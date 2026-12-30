use std::{ffi::c_void, ptr::null_mut};

use objc2_core_foundation::{
    CFArray, CFBoolean, CFData, CFDictionary, CFNumber, CFRetained, CFString,
};

use crate::keys::{Keys, Place, Refusal};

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
    fn CopySymbolicHotKeys(keys: *mut *mut CFArray) -> i32;
    fn TISCopyCurrentKeyboardLayoutInputSource() -> *mut c_void;
    fn TISGetInputSourceProperty(source: *mut c_void, name: *const CFString) -> *mut CFData;
    fn LMGetKbdType() -> u8;
    fn UCKeyTranslate(
        layout: *const u8,
        code: u16,
        action: u16,
        modifiers: u32,
        keyboard: u32,
        options: u32,
        dead: *mut u32,
        most: usize,
        length: *mut usize,
        text: *mut u16,
    ) -> i32;
    fn CFRelease(object: *const c_void);
    static kTISPropertyUnicodeKeyLayoutData: *const CFString;
}

const KEYBOARD: u32 = u32::from_be_bytes(*b"keyb");
const HOT_KEY_PRESSED: u32 = 5;
const EXCLUSIVE: u32 = 1;
const EXISTS: i32 = -9878;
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

fn modifiers(keys: &Keys) -> u32 {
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

/// Whether macOS itself uses the keys, for example Command Space for Spotlight.
pub fn is_reserved(keys: &Keys, place: &Place) -> bool {
    let mut list = null_mut();
    if unsafe { CopySymbolicHotKeys(&mut list) } != 0 {
        return false;
    }
    let Some(list) = std::ptr::NonNull::new(list) else {
        return false;
    };
    let list: CFRetained<CFArray<CFDictionary<CFString, objc2_core_foundation::CFType>>> =
        unsafe { CFRetained::from_raw(list.cast()) };
    list.iter().any(|one| {
        let number = |name: &'static str| {
            one.get(&CFString::from_static_str(name))
                .and_then(|value| value.downcast_ref::<CFNumber>()?.as_i64())
        };
        let on = one
            .get(&CFString::from_static_str("kHISymbolicHotKeyEnabled"))
            .and_then(|value| Some(value.downcast_ref::<CFBoolean>()?.as_bool()))
            .unwrap_or(false);
        on && number("kHISymbolicHotKeyCode") == Some(i64::from(place.1))
            && number("kHISymbolicHotKeyModifiers").map(|own| own & 0x1f00)
                == Some(i64::from(modifiers(keys)))
    })
}

/// The sign that a key writes without a modifier.
pub fn sign(place: &Place) -> Option<char> {
    const SHOWN: u16 = 3;
    const NO_DEAD_KEYS: u32 = 1;
    unsafe {
        let source = TISCopyCurrentKeyboardLayoutInputSource();
        if source.is_null() {
            return None;
        }
        let data = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData);
        let layout = data.as_ref().map(|data| data.byte_ptr());
        let (mut dead, mut length, mut text) = (0, 0, [0u16; 4]);
        let status = layout.map(|layout| {
            UCKeyTranslate(
                layout,
                place.1,
                SHOWN,
                0,
                u32::from(LMGetKbdType()),
                NO_DEAD_KEYS,
                &mut dead,
                text.len(),
                &mut length,
                text.as_mut_ptr(),
            )
        });
        CFRelease(source.cast());
        (status == Some(0) && length > 0)
            .then(|| char::decode_utf16(text).next()?.ok())
            .flatten()
    }
}

pub fn hold(keys: &Keys, place: &Place, pressed: Pressed) -> Result<Held, Refusal> {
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
        RegisterEventHotKey(
            u32::from(place.1),
            modifiers(keys),
            id,
            target,
            EXCLUSIVE,
            &mut held.key,
        )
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
        assert_eq!(modifiers(&FIRST), 0x0a00);
    }

    #[test]
    fn keys_of_macos_are_known_a73() {
        let command_space = Keys {
            command: true,
            key: "Space".into(),
            ..Keys::default()
        };
        let mut list = null_mut();
        assert_eq!(unsafe { CopySymbolicHotKeys(&mut list) }, 0);
        assert!(!list.is_null());
        // A user can change every key of macOS, so only the way of reading is certain.
        let _ = is_reserved(&command_space, command_space.place().unwrap());
        let nothing = Keys {
            control: true,
            alt: true,
            shift: true,
            command: true,
            key: "F9".into(),
        };
        assert!(!is_reserved(&nothing, nothing.place().unwrap()));
    }
}
