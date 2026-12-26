#[cfg(target_os = "macos")]
use crate::mac::keys as system;
#[cfg(windows)]
use crate::win::keys as system;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keys {
    pub alt: bool,
    pub shift: bool,
    pub control: bool,
    pub command: bool,
    pub letter: char,
}

pub const FIRST: Keys = Keys {
    alt: true,
    shift: true,
    control: false,
    command: false,
    letter: 'S',
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refusal {
    Taken,
    Other(i32),
}

pub struct Shortcut {
    _held: system::Held,
}

pub fn hold(keys: Keys, pressed: impl Fn(f64) + Send + 'static) -> Result<Shortcut, Refusal> {
    system::hold(keys, Box::new(pressed)).map(|held| Shortcut { _held: held })
}
