//! OpenRGB SDK protocol 6: packet framing and data blocks.
//!
//! Layouts follow `Documentation/OpenRGBSDK.md` of OpenRGB 1.1. All integers
//! are little-endian; strings carry a u16 length that includes the final NUL.

use std::{
    io::{self, Read, Write},
    ops::Range,
};

pub const PROTOCOL_VERSION: u32 = 6;
const MAGIC: &[u8; 4] = b"ORGB";
/// Same limit as OPENRGB_SDK_MAX_PACKET_SIZE.
const MAX_PACKET_SIZE: u32 = 8 * 1024 * 1024;

pub mod packet {
    pub const REQUEST_CONTROLLER_COUNT: u32 = 0;
    pub const REQUEST_CONTROLLER_DATA: u32 = 1;
    pub const ACK: u32 = 10;
    pub const REQUEST_PROTOCOL_VERSION: u32 = 40;
    pub const SET_CLIENT_NAME: u32 = 50;
    pub const RESIZE_ZONE: u32 = 1000;
    pub const UPDATE_LEDS: u32 = 1050;
    pub const UPDATE_MODE: u32 = 1101;
}

pub const MODE_FLAG_HAS_SPEED: u32 = 1 << 0;
pub const MODE_FLAG_HAS_BRIGHTNESS: u32 = 1 << 4;
pub const MODE_FLAG_HAS_PER_LED_COLOR: u32 = 1 << 5;
pub const MODE_FLAG_HAS_MODE_SPECIFIC_COLOR: u32 = 1 << 6;
pub const MODE_FLAG_AUTOMATIC_SAVE: u32 = 1 << 9;

/// The zone has one color no matter how many LEDs are configured.
const ZONE_FLAG_SIZE_EFFECTS_ONLY: u32 = 1 << 0;

pub const MODE_COLORS_NONE: u32 = 0;
pub const MODE_COLORS_PER_LED: u32 = 1;
pub const MODE_COLORS_MODE_SPECIFIC: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packet {
    pub device_id: u32,
    pub id: u32,
    pub data: Vec<u8>,
}

pub fn write_packet(w: &mut impl Write, device_id: u32, id: u32, data: &[u8]) -> io::Result<()> {
    let mut buffer = Vec::with_capacity(16 + data.len());
    buffer.extend_from_slice(MAGIC);
    put_u32(&mut buffer, device_id);
    put_u32(&mut buffer, id);
    put_u32(&mut buffer, data.len() as u32);
    buffer.extend_from_slice(data);
    w.write_all(&buffer)
}

