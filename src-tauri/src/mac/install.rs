use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

/// The program as the user sees it in the folder Applications.
fn bundle() -> Option<PathBuf> {
    let own = env::current_exe().ok()?.canonicalize().ok()?;
    let bundle = own.ancestors().nth(3)?;
    (bundle.extension()? == "app").then(|| bundle.to_path_buf())
}

fn identifier(bundle: &Path) -> Option<String> {
    let output = Command::new("/usr/bin/plutil")
        .args(["-extract", "CFBundleIdentifier", "raw", "-o", "-"])
        .arg(bundle.join("Contents/Info.plist"))
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    output.status.success().then(|| text.trim().to_owned())
}

/// Puts the new version in the place of this one. If anything fails, the old one stays.
pub fn install(package: &Path) -> bool {
    let Some(own) = bundle() else { return false };
    let Some(room) = own.parent().map(|parent| parent.join(".update-of-program")) else {
        return false;
    };
    let _ = fs::remove_dir_all(&room);
    let done = fs::create_dir(&room).is_ok() && replace(&own, &room, package);
    let _ = fs::remove_dir_all(&room);
    done
}

fn replace(own: &Path, room: &Path, package: &Path) -> bool {
    let unpacked = Command::new("/usr/bin/tar")
        .arg("-xzf")
        .arg(package)
        .arg("-C")
        .arg(room)
        .status();
    if !unpacked.is_ok_and(|status| status.success()) {
        return false;
    }
    let new = fs::read_dir(room)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .find(|path| path.extension().is_some_and(|ending| ending == "app"));
    let Some(new) = new else { return false };
    if identifier(&new).is_none() || identifier(&new) != identifier(own) {
        return false;
    }
    let old = room.join("old");
    if fs::rename(own, &old).is_err() {
        return false;
    }
    if fs::rename(&new, own).is_err() {
        let _ = fs::rename(&old, own);
        return false;
    }
    true
}
