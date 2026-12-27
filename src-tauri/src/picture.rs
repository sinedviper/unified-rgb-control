//! Still and animated pictures.

use std::{
    fs,
    io::{self, Cursor},
    path::Path,
    time::Duration,
};

use image::{
    AnimationDecoder, DynamicImage, Frames, ImageFormat, ImageReader, ImageResult, RgbImage,
    codecs::{gif::GifDecoder, webp::WebPDecoder},
};

const MAX_ANIMATION_BYTES: u64 = 64 * 1024 * 1024;
const MAX_FRAMES: usize = 900;
const STILL_DELAY: Duration = Duration::from_secs(1);

pub type FrameSource = Box<dyn Iterator<Item = ImageResult<(RgbImage, Duration)>>>;

#[derive(Clone)]
pub enum Picture {
    Still(RgbImage),
    /// The unchanged file, because decoded frames would need too much memory.
    Animated {
        format: ImageFormat,
        data: Vec<u8>,
    },
}

impl Picture {
    pub fn open(path: &Path) -> Result<Self, String> {
        let failed = |e: &dyn std::fmt::Display| format!("Could not read the picture: {e}");
        let reader = open_reader(path).map_err(|e| failed(&e))?;
        let format = reader.format();
        if let Some(format @ (ImageFormat::Gif | ImageFormat::WebP)) = format {
            let size = fs::metadata(path).map_err(|e| failed(&e))?.len();
            if size <= MAX_ANIMATION_BYTES {
                let data = fs::read(path).map_err(|e| failed(&e))?;
                let frames = decode(format, data.clone()).map_err(|e| failed(&e))?;
                if frames.is_some_and(|frames| frames.take(2).flatten().count() > 1) {
                    return Ok(Self::Animated { format, data });
                }
            } else {
                return Err("GIF and WebP files can be at most 64 MB".into());
            }
        }
        let image = reader.decode().map_err(|e| failed(&e))?;
        Ok(Self::Still(on_black(image)))
    }

    /// Decodes the whole animation once to find problems before it is used.
    pub fn check(&self) -> Result<(), String> {
        let mut count = 0;
        for frame in self.frames().map_err(|e| e.to_string())? {
            frame.map_err(|e| format!("The animation is damaged: {e}"))?;
            count += 1;
            if count > MAX_FRAMES {
                return Err(format!(
                    "The animation is too long (at most {MAX_FRAMES} frames)"
                ));
            }
        }
        Ok(())
    }

    /// Every frame once, with the time it is shown.
    pub fn frames(&self) -> ImageResult<FrameSource> {
        match self {
            Self::Still(image) => Ok(Box::new(std::iter::once(Ok((image.clone(), STILL_DELAY))))),
            Self::Animated { format, data } => {
                let frames = decode(*format, data.clone())?;
                Ok(Box::new(frames.into_iter().flatten().map(|frame| {
                    frame.map(|frame| {
                        let delay = playback_delay(frame.delay().into());
                        (on_black(frame.into_buffer().into()), delay)
                    })
                })))
            }
        }
    }
}

/// Only the first frame of an animation.
pub fn open_first_frame(path: &Path) -> ImageResult<RgbImage> {
    open_reader(path)?.decode().map(on_black)
}

fn open_reader(path: &Path) -> io::Result<ImageReader<io::BufReader<fs::File>>> {
    ImageReader::open(path)?.with_guessed_format()
}

/// `None` if the file has no animation.
fn decode(format: ImageFormat, data: Vec<u8>) -> ImageResult<Option<Frames<'static>>> {
    let data = Cursor::new(data);
    if format == ImageFormat::Gif {
        return Ok(Some(GifDecoder::new(data)?.into_frames()));
    }
    let decoder = WebPDecoder::new(data)?;
    Ok(decoder.has_animation().then(|| decoder.into_frames()))
}

/// Browsers also treat very short delays as unset.
fn playback_delay(delay: Duration) -> Duration {
    if delay <= Duration::from_millis(10) {
        Duration::from_millis(100)
    } else {
        delay
    }
}

