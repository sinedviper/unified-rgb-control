//! Everything this app stores in one ZIP file, to move it to another Windows.
//!
//! It holds `backup.json`, `profiles.json` and the files of the pictures folder.

use std::{
    collections::HashSet,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

use super::{Data, PICTURE_EXTENSIONS, ProfileStore, valid_name};
use crate::{
    desktop::Wallpaper, devices::LedCount, fans::curve, overlay, wallpapers::library::is_wallpaper,
};

const FORMAT: u32 = 1;
const INFO: &str = "backup.json";
const PROFILES: &str = "profiles.json";
const PICTURES: &str = "pictures/";
/// What was there before the last import.
const PREVIOUS: &str = "before-import.zip";
const MAX_JSON_BYTES: u64 = 16 * 1024 * 1024;
const MAX_PICTURE_BYTES: u64 = 1024 * 1024 * 1024;

/// What is stored outside of the app data folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// Colors as "#rrggbb".
    pub palette: Vec<String>,
    pub autostart: bool,
    pub led_counts: Vec<LedCount>,
}

#[derive(Serialize, Deserialize)]
struct Info {
    format: u32,
    app_version: String,
    settings: Settings,
}

/// What the user sees before importing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    path: PathBuf,
    app_version: String,
    profiles: Vec<String>,
    pictures: usize,
    colors: usize,
}

type Archive = ZipArchive<File>;

impl ProfileStore {
    pub fn export(&self, path: &Path, settings: Settings) -> Result<(), String> {
        let data = self.lock().clone();
        // Keeps an older backup of the same name if this one fails.
        let unfinished = path.with_extension("zip.tmp");
        self.write(&data, &unfinished, settings)
            .and_then(|()| fs::rename(&unfinished, path))
            .map_err(|error| {
                let _ = fs::remove_file(&unfinished);
                format!("Could not save the backup: {error}")
            })
    }

    fn write(&self, data: &Data, path: &Path, settings: Settings) -> io::Result<()> {
        let mut zip = ZipWriter::new(File::create(path)?);
        let info = Info {
            format: FORMAT,
            app_version: env!("CARGO_PKG_VERSION").into(),
            settings,
        };
        // Pictures are compressed already.
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .large_file(true);
        zip.start_file(INFO, options)?;
        zip.write_all(&serde_json::to_vec_pretty(&info)?)?;
        zip.start_file(PROFILES, options)?;
        zip.write_all(&serde_json::to_vec_pretty(data)?)?;
        let library = self.library();
        let wallpapers = library.files().into_iter().map(|file| library.path(&file));
        let pictures = data.profiles.iter().filter_map(|p| self.find_picture(p.id));
        for path in wallpapers.chain(pictures) {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            zip.start_file(format!("{PICTURES}{name}"), options)?;
            io::copy(&mut File::open(&path)?, &mut zip)?;
        }
        zip.finish()?.sync_all()
    }

    /// Replaces the profiles. Saved wallpapers are added to those that exist.
    /// Returns the other settings, which the caller has to restore.
    pub fn import(&self, path: &Path, current: Settings) -> Result<Settings, String> {
        let (mut archive, info, data) = open(path)?;
        let files = picture_files(&archive);
        let unpacked: Vec<_> = files.iter().map(|name| self.unpacked(name)).collect();
        let result = self
            .unpack(&mut archive, &files)
            .and_then(|()| {
                // The backup may be the file that is replaced here.
                drop(archive);
                self.export(&self.previous_backup(), current)
            })
            .and_then(|()| {
                self.replace(data, &files)
                    .map_err(|error| format!("Could not import the backup: {error}"))
            });
        for path in unpacked {
            let _ = fs::remove_file(path);
        }
        result.map(|()| info.settings)
    }

    pub fn previous_backup(&self) -> PathBuf {
        self.folder.join(PREVIOUS)
    }

    fn unpacked(&self, name: &str) -> PathBuf {
        self.pictures().join(format!("{name}.import"))
    }

    fn unpack(&self, archive: &mut Archive, files: &[String]) -> Result<(), String> {
        let failed = |e: io::Error| format!("The backup could not be unpacked: {e}");
        fs::create_dir_all(self.pictures()).map_err(failed)?;
        for name in files {
            let file = archive
                .by_name(&format!("{PICTURES}{name}"))
                .map_err(|e| failed(e.into()))?;
            let mut target = File::create(self.unpacked(name)).map_err(failed)?;
            // Reading to the end also compares the checksum.
            let size =
                io::copy(&mut file.take(MAX_PICTURE_BYTES + 1), &mut target).map_err(failed)?;
            if size > MAX_PICTURE_BYTES {
                return Err(format!("{name} in the backup is too large"));
            }
        }
        Ok(())
    }

