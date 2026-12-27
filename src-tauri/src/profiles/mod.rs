//! Profiles: a set of colors plus a picture for the display.
//!
//! Stored in the app data folder as `profiles.json` and `pictures/<id>.png`,
//! or `.gif` and `.webp` for animations.

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};

use base64::{Engine, prelude::BASE64_STANDARD};
use image::{DynamicImage, ImageFormat, RgbImage};
use serde::{Deserialize, Serialize};

use crate::{
    devices::{AdapterRegistry, Device, Lighting, Rgb},
    ocypus::DisplaySize,
    picture::{self, Crop, Picture},
};

/// Larger pictures are scaled down when added.
const MAX_PICTURE_SIDE: u32 = 2560;
const MAX_PREVIEW_SIDE: u32 = 1024;
/// Larger animations are previewed as a still picture.
const MAX_ANIMATED_PREVIEW_BYTES: usize = 8 * 1024 * 1024;
const PICTURE_EXTENSIONS: [&str; 3] = ["png", "gif", "webp"];

/// Devices and zones are stored by name because their IDs change whenever
/// OpenRGB restarts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// `None` stands for every device.
    device: Option<String>,
    /// Tells devices with the same name apart, such as memory modules. `None`
    /// stands for all of them.
    position: Option<usize>,
    zone: Option<String>,
    lighting: Lighting,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Profile {
    id: u32,
    name: String,
    entries: Vec<Entry>,
    has_picture: bool,
    /// `None` shows as much as possible of the middle.
    crop: Option<Crop>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Data {
    profiles: Vec<Profile>,
    active: Option<u32>,
    apply_on_start: bool,
}

impl Default for Data {
    fn default() -> Self {
        let theme = |id, name: &str, color, brightness| Profile {
            id,
            name: name.into(),
            entries: vec![Entry {
                device: None,
                position: None,
                zone: None,
                lighting: Lighting::Static {
                    color: Rgb(color),
                    brightness,
                },
            }],
            has_picture: false,
            crop: None,
        };
        Self {
            profiles: vec![
                theme(1, "Ice White", [190, 225, 255], 100),
                theme(2, "Arctic Blue", [0, 110, 255], 100),
                theme(3, "Purple Night", [110, 0, 255], 100),
                theme(4, "Minimal White", [255, 255, 255], 35),
            ],
            active: None,
            apply_on_start: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileView {
    id: u32,
    name: String,
    /// The distinct colors of the profile, without dimming.
    colors: Vec<Rgb>,
    /// Data URL of a thumbnail.
    picture: Option<String>,
    animated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfilesView {
    profiles: Vec<ProfileView>,
    active: Option<u32>,
    apply_on_start: bool,
    display: DisplaySize,
}

/// What the frontend needs to let the user choose an area.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CropSource {
    /// Data URL of the whole picture.
    picture: String,
    width: u32,
    height: u32,
    crop: Option<Crop>,
    display: DisplaySize,
}

pub struct ProfileStore {
    folder: PathBuf,
    data: Mutex<Data>,
}

impl ProfileStore {
    /// Never fails: an unreadable file is set aside and replaced by the
    /// default profiles.
    pub fn load(folder: PathBuf) -> Self {
        let file = folder.join("profiles.json");
        let data = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|error| {
                log::error!("profiles.json is damaged, using defaults: {error}");
                if let Err(error) = fs::rename(&file, folder.join("profiles.damaged.json")) {
                    log::error!("could not keep the damaged file: {error}");
                }
                Data::default()
            }),
            Err(_) => Data::default(),
        };
        Self {
            folder,
            data: Mutex::new(data),
        }
    }

    pub fn view(&self, display: DisplaySize) -> ProfilesView {
        let data = self.lock();
        ProfilesView {
            profiles: data
                .profiles
                .iter()
                .map(|p| self.view_profile(p, display))
                .collect(),
            active: data.active,
            apply_on_start: data.apply_on_start,
            display,
        }
    }

    fn view_profile(&self, profile: &Profile, display: DisplaySize) -> ProfileView {
        let mut colors = vec![];
        for entry in &profile.entries {
            if let Lighting::Static { color, .. } = entry.lighting
                && !colors.contains(&color)
            {
                colors.push(color);
            }
        }
        let path = profile
            .has_picture
            .then(|| self.find_picture(profile.id))
            .flatten();
        ProfileView {
            id: profile.id,
            name: profile.name.clone(),
            colors,
            animated: path
                .as_ref()
                .is_some_and(|p| p.extension().is_some_and(|e| e != "png")),
            picture: path
                .as_deref()
                .and_then(|p| thumbnail(p, profile.crop, display)),
        }
    }

    /// Saves the current lighting as a new profile.
    pub fn create(&self, name: &str, devices: &[Device]) -> Result<(), String> {
        let name = valid_name(name)?;
        let entries = capture(devices)?;
        self.update(|data| {
            let id = data.profiles.iter().map(|p| p.id).max().unwrap_or(0) + 1;
            data.profiles.push(Profile {
                id,
                name,
                entries,
                has_picture: false,
                crop: None,
            });
            data.active = Some(id);
            Ok(())
        })
    }

    pub fn update_lighting(&self, id: u32, devices: &[Device]) -> Result<(), String> {
        let entries = capture(devices)?;
        self.update_profile(id, |profile| profile.entries = entries)
    }

    pub fn rename(&self, id: u32, name: &str) -> Result<(), String> {
        let name = valid_name(name)?;
        self.update_profile(id, |profile| profile.name = name)
    }

    pub fn delete(&self, id: u32) -> Result<(), String> {
        self.update(|data| {
            data.profiles.retain(|profile| profile.id != id);
            data.active = data.active.filter(|active| *active != id);
            Ok(())
        })?;
        self.remove_pictures(id, None);
        Ok(())
    }

    pub fn set_apply_on_start(&self, enabled: bool) -> Result<(), String> {
        self.update(|data| {
            data.apply_on_start = enabled;
            Ok(())
        })
    }

    /// Copies the picture at `source` into the profile, or removes it.
    pub fn set_picture(&self, id: u32, source: Option<&Path>) -> Result<(), String> {
        let mut extension = None;
        if let Some(source) = source {
            let picture = Picture::open(source)?;
            picture.check()?;
            extension = Some(
                self.write_picture(id, picture)
                    .map_err(|e| format!("Could not save the picture: {e}"))?,
            );
        }
        self.update_profile(id, |profile| {
            profile.has_picture = source.is_some();
            profile.crop = None;
        })?;
        self.remove_pictures(id, extension);
        Ok(())
    }

    pub fn set_crop(&self, id: u32, crop: Crop) -> Result<(), String> {
        if !crop.is_valid() {
            return Err("The chosen area is outside the picture".into());
        }
        self.update_profile(id, |profile| profile.crop = Some(crop))
    }

    pub fn crop_source(&self, id: u32, display: DisplaySize) -> Result<CropSource, String> {
        let crop = find(&mut self.lock(), id)?.crop;
        let path = self.find_picture(id).ok_or("The picture file is missing")?;
        let first = picture::open_first_frame(&path).map_err(|e| e.to_string())?;
        let (width, height) = first.dimensions();
        let picture = match Picture::open(&path)? {
            Picture::Animated { format, data } if data.len() <= MAX_ANIMATED_PREVIEW_BYTES => {
                data_url(format, &data)
            }
            _ if width.max(height) > MAX_PREVIEW_SIDE => jpeg_url(
                &DynamicImage::from(first)
                    .thumbnail(MAX_PREVIEW_SIDE, MAX_PREVIEW_SIDE)
                    .into_rgb8(),
            )?,
            _ => jpeg_url(&first)?,
        };
        Ok(CropSource {
            picture,
            width,
            height,
            crop,
            display,
        })
    }

    /// Returns the extension of the file.
    fn write_picture(&self, id: u32, picture: Picture) -> image::ImageResult<&'static str> {
        fs::create_dir_all(self.folder.join("pictures"))?;
        match picture {
            Picture::Still(image) => {
                let image = if image.width().max(image.height()) > MAX_PICTURE_SIDE {
                    DynamicImage::from(image)
                        .thumbnail(MAX_PICTURE_SIDE, MAX_PICTURE_SIDE)
                        .into_rgb8()
                } else {
                    image
                };
                image.save_with_format(self.picture_path(id, "png"), ImageFormat::Png)?;
                Ok("png")
            }
            Picture::Animated { format, data } => {
                let extension = if format == ImageFormat::Gif {
                    "gif"
                } else {
                    "webp"
                };
                fs::write(self.picture_path(id, extension), data)?;
                Ok(extension)
            }
        }
    }

    /// Returns the picture of the active profile.
    pub fn active_picture(&self) -> Result<Option<(Picture, Option<Crop>)>, String> {
        let active = {
            let data = self.lock();
            data.profiles
                .iter()
                .find(|p| Some(p.id) == data.active && p.has_picture)
                .map(|p| (p.id, p.crop))
        };
        active
            .map(|(id, crop)| {
                let path = self.find_picture(id).ok_or("The picture file is missing")?;
                Ok((Picture::open(&path)?, crop))
            })
            .transpose()
    }

    pub fn is_active(&self, id: u32) -> bool {
        self.lock().active == Some(id)
    }

    /// Makes a profile active and returns its colors.
    pub fn activate(&self, id: u32) -> Result<Vec<Entry>, String> {
        self.update(|data| {
            let entries = find(data, id)?.entries.clone();
            data.active = Some(id);
            Ok(entries)
        })
    }

    fn picture_path(&self, id: u32, extension: &str) -> PathBuf {
        self.folder
            .join("pictures")
            .join(format!("{id}.{extension}"))
    }

    fn find_picture(&self, id: u32) -> Option<PathBuf> {
        PICTURE_EXTENSIONS
            .iter()
            .map(|extension| self.picture_path(id, extension))
            .find(|path| path.exists())
    }

    fn remove_pictures(&self, id: u32, keep: Option<&str>) {
        for extension in PICTURE_EXTENSIONS {
            if Some(extension) != keep {
                let _ = fs::remove_file(self.picture_path(id, extension));
            }
        }
    }

    fn lock(&self) -> MutexGuard<'_, Data> {
        self.data.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn update_profile(&self, id: u32, change: impl FnOnce(&mut Profile)) -> Result<(), String> {
        self.update(|data| {
            change(find(data, id)?);
            Ok(())
        })
    }

    /// Keeps the change only if it could be saved.
    fn update<T>(&self, change: impl FnOnce(&mut Data) -> Result<T, String>) -> Result<T, String> {
        let mut data = self.lock();
        let mut changed = data.clone();
        let result = change(&mut changed)?;
        self.save(&changed)
            .map_err(|e| format!("Could not save the profiles: {e}"))?;
        *data = changed;
        Ok(result)
    }

    fn save(&self, data: &Data) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        // Replacing the file in one step keeps the old one if writing fails.
        let temporary = self.folder.join("profiles.json.tmp");
        fs::write(&temporary, serde_json::to_vec_pretty(data)?)?;
        fs::rename(temporary, self.folder.join("profiles.json"))
    }
}

