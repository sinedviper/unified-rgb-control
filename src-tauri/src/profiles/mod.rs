//! Profiles: a set of colors plus a picture for the display.
//!
//! Stored in the app data folder as `profiles.json` and `pictures/<id>.png`,
//! or `.gif` and `.webp` for animations.

pub mod backup;

use std::{
    collections::{BTreeSet, HashSet},
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};

use base64::{Engine, prelude::BASE64_STANDARD};
use image::{DynamicImage, ImageFormat, RgbImage, codecs::jpeg::JpegEncoder};
use serde::{Deserialize, Serialize};

use crate::{
    desktop::{self, Desktop, Glass, Mode, Moving, engine, smooth},
    devices::{AdapterRegistry, Device, LedCount, Lighting, Rgb, effects::ActiveEffect},
    fans::{self, curve::Curves},
    language::LanguageChoice,
    mouse,
    ocypus::{Content, DisplaySize},
    overlay::{self, Layer},
    picture::{self, Crop, Picture},
    system::Readings,
    wallpapers::library::Library,
};

/// Larger pictures are scaled down when added.
const MAX_PICTURE_SIDE: u32 = 2560;
const THUMBNAIL_WIDTH: u32 = 480;
const STILL_QUALITY: u8 = 95;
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
    #[serde(default)]
    layers: Vec<Layer>,
    #[serde(default)]
    desktop: Desktop,
    /// `None` leaves the fans as they are.
    #[serde(default)]
    fans: Option<fans::Choice>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Data {
    profiles: Vec<Profile>,
    active: Option<u32>,
    #[serde(default)]
    apply_on_start: bool,
    /// Whether `apply_on_start` was turned on for a file from before 0.3.7. Older
    /// versions need all the fields they know, so none may be renamed.
    #[serde(default)]
    start_turned_on: bool,
    /// Wallpaper Engine wallpapers the user does not want to see in lists.
    #[serde(default)]
    hidden_wallpapers: BTreeSet<PathBuf>,
    /// `None` leaves the mouse alone.
    #[serde(default)]
    mouse: Option<mouse::Settings>,
    /// `None` until they are known.
    #[serde(default)]
    led_counts: Option<Vec<LedCount>>,
    #[serde(default)]
    fans: fans::Settings,
    #[serde(default)]
    glass: Glass,
    #[serde(default)]
    language: LanguageChoice,
    #[serde(default)]
    background_updates: bool,
}

impl Data {
    /// The memory and the display lose what they show when the app ends, so it
    /// was wrong that this used to be off. Turned on once for everyone.
    fn turn_start_on(mut self) -> Self {
        self.apply_on_start |= !self.start_turned_on;
        self.start_turned_on = true;
        self
    }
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
            layers: vec![],
            desktop: Desktop::default(),
            fans: None,
        };
        Self {
            profiles: vec![
                theme(1, "Ice White", [190, 225, 255], 100),
                theme(2, "Arctic Blue", [0, 110, 255], 100),
                theme(3, "Purple Night", [110, 0, 255], 100),
                theme(4, "Minimal White", [255, 255, 255], 35),
            ],
            active: None,
            apply_on_start: true,
            start_turned_on: true,
            hidden_wallpapers: BTreeSet::new(),
            mouse: None,
            led_counts: None,
            fans: fans::Settings::default(),
            glass: Glass::default(),
            language: LanguageChoice::default(),
            background_updates: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileView {
    id: u32,
    name: String,
    lights: Vec<Entry>,
    /// The accent color it gives Windows.
    accent: Option<Rgb>,
    /// Data URL of a thumbnail of the display, with the layers.
    picture: Option<String>,
    has_picture: bool,
    animated: bool,
    fans: Option<fans::Choice>,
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

/// Which picture of Windows is meant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Screen {
    Desktop,
    Lock,
}

/// Pictures are data URLs of thumbnails.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopView {
    wallpaper: Option<WallpaperView>,
    /// Covers the wallpaper as long as Wallpaper Engine runs.
    moving: Option<WallpaperView>,
    lock_screen: Option<WallpaperView>,
    #[serde(flatten)]
    colors: WindowsColors,
    smooth: Option<smooth::Look>,
}

