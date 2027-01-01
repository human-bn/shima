//! Windows is only built until File Converter has its restricted process there. Every file says so.

use std::{
    fs::File,
    io,
    path::{Path, PathBuf},
    process::Child,
};

use crate::convert::{Part, Parts};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Group;

impl Group {
    pub fn hold(self) {}
    pub fn go_on(self) {}
    pub fn end(self) {}
}

pub fn start(
    _: &Parts,
    _: Part,
    _: &[String],
    _: &File,
    _: Option<&File>,
    _: &str,
) -> io::Result<(Child, Group)> {
    Err(io::ErrorKind::Unsupported.into())
}

pub fn free(_: &Path) -> Option<u64> {
    None
}

pub fn memory() -> u64 {
    8 << 30
}

pub fn asking<T>(work: impl FnOnce() -> T) -> T {
    work()
}

pub fn draft_folder(_: &Path) -> io::Result<PathBuf> {
    let own = std::env::temp_dir().join(format!("converter-{}", std::process::id()));
    std::fs::create_dir_all(&own)?;
    Ok(own)
}