    fn replace(&self, new: Data, files: &[String]) -> io::Result<()> {
        let mut data = self.lock();
        for profile in data.profiles.iter().chain(&new.profiles) {
            self.remove_pictures(profile.id, None);
        }
        let library = self.library();
        for name in files {
            if is_wallpaper(name) {
                library.restore(name, &self.unpacked(name))?;
            } else {
                fs::rename(self.unpacked(name), self.pictures().join(name))?;
            }
        }
        self.save(&new)?;
        *data = new;
        Ok(())
    }
}

pub fn summary(path: PathBuf) -> Result<Summary, String> {
    let (archive, info, data) = open(&path)?;
    Ok(Summary {
        path,
        app_version: info.app_version,
        profiles: data.profiles.into_iter().map(|p| p.name).collect(),
        pictures: picture_files(&archive).len(),
        colors: info.settings.palette.len(),
    })
}

fn open(path: &Path) -> Result<(Archive, Info, Data), String> {
    let file = File::open(path).map_err(|e| format!("Could not open the backup: {e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|_| "This file is not a backup")?;
    // Read alone first, because the rest can differ in another format.
    let version: serde_json::Value = read_json(&mut archive, INFO)?;
    if version["format"].as_u64() > Some(FORMAT.into()) {
        return Err("This backup was made by a newer version of this app. Update it first.".into());
    }
    let info = read_json(&mut archive, INFO)?;
    let data: Data = read_json(&mut archive, PROFILES)?;
    check(&data).map_err(|e| format!("The backup is damaged: {e}"))?;
    Ok((archive, info, data))
}

fn read_json<T: DeserializeOwned>(archive: &mut Archive, name: &str) -> Result<T, String> {
    let file = archive
        .by_name(name)
        .map_err(|_| "This file is not a backup of this app")?;
    let mut json = vec![];
    file.take(MAX_JSON_BYTES)
        .read_to_end(&mut json)
        .map_err(|e| format!("The backup is damaged: {e}"))?;
    serde_json::from_slice(&json).map_err(|e| format!("The backup is damaged: {e}"))
}

/// The same rules as for changes in the app.
fn check(data: &Data) -> Result<(), String> {
    if let Some(mouse) = &data.mouse {
        mouse.check()?;
    }
    if !data.glass.is_valid() {
        return Err("the transparency is not valid".into());
    }
    let mut fan_profiles = HashSet::new();
    for profile in &data.fans.own {
        valid_name(&profile.name)?;
        curve::check(&profile.curves)?;
        if !fan_profiles.insert(profile.id) {
            return Err(format!("the fan profile {} is not valid", profile.name));
        }
    }
    let mut ids = HashSet::new();
    for profile in &data.profiles {
        valid_name(&profile.name)?;
        overlay::check(&profile.layers)?;
        let desktop = &profile.desktop;
        let wallpaper = match &desktop.wallpaper {
            Some(Wallpaper::Picture { file }) => Some(file),
            _ => None,
        };
        let is_valid = ids.insert(profile.id)
            && profile.fans.is_none_or(|choice| data.fans.has(choice))
            && profile.crop.is_none_or(|crop| crop.is_valid())
            && desktop.smooth.as_ref().is_none_or(|look| look.is_valid())
            && wallpaper
                .into_iter()
                .chain(&desktop.lock_screen)
                .all(|file| is_wallpaper(file));
        if !is_valid {
            return Err(format!("the profile {} is not valid", profile.name));
        }
    }
    Ok(())
}

/// Names of the pictures. Anything else in the file is ignored, so nothing can
/// be written outside of the pictures folder.
fn picture_files(archive: &Archive) -> Vec<String> {
    let is_display_picture = |name: &str| {
        name.split_once('.').is_some_and(|(id, extension)| {
            id.parse::<u32>().is_ok_and(|n| n.to_string() == id)
                && PICTURE_EXTENSIONS.contains(&extension)
        })
    };
    archive
        .file_names()
        .filter_map(|name| Some(name.ok()?.strip_prefix(PICTURES)?.to_owned()))
        .filter(|name| is_wallpaper(name) || is_display_picture(name))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::{Screen, tests::DISPLAY};

    fn settings(color: &str) -> Settings {
        Settings {
            palette: vec![color.into()],
            autostart: true,
            led_counts: vec![LedCount {
                device: "Board".into(),
                zone: "JARGB 1".into(),
                count: 3,
            }],
        }
    }

    fn picture(folder: &Path, side: u32) -> PathBuf {
        let path = folder.join(format!("source{side}.png"));
        image::RgbImage::new(side, side).save(&path).unwrap();
        path
    }

    #[test]
    fn everything_arrives_in_a_new_installation() {
        let folder = tempfile::tempdir().unwrap();
        let source = picture(folder.path(), 40);
        let old = ProfileStore::load(folder.path().join("old"));
        old.set_picture(2, Some(&source)).unwrap();
        old.rename(2, "Mine").unwrap();
        old.delete(1).unwrap();
        let wallpaper = old.library().add(&fs::read(&source).unwrap()).unwrap();
        old.set_wallpaper(2, Screen::Lock, Some(wallpaper.clone()))
            .unwrap();
        let backup = folder.path().join("backup.zip");
        old.export(&backup, settings("#111111")).unwrap();

        let summary = summary(backup.clone()).unwrap();
        assert_eq!((summary.pictures, summary.profiles.len()), (2, 3));

        let new = ProfileStore::load(folder.path().join("new"));
        new.set_picture(1, Some(&source)).unwrap();
        let own = fs::read(picture(folder.path(), 30)).unwrap();
        let own = new.library().add(&own).unwrap();
        let restored = new.import(&backup, settings("#222222")).unwrap();
        assert_eq!(restored, settings("#111111"));
        assert_eq!(*new.lock(), *old.lock());
        assert!(new.find_picture(2).is_some() && new.find_picture(1).is_none());
        assert!(new.library().contains(&wallpaper) && new.library().contains(&own));
        assert!(new.crop_source(2, DISPLAY).is_ok());
        // Nothing unfinished is left, also after a restart.
        let files = fs::read_dir(new.pictures()).unwrap().flatten();
        assert!(
            files
                .into_iter()
                .all(|f| f.path().extension().unwrap() != "import")
        );
        let again = ProfileStore::load(folder.path().join("new"));
        assert_eq!(*again.lock(), *old.lock());

        // The import can be undone.
        let undone = new.import(&new.previous_backup(), settings("#111111"));
        assert_eq!(undone.unwrap(), settings("#222222"));
        assert!(new.find_picture(1).is_some() && new.find_picture(2).is_none());
    }

    #[test]
    fn refuses_other_files_and_changes_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let store = ProfileStore::load(folder.path().join("app"));
        let before = store.lock().clone();
        let path = folder.path().join("other.zip");
        let refuse = |files: &[(&str, &str)]| {
            let mut zip = ZipWriter::new(File::create(&path).unwrap());
            for (name, content) in files {
                zip.start_file(*name, SimpleFileOptions::default()).unwrap();
                zip.write_all(content.as_bytes()).unwrap();
            }
            zip.finish().unwrap();
            store.import(&path, settings("#111111")).unwrap_err()
        };
        assert!(refuse(&[("a.txt", "a")]).contains("not a backup"));
        assert!(refuse(&[(INFO, r#"{"format":2}"#)]).contains("newer version"));
        let info = r##"{"format":1,"app_version":"1","settings":
            {"palette":[],"autostart":false,"led_counts":[]}}"##;
        let outside = r#"{"active":null,"apply_on_start":false,"profiles":[{"id":1,"name":"A",
            "entries":[],"has_picture":false,"crop":null,
            "desktop":{"lock_screen":"wallpaper-/../../a.png"}}]}"#;
        assert!(refuse(&[(INFO, info), (PROFILES, outside)]).contains("not valid"));
        fs::write(&path, "text").unwrap();
        assert!(summary(path).is_err());
        assert_eq!(*store.lock(), before);
    }

    #[test]
    fn ignores_files_that_are_no_pictures() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.zip");
        let mut zip = ZipWriter::new(File::create(&path).unwrap());
        for name in [
            "pictures/1.png",
            "pictures/wallpaper-1.jpg",
            "pictures/../evil.png",
            "pictures/wallpaper-..\\1.png",
            "pictures/01.png",
            "pictures/1.exe",
        ] {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
        }
        zip.finish().unwrap();
        let mut files = picture_files(&ZipArchive::new(File::open(path).unwrap()).unwrap());
        files.sort();
        assert_eq!(files, ["1.png", "wallpaper-1.jpg"]);
    }
}