/// Applies colors to the connected devices and returns what did not work.
pub fn apply_entries(registry: &AdapterRegistry, entries: &[Entry]) -> Vec<String> {
    let devices = registry.snapshot().devices;
    let (targets, mut problems) = resolve(entries, &devices);
    for (device, zone, lighting) in targets {
        if let Err(problem) = registry.apply(&device.integration_id, &device.id, zone, lighting) {
            problems.push(problem);
        }
    }
    problems
}

type Target<'a> = (&'a Device, Option<usize>, Lighting);

fn resolve<'a>(entries: &[Entry], devices: &'a [Device]) -> (Vec<Target<'a>>, Vec<String>) {
    let mut targets = vec![];
    let mut problems = vec![];
    let mut missing = |problem: String| {
        if !problems.contains(&problem) {
            problems.push(problem);
        }
    };
    for entry in entries {
        let mut matching = devices
            .iter()
            .filter(|d| d.supports_color && entry.device.as_ref().is_none_or(|n| *n == d.name))
            .enumerate()
            .filter(|(index, _)| entry.position.is_none_or(|p| p == *index))
            .map(|(_, device)| device)
            .peekable();
        if matching.peek().is_none() {
            missing(match &entry.device {
                Some(name) => format!("{name} is not connected"),
                None => "No lighting devices are connected".into(),
            });
        }
        for device in matching {
            let zone = match &entry.zone {
                None => None,
                Some(name) => match device.zones.iter().find(|z| z.name == *name) {
                    Some(zone) => Some(zone.index),
                    None => {
                        missing(format!("{} has no zone {name}", device.name));
                        continue;
                    }
                },
            };
            targets.push((device, zone, entry.lighting));
        }
    }
    (targets, problems)
}

