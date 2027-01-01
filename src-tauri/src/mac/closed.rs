//! Starts a program that reads a file from a stranger. It gets the open file and nothing else: no folder, no
//! internet, and only the few services of macOS that read and write its videos, photos and sound.

use std::{
    fs::File,
    io::{self, Write},
    os::{
        fd::{AsRawFd, RawFd},
        unix::process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

use crate::convert::{Part, Parts};
use objc2_foundation::{NSFileManager, NSSearchPathDirectory, NSSearchPathDomainMask, NSURL};

const PROFILE: &str = r#"(version 1)
(deny default)
(allow process-fork)
(allow process-exec (literal (param "FFMPEG")) (literal (param "CONVERTER")))
(allow signal (target same-sandbox))
(allow sysctl-read)
(allow file-read-metadata)
(allow file-read*
  (literal "/") (literal "/dev/null") (literal "/dev/random") (literal "/dev/urandom")
  (subpath "/System") (subpath "/usr/lib") (subpath "/usr/share") (subpath "/Library/Fonts")
  (literal (param "FFMPEG")) (literal (param "CONVERTER")) (literal (param "PDFIUM")))
(allow file-map-executable (subpath "/System") (subpath "/usr/lib") (literal (param "PDFIUM")))
(allow file-write-data (literal "/dev/null"))
(allow mach-lookup
  (global-name "com.apple.audio.AudioComponentRegistrar")
  (global-name "com.apple.coremedia.videodecoder") (global-name "com.apple.coremedia.videoencoder")
  (global-name "com.apple.trustd.agent"))
(allow iokit-open (iokit-user-client-class "AppleAVE2UserClient" "IOSurfaceRootUserClient"))
"#;

/// A little less important than what the user does now.
const NICE: i32 = 5;
const STOP: i32 = 17;
const CONTINUE: i32 = 19;
const KILL: i32 = 9;

unsafe extern "C" {
    fn dup2(from: RawFd, to: RawFd) -> RawFd;
    fn fcntl(file: RawFd, order: i32, ...) -> i32;
    fn setpriority(which: i32, who: u32, nice: i32) -> i32;
    fn killpg(group: i32, signal: i32) -> i32;
}

/// The group of a running program with everything that it has started itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Group(i32);

impl Group {
    pub fn hold(self) {
        unsafe { killpg(self.0, STOP) };
    }

    pub fn go_on(self) {
        unsafe { killpg(self.0, CONTINUE) };
    }

    pub fn end(self) {
        unsafe { killpg(self.0, KILL) };
    }
}

/// Puts the two files at the numbers 3 and 4, where the program looks for them.
fn place(input: RawFd, output: RawFd) -> io::Result<()> {
    /// The first free number from here on.
    const COPY: i32 = 0;
    unsafe {
        let (first, second) = (fcntl(input, COPY, 20), fcntl(output, COPY, 20));
        if first < 0 || second < 0 || dup2(first, 3) < 0 || dup2(second, 4) < 0 {
            return Err(io::Error::last_os_error());
        }
        setpriority(0, 0, NICE);
    }
    Ok(())
}

/// The word goes to the program in secret, because every other program can read its orders.
pub fn start(
    parts: &Parts,
    program: Part,
    words: &[String],
    input: &File,
    output: Option<&File>,
    secret: &str,
) -> io::Result<(Child, Group)> {
    let nothing = File::open("/dev/null")?;
    let (input, output) = (input.as_raw_fd(), output.unwrap_or(&nothing).as_raw_fd());
    let mut command = Command::new("/usr/bin/sandbox-exec");
    command.args(["-p", PROFILE]);
    for (name, part) in [
        ("FFMPEG", Part::Ffmpeg),
        ("CONVERTER", Part::Converter),
        ("PDFIUM", Part::Pdfium),
    ] {
        command.args(["-D", &format!("{name}={}", parts.word(part))]);
    }
    command
        .arg(parts.word(program))
        .args(words)
        .env_clear()
        .current_dir("/")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    unsafe { command.pre_exec(move || place(input, output)) };
    let mut child = command.spawn()?;
    if let Some(mut to) = child.stdin.take() {
        let _ = to.write_all(secret.as_bytes());
    }
    let group = Group(child.id() as i32);
    Ok((child, group))
}

/// How many bytes are free in the place of this folder.
pub fn free(folder: &Path) -> Option<u64> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    #[repr(C)]
    #[derive(Default)]
    struct Facts {
        block: u64,
        fragment: u64,
        blocks: u32,
        free: u32,
        available: u32,
        rest: [u64; 8],
    }
    unsafe extern "C" {
        fn statvfs(path: *const std::ffi::c_char, facts: *mut Facts) -> i32;
    }
    let path = CString::new(folder.as_os_str().as_bytes()).ok()?;
    let mut facts = Facts::default();
    (unsafe { statvfs(path.as_ptr(), &mut facts) } == 0)
        .then(|| u64::from(facts.available) * facts.fragment)
}

/// The memory of this computer in bytes.
pub fn memory() -> u64 {
    objc2_foundation::NSProcessInfo::processInfo().physicalMemory()
}

/// Work with a folder or a file that macOS can ask the user about.
pub fn asking<T>(work: impl FnOnce() -> T) -> T {
    super::asks::during(work)
}

/// An empty folder on the same disk as this one, which macOS keeps out of sight and empties by itself.
pub fn draft_folder(folder: &Path) -> io::Result<PathBuf> {
    let place = NSURL::from_directory_path(folder).ok_or(io::ErrorKind::NotFound)?;
    let around = NSFileManager::defaultManager()
        .URLForDirectory_inDomain_appropriateForURL_create_error(
            NSSearchPathDirectory::ItemReplacementDirectory,
            NSSearchPathDomainMask::UserDomainMask,
            Some(&place),
            true,
        )
        .map_err(|error| match error.code() {
            // The words of macOS for a full disk.
            640 => io::Error::from(io::ErrorKind::StorageFull),
            _ => io::ErrorKind::NotFound.into(),
        })?;
    let own = around
        .to_file_path()
        .ok_or(io::ErrorKind::NotFound)?
        .join("files");
    std::fs::create_dir(&own)?;
    Ok(own)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Stands in for a program that a hostile file has taken over. Its own file tells what it has to try.
    #[test]
    fn inside() {
        let mut words = std::env::args();
        if !words.any(|word| word == "mac::closed::tests::inside") {
            return;
        }
        let mut own = String::new();
        let file = unsafe { std::os::fd::FromRawFd::from_raw_fd(3) };
        let is_read = io::Read::read_to_string(
            &mut {
                let file: File = file;
                file
            },
            &mut own,
        )
        .is_ok();
        let mut lines = own.lines();
        let address = lines.next().unwrap_or_default().to_owned();
        let folder = lines.next().unwrap_or_default().to_owned();
        println!("own {}", is_read && !address.is_empty());
        println!("internet {}", std::net::TcpStream::connect(address).is_ok());
        println!(
            "write {}",
            std::fs::write(format!("{folder}/new"), "x").is_ok()
        );
        println!("start {}", Command::new("/bin/ls").status().is_ok());
        for path in ["/etc/hosts", "/Users", &format!("{folder}/other")] {
            let is_open = std::fs::read(path).is_ok() || std::fs::read_dir(path).is_ok();
            println!("read {is_open}");
        }
    }

    #[test]
    fn a_program_reaches_its_own_file_and_nothing_else_cr24_cr34() {
        let folder = std::env::temp_dir().join(format!("closed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        // Links have several paths, and the sandbox knows only the true one.
        let folder = folder.canonicalize().unwrap();
        std::fs::copy(std::env::current_exe().unwrap(), folder.join("ffmpeg")).unwrap();
        std::fs::write(folder.join("other"), "another file").unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let orders = format!("{}\n{}\n", listener.local_addr().unwrap(), folder.display());
        std::fs::write(folder.join("own"), orders).unwrap();
        let input = File::open(folder.join("own")).unwrap();
        let words = ["--exact", "mac::closed::tests::inside", "--nocapture"].map(String::from);
        let parts = Parts::new(folder.clone());
        let (child, _) = start(&parts, Part::Ffmpeg, &words, &input, None, "").unwrap();
        let told = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap();
        let told: Vec<_> = told
            .lines()
            .filter(|line| line.ends_with(" true") || line.ends_with(" false"))
            .collect();
        let _ = std::fs::remove_dir_all(&folder);
        assert_eq!(
            told,
            [
                "own true",
                "internet false",
                "write false",
                "start false",
                "read false",
                "read false",
                "read false"
            ]
        );
    }

    #[test]
    fn the_free_space_is_a_number_of_this_computer() {
        let free = free(Path::new("/")).unwrap();
        assert!((1 << 20..1 << 50).contains(&free), "{free}");
        assert_eq!(super::free(Path::new("/nowhere at all")), None);
    }
}
