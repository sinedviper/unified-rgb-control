//! Copies of all pictures the user has chosen as a wallpaper. They stay until
//! the user deletes them here, whatever happens to the original.

use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io,
    path::{Path, PathBuf},
};

use image::ImageFormat;

use crate::picture;

const PREFIX: &str = "wallpaper-";
const THUMBNAILS: &str = "thumbnails";
/// Marks a deleted picture that Windows still shows.
const DELETED: &str = "deleted";

pub struct Library {
    folder: PathBuf,
}

impl Library {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    pub fn path(&self, file: &str) -> PathBuf {
        self.folder.join(file)
    }

    /// Newest first.
    pub fn files(&self) -> Vec<String> {
        let mut files: Vec<_> = fs::read_dir(&self.folder)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                let time = entry.metadata().ok()?.modified().ok()?;
                (is_wallpaper(&name) && !self.mark(&name).exists()).then_some((time, name))
            })
            .collect();
        files.sort_unstable_by(|a, b| b.cmp(a));
        files.into_iter().map(|(_, name)| name).collect()
    }

    pub fn contains(&self, file: &str) -> bool {
        self.files().iter().any(|name| name == file)
    }

    /// Returns the name of the copy. Windows reads JPEG and PNG best, so
    /// everything else is converted. The name depends on the content, because
    /// Windows can keep showing an old picture if only the content changes.
    pub fn add(&self, data: &[u8]) -> Result<String, String> {
        let failed = |e: &dyn std::fmt::Display| format!("Could not save the picture: {e}");
        let (image, format) =
            picture::read(data).map_err(|e| format!("Could not read the picture: {e}"))?;
        let extension = if format == Some(ImageFormat::Jpeg) {
            "jpg"
        } else {
            "png"
        };
        let mut hasher = DefaultHasher::new();
        data.hash(&mut hasher);
        let name = format!("{PREFIX}{:016x}.{extension}", hasher.finish());
        let target = self.path(&name);
        let _ = fs::remove_file(self.mark(&name));
        if target.exists() {
            return Ok(name);
        }
        fs::create_dir_all(&self.folder).map_err(|e| failed(&e))?;
        // Never leaves half a picture under the final name.
        let unfinished = self.path(&format!("{name}.tmp"));
        let written = if matches!(format, Some(ImageFormat::Jpeg | ImageFormat::Png)) {
            fs::write(&unfinished, data).map_err(|e| failed(&e))
        } else {
            image
                .save_with_format(&unfinished, ImageFormat::Png)
                .map_err(|e| failed(&e))
        };
        written
            .and_then(|()| fs::rename(&unfinished, target).map_err(|e| failed(&e)))
            .inspect_err(|_| {
                let _ = fs::remove_file(&unfinished);
            })?;
        Ok(name)
    }

    /// Moves a picture from a backup back to its old name.
    pub fn restore(&self, name: &str, from: &Path) -> io::Result<()> {
        let _ = fs::remove_file(self.mark(name));
        if self.path(name).exists() {
            return Ok(());
        }
        fs::rename(from, self.path(name))
    }

    /// Windows needs the file of the picture it shows, so `shown` only
    /// disappears from the list until another one is shown.
    pub fn remove(&self, file: &str, shown: Option<&Path>) -> Result<(), String> {
        if !self.contains(file) {
            return Err("This picture is no longer saved".into());
        }
        if shown == Some(&self.path(file)) {
            fs::write(self.mark(file), "")
        } else {
            fs::remove_file(self.path(file))
        }
        .map_err(|e| format!("Could not delete the picture: {e}"))?;
        let _ = fs::remove_file(self.thumbnail_path(file));
        Ok(())
    }

    /// Deletes what `remove` had to leave.
    pub fn clean_up(&self, shown: Option<&Path>) {
        for entry in fs::read_dir(&self.folder).into_iter().flatten().flatten() {
            let mark = entry.path();
            let file = mark.with_extension("");
            if mark.extension().is_some_and(|e| e == DELETED)
                && shown != Some(&file)
                && (!file.exists() || fs::remove_file(&file).is_ok())
            {
                let _ = fs::remove_file(mark);
            }
        }
    }

    fn mark(&self, file: &str) -> PathBuf {
        self.path(&format!("{file}.{DELETED}"))
    }

    /// A small JPEG. Kept as a file, because reading large pictures is slow.
    pub fn thumbnail(&self, file: &str) -> Option<Vec<u8>> {
        let path = self.thumbnail_path(file);
        if let Ok(data) = fs::read(&path) {
            return Some(data);
        }
        let data = picture::thumbnail(&self.path(file))?;
        let saved =
            fs::create_dir_all(self.folder.join(THUMBNAILS)).and_then(|()| fs::write(&path, &data));
        if let Err(error) = saved {
            log::warn!("{}: {error}", path.display());
        }
        Some(data)
    }

    fn thumbnail_path(&self, file: &str) -> PathBuf {
        self.folder.join(THUMBNAILS).join(format!("{file}.jpg"))
    }
}

/// Whether this is the name of a picture in the library, and not a path.
pub fn is_wallpaper(name: &str) -> bool {
    name.starts_with(PREFIX)
        && !name.contains(['/', '\\', ':'])
        && Path::new(name)
            .extension()
            .is_some_and(|extension| extension == "jpg" || extension == "png")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_one_copy_of_each_picture_until_it_is_removed() {
        let folder = tempfile::tempdir().unwrap();
        let library = Library::new(folder.path().join("pictures"));
        assert!(library.files().is_empty());
        let picture = |side, extension: &str| {
            let path = folder.path().join(format!("source.{extension}"));
            image::RgbImage::new(side, side).save(&path).unwrap();
            let data = fs::read(&path).unwrap();
            fs::remove_file(path).unwrap();
            data
        };
        let file = library.add(&picture(40, "bmp")).unwrap();
        assert!(file.ends_with(".png"));
        assert_eq!(library.add(&picture(40, "bmp")).unwrap(), file);
        assert!(library.add(&picture(30, "jpg")).unwrap().ends_with(".jpg"));
        assert_eq!(library.files().len(), 2);

        assert!(library.thumbnail(&file).is_some());
        assert!(library.thumbnail_path(&file).exists());
        let shown = library.path(&file);
        library.remove(&file, Some(&shown)).unwrap();
        library.clean_up(Some(&shown));
        assert!(!library.contains(&file) && shown.exists());
        library.clean_up(None);
        assert!(!shown.exists() && !library.mark(&file).exists());

        library.add(&picture(40, "bmp")).unwrap();
        library.thumbnail(&file).unwrap();
        library.remove(&file, None).unwrap();
        assert!(!library.contains(&file) && !library.thumbnail_path(&file).exists());

        // Other files, such as pictures of the display, are out of reach.
        fs::write(library.path("1.png"), "").unwrap();
        assert!(library.remove("1.png", None).is_err());
        assert!(library.remove("../source.png", None).is_err());
        assert!(library.add(b"no picture").is_err());
    }
}