pub fn read_packet(r: &mut impl Read) -> io::Result<Packet> {
    let mut header = [0u8; 16];
    r.read_exact(&mut header)?;
    if &header[..4] != MAGIC {
        return Err(invalid("not an OpenRGB packet"));
    }
    let mut fields = Reader::new(&header[4..]);
    let (device_id, id, size) = (fields.u32()?, fields.u32()?, fields.u32()?);
    if size > MAX_PACKET_SIZE {
        return Err(invalid("packet is too large"));
    }
    let mut data = vec![0; size as usize];
    r.read_exact(&mut data)?;
    Ok(Packet {
        device_id,
        id,
        data,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mode {
    pub name: String,
    pub flags: u32,
    pub speed_min: u32,
    pub speed_max: u32,
    pub brightness_min: u32,
    pub brightness_max: u32,
    pub colors_min: u32,
    pub colors_max: u32,
    pub speed: u32,
    pub brightness: u32,
    pub direction: u32,
    pub color_mode: u32,
    /// OpenRGB packs colors as 0x00BBGGRR.
    pub colors: Vec<u32>,
}

impl Mode {
    pub fn has(&self, flag: u32) -> bool {
        self.flags & flag != 0
    }

    fn parse(r: &mut Reader) -> io::Result<Self> {
        Ok(Self {
            name: r.string()?,
            flags: r.u32()?,
            speed_min: r.u32()?,
            speed_max: r.u32()?,
            brightness_min: r.u32()?,
            brightness_max: r.u32()?,
            colors_min: r.u32()?,
            colors_max: r.u32()?,
            speed: r.u32()?,
            brightness: r.u32()?,
            direction: r.u32()?,
            color_mode: r.u32()?,
            colors: r.colors()?,
        })
    }

    fn write(&self, out: &mut Vec<u8>) {
        put_string(out, &self.name);
        for value in [
            self.flags,
            self.speed_min,
            self.speed_max,
            self.brightness_min,
            self.brightness_max,
            self.colors_min,
            self.colors_max,
            self.speed,
            self.brightness,
            self.direction,
            self.color_mode,
        ] {
            put_u32(out, value);
        }
        put_colors(out, &self.colors);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Zone {
    pub name: String,
    pub led_count: u32,
    /// Number of entries this zone has in `Controller::colors`.
    pub color_count: usize,
}

impl Zone {
    fn parse(r: &mut Reader) -> io::Result<Self> {
        let name = r.string()?;
        r.skip(12)?; // type, leds_min, leds_max
        let led_count = r.u32()?;
        r.skip_block()?; // matrix map
        for _ in 0..r.u16()? {
            r.skip_block()?; // segment name
            r.skip(12)?; // type, start index, LED count
            r.skip_block()?; // matrix map
            r.skip(4)?; // flags
        }
        let flags = r.u32()?;
        r.skip(4)?; // active mode
        for _ in 0..r.u16()? {
            Mode::parse(r)?;
        }
        r.skip_block()?; // display name
        let color_count = if flags & ZONE_FLAG_SIZE_EFFECTS_ONLY != 0 {
            led_count.min(1)
        } else {
            led_count
        };
        Ok(Self {
            name,
            led_count,
            color_count: color_count as usize,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Controller {
    pub kind: u32,
    pub name: String,
    pub vendor: String,
    /// Names the OpenRGB driver.
    pub description: String,
    pub active_mode: usize,
    pub modes: Vec<Mode>,
    pub zones: Vec<Zone>,
    pub colors: Vec<u32>,
}

impl Controller {
    /// The entries of `colors` that belong to a zone. Zones are stored one
    /// after another.
    pub fn zone_colors(&self, zone: usize) -> Option<Range<usize>> {
        let count = self.zones.get(zone)?.color_count;
        let start = self.zones[..zone].iter().map(|z| z.color_count).sum();
        let range = start..start + count;
        (range.end <= self.colors.len()).then_some(range)
    }
}

/// Parses the response to REQUEST_CONTROLLER_DATA. Fields after the colors are
/// not used and therefore not read.
pub fn parse_controller(data: &[u8]) -> io::Result<Controller> {
    let mut r = Reader::new(data);
    if r.u32()? as usize != data.len() {
        return Err(invalid("device data has the wrong size"));
    }
    let kind = r.u32()?;
    let name = r.string()?;
    let vendor = r.string()?;
    let description = r.string()?;
    for _ in 0..3 {
        r.skip_block()?; // version, serial, location
    }
    let mode_count = r.u16()?;
    let active_mode = r.u32()? as usize;
    let modes = (0..mode_count)
        .map(|_| Mode::parse(&mut r))
        .collect::<io::Result<_>>()?;
    let zones = (0..r.u16()?)
        .map(|_| Zone::parse(&mut r))
        .collect::<io::Result<_>>()?;
    for _ in 0..r.u16()? {
        r.skip_block()?; // LED name
    }
    Ok(Controller {
        kind,
        name,
        vendor,
        description,
        active_mode,
        modes,
        zones,
        colors: r.colors()?,
    })
}

/// Parses the response to REQUEST_CONTROLLER_COUNT into device IDs.
pub fn parse_controller_ids(data: &[u8]) -> io::Result<Vec<u32>> {
    let mut r = Reader::new(data);
    (0..r.u32()?).map(|_| r.u32()).collect()
}

pub fn parse_u32(data: &[u8]) -> io::Result<u32> {
    Reader::new(data).u32()
}

/// Returns the acknowledged packet ID and the status code.
pub fn parse_ack(data: &[u8]) -> io::Result<(u32, u32)> {
    let mut r = Reader::new(data);
    Ok((r.u32()?, r.u32()?))
}

pub fn update_mode_data(index: usize, mode: &Mode) -> Vec<u8> {
    with_size_prefix(|out| {
        put_u32(out, index as u32);
        mode.write(out);
    })
}

pub fn resize_zone_data(zone: usize, led_count: u32) -> Vec<u8> {
    [zone as u32, led_count].map(u32::to_le_bytes).concat()
}

pub fn update_leds_data(colors: &[u32]) -> Vec<u8> {
    with_size_prefix(|out| put_colors(out, colors))
}

/// The leading size field counts itself.
fn with_size_prefix(write: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
    let mut out = vec![0; 4];
    write(&mut out);
    let size = out.len() as u32;
    out[..4].copy_from_slice(&size.to_le_bytes());
    out
}

fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn put_string(out: &mut Vec<u8>, value: &str) {
    out.extend_from_slice(&(value.len() as u16 + 1).to_le_bytes());
    out.extend_from_slice(value.as_bytes());
    out.push(0);
}

fn put_colors(out: &mut Vec<u8>, colors: &[u32]) {
    out.extend_from_slice(&(colors.len() as u16).to_le_bytes());
    for color in colors {
        put_u32(out, *color);
    }
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { rest: data }
    }

    fn take(&mut self, count: usize) -> io::Result<&'a [u8]> {
        let (head, rest) = self
            .rest
            .split_at_checked(count)
            .ok_or_else(|| invalid("packet data is truncated"))?;
        self.rest = rest;
        Ok(head)
    }

    fn skip(&mut self, count: usize) -> io::Result<()> {
        self.take(count).map(|_| ())
    }

    /// Skips a block that starts with its u16 length.
    fn skip_block(&mut self) -> io::Result<()> {
        let length = self.u16()?;
        self.skip(length.into())
    }

    fn u16(&mut self) -> io::Result<u16> {
        let bytes = self.take(2)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    fn u32(&mut self) -> io::Result<u32> {
        let bytes = self.take(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn string(&mut self) -> io::Result<String> {
        let length = self.u16()?;
        let bytes = self.take(length.into())?;
        Ok(String::from_utf8_lossy(bytes)
            .trim_end_matches('\0')
            .to_owned())
    }

    fn colors(&mut self) -> io::Result<Vec<u32>> {
        (0..self.u16()?).map(|_| self.u32()).collect()
    }
}

#[cfg(test)]
pub mod test_data {
    use super::*;

    pub fn mode(name: &str, flags: u32, color_mode: u32, colors: Vec<u32>) -> Mode {
        Mode {
            name: name.into(),
            flags,
            speed_min: 0,
            speed_max: 0,
            brightness_min: 1,
            brightness_max: 10,
            colors_min: colors.len() as u32,
            colors_max: colors.len() as u32,
            speed: 0,
            brightness: 10,
            direction: 0,
            color_mode,
            colors,
        }
    }

    /// Encodes a controller the way an OpenRGB 1.1 server does, including one
    /// matrix map, one segment and one zone mode to exercise skipping.
    pub fn encode_controller(c: &Controller) -> Vec<u8> {
        with_size_prefix(|out| {
            put_u32(out, c.kind);
            for text in [&c.name, &c.vendor, &c.description, "1.0", "", "bus"] {
                put_string(out, text);
            }
            out.extend_from_slice(&(c.modes.len() as u16).to_le_bytes());
            put_u32(out, c.active_mode as u32);
            c.modes.iter().for_each(|m| m.write(out));
            out.extend_from_slice(&(c.zones.len() as u16).to_le_bytes());
            for zone in &c.zones {
                put_string(out, &zone.name);
                [1, 0, 240, zone.led_count]
                    .iter()
                    .for_each(|v| put_u32(out, *v));
                out.extend_from_slice(&12u16.to_le_bytes()); // 1x1 matrix map
                [1, 1, 0].iter().for_each(|v| put_u32(out, *v));
                out.extend_from_slice(&1u16.to_le_bytes()); // one segment
                put_string(out, "segment");
                [1, 0, 1].iter().for_each(|v| put_u32(out, *v));
                out.extend_from_slice(&0u16.to_le_bytes());
                put_u32(out, 0);
                let effects_only = zone.color_count as u32 != zone.led_count;
                put_u32(out, effects_only.into()); // zone flags
                put_u32(out, u32::MAX); // zone active mode
                out.extend_from_slice(&1u16.to_le_bytes()); // one zone mode
                mode("zone mode", 0, 0, vec![]).write(out);
                put_string(out, "");
            }
            out.extend_from_slice(&(c.colors.len() as u16).to_le_bytes());
            c.colors.iter().for_each(|_| put_string(out, "LED"));
            put_colors(out, &c.colors);
            out.extend_from_slice(&0u16.to_le_bytes());
            put_u32(out, 1);
            put_string(out, "");
            put_u32(out, 1);
            out.push(0);
        })
    }
}

#[cfg(test)]
mod tests {
    use super::test_data::*;
    use super::*;

    fn sample() -> Controller {
        Controller {
            kind: 2,
            name: "GPU".into(),
            vendor: "Vendor".into(),
            description: "Driver".into(),
            active_mode: 1,
            modes: vec![
                mode(
                    "Direct",
                    MODE_FLAG_HAS_PER_LED_COLOR,
                    MODE_COLORS_PER_LED,
                    vec![],
                ),
                mode(
                    "Static",
                    MODE_FLAG_HAS_MODE_SPECIFIC_COLOR,
                    MODE_COLORS_MODE_SPECIFIC,
                    vec![0xff],
                ),
            ],
            zones: vec![
                Zone {
                    name: "Header".into(),
                    led_count: 8,
                    color_count: 1,
                },
                Zone {
                    name: "Side".into(),
                    led_count: 2,
                    color_count: 2,
                },
            ],
            colors: vec![0x0000ff, 0xff0000, 0],
        }
    }

    #[test]
    fn parses_a_controller() {
        assert_eq!(
            parse_controller(&encode_controller(&sample())).unwrap(),
            sample()
        );
    }

    #[test]
    fn zones_map_to_consecutive_colors() {
        assert_eq!(sample().zone_colors(0), Some(0..1));
        assert_eq!(sample().zone_colors(1), Some(1..3));
        assert_eq!(sample().zone_colors(2), None);
    }

    #[test]
    fn truncated_controller_data_is_an_error_at_every_length() {
        let full = encode_controller(&sample());
        let needed = full.len() - (2 + 4 + 3 + 5); // fields after the colors
        for length in 0..needed {
            let mut data = full[..length].to_vec();
            if length >= 4 {
                data[..4].copy_from_slice(&(length as u32).to_le_bytes());
            }
            assert!(parse_controller(&data).is_err(), "length {length}");
        }
    }

    #[test]
    fn rejects_bad_magic_and_oversized_packets() {
        assert!(read_packet(&mut &b"XXXX\0\0\0\0\0\0\0\0\0\0\0\0"[..]).is_err());
        let mut oversized = b"ORGB\0\0\0\0\0\0\0\0".to_vec();
        oversized.extend_from_slice(&(MAX_PACKET_SIZE + 1).to_le_bytes());
        let error = read_packet(&mut &oversized[..]).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn update_leds_has_the_documented_layout() {
        assert_eq!(
            update_leds_data(&[0x0000ff]),
            [10, 0, 0, 0, 1, 0, 0xff, 0, 0, 0]
        );
    }
}
