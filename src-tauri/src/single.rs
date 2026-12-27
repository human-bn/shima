use std::{
    fs::{File, create_dir_all},
    io,
    path::Path,
};

pub struct Only {
    _lock: File,
}

/// Returns nothing if the program already runs. The running one is then asked to open.
pub fn claim(folder: &Path, opened: impl Fn() + Send + 'static) -> io::Result<Option<Only>> {
    create_dir_all(folder)?;
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(folder.join("running"))?;
    if lock.try_lock().is_err() {
        let _ = call::ring(folder);
        return Ok(None);
    }
    call::listen(folder, opened)?;
    Ok(Some(Only { _lock: lock }))
}

#[cfg(unix)]
mod call {
    use std::{
        fs::remove_file,
        io,
        os::unix::net::{UnixListener, UnixStream},
        path::Path,
        thread::spawn,
    };

    pub fn ring(folder: &Path) -> io::Result<()> {
        UnixStream::connect(folder.join("open")).map(drop)
    }

    pub fn listen(folder: &Path, opened: impl Fn() + Send + 'static) -> io::Result<()> {
        let place = folder.join("open");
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
        let (sender, receiver) = channel();
        let first = claim(&folder, move || sender.send(()).unwrap()).unwrap();
        assert!(first.is_some());
        assert!(claim(&folder, || ()).unwrap().is_none());
        assert!(receiver.recv_timeout(Duration::from_secs(2)).is_ok());
        drop(first);
        assert!(claim(&folder, || ()).unwrap().is_some());
    }
}