fn capture(devices: &[Device]) -> Result<Vec<Entry>, String> {
    let mut entries = vec![];
    let devices: Vec<_> = devices.iter().filter(|d| d.supports_color).collect();
    for (index, device) in devices.iter().enumerate() {
        let same_name =
            |others: &[&Device]| others.iter().filter(|d| d.name == device.name).count();
        let position = (same_name(&devices) > 1).then(|| same_name(&devices[..index]));
        let mut add = |zone: Option<&str>, color: Option<Rgb>, brightness| {
            let lighting = match color {
                Some(color) => Lighting::Static { color, brightness },
                None if device.active_mode.as_deref() == Some("Off") => Lighting::Off,
                None => return, // An effect, which profiles cannot store yet.
            };
            entries.push(Entry {
                device: Some(device.name.clone()),
                position,
                zone: zone.map(Into::into),
                lighting,
            });
        };
        if device.supports_zones {
            for zone in device.zones.iter().filter(|z| z.led_count != Some(0)) {
                add(Some(&zone.name), zone.color, zone.brightness);
            }
        } else {
            add(None, device.color, device.brightness);
        }
    }
    if entries.is_empty() {
        return Err("There is no lighting to save. Check that OpenRGB is connected.".into());
    }
    Ok(entries)
}

fn find(data: &mut Data, id: u32) -> Result<&mut Profile, String> {
    data.profiles
        .iter_mut()
        .find(|profile| profile.id == id)
        .ok_or_else(|| "This profile no longer exists".into())
}

