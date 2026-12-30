use std::borrow::Cow;

use serde::{Deserialize, Serialize};

#[cfg(target_os = "macos")]
use crate::mac::keys as system;
#[cfg(windows)]
use crate::win::keys as system;

/// A shortcut. `key` is the name that the web gives to a place on the keyboard, such as KeyS.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Keys {
    pub alt: bool,
    pub shift: bool,
    pub control: bool,
    pub command: bool,
    pub key: Cow<'static, str>,
}

pub const FIRST: Keys = Keys {
    alt: true,
    shift: true,
    control: false,
    command: false,
    key: Cow::Borrowed("KeyS"),
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refusal {
    Taken,
    Other(i32),
}

pub struct Shortcut {
    _held: system::Held,
}

/// A place on the keyboard: its name, its code on macOS and its code on Windows.
#[allow(dead_code)]
pub struct Place(&'static str, pub u16, pub u16);

const PLACES: [Place; 71] = [
    Place("KeyA", 0, 0x1e),
    Place("KeyB", 11, 0x30),
    Place("KeyC", 8, 0x2e),
    Place("KeyD", 2, 0x20),
    Place("KeyE", 14, 0x12),
    Place("KeyF", 3, 0x21),
    Place("KeyG", 5, 0x22),
    Place("KeyH", 4, 0x23),
    Place("KeyI", 34, 0x17),
    Place("KeyJ", 38, 0x24),
    Place("KeyK", 40, 0x25),
    Place("KeyL", 37, 0x26),
    Place("KeyM", 46, 0x32),
    Place("KeyN", 45, 0x31),
    Place("KeyO", 31, 0x18),
    Place("KeyP", 35, 0x19),
    Place("KeyQ", 12, 0x10),
    Place("KeyR", 15, 0x13),
    Place("KeyS", 1, 0x1f),
    Place("KeyT", 17, 0x14),
    Place("KeyU", 32, 0x16),
    Place("KeyV", 9, 0x2f),
    Place("KeyW", 13, 0x11),
    Place("KeyX", 7, 0x2d),
    Place("KeyY", 16, 0x15),
    Place("KeyZ", 6, 0x2c),
    Place("Digit1", 18, 0x02),
    Place("Digit2", 19, 0x03),
    Place("Digit3", 20, 0x04),
    Place("Digit4", 21, 0x05),
    Place("Digit5", 23, 0x06),
    Place("Digit6", 22, 0x07),
    Place("Digit7", 26, 0x08),
    Place("Digit8", 28, 0x09),
    Place("Digit9", 25, 0x0a),
    Place("Digit0", 29, 0x0b),
    Place("Minus", 27, 0x0c),
    Place("Equal", 24, 0x0d),
    Place("BracketLeft", 33, 0x1a),
    Place("BracketRight", 30, 0x1b),
    Place("Backslash", 42, 0x2b),
    Place("Semicolon", 41, 0x27),
    Place("Quote", 39, 0x28),
    Place("Backquote", 50, 0x29),
    Place("Comma", 43, 0x33),
    Place("Period", 47, 0x34),
    Place("Slash", 44, 0x35),
    Place("Space", 49, 0x39),
    Place("Enter", 36, 0x1c),
    Place("Tab", 48, 0x0f),
    Place("Backspace", 51, 0x0e),
    Place("F1", 122, 0x3b),
    Place("F2", 120, 0x3c),
    Place("F3", 99, 0x3d),
    Place("F4", 118, 0x3e),
    Place("F5", 96, 0x3f),
    Place("F6", 97, 0x40),
    Place("F7", 98, 0x41),
    Place("F8", 100, 0x42),
    Place("F9", 101, 0x43),
    Place("F10", 109, 0x44),
    Place("F11", 103, 0x57),
    Place("F12", 111, 0x58),
    Place("Home", 115, 0xe047),
    Place("End", 119, 0xe04f),
    Place("PageUp", 116, 0xe049),
    Place("PageDown", 121, 0xe051),
    Place("ArrowLeft", 123, 0xe04b),
    Place("ArrowRight", 124, 0xe04d),
    Place("ArrowUp", 126, 0xe048),
    Place("ArrowDown", 125, 0xe050),
];

impl Keys {
    pub fn place(&self) -> Option<&'static Place> {
        PLACES.iter().find(|Place(name, ..)| *name == self.key)
    }

    /// At least one of Option, Command, Control, Alt or Ctrl, and one more key.
    pub fn is_possible(&self) -> bool {
        let command = self.command && cfg!(target_os = "macos");
        self.place().is_some() && (self.alt || self.control || command)
    }

    /// What stands on the key, if it writes a sign. It depends on the keyboard of the user.
    pub fn sign(&self) -> Option<String> {
        let names_itself = !self.key.starts_with("Key")
            && !self.key.starts_with("Digit")
            && !SIGNS.contains(&&*self.key);
        if names_itself {
            return None;
        }
        let sign = system::sign(self.place()?)?;
        (!sign.is_control() && !sign.is_whitespace()).then(|| sign.to_uppercase().collect())
    }

    /// The keys that the program uses itself while it is open.
    fn is_own(&self) -> bool {
        let main = if cfg!(target_os = "macos") {
            self.command && !self.control
        } else {
            self.control && !self.command
        };
        let again = self.shift && &*self.key == "KeyZ";
        let plain = !self.shift
            && [
                "KeyZ", "KeyY", "KeyC", "KeyV", "KeyX", "KeyA", "KeyQ", "Comma",
            ]
            .contains(&&*self.key);
        main && !self.alt && (again || plain)
    }
}

const SIGNS: [&str; 11] = [
    "Minus",
    "Equal",
    "BracketLeft",
    "BracketRight",
    "Backslash",
    "Semicolon",
    "Quote",
    "Backquote",
    "Comma",
    "Period",
    "Slash",
];

/// Reserves the keys. The system tells if another program has them, and the keys of the system and
/// of this program count as taken too.
pub fn hold(keys: &Keys, pressed: impl Fn(f64) + Send + 'static) -> Result<Shortcut, Refusal> {
    let place = keys.place().ok_or(Refusal::Other(0))?;
    if keys.is_own() || system::is_reserved(keys, place) {
        return Err(Refusal::Taken);
    }
    system::hold(keys, place, Box::new(pressed)).map(|held| Shortcut { _held: held })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(text: &str) -> Keys {
        let mut keys = Keys::default();
        for part in text.split(' ') {
            match part {
                "alt" => keys.alt = true,
                "shift" => keys.shift = true,
                "control" => keys.control = true,
                "command" => keys.command = true,
                key => keys.key = key.to_string().into(),
            }
        }
        keys
    }

    #[test]
    fn keys_need_a_modifier_and_one_more_key_a72() {
        for text in [
            "alt shift KeyS",
            "alt Space",
            "control F5",
            "control alt shift ArrowUp",
        ] {
            assert!(keys(text).is_possible(), "{text}");
        }
        for text in ["KeyS", "shift KeyS", "F5", "alt", "alt shift", "alt Escape"] {
            assert!(!keys(text).is_possible(), "{text}");
        }
        assert_eq!(
            keys("command KeyS").is_possible(),
            cfg!(target_os = "macos")
        );
    }

    #[test]
    fn every_place_stands_once() {
        for (index, Place(name, mac, windows)) in PLACES.iter().enumerate() {
            for Place(other, one, two) in &PLACES[index + 1..] {
                assert!(
                    name != other && mac != one && windows != two,
                    "{name} {other}"
                );
            }
        }
    }

    #[test]
    fn keys_of_the_program_are_taken_a73() {
        let main = if cfg!(target_os = "macos") {
            "command"
        } else {
            "control"
        };
        for key in ["KeyC", "KeyV", "Comma", "shift KeyZ"] {
            let refusal = hold(&keys(&format!("{main} {key}")), |_| ()).err();
            assert_eq!(refusal, Some(Refusal::Taken), "{key}");
        }
    }

    #[test]
    fn a_sign_is_read_from_the_keyboard() {
        assert_eq!(keys("alt Space").sign(), None);
        assert_eq!(keys("alt F5").sign(), None);
        assert!(
            keys("alt KeyS")
                .sign()
                .is_some_and(|sign| sign.chars().count() == 1)
        );
    }
}
