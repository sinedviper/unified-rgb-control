use std::{
    fmt, io,
    net::{SocketAddr, TcpStream},
    time::Duration,
};

use super::protocol::{self, Controller, Mode, PROTOCOL_VERSION, Packet, packet};

const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);
const IO_TIMEOUT: Duration = Duration::from_secs(3);
const CLIENT_NAME: &[u8] = b"Unified RGB Control\0";

#[derive(Debug)]
pub enum Error {
    /// The connection cannot be used any more.
    Io(io::Error),
    IncompatibleServer(u32),
    /// The server refused one request; the connection is still usable.
    Rejected(u32),
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "Lost the connection to OpenRGB: {error}"),
            Self::IncompatibleServer(version) => write!(
                f,
                "OpenRGB 1.0 or newer is required (server uses SDK protocol {version}, \
                 this app needs {PROTOCOL_VERSION})"
            ),
            Self::Rejected(status) => write!(f, "OpenRGB rejected the request (status {status})"),
        }
    }
}

/// A blocking connection to an OpenRGB SDK server.
pub struct Client {
    stream: TcpStream,
}

impl Client {
    pub fn connect(address: SocketAddr) -> Result<Self, Error> {
        let stream = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT)?;
        stream.set_read_timeout(Some(IO_TIMEOUT))?;
        stream.set_write_timeout(Some(IO_TIMEOUT))?;
        stream.set_nodelay(true)?;
        let mut client = Self { stream };

        let reply = client.request(
            0,
            packet::REQUEST_PROTOCOL_VERSION,
            &PROTOCOL_VERSION.to_le_bytes(),
        )?;
        let version = protocol::parse_u32(&reply)?;
        if version < PROTOCOL_VERSION {
            return Err(Error::IncompatibleServer(version));
        }
        client.command(0, packet::SET_CLIENT_NAME, CLIENT_NAME)?;
        Ok(client)
    }

    pub fn controller_ids(&mut self) -> Result<Vec<u32>, Error> {
        let reply = self.request(0, packet::REQUEST_CONTROLLER_COUNT, &[])?;
        Ok(protocol::parse_controller_ids(&reply)?)
    }

    pub fn controller(&mut self, id: u32) -> Result<Controller, Error> {
        let reply = self.request(
            id,
            packet::REQUEST_CONTROLLER_DATA,
            &PROTOCOL_VERSION.to_le_bytes(),
        )?;
        Ok(protocol::parse_controller(&reply)?)
    }

    pub fn update_mode(&mut self, id: u32, index: usize, mode: &Mode) -> Result<(), Error> {
        let data = protocol::update_mode_data(index, mode);
        self.command(id, packet::UPDATE_MODE, &data)
    }

    pub fn resize_zone(&mut self, id: u32, zone: usize, led_count: u32) -> Result<(), Error> {
        let data = protocol::resize_zone_data(zone, led_count);
        self.command(id, packet::RESIZE_ZONE, &data)
    }

    pub fn update_leds(&mut self, id: u32, colors: &[u32]) -> Result<(), Error> {
        self.command(id, packet::UPDATE_LEDS, &protocol::update_leds_data(colors))
    }

    /// Sends a packet that is answered with data.
    fn request(&mut self, device_id: u32, id: u32, data: &[u8]) -> Result<Vec<u8>, Error> {
        protocol::write_packet(&mut self.stream, device_id, id, data)?;
        self.wait_for(device_id, id, |p| {
            (p.id == id && p.device_id == device_id).then_some(p.data)
        })
    }

    /// Sends a packet that is only acknowledged.
    fn command(&mut self, device_id: u32, id: u32, data: &[u8]) -> Result<(), Error> {
        protocol::write_packet(&mut self.stream, device_id, id, data)?;
        self.wait_for(device_id, id, |p| (p.id == packet::ACK).then_some(()))
    }

    /// Reads until `accept` matches or the server reports a failure of packet
    /// `id`. Notifications and acknowledgements of earlier packets are skipped.
    fn wait_for<T>(
        &mut self,
        device_id: u32,
        id: u32,
        accept: impl Fn(Packet) -> Option<T>,
    ) -> Result<T, Error> {
        loop {
            let received = protocol::read_packet(&mut self.stream)?;
            if received.id == packet::ACK {
                let (acked_id, status) = protocol::parse_ack(&received.data)?;
                if acked_id != id || received.device_id != device_id {
                    continue;
                }
                if status != 0 {
                    return Err(Error::Rejected(status));
                }
            }
            if let Some(value) = accept(received) {
                return Ok(value);
            }
        }
    }
}