fn valid_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 40 {
        return Err("Enter a name of up to 40 characters".into());
    }
    Ok(name.into())
}

fn thumbnail(path: &Path, crop: Option<Crop>, display: DisplaySize) -> Option<String> {
    let picture = picture::open_first_frame(path)
        .inspect_err(|error| log::warn!("{}: {error}", path.display()))
        .ok()?;
    let height = (320 * display.height / display.width).max(1);
    jpeg_url(&picture::fit(picture, crop, 320, height)).ok()
}

fn jpeg_url(image: &RgbImage) -> Result<String, String> {
    let mut jpeg = io::Cursor::new(Vec::new());
    image
        .write_to(&mut jpeg, ImageFormat::Jpeg)
        .map_err(|e| e.to_string())?;
    Ok(data_url(ImageFormat::Jpeg, jpeg.get_ref()))
}

fn data_url(format: ImageFormat, data: &[u8]) -> String {
    format!(
        "data:{};base64,{}",
        format.to_mime_type(),
        BASE64_STANDARD.encode(data)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::{DeviceKind, DeviceZone};

    const DISPLAY: DisplaySize = DisplaySize {
        width: 640,
        height: 480,
        confirmed: true,
    };

    fn device(id: &str, name: &str, zones: &[&str]) -> Device {
        Device {
            id: id.into(),
            integration_id: "test".into(),
            name: name.into(),
            vendor: "Vendor".into(),
            kind: DeviceKind::Other,
            active_mode: Some("Direct".into()),
            color: Some(Rgb([1, 2, 3])),
            supports_color: true,
            supports_zones: zones.len() > 1,
            brightness: 60,
            zones: zones
                .iter()
                .enumerate()
                .map(|(index, name)| DeviceZone {
                    index,
                    name: (*name).into(),
                    led_count: Some(index as u32),
                    color: Some(Rgb([index as u8, 0, 0])),
                    brightness: 50,
                })
                .collect(),
        }
    }

    #[test]
    fn captured_lighting_finds_devices_again_after_ids_change() {
        let before = [
            device("1", "Board", &["JAF", "JARGB 1", "JARGB 2"]),
            device("2", "Mouse", &[]),
        ];
        let entries = capture(&before).unwrap();
        // JAF has no LEDs.
        assert_eq!(entries.len(), 3);

        let after = [
            device("8", "Mouse", &[]),
            device("9", "Board", &["JAF", "JARGB 1", "JARGB 2"]),
        ];
        let (targets, problems) = resolve(&entries, &after);
        let found: Vec<_> = targets.iter().map(|(d, z, _)| (&*d.id, *z)).collect();
        assert_eq!(found, [("9", Some(1)), ("9", Some(2)), ("8", None)]);
        assert!(problems.is_empty());

        let (targets, problems) = resolve(&entries, &after[..1]);
        assert_eq!(targets.len(), 1);
        assert_eq!(problems, ["Board is not connected"]);
    }

    #[test]
    fn devices_with_the_same_name_keep_their_own_colors() {
        let mut modules = [device("1", "ENE DRAM", &[]), device("2", "ENE DRAM", &[])];
        modules[1].color = Some(Rgb([9, 9, 9]));
        let entries = capture(&modules).unwrap();
        let (targets, problems) = resolve(&entries, &modules);
        let found: Vec<_> = targets.iter().map(|(d, _, l)| (&*d.id, *l)).collect();
        let color = |color| Lighting::Static {
            color: Rgb(color),
            brightness: 60,
        };
        assert_eq!(found, [("1", color([1, 2, 3])), ("2", color([9, 9, 9]))]);
        assert!(problems.is_empty());
        // One module is missing.
        let (targets, problems) = resolve(&entries, &modules[..1]);
        assert_eq!(targets.len(), 1);
        assert_eq!(problems, ["ENE DRAM is not connected"]);
    }

    #[test]
    fn profiles_saved_by_older_versions_still_load() {
        let old = r#"{"profiles":[{"id":1,"name":"A","entries":[{"device":"X","zone":null,
            "lighting":{"type":"off"}}],"has_picture":true}],"active":1,"apply_on_start":true}"#;
        let data: Data = serde_json::from_str(old).unwrap();
        assert_eq!(data.profiles[0].crop, None);
        assert_eq!(data.profiles[0].entries[0].position, None);
    }

    #[test]
    fn default_themes_apply_to_every_device() {
        let devices = [device("1", "A", &[]), device("2", "B", &[])];
        let (targets, _) = resolve(&Data::default().profiles[0].entries, &devices);
        assert_eq!(targets.len(), 2);
    }

    #[test]
    fn capturing_nothing_is_an_error() {
        assert!(capture(&[]).is_err());
    }

    #[test]
    fn profiles_and_pictures_survive_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let store = ProfileStore::load(folder.path().into());
        store.create(" Mine ", &[device("1", "A", &[])]).unwrap();
        assert!(store.is_active(5));

        let source = folder.path().join("source.png");
        image::RgbImage::new(4000, 2000).save(&source).unwrap();
        store.set_picture(5, Some(&source)).unwrap();
        fs::write(&source, "not a picture").unwrap();
        assert!(store.set_picture(5, Some(&source)).is_err());

        let store = ProfileStore::load(folder.path().into());
        let Some((Picture::Still(picture), None)) = store.active_picture().unwrap() else {
            panic!("expected a still picture");
        };
        assert_eq!(picture.width(), 2560);
        let crop: Crop =
            serde_json::from_str(r#"{"x":0.5,"y":0.0,"width":0.5,"height":0.75}"#).unwrap();
        store.set_crop(5, crop).unwrap();
        let source = store.crop_source(5, DISPLAY).unwrap();
        assert_eq!((source.width, source.height), (2560, 1280));
        assert_eq!(source.crop, Some(crop));
        assert_eq!(store.active_picture().unwrap().unwrap().1, Some(crop));
        let view = store.view(DISPLAY);
        assert_eq!(view.profiles[4].name, "Mine");
        assert_eq!(view.profiles[4].colors, [Rgb([1, 2, 3])]);
        assert!(view.profiles[4].picture.is_some());

        // An animation replaces the still picture and is kept as it is.
        let gif = folder.path().join("source.gif");
        crate::picture::tests::write_gif(&gif, &[[255, 0, 0, 255], [0, 0, 255, 255]], 50);
        store.set_picture(5, Some(&gif)).unwrap();
        assert!(!store.picture_path(5, "png").exists());
        assert!(store.view(DISPLAY).profiles[4].animated);
        assert!(store.view(DISPLAY).profiles[4].picture.is_some());
        assert!(matches!(
            store.active_picture(),
            // A new picture starts without the old area.
            Ok(Some((Picture::Animated { .. }, None)))
        ));

        store.delete(5).unwrap();
        assert_eq!(store.view(DISPLAY).active, None);
        assert!(store.find_picture(5).is_none());
        assert!(store.activate(5).is_err());
    }

    #[test]
    fn a_damaged_file_is_kept_and_replaced_by_defaults() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("profiles.json"), "{").unwrap();
        let store = ProfileStore::load(folder.path().into());
        assert_eq!(store.view(DISPLAY).profiles.len(), 4);
        assert!(folder.path().join("profiles.damaged.json").exists());
    }
}
