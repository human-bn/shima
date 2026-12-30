use std::{
    collections::hash_map::DefaultHasher,
    env::temp_dir,
    fs::{File, TryLockError, create_dir_all},
    hash::{Hash, Hasher},
    io,
    path::{Path, PathBuf},
    sync::Arc,
};

pub struct Only {
    _lock: Option<File>,
}

/// A place for the same purpose, if the folder of the program cannot be used.
fn elsewhere(folder: &Path) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    folder.hash(&mut hasher);
    temp_dir().join(format!("open-{:x}", hasher.finish()))
}

/// Returns nothing if the program already runs. The running one is then asked to open. A full disk or
/// a locked folder never keeps the program from starting.
pub fn claim(folder: &Path, opened: impl Fn() + Send + Sync + 'static) -> Option<Only> {
    let opened = Arc::new(opened);
    for place in [folder.to_path_buf(), elsewhere(folder)] {
        let opened = opened.clone();
        if let Ok(found) = claim_in(&place, move || opened()) {
            return found;
        }
    }
    Some(Only { _lock: None })
}

fn claim_in(folder: &Path, opened: impl Fn() + Send + 'static) -> io::Result<Option<Only>> {
    create_dir_all(folder)?;
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(folder.join("running"))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            let _ = call::ring(folder);
            return Ok(None);
        }
        Err(TryLockError::Error(error)) => return Err(error),
    }
    call::listen(folder, opened)?;
    Ok(Some(Only { _lock: Some(lock) }))
}

#[cfg(unix)]
mod call {
    use std::{
        fs::remove_file,
        io,
        os::unix::net::{UnixListener, UnixStream},
        path::{Path, PathBuf},
        thread::spawn,
    };

    use super::elsewhere;

    /// The system allows only short paths for such a place.
    fn place(folder: &Path) -> PathBuf {
        const LONGEST: usize = 100;
        let place = folder.join("open");
        if place.as_os_str().len() <= LONGEST {
            place
        } else {
            elsewhere(folder).with_extension("open")
        }
    }

    pub fn ring(folder: &Path) -> io::Result<()> {
        UnixStream::connect(place(folder)).map(drop)
    }

    pub fn listen(folder: &Path, opened: impl Fn() + Send + 'static) -> io::Result<()> {
        let place = place(folder);
        let _ = remove_file(&place);
        let calls = UnixListener::bind(place)?;
        spawn(move || calls.incoming().flatten().for_each(|_| opened()));
        Ok(())
    }
}

#[cfg(windows)]
mod call {
    use std::{io, path::Path, thread::spawn};

    use crate::win::call;

    pub fn ring(folder: &Path) -> io::Result<()> {
        call::ring(&name(folder))
    }

    pub fn listen(folder: &Path, opened: impl Fn() + Send + 'static) -> io::Result<()> {
        let calls = call::Calls::new(&name(folder))?;
        spawn(move || {
            while calls.wait() {
                opened();
            }
        });
        Ok(())
    }

    fn name(folder: &Path) -> String {
        folder
            .to_string_lossy()
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::{sync::mpsc::channel, time::Duration};

    use super::*;

    #[test]
    fn a_second_start_opens_the_first_a6() {
        let folder = std::env::temp_dir().join(format!("single-{}", std::process::id()));
        opens(&folder);
        // Also in a home folder with a very long path.
        opens(&folder.join("a".repeat(150)));
        // Also if nothing can be written there.
        std::fs::write(folder.join("file"), "").unwrap();
        opens(&folder.join("file/inside"));
        std::fs::remove_dir_all(folder).unwrap();
    }

    fn opens(folder: &Path) {
        let (sender, receiver) = channel();
        let first = claim(folder, move || sender.send(()).unwrap());
        assert!(first.is_some());
        assert!(claim(folder, || ()).is_none());
        assert!(receiver.recv_timeout(Duration::from_secs(2)).is_ok());
        drop(first);
        assert!(claim(folder, || ()).is_some());
    }
}