fn on_black(image: DynamicImage) -> RgbImage {
    if !image.color().has_alpha() {
        return image.into_rgb8();
    }
    let image = image.into_rgba8();
    RgbImage::from_fn(image.width(), image.height(), |x, y| {
        let [r, g, b, a] = image.get_pixel(x, y).0;
        image::Rgb([r, g, b].map(|c| (u16::from(c) * u16::from(a) / 255) as u8))
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use image::{Delay, Frame, Rgba, RgbaImage, codecs::gif::GifEncoder};

    pub fn write_gif(path: &Path, colors: &[[u8; 4]], delay_ms: u32) {
        let mut encoder = GifEncoder::new(fs::File::create(path).unwrap());
        for color in colors {
            let image = RgbaImage::from_pixel(64, 48, Rgba(*color));
            let delay = Delay::from_numer_denom_ms(delay_ms, 1);
            encoder
                .encode_frame(Frame::from_parts(image, 0, 0, delay))
                .unwrap();
        }
    }

    #[test]
    fn reads_all_frames_of_a_gif() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.gif");
        write_gif(&path, &[[255, 0, 0, 255], [0, 0, 255, 255]], 50);
        let picture = Picture::open(&path).unwrap();
        assert!(matches!(picture, Picture::Animated { .. }));
        picture.check().unwrap();
        let frames: Vec<_> = picture.frames().unwrap().map(Result::unwrap).collect();
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].0.get_pixel(5, 5).0, [255, 0, 0]);
        assert_eq!(frames[1].0.get_pixel(5, 5).0, [0, 0, 255]);
        assert_eq!(frames[1].1, Duration::from_millis(50));
    }

    #[test]
    fn reads_all_frames_of_a_webp() {
        fn chunk(name: &[u8; 4], data: &[u8]) -> Vec<u8> {
            [&name[..], &(data.len() as u32).to_le_bytes(), data].concat()
        }
        // Width - 1 and height - 1 as 24-bit numbers, for 64x48.
        let size = [63, 0, 0, 47, 0, 0];
        let mut body = b"WEBP".to_vec();
        body.extend(chunk(b"VP8X", &[&[2, 0, 0, 0][..], &size].concat()));
        body.extend(chunk(b"ANIM", &[0; 6]));
        for color in [[255, 0, 0], [0, 0, 255]] {
            let mut still = Cursor::new(vec![]);
            RgbImage::from_pixel(64, 48, image::Rgb(color))
                .write_to(&mut still, ImageFormat::WebP)
                .unwrap();
            // Position, size, 70 ms, flags, then the picture without its file header.
            let header = [&[0; 6][..], &size, &[70, 0, 0, 0]].concat();
            body.extend(chunk(b"ANMF", &[&header, &still.get_ref()[12..]].concat()));
        }
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.webp");
        fs::write(&path, chunk(b"RIFF", &body)).unwrap();

        let picture = Picture::open(&path).unwrap();
        assert!(matches!(picture, Picture::Animated { .. }));
        picture.check().unwrap();
        let frames: Vec<_> = picture.frames().unwrap().map(Result::unwrap).collect();
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].0.get_pixel(5, 5).0, [255, 0, 0]);
        assert_eq!(frames[1].0.get_pixel(5, 5).0, [0, 0, 255]);
        assert_eq!(frames[1].1, Duration::from_millis(70));
        assert!(open_first_frame(&path).is_ok());
    }

    #[test]
    fn a_gif_with_one_frame_is_a_still_picture() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.gif");
        write_gif(&path, &[[255, 0, 0, 255]], 50);
        assert!(matches!(Picture::open(&path), Ok(Picture::Still(_))));
    }

    #[test]
    fn long_animations_are_refused() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.gif");
        write_gif(&path, &vec![[1, 2, 3, 255]; MAX_FRAMES + 1], 50);
        assert!(Picture::open(&path).unwrap().check().is_err());
    }

    #[test]
    fn transparent_pixels_become_black() {
        let image = RgbaImage::from_pixel(1, 1, Rgba([200, 100, 50, 0]));
        assert_eq!(on_black(image.into()).get_pixel(0, 0).0, [0, 0, 0]);
    }

    #[test]
    fn missing_delays_get_a_usual_speed() {
        assert_eq!(playback_delay(Duration::ZERO), Duration::from_millis(100));
        let normal = Duration::from_millis(20);
        assert_eq!(playback_delay(normal), normal);
    }
}
