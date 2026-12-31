//! Names for results. Nothing is ever replaced.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// The name with a number behind it, such as “lab-setup (1).png”.
fn numbered(stem: &str, ending: &str, number: u32) -> String {
    let dot = if ending.is_empty() { "" } else { "." };
    match number {
        0 => fitting(stem, &format!("{dot}{ending}")),
        _ => fitting(stem, &format!(" ({number}){dot}{ending}")),
    }
}

const MOST: u32 = 10_000;

/// So many units of UTF-16 fit into a name on macOS and on Windows.
const LONGEST: usize = 255;

/// The stem with its end. If both together are too long for a name, the stem gives way.
pub fn fitting(stem: &str, end: &str) -> String {
    let units = |text: &str| text.encode_utf16().count();
    let mut room = LONGEST.saturating_sub(units(end));
    let fits = |sign: &char| {
        let left = room.checked_sub(sign.len_utf16());
        room = left.unwrap_or(0);
        left.is_some()
    };
    let short: String = stem.chars().take_while(fits).collect();
    short + end
}

/// Moves a finished file or folder to its place. If the name exists, the next number is tried. Two programs
/// can do this at the same moment, so looking first would not be enough.
pub fn move_in(finished: &Path, folder: &Path, stem: &str, ending: &str) -> io::Result<PathBuf> {
    for number in 0..MOST {
        let place = folder.join(numbered(stem, ending, number));
        match move_new(finished, &place) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error)
                if place.symlink_metadata().is_ok() && finished.symlink_metadata().is_ok() =>
            {
                // Some systems name another reason if a folder stands in the way.
                if error.kind() == io::ErrorKind::StorageFull {
                    return Err(error);
                }
            }
            result => return result.map(|()| place),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

#[cfg(target_os = "macos")]
fn move_new(from: &Path, to: &Path) -> io::Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    unsafe extern "C" {
        fn renamex_np(
            from: *const std::ffi::c_char,
            to: *const std::ffi::c_char,
            flags: u32,
        ) -> i32;
    }
    const EXCLUSIVE: u32 = 4;
    const NOT_SUPPORTED: i32 = 45;
    let own = |path: &Path| CString::new(path.as_os_str().as_bytes());
    let (first, second) = (own(from)?, own(to)?);
    if unsafe { renamex_np(first.as_ptr(), second.as_ptr(), EXCLUSIVE) } == 0 {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() != Some(NOT_SUPPORTED) {
        return Err(error);
    }
    // A memory stick may not know this. There, an empty place is taken first.
    if from.is_dir() {
        fs::create_dir(to)?;
    } else {
        fs::File::create_new(to)?;
    }
    fs::rename(from, to)
}

#[cfg(windows)]
fn move_new(from: &Path, to: &Path) -> io::Result<()> {
    if to.symlink_metadata().is_ok() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    fs::rename(from, to)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("convert-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn nothing_is_ever_replaced_cr27() {
        let folder = folder("names");
        let finished = folder.join("finished");
        for (number, name) in ["a.b.png", "a.b (1).png", "a.b (2).png"]
            .into_iter()
            .enumerate()
        {
            fs::write(&finished, number.to_string()).unwrap();
            let place = move_in(&finished, &folder, "a.b", "png").unwrap();
            assert_eq!(place, folder.join(name));
            assert_eq!(fs::read_to_string(&place).unwrap(), number.to_string());
            assert!(!finished.exists());
        }
        fs::create_dir(folder.join("pages")).unwrap();
        fs::write(folder.join("pages/one"), "old").unwrap();
        fs::create_dir(&finished).unwrap();
        assert_eq!(
            move_in(&finished, &folder, "pages", "").unwrap(),
            folder.join("pages (1)")
        );
        assert_eq!(fs::read_to_string(folder.join("pages/one")).unwrap(), "old");
        // 255 letters are the most that a name can have. The end of the stem gives way.
        for name in [
            format!("{}éx.webp", "x".repeat(248)),
            format!("{} (1).webp", "x".repeat(246)),
        ] {
            fs::write(&finished, "long").unwrap();
            let stem = format!("{}éxx", "x".repeat(248));
            let place = move_in(&finished, &folder, &stem, "webp").unwrap();
            assert_eq!(place, folder.join(name));
        }
        fs::write(&finished, "x").unwrap();
        assert!(move_in(&finished, &folder.join("gone"), "a", "png").is_err());
        let _ = fs::remove_dir_all(&folder);
    }
}
