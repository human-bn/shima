use std::{
    fs::{self, OpenOptions},
    io::Write,
    panic,
    path::{Path, PathBuf},
    sync::OnceLock,
    time::{SystemTime, UNIX_EPOCH},
};

#[cfg(target_os = "macos")]
use crate::mac::crash as system;
#[cfg(windows)]
use crate::win::crash as system;

/// The file with the crashes. It holds the time, the version, the system and places in the program,
/// and never a question, a row, a file name or a key.
pub const FILE: &str = "crashes.txt";
const LARGEST: u64 = 100_000;
const MINUTE: u64 = 60;
const MOST_IN_A_MINUTE: usize = 3;

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

/// The times of the crashes in the file. Each crash begins with a line such as "crash 1798600000".
fn times(text: &str) -> Vec<u64> {
    text.lines()
        .filter_map(|line| line.strip_prefix("crash ")?.split(' ').next()?.parse().ok())
        .collect()
}

/// The time of the crash from which the next one counts as the third in a minute.
fn third_from(times: &[u64]) -> u64 {
    times
        .len()
        .checked_sub(MOST_IN_A_MINUTE - 1)
        .map_or(0, |place| times[place])
}

/// Whether the program may start again after a crash at this time. Windows decides it by itself, and
/// never starts a program again that ran for less than a minute.
#[cfg_attr(windows, allow(dead_code))]
pub fn may_return(third_from: u64, now: u64) -> bool {
    third_from == 0 || now.saturating_sub(third_from) > MINUTE
}

static PANIC_FILE: OnceLock<PathBuf> = OnceLock::new();

/// Notes every crash from now on, and lets the program return after it as an icon in the bar.
pub fn watch(folder: &Path, version: &str, os: &str) {
    let file = folder.join(FILE);
    if fs::metadata(&file).is_ok_and(|data| data.len() > LARGEST) {
        let _ = fs::remove_file(&file);
    }
    let text = fs::read_to_string(&file).unwrap_or_default();
    let _ = PANIC_FILE.set(file.clone());
    panic::set_hook(Box::new(|info| {
        let place = info.location().map_or_else(
            || "an unknown place".into(),
            |place| {
                let file = place.file().replace('\\', "/");
                let name = file.rsplit('/').next().unwrap_or_default().to_owned();
                format!("{name}:{}", place.line())
            },
        );
        if let Some(file) = PANIC_FILE.get()
            && let Ok(mut file) = OpenOptions::new().append(true).create(true).open(file)
        {
            let _ = writeln!(file, "panic {} at {place}", now());
        }
        // Without its main thread, the program is over. This ends it as every other crash does.
        if std::thread::current().name() == Some("main") {
            std::process::abort();
        }
    }));
    system::watch(&file, third_from(&times(&text)), version, os);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_crashes_in_a_minute_are_enough_a92() {
        let text = "crash 1000 signal 11\n  0x10\npanic 1010 at a.rs:3\ncrash 1010 signal 6\n";
        assert_eq!(times(text), [1000, 1010]);
        assert_eq!(third_from(&[]), 0);
        assert_eq!(third_from(&[1000]), 0);
        assert_eq!(third_from(&[1000, 1010]), 1000);
        assert_eq!(third_from(&[1, 1000, 1010]), 1000);
        assert!(may_return(0, 5000));
        assert!(!may_return(1000, 1020));
        assert!(!may_return(1000, 1060));
        assert!(may_return(1000, 1061));
    }
}
