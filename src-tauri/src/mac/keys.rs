use std::{ffi::c_void, ptr::null_mut};

use crate::keys::{Keys, Refusal};

type Pressed = Box<dyn Fn(f64) + Send>;
type Handler = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;

#[repr(C)]
struct EventType {
    class: u32,
    kind: u32,
}

#[repr(C)]
struct KeyId {
    signature: u32,
    id: u32,
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn GetEventDispatcherTarget() -> *mut c_void;
    fn GetEventTime(event: *mut c_void) -> f64;
    fn InstallEventHandler(
        target: *mut c_void,
        handler: Handler,
        count: usize,
        types: *const EventType,
        data: *mut c_void,
        out: *mut *mut c_void,
    ) -> i32;
    fn RemoveEventHandler(handler: *mut c_void) -> i32;
    fn RegisterEventHotKey(
        code: u32,
        modifiers: u32,
        id: KeyId,
        target: *mut c_void,
        options: u32,
        out: *mut *mut c_void,
    ) -> i32;
    fn UnregisterEventHotKey(key: *mut c_void) -> i32;
}

const KEYBOARD: u32 = u32::from_be_bytes(*b"keyb");
const HOT_KEY_PRESSED: u32 = 5;
const EXCLUSIVE: u32 = 1;
const EXISTS: i32 = -9878;
const LETTERS: [(char, u32); 26] = [
    ('A', 0),
    ('B', 11),
    ('C', 8),
    ('D', 2),
    ('E', 14),
    ('F', 3),
    ('G', 5),
    ('H', 4),
    ('I', 34),
    ('J', 38),
    ('K', 40),
    ('L', 37),
    ('M', 46),
    ('N', 45),
    ('O', 31),
    ('P', 35),
    ('Q', 12),
    ('R', 15),
    ('S', 1),
    ('T', 17),
    ('U', 32),
    ('V', 9),
    ('W', 13),
    ('X', 7),
    ('Y', 16),
    ('Z', 6),
];

pub struct Held {
    key: *mut c_void,
    handler: *mut c_void,
    pressed: *mut Pressed,
}

unsafe impl Send for Held {}
unsafe impl Sync for Held {}

impl Drop for Held {
    fn drop(&mut self) {
        unsafe {
            if !self.key.is_null() {
                UnregisterEventHotKey(self.key);
            }
            RemoveEventHandler(self.handler);
            drop(Box::from_raw(self.pressed));
        }
    }
}

unsafe extern "C" fn handle(_: *mut c_void, event: *mut c_void, data: *mut c_void) -> i32 {
    unsafe { (*data.cast::<Pressed>())(GetEventTime(event)) };
    0
}

fn modifiers(keys: Keys) -> u32 {
    [
        (keys.command, 1 << 8),
        (keys.shift, 1 << 9),
        (keys.alt, 1 << 11),
        (keys.control, 1 << 12),
    ]
    .iter()
    .filter(|(on, _)| *on)
    .map(|(_, bit)| bit)
    .sum()
}

pub fn hold(keys: Keys, pressed: Pressed) -> Result<Held, Refusal> {
    let code = LETTERS
        .iter()
        .find(|(letter, _)| *letter == keys.letter)
        .map(|(_, code)| *code)
        .ok_or(Refusal::Other(0))?;
    let kind = EventType {
        class: KEYBOARD,
        kind: HOT_KEY_PRESSED,
    };
    let mut held = Held {
        key: null_mut(),
        handler: null_mut(),
        pressed: Box::into_raw(Box::new(pressed)),
    };
    let status = unsafe {
        let target = GetEventDispatcherTarget();
        InstallEventHandler(
            target,
            handle,
            1,
            &kind,
            held.pressed.cast(),
            &mut held.handler,
        );
        let id = KeyId {
            signature: u32::from_be_bytes(*b"open"),
            id: 1,
        };
        RegisterEventHotKey(code, modifiers(keys), id, target, EXCLUSIVE, &mut held.key)
    };
    match status {
        0 => Ok(held),
        EXISTS => Err(Refusal::Taken),
        other => Err(Refusal::Other(other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::FIRST;

    #[test]
    fn modifiers_have_the_values_of_the_system() {
        assert_eq!(modifiers(FIRST), 0x0a00);
    }
}