/// `None` leaves a setting as it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowsColors {
    accent: Option<Rgb>,
    mode: Option<Mode>,
    transparency: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WallpaperView {
    /// Name in the library, or the project of Wallpaper Engine.
    file: String,
    preview: Option<String>,
    /// Only for wallpapers of Wallpaper Engine.
    engine_title: Option<String>,
    /// Only for wallpapers of Wallpaper Engine, in percent.
    volume: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineWallpaper {
    title: String,
    file: PathBuf,
    preview: Option<String>,
    kind: String,
    /// Only for those of the Steam Workshop.
    workshop_id: Option<String>,
    hidden: bool,
}

/// A picture in the library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedWallpaper {
    file: String,
    preview: Option<String>,
    width: u32,
    height: u32,
    /// Names of the profiles that show it.
    used_by: Vec<String>,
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
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map(Data::turn_start_on)
                .unwrap_or_else(|error| {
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

    pub fn view(&self, display: DisplaySize, readings: &Readings) -> ProfilesView {
        let data = self.lock();
        ProfilesView {
            profiles: data
                .profiles
                .iter()
                .map(|p| self.view_profile(p, display, readings))
                .collect(),
            active: data.active,
            apply_on_start: data.apply_on_start,
            display,
        }
    }

    fn view_profile(
        &self,
        profile: &Profile,
        display: DisplaySize,
        readings: &Readings,
    ) -> ProfileView {
        let path = profile
            .has_picture
            .then(|| self.find_picture(profile.id))
            .flatten();
        ProfileView {
            id: profile.id,
            name: profile.name.clone(),
            lights: profile.entries.clone(),
            accent: profile.desktop.accent,
            animated: path
                .as_ref()
                .is_some_and(|p| p.extension().is_some_and(|e| e != "png")),
            picture: thumbnail(path.as_deref(), profile, display, readings),
            has_picture: path.is_some(),
            fans: profile.fans,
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
                layers: vec![],
                desktop: Desktop::default(),
                fans: None,
            });
            data.active = Some(id);
            Ok(())
        })
    }

    pub fn update_lighting(&self, id: u32, devices: &[Device]) -> Result<(), String> {
        let mut entries = capture(devices)?;
        self.update_profile(id, |profile| {
            // Devices that are not connected now keep their colors.
            let is_missing = |entry: &Entry| {
                entry
                    .device
                    .as_ref()
                    .is_some_and(|name| devices.iter().all(|d| d.name != *name))
            };
            entries.extend(profile.entries.iter().filter(|e| is_missing(e)).cloned());
            profile.entries = entries;
        })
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

    pub fn mouse(&self) -> Option<mouse::Settings> {
        let settings = self.lock().mouse.clone();
        settings.filter(|settings| settings.check().is_ok())
    }

    pub fn set_mouse(&self, settings: Option<mouse::Settings>) -> Result<(), String> {
        if let Some(settings) = &settings {
            settings.check()?;
        }
        self.update(|data| {
            data.mouse = settings;
            Ok(())
        })
    }

    pub fn language(&self) -> LanguageChoice {
        self.lock().language
    }

    pub fn set_language(&self, choice: LanguageChoice) -> Result<(), String> {
        self.update(|data| {
            data.language = choice;
            Ok(())
        })
    }

    pub fn background_updates(&self) -> bool {
        self.lock().background_updates
    }

    pub fn set_background_updates(&self, enabled: bool) -> Result<(), String> {
        self.update(|data| {
            data.background_updates = enabled;
            Ok(())
        })
    }

    pub fn glass(&self) -> Glass {
        self.lock().glass
    }

    pub fn set_glass(&self, glass: Glass) -> Result<(), String> {
        if !glass.is_valid() {
            return Err("The transparency has to be between 0 and 100%".into());
        }
        self.update(|data| {
            data.glass = glass;
            Ok(())
        })
    }

    pub fn fans(&self) -> fans::Settings {
        self.lock().fans.clone()
    }

    pub fn select_fans(&self, choice: Option<fans::Choice>) -> Result<(), String> {
        self.update(|data| {
            data.fans.selected = choice;
            Ok(())
        })
    }

    /// Adds a fan profile, or changes the one with this ID. Returns the ID.
    pub fn save_fan_profile(
        &self,
        id: Option<u32>,
        name: &str,
        curves: Curves,
    ) -> Result<u32, String> {
        let name = valid_name(name)?;
        fans::curve::check_shape(&curves)?;
        self.update(|data| {
            let own = &mut data.fans.own;
            let id = match id {
                Some(id) => {
                    let profile = own
                        .iter_mut()
                        .find(|profile| profile.id == id)
                        .ok_or("This fan profile no longer exists")?;
                    (profile.name, profile.curves) = (name, curves);
                    id
                }
                None => {
                    let id = own.iter().map(|p| p.id).max().unwrap_or(0) + 1;
                    own.push(fans::OwnProfile { id, name, curves });
                    id
                }
            };
            Ok(id)
        })
    }

    /// Themes that used it leave the fans alone from now on.
    pub fn delete_fan_profile(&self, id: u32) -> Result<(), String> {
        let choice = Some(fans::Choice::Own { id });
        self.update(|data| {
            if data.fans.selected == choice {
                return Err("This fan profile is in use. Choose another one first.".into());
            }
            data.fans.own.retain(|profile| profile.id != id);
            for profile in &mut data.profiles {
                profile.fans = profile.fans.filter(|_| profile.fans != choice);
            }
            Ok(())
        })
    }

    /// Which fan profile a theme brings along.
    pub fn set_profile_fans(&self, id: u32, choice: Option<fans::Choice>) -> Result<(), String> {
        self.update(|data| {
            if choice.is_some_and(|choice| !data.fans.has(choice)) {
                return Err("This fan profile no longer exists".into());
            }
            find(data, id)?.fans = choice;
            Ok(())
        })
    }

    pub fn profile_fans(&self, id: u32) -> Option<fans::Choice> {
        find(&mut self.lock(), id).ok()?.fans
    }

    pub fn led_counts(&self) -> Option<Vec<LedCount>> {
        self.lock().led_counts.clone()
    }

    pub fn set_led_counts(&self, counts: Vec<LedCount>) -> Result<(), String> {
        self.update(|data| {
            data.led_counts = Some(counts);
            Ok(())
        })
    }

    /// Copies the picture at `source` into the profile, or removes it.
    pub fn set_picture(&self, id: u32, source: Option<&Path>) -> Result<(), String> {
        self.replace_picture(id, source.map(Picture::open).transpose()?)
    }

    /// Like `set_picture`, with the content of a picture file.
    pub fn set_picture_data(&self, id: u32, data: Vec<u8>) -> Result<(), String> {
        self.replace_picture(id, Some(Picture::from_data(data)?))
    }

    fn replace_picture(&self, id: u32, picture: Option<Picture>) -> Result<(), String> {
        let has_picture = picture.is_some();
        let mut extension = None;
        if let Some(picture) = picture {
            picture.check()?;
            extension = Some(
                self.write_picture(id, picture)
                    .map_err(|e| format!("Could not save the picture: {e}"))?,
            );
        }
        self.update_profile(id, |profile| {
            profile.has_picture = has_picture;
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

    pub fn desktop_view(&self, id: u32) -> Result<DesktopView, String> {
        let desktop = self.desktop(id)?;
        let picture = |file: &String| WallpaperView {
            file: file.clone(),
            preview: self.saved_preview(file),
            engine_title: None,
            volume: None,
        };
        Ok(DesktopView {
            wallpaper: desktop.picture.as_ref().map(picture),
            moving: desktop.moving.map(|Moving { file, volume }| {
                let file = engine::locate(&file);
                let project = engine::read_project(&file);
                WallpaperView {
                    file: file.to_string_lossy().into_owned(),
                    preview: project
                        .as_ref()
                        .and_then(|p| wallpaper_thumbnail(p.preview.as_deref()?)),
                    engine_title: Some(project.map_or("No longer installed".into(), |p| p.title)),
                    volume: Some(volume),
                }
            }),
            lock_screen: desktop.lock_screen.as_ref().map(picture),
            colors: WindowsColors {
                accent: desktop.accent,
                mode: desktop.mode,
                transparency: desktop.transparency,
            },
            smooth: desktop.smooth,
        })
    }

    pub fn desktop(&self, id: u32) -> Result<Desktop, String> {
        Ok(find(&mut self.lock(), id)?.desktop.clone())
    }

    /// `file` is the name of a picture in the library. `None` removes it from
    /// the profile, but not from the library.
    pub fn set_wallpaper(
        &self,
        id: u32,
        screen: Screen,
        file: Option<String>,
    ) -> Result<(), String> {
        if file
            .as_ref()
            .is_some_and(|file| !self.library().contains(file))
        {
            return Err("This picture is no longer saved".into());
        }
        self.change_desktop(id, |desktop| match screen {
            Screen::Desktop => desktop.picture = file,
            Screen::Lock => desktop.lock_screen = file,
        })
    }

    pub fn use_wallpaper_on_lock_screen(&self, id: u32) -> Result<(), String> {
        let desktop = self.desktop(id)?;
        match (desktop.picture, desktop.moving) {
            (Some(file), _) => self.set_wallpaper(id, Screen::Lock, Some(file)),
            (None, Some(moving)) => self.set_engine_picture(id, Screen::Lock, &moving.file),
            (None, None) => Err("Choose a desktop wallpaper first".into()),
        }
    }

    /// Windows itself can only show pictures, so this takes one of the wallpaper
    /// and saves it in the library.
    pub fn set_engine_picture(&self, id: u32, screen: Screen, file: &Path) -> Result<(), String> {
        check_installed(file)?;
        let mut jpeg = vec![];
        JpegEncoder::new_with_quality(&mut jpeg, STILL_QUALITY)
            .encode_image(&desktop::still(file)?)
            .map_err(|e| format!("Could not save the picture: {e}"))?;
        let picture = self.library().add(&jpeg)?;
        self.set_wallpaper(id, screen, Some(picture))
    }

    pub fn library(&self) -> Library {
        Library::new(self.pictures())
    }

    pub fn saved_wallpapers(&self) -> Vec<SavedWallpaper> {
        let library = self.library();
        library.clean_up(desktop::current_wallpaper().as_deref());
        library
            .files()
            .into_iter()
            .map(|file| {
                let (width, height) =
                    image::image_dimensions(library.path(&file)).unwrap_or_default();
                SavedWallpaper {
                    preview: self.saved_preview(&file),
                    width,
                    height,
                    used_by: self.profiles_with(&file),
                    file,
                }
            })
            .collect()
    }

    /// Also takes the picture out of all profiles.
    pub fn delete_wallpaper(&self, file: &str) -> Result<(), String> {
        let library = self.library();
        let shown = desktop::current_wallpaper();
        library.clean_up(shown.as_deref());
        library.remove(file, shown.as_deref())?;
        self.update(|data| {
            for Profile { desktop, .. } in &mut data.profiles {
                desktop.picture.take_if(|f| f == file);
                desktop.lock_screen.take_if(|f| f == file);
            }
            Ok(())
        })
    }

    /// `None` if Wallpaper Engine is not running.
    pub fn engine_wallpapers(&self) -> Option<Vec<EngineWallpaper>> {
        let installed = engine::installed()?;
        let hidden = self.lock().hidden_wallpapers.clone();
        Some(
            installed
                .into_iter()
                .map(|wallpaper| EngineWallpaper {
                    preview: wallpaper.preview.as_deref().and_then(wallpaper_thumbnail),
                    workshop_id: wallpaper.workshop_id().map(Into::into),
                    hidden: hidden.contains(&wallpaper.file),
                    title: wallpaper.title,
                    file: wallpaper.file,
                    kind: wallpaper.kind,
                })
                .collect(),
        )
    }

    /// Only changes the lists of this app, not Wallpaper Engine.
    pub fn hide_engine_wallpaper(&self, file: PathBuf, hidden: bool) -> Result<(), String> {
        self.update(|data| {
            if hidden {
                data.hidden_wallpapers.insert(file);
            } else {
                data.hidden_wallpapers.remove(&file);
            }
            Ok(())
        })
    }

    fn profiles_with(&self, file: &str) -> Vec<String> {
        let shows = |desktop: &Desktop| {
            desktop.lock_screen.as_deref() == Some(file) || desktop.picture.as_deref() == Some(file)
        };
        self.lock()
            .profiles
            .iter()
            .filter(|profile| shows(&profile.desktop))
            .map(|profile| profile.name.clone())
            .collect()
    }

    fn saved_preview(&self, file: &str) -> Option<String> {
        let jpeg = self.library().thumbnail(file)?;
        Some(data_url(ImageFormat::Jpeg, &jpeg))
    }

    /// `file` has to be one of the installed wallpapers. `None` removes it.
    pub fn set_engine_wallpaper(&self, id: u32, file: Option<PathBuf>) -> Result<(), String> {
        if let Some(file) = &file {
            check_installed(file)?;
            self.hide_engine_wallpaper(file.clone(), false)?;
        }
        self.change_desktop(id, |desktop| {
            desktop.moving = file.map(|file| Moving { file, volume: 0 });
        })
    }

    pub fn set_engine_volume(&self, id: u32, percent: u8) -> Result<(), String> {
        if percent > 100 {
            return Err("The volume has to be between 0 and 100%".into());
        }
        self.change_desktop(id, |desktop| {
            if let Some(moving) = &mut desktop.moving {
                moving.volume = percent;
            }
        })
    }

    /// Of the active profile, if it has a Wallpaper Engine wallpaper.
    pub fn engine_volume(&self) -> Option<u8> {
        let data = self.lock();
        let active = data.profiles.iter().find(|p| Some(p.id) == data.active)?;
        Some(active.desktop.moving.as_ref()?.volume)
    }

    pub fn set_windows_colors(&self, id: u32, colors: WindowsColors) -> Result<(), String> {
        self.change_desktop(id, |desktop| {
            desktop.accent = colors.accent;
            desktop.mode = colors.mode;
            desktop.transparency = colors.transparency;
        })
    }

    pub fn set_smooth(&self, id: u32, look: Option<smooth::Look>) -> Result<(), String> {
        if look.as_ref().is_some_and(|look| !look.is_valid()) {
            return Err("Smooth does not allow this transparency".into());
        }
        self.change_desktop(id, |desktop| desktop.smooth = look)
    }

    pub fn apply_desktop(&self, desktop: &Desktop) -> Vec<String> {
        desktop::apply(desktop, &self.pictures())
    }

    fn change_desktop(&self, id: u32, change: impl FnOnce(&mut Desktop)) -> Result<(), String> {
        self.update_profile(id, |profile| change(&mut profile.desktop))
    }

    fn pictures(&self) -> PathBuf {
        self.folder.join("pictures")
    }

    /// What the active profile shows on the display, if anything.
    pub fn active_content(&self) -> Result<Option<Content>, String> {
        let active = {
            let data = self.lock();
            data.profiles
                .iter()
                .find(|p| Some(p.id) == data.active)
                .map(|p| (p.id, p.has_picture, p.crop, p.layers.clone()))
        };
        let Some((id, has_picture, crop, layers)) = active else {
            return Ok(None);
        };
        let picture = if has_picture {
            let path = self.find_picture(id).ok_or("The picture file is missing")?;
            Picture::open(&path)?
        } else if layers.is_empty() {
            return Ok(None);
        } else {
            Picture::Still(RgbImage::new(4, 3)) // Black.
        };
        Ok(Some(Content {
            picture,
            crop,
            layers,
        }))
    }

    pub fn layers(&self, id: u32) -> Result<Vec<Layer>, String> {
        Ok(find(&mut self.lock(), id)?.layers.clone())
    }

    pub fn set_layers(&self, id: u32, layers: Vec<Layer>) -> Result<(), String> {
        overlay::check(&layers)?;
        self.update_profile(id, |profile| profile.layers = layers)
    }

    pub fn is_active(&self, id: u32) -> bool {
        self.lock().active == Some(id)
    }

    pub fn entries(&self, id: u32) -> Result<Vec<Entry>, String> {
        Ok(find(&mut self.lock(), id)?.entries.clone())
    }

    /// The active profile and its colors, if it is applied at the start.
    pub fn start_profile(&self) -> Option<(u32, Vec<Entry>)> {
        let data = self.lock();
        let id = data.active.filter(|_| data.apply_on_start)?;
        let profile = data.profiles.iter().find(|p| p.id == id)?;
        Some((id, profile.entries.clone()))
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

/// How a device took its new light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Answer<'a> {
    integration_id: &'a str,
    device_id: &'a str,
    /// `None` stands for the whole device.
    zone: Option<usize>,
    worked: bool,
}

/// Applies colors to the connected devices and returns what did not work.
/// Tells `answered` about every device or zone right away.
pub fn apply_entries(
    registry: &AdapterRegistry,
    entries: &[Entry],
    answered: impl Fn(Answer),
) -> Vec<String> {
    let (missing, rejected) = apply_connected(registry, entries, answered);
    [missing, rejected].concat()
}

/// Like `apply_entries`, but returns the missing devices apart from those that
/// did not take their light.
pub fn apply_connected(
    registry: &AdapterRegistry,
    entries: &[Entry],
    answered: impl Fn(Answer),
) -> (Vec<String>, Vec<String>) {
    let devices = registry.snapshot().devices;
    let (targets, missing) = resolve(entries, &devices);
    let mut rejected = Vec::new();
    for (device, zone, lighting) in targets {
        let result = registry.apply(&device.integration_id, &device.id, zone, lighting);
        answered(Answer {
            integration_id: &device.integration_id,
            device_id: &device.id,
            zone,
            worked: result.is_ok(),
        });
        rejected.extend(result.err());
    }
    (missing, rejected)
}

/// Only changes devices of one integration. Missing devices are no problem.
pub fn apply_to_integration(
    registry: &AdapterRegistry,
    entries: &[Entry],
    integration: &str,
) -> Vec<String> {
    let devices = registry.snapshot().devices;
    let (targets, _) = resolve(entries, &devices);
    targets
        .into_iter()
        .filter(|(device, ..)| device.integration_id == integration)
        .filter_map(|(device, zone, lighting)| {
            registry
                .apply(integration, &device.id, zone, lighting)
                .err()
        })
        .collect()
}

/// Integration, device and zone.
pub type Changed = HashSet<(String, String, Option<usize>)>;

/// Applies colors to devices that did not get theirs yet. Returns whether no
/// more devices are expected.
pub fn apply_to_new_devices(
    registry: &AdapterRegistry,
    entries: &[Entry],
    done: &mut Changed,
) -> bool {
    let devices = registry.snapshot().devices;
    let (targets, problems) = resolve(entries, &devices);
    // An entry for all devices does not tell which ones are still missing.
    let mut complete = problems.is_empty() && entries.iter().all(|e| e.device.is_some());
    let mut changed = vec![];
    for (device, zone, lighting) in targets {
        let target = (device.integration_id.clone(), device.id.clone(), zone);
        if done.contains(&target) {
            continue;
        }
        match registry.apply(&device.integration_id, &device.id, zone, lighting) {
            Ok(()) => changed.push(target),
            Err(problem) => {
                log::warn!("start profile: {problem}");
                complete = false;
            }
        }
    }
    done.extend(changed);
    complete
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
        let mut add = |zone: Option<&str>, color: Option<Rgb>, brightness, effect| {
            let is_off = device.active_mode.as_deref() == Some("Off");
            let effect: Option<ActiveEffect> = effect;
            let lighting = match (effect, color) {
                _ if is_off && color.is_none() => Lighting::Off,
                (Some(active), _) => Lighting::Effect {
                    effect: active.effect,
                    color: active.color.unwrap_or(Rgb([255, 255, 255])),
                    brightness,
                    speed: active.speed,
                },
                (None, Some(color)) => Lighting::Static { color, brightness },
                (None, None) => return, // An effect this app does not know.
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
                add(Some(&zone.name), zone.color, zone.brightness, zone.effect);
            }
        } else {
            add(None, device.color, device.brightness, device.effect);
        }
    }
    if entries.is_empty() {
        return Err(
            "There is no lighting to save. Check the connections on the Devices page.".into(),
        );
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

fn thumbnail(
    path: Option<&Path>,
    profile: &Profile,
    display: DisplaySize,
    readings: &Readings,
) -> Option<String> {
    let height = (THUMBNAIL_WIDTH * display.height / display.width).max(1);
    let mut image = match path {
        Some(path) => {
            let picture = picture::open_first_frame(path)
                .inspect_err(|error| log::warn!("{}: {error}", path.display()))
                .ok()?;
            picture::fit(picture, profile.crop, THUMBNAIL_WIDTH, height)
        }
        None if profile.layers.is_empty() => return None,
        None => RgbImage::new(THUMBNAIL_WIDTH, height),
    };
    overlay::draw(&mut image, &profile.layers, readings);
    jpeg_url(&image).ok()
}

pub fn wallpaper_thumbnail(path: &Path) -> Option<String> {
    Some(data_url(ImageFormat::Jpeg, &picture::thumbnail(path)?))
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

fn check_installed(file: &Path) -> Result<(), String> {
    let installed = engine::installed().ok_or("Wallpaper Engine is not running")?;
    if installed.iter().any(|wallpaper| wallpaper.file == file) {
        Ok(())
    } else {
        Err("This wallpaper is not installed".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use crate::devices::{
        AdapterSnapshot, DeviceKind, DeviceZone, Integration, IntegrationState,
        adapters::DeviceAdapter,
    };

    pub const DISPLAY: DisplaySize = DisplaySize {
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
            effect: None,
            effects: vec![],
            zones: zones
                .iter()
                .enumerate()
                .map(|(index, name)| DeviceZone {
                    index,
                    name: (*name).into(),
                    led_count: Some(index as u32),
                    max_led_count: None,
                    color: Some(Rgb([index as u8, 0, 0])),
                    brightness: 50,
                    effect: None,
                    effects: vec![],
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

    struct LateAdapter {
        /// Devices that are available at each snapshot.
        steps: Mutex<Vec<Vec<Device>>>,
        applied: Arc<Mutex<Vec<String>>>,
    }

    impl DeviceAdapter for LateAdapter {
        fn id(&self) -> &'static str {
            "test"
        }

        fn snapshot(&self) -> AdapterSnapshot {
            AdapterSnapshot {
                integration: Integration {
                    id: "test".into(),
                    name: "Test".into(),
                    state: IntegrationState::Connected,
                    message: None,
                },
                devices: self.steps.lock().unwrap().remove(0),
            }
        }

        fn apply(&self, id: &str, _: Option<usize>, _: Lighting) -> Result<(), String> {
            let mut applied = self.applied.lock().unwrap();
            applied.push(id.into());
            // The first change of the board fails.
            if id == "1" && applied.iter().filter(|a| *a == "1").count() == 1 {
                return Err("not ready".into());
            }
            Ok(())
        }
    }

    #[test]
    fn tells_about_every_answer() {
        let both = [device("1", "Board", &[]), device("2", "Mouse", &[])];
        let registry = AdapterRegistry::new(vec![Box::new(LateAdapter {
            steps: Mutex::new(vec![both.to_vec()]),
            applied: Arc::default(),
        })]);
        let answers = Mutex::new(vec![]);
        let problems = apply_entries(&registry, &capture(&both).unwrap(), |answer| {
            answers
                .lock()
                .unwrap()
                .push((answer.device_id.to_owned(), answer.worked));
        });
        assert_eq!(
            *answers.lock().unwrap(),
            [("1".into(), false), ("2".into(), true)]
        );
        assert_eq!(problems, ["not ready"]);
    }

    #[test]
    fn devices_that_appear_late_get_their_color_once() {
        let both = [device("1", "Board", &[]), device("2", "Mouse", &[])];
        let entries = capture(&both).unwrap();
        let applied = Arc::<Mutex<Vec<String>>>::default();
        let registry = AdapterRegistry::new(vec![Box::new(LateAdapter {
            steps: Mutex::new(vec![
                vec![],
                both[1..].to_vec(),
                both.to_vec(),
                both.to_vec(),
            ]),
            applied: applied.clone(),
        })]);
        let mut done = Changed::new();
        let complete: Vec<_> = (0..4)
            .map(|_| apply_to_new_devices(&registry, &entries, &mut done))
            .collect();
        assert_eq!(complete, [false, false, false, true]);
        assert_eq!(*applied.lock().unwrap(), ["2", "1", "1"]);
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
        let Some(Content {
            picture: Picture::Still(picture),
            crop: None,
            ..
        }) = store.active_content().unwrap()
        else {
            panic!("expected a still picture");
        };
        assert_eq!(picture.width(), 2560);
        let crop: Crop =
            serde_json::from_str(r#"{"x":0.5,"y":0.0,"width":0.5,"height":0.75}"#).unwrap();
        store.set_crop(5, crop).unwrap();
        let source = store.crop_source(5, DISPLAY).unwrap();
        assert_eq!((source.width, source.height), (2560, 1280));
        assert_eq!(source.crop, Some(crop));
        assert_eq!(store.active_content().unwrap().unwrap().crop, Some(crop));
        let view = store.view(DISPLAY, &Readings::default());
        assert_eq!(view.profiles[4].name, "Mine");
        assert_eq!(view.profiles[4].lights.len(), 1);
        assert!(view.profiles[4].picture.is_some());

        // An animation replaces the still picture and is kept as it is.
        let gif = folder.path().join("source.gif");
        crate::picture::tests::write_gif(&gif, &[[255, 0, 0, 255], [0, 0, 255, 255]], 50);
        store.set_picture(5, Some(&gif)).unwrap();
        assert!(!store.picture_path(5, "png").exists());
        assert!(store.view(DISPLAY, &Readings::default()).profiles[4].animated);
        assert!(
            store.view(DISPLAY, &Readings::default()).profiles[4]
                .picture
                .is_some()
        );
        assert!(matches!(
            store.active_content(),
            // A new picture starts without the old area.
            Ok(Some(Content {
                picture: Picture::Animated { .. },
                crop: None,
                ..
            }))
        ));

        store.delete(5).unwrap();
        assert_eq!(store.view(DISPLAY, &Readings::default()).active, None);
        assert!(store.find_picture(5).is_none());
        assert!(store.activate(5).is_err());
    }

    #[test]
    fn layers_are_saved_and_shown_without_a_picture() {
        let folder = tempfile::tempdir().unwrap();
        let store = ProfileStore::load(folder.path().into());
        store.activate(1).unwrap();
        assert!(store.active_content().unwrap().is_none());
        let layers = overlay::tests::load_layer();
        store.set_layers(1, layers.clone()).unwrap();
        let store = ProfileStore::load(folder.path().into());
        assert_eq!(store.layers(1).unwrap(), layers);
        assert_eq!(store.active_content().unwrap().unwrap().layers, layers);
        let view = &store.view(DISPLAY, &Readings::default()).profiles[0];
        assert!(view.picture.is_some() && !view.has_picture);
    }

    #[test]
    fn wallpaper_engine_is_silent_unless_wanted() {
        let folder = tempfile::tempdir().unwrap();
        let store = ProfileStore::load(folder.path().into());
        // As saved before there was a volume.
        let old = r#"{"wallpaper":{"type":"engine","file":"project.json"}}"#;
        let old = serde_json::from_str(old).unwrap();
        store.change_desktop(1, |desktop| *desktop = old).unwrap();
        assert_eq!(store.engine_volume(), None);
        store.activate(1).unwrap();
        assert_eq!(store.engine_volume(), Some(0));
        store.set_engine_volume(1, 40).unwrap();
        assert_eq!(store.engine_volume(), Some(40));
        assert!(store.set_engine_volume(1, 101).is_err());
        store.activate(2).unwrap();
        assert_eq!(store.engine_volume(), None);
    }

    #[test]
    fn wallpapers_stay_saved_until_they_are_deleted() {
        let folder = tempfile::tempdir().unwrap();
        let store = ProfileStore::load(folder.path().into());
        let source = folder.path().join("source.bmp");
        image::RgbImage::new(40, 30).save(&source).unwrap();
        let file = store.library().add(&fs::read(&source).unwrap()).unwrap();
        fs::remove_file(source).unwrap();

        store
            .set_wallpaper(1, Screen::Desktop, Some(file.clone()))
            .unwrap();
        store.use_wallpaper_on_lock_screen(1).unwrap();
        store
            .set_windows_colors(
                1,
                WindowsColors {
                    accent: Some(Rgb([1, 2, 3])),
                    mode: Some(Mode::Light),
                    transparency: Some(false),
                },
            )
            .unwrap();
        let missing = Some("wallpaper-1.png".into());
        assert!(store.set_wallpaper(1, Screen::Desktop, missing).is_err());

        let loaded = ProfileStore::load(folder.path().into());
        assert_eq!(loaded.desktop(1).unwrap(), store.desktop(1).unwrap());
        let view = loaded.desktop_view(1).unwrap();
        assert!(view.wallpaper.unwrap().preview.is_some());
        assert!(view.lock_screen.unwrap().preview.is_some());
        assert_eq!(view.colors.mode, Some(Mode::Light));

        store.set_wallpaper(1, Screen::Desktop, None).unwrap();
        assert!(store.use_wallpaper_on_lock_screen(1).is_err());
        let saved = store.saved_wallpapers();
        assert_eq!((saved.len(), saved[0].width, saved[0].height), (1, 40, 30));
        assert!(saved[0].preview.is_some() && saved[0].used_by.len() == 1);
        store.delete_wallpaper(&file).unwrap();
        assert!(store.saved_wallpapers().is_empty());
        assert_eq!(store.desktop(1).unwrap().lock_screen, None);
    }

    #[test]
    fn hidden_wallpapers_are_remembered() {
        let folder = tempfile::tempdir().unwrap();
        let store = ProfileStore::load(folder.path().into());
        let hidden = || {
            let store = ProfileStore::load(folder.path().into());
            store.lock().hidden_wallpapers.len()
        };
        store.hide_engine_wallpaper("a".into(), true).unwrap();
        assert_eq!(hidden(), 1);
        store.hide_engine_wallpaper("a".into(), false).unwrap();
        assert_eq!(hidden(), 0);
    }

    #[test]
    fn profiles_of_older_versions_have_no_layers() {
        let old = r#"{"id":1,"name":"A","entries":[],"has_picture":false,"crop":null}"#;
        assert!(
            serde_json::from_str::<Profile>(old)
                .unwrap()
                .layers
                .is_empty()
        );
    }

    #[test]
    fn updating_colors_keeps_those_of_missing_devices() {
        let folder = tempfile::tempdir().unwrap();
        let store = ProfileStore::load(folder.path().into());
        let mut both = [device("1", "Board", &[]), device("2", "Keyboard", &[])];
        store.create("Mine", &both).unwrap();
        both[0].color = Some(Rgb([9, 9, 9]));
        store.update_lighting(5, &both[..1]).unwrap();
        let entries = store.activate(5).unwrap();
        let names: Vec<_> = entries.iter().map(|e| e.device.as_deref()).collect();
        assert_eq!(names, [Some("Board"), Some("Keyboard")]);
        assert!(matches!(
            entries[0].lighting,
            Lighting::Static {
                color: Rgb([9, 9, 9]),
                ..
            }
        ));
    }

    #[test]
    fn a_damaged_file_is_kept_and_replaced_by_defaults() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("profiles.json"), "{").unwrap();
        let store = ProfileStore::load(folder.path().into());
        assert_eq!(store.view(DISPLAY, &Readings::default()).profiles.len(), 4);
        assert!(folder.path().join("profiles.damaged.json").exists());
    }

    #[test]
    fn older_versions_can_read_the_file_and_the_start_is_turned_on_once() {
        let json = serde_json::to_string(&Data::default()).unwrap();
        assert!(json.contains(r#""apply_on_start":true"#));
        let old = json
            .replace(r#""apply_on_start":true"#, r#""apply_on_start":false"#)
            .replace(r#""start_turned_on":true"#, r#""start_turned_on":false"#);
        let data = serde_json::from_str::<Data>(&old).unwrap().turn_start_on();
        assert!(data.apply_on_start);
        let off = Data {
            apply_on_start: false,
            ..data
        };
        assert!(!off.turn_start_on().apply_on_start);
    }
}
