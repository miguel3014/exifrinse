use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::{Cleaned, Error};

/// Folder created next to each original.
pub const FOLDER: &str = "ExifRinse";

/// Writes a new file and never replaces an existing one. A new file also leaves
/// behind the Windows "downloaded from" mark of the original.
pub fn save(cleaned: &Cleaned, original: &Path, neutral_name: bool) -> Result<PathBuf, Error> {
    let folder = original.parent().unwrap_or(Path::new(".")).join(FOLDER);
    fs::create_dir_all(&folder).map_err(Error::Save)?;

    let stem = match original.file_stem() {
        Some(stem) if !neutral_name => stem.to_string_lossy().into_owned(),
        _ => "image".into(),
    };
    let extension = cleaned.format.extension();
    for n in 1..100_000 {
        let name = match (neutral_name, n) {
            (true, n) => format!("{stem}-{n:03}.{extension}"),
            (false, 1) => format!("{stem}.{extension}"),
            (false, n) => format!("{stem}-{n}.{extension}"),
        };
        let path = folder.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                if let Err(e) = file.write_all(&cleaned.data) {
                    drop(file);
                    let _ = fs::remove_file(&path);
                    return Err(Error::Save(e));
                }
                return Ok(path);
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(Error::Save(e)),
        }
    }
    Err(Error::Save(ErrorKind::AlreadyExists.into()))
}
