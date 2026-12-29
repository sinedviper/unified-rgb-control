//! Serial protocol of the Ocypus Sigma L24 Pro display (USB `33C3:7789`).
//!
//! Derived from the vendor's Ocypus Display 1.0.76 for model
//! "TXW818-NV3052C-3.5inch-hor", firmware 4.6. See "Ocypus LCD" in
//! DEVELOPMENT_PLAN.md.
//!
//! The vendor protocol also has commands that replace the firmware of the display
//! and change its serial number and region. They must not be added.

use std::{
    io::{self, Read, Write},
    thread,
    time::{Duration, Instant},
};

use image::RgbImage;
use jpeg_encoder::{ColorType, Encoder, EncodingError, SamplingFactor};
use serde::Deserialize;

const START_STREAM: u8 = 0x11;
const GET_INFO: u8 = 0x06;
const SET_BRIGHTNESS: u8 = 0x03;
const RESTART: u8 = 0x01;
/// Goes back to what the display shows by itself.
const STAND_BY: u8 = 0x14;
/// Firmware 4.6 ignores a command that arrives together with `END_OF_IMAGE`.
pub const PAUSE: Duration = Duration::from_millis(50);
/// The display only restarts right after it has shown pictures.
const PAUSE_BEFORE_RESTART: Duration = Duration::from_millis(8);
/// Ends a JPEG that was cut off, so that the display listens to commands again.
const END_OF_IMAGE: &[u8] = &[0xff, 0xd9, 0xff, 0xd9];
const INFO_TIMEOUT: Duration = Duration::from_secs(3);
/// Limit the vendor software uses for this firmware.
const MAX_JPEG_SIZE: usize = 80 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DisplayInfo {
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub angle: i32,
    pub model: String,
    pub version: String,
}

/// The JSON in the reply: `{"cmd":"info","data":{...}}`.
#[derive(Deserialize)]
struct InfoReply {
    data: DisplayInfo,
}

impl DisplayInfo {
    /// Refuses displays that the vendor software drives in a different way.
    pub fn check_supported(&self) -> Result<(), String> {
        let firmware: f32 = self.version.parse().unwrap_or(0.0);
        let other_protocol = ["2.99", "TXW813-ST7789-2.8inch", "qspi"]
            .iter()
            .any(|part| self.model.contains(part));
        let plausible_size = (1..=1024).contains(&self.width) && (1..=1024).contains(&self.height);
        if firmware <= 2.8 || other_protocol || !plausible_size || self.angle != 0 {
            return Err(format!(
                "This display is not supported ({}, firmware {})",
                self.model, self.version
            ));
        }
        Ok(())
    }
}

/// 55 AA, u16 total length, key, payload, u16 sum of all preceding bytes.
fn command(key: u8, payload: &[u8]) -> Vec<u8> {
    let mut packet = vec![0x55, 0xaa];
    packet.extend_from_slice(&(payload.len() as u16 + 7).to_le_bytes());
    packet.push(key);
    packet.extend_from_slice(payload);
    append_checksum(&mut packet);
    packet
}

fn append_checksum(data: &mut Vec<u8>) {
    let sum = data
        .iter()
        .fold(0u16, |sum, byte| sum.wrapping_add(u16::from(*byte)));
    data.extend_from_slice(&sum.to_le_bytes());
}

/// One picture as it is sent while streaming: u32 length, JPEG, checksum.
pub fn encode_frame(picture: &RgbImage) -> Result<Vec<u8>, EncodingError> {
    let mut quality = 95;
    loop {
        let mut jpeg = Vec::new();
        let mut encoder = Encoder::new(&mut jpeg, quality);
        // Chromium, which the vendor software encodes with, uses 4:2:0.
        encoder.set_sampling_factor(SamplingFactor::F_2_2);
        encoder.encode(
            picture.as_raw(),
            picture.width() as u16,
            picture.height() as u16,
            ColorType::Rgb,
        )?;
        if jpeg.len() <= MAX_JPEG_SIZE || quality <= 5 {
            let mut frame = (jpeg.len() as u32).to_le_bytes().to_vec();
            frame.append(&mut jpeg);
            append_checksum(&mut frame);
            return Ok(frame);
        }
        quality -= 5;
    }
}

/// The JPEG inside an encoded frame.
pub fn jpeg_of(frame: &[u8]) -> &[u8] {
    &frame[4..frame.len() - 2]
}

/// Brings the display into a known state.
pub fn reset(port: &mut impl Write) -> io::Result<()> {
    port.write_all(END_OF_IMAGE)?;
    port.write_all(&[0; 4])
}

/// Also has to be repeated while streaming.
pub fn start_stream(port: &mut impl Write) -> io::Result<()> {
    port.write_all(&command(START_STREAM, &[]))
}

/// In percent. The vendor software sets it after each connection.
pub fn set_brightness(port: &mut impl Write, brightness: u8) -> io::Result<()> {
    port.write_all(&command(SET_BRIGHTNESS, &[brightness]))?;
    thread::sleep(PAUSE);
    Ok(())
}

pub fn stop_stream(port: &mut impl Write) -> io::Result<()> {
    port.write_all(END_OF_IMAGE)?;
    thread::sleep(PAUSE);
    port.write_all(&command(STAND_BY, &[0, 0]))
}

/// Ends the stream and restarts the display, as the vendor software does when it
/// quits. The display leaves USB about two seconds later.
pub fn restart(port: &mut impl Write) -> io::Result<()> {
    port.write_all(END_OF_IMAGE)?;
    thread::sleep(PAUSE_BEFORE_RESTART);
    port.write_all(&command(RESTART, &[]))
}

/// The port needs a short read timeout.
pub fn read_info(port: &mut (impl Read + Write)) -> io::Result<DisplayInfo> {
    port.write_all(&command(GET_INFO, &[]))?;
    let deadline = Instant::now() + INFO_TIMEOUT;
    let mut received = Vec::new();
    let mut chunk = [0; 1024];
    while Instant::now() < deadline {
        match port.read(&mut chunk) {
            Ok(count) => received.extend_from_slice(&chunk[..count]),
            Err(error) if error.kind() == io::ErrorKind::TimedOut => continue,
            Err(error) => return Err(error),
        }
        // JSON between the 5-byte header and the checksum.
        let json = received
            .len()
            .checked_sub(2)
            .and_then(|end| received.get(5..end));
        if let Some(Ok(reply)) = json.map(serde_json::from_slice::<InfoReply>) {
            return Ok(reply.data);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        if received.is_empty() {
            "the display did not answer".to_string()
        } else {
            format!(
                "the display sent an unknown answer ({} bytes)",
                received.len()
            )
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns queued chunks on read and records writes.
    struct FakePort {
        replies: Vec<Vec<u8>>,
        written: Vec<u8>,
    }

    impl Read for FakePort {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if self.replies.is_empty() {
                return Err(io::ErrorKind::TimedOut.into());
            }
            let chunk = self.replies.remove(0);
            buffer[..chunk.len()].copy_from_slice(&chunk);
            Ok(chunk.len())
        }
    }

    impl Write for FakePort {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            self.written.extend_from_slice(data);
            Ok(data.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn info() -> DisplayInfo {
        DisplayInfo {
            width: 640,
            height: 480,
            angle: 0,
            model: "TXW818-NV3052C-3.5inch-hor".into(),
            version: "4.6".into(),
        }
    }

    #[test]
    fn commands_have_length_and_checksum() {
        // 0x55 + 0xaa + 0x07 + 0x06 = 0x10c
        assert_eq!(
            command(GET_INFO, &[]),
            [0x55, 0xaa, 0x07, 0x00, 0x06, 0x0c, 0x01]
        );
    }

    #[test]
    fn a_stream_ends_with_standby() {
        let mut port = FakePort {
            replies: vec![],
            written: vec![],
        };
        stop_stream(&mut port).unwrap();
        let standby = [0x55, 0xaa, 0x09, 0x00, 0x14, 0x00, 0x00, 0x1c, 0x01];
        assert_eq!(port.written, [END_OF_IMAGE, &standby].concat());
    }

    #[test]
    fn restarts_right_after_the_stream() {
        let mut port = FakePort {
            replies: vec![],
            written: vec![],
        };
        restart(&mut port).unwrap();
        let command = [0x55, 0xaa, 0x07, 0x00, 0x01, 0x07, 0x01];
        assert_eq!(port.written, [END_OF_IMAGE, &command].concat());
    }

    #[test]
    fn reads_info_that_arrives_in_pieces() {
        let json = br#"{"cmd":"info","data":{"uid":"x","width":640,"height":480,"diplay_on":true,"brightness":100,"model":"TXW818-NV3052C-3.5inch-hor","version":"4.6"}}"#;
        let reply = command(GET_INFO, json);
        let mut port = FakePort {
            replies: vec![reply[..20].to_vec(), reply[20..].to_vec()],
            written: vec![],
        };
        assert_eq!(read_info(&mut port).unwrap(), info());
        assert_eq!(port.written, command(GET_INFO, &[]));
    }

    #[test]
    fn unknown_displays_are_refused() {
        assert!(info().check_supported().is_ok());
        let refused = [
            DisplayInfo {
                version: "2.8".into(),
                ..info()
            },
            DisplayInfo {
                model: "X-qspi".into(),
                ..info()
            },
            DisplayInfo {
                angle: 90,
                ..info()
            },
            DisplayInfo { width: 0, ..info() },
        ];
        assert!(refused.iter().all(|d| d.check_supported().is_err()));
    }

    #[test]
    fn frames_fit_the_limit_and_contain_a_readable_jpeg() {
        // Noise is the worst case for JPEG.
        let mut seed = 1u32;
        let noise = RgbImage::from_fn(640, 480, |_, _| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            image::Rgb([(seed >> 24) as u8, (seed >> 16) as u8, (seed >> 8) as u8])
        });
        let frame = encode_frame(&noise).unwrap();
        let (body, checksum) = frame.split_at(frame.len() - 2);
        let jpeg = &body[4..];
        assert_eq!(body[..4], (jpeg.len() as u32).to_le_bytes());
        assert!(jpeg.len() <= MAX_JPEG_SIZE);
        let mut expected = body.to_vec();
        append_checksum(&mut expected);
        assert_eq!(checksum, &expected[body.len()..]);
        let decoded = image::load_from_memory(jpeg).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (640, 480));
    }
}
