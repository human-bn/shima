use std::{sync::mpsc::channel, thread};

use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::{
    Foundation::{ERROR_HOTKEY_ALREADY_REGISTERED, LPARAM, WPARAM},
    UI::{
        Input::KeyboardAndMouse::{
            HOT_KEY_MODIFIERS, MAPVK_VK_TO_CHAR, MAPVK_VSC_TO_VK_EX, MOD_ALT, MOD_CONTROL,
            MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, MapVirtualKeyW, RegisterHotKey, UnregisterHotKey,
        },
        WindowsAndMessaging::{GetMessageW, MSG, PostThreadMessageW, WM_HOTKEY, WM_QUIT},
    },
};

use crate::keys::{Keys, Place, Refusal};

const ID: i32 = 1;

pub struct Held {
    thread: u32,
}

impl Drop for Held {
    fn drop(&mut self) {
        let _ = unsafe { PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
    }
}

fn modifiers(keys: &Keys) -> HOT_KEY_MODIFIERS {
    [
        (keys.alt, MOD_ALT),
        (keys.shift, MOD_SHIFT),
        (keys.control, MOD_CONTROL),
        (keys.command, MOD_WIN),
    ]
    .iter()
    .filter(|(on, _)| *on)
    .fold(MOD_NOREPEAT, |all, (_, one)| all | *one)
}

fn code(place: &Place) -> u32 {
    unsafe { MapVirtualKeyW(u32::from(place.2), MAPVK_VSC_TO_VK_EX) }
}

/// Windows lets a program register these keys, although it uses them itself.
pub fn is_reserved(keys: &Keys, _: &Place) -> bool {
    let Keys {
        alt,
        shift,
        control,
        ..
    } = *keys;
    match &*keys.key {
        "Tab" | "F4" | "Space" => alt && !control,
        "Enter" => alt,
        "Escape" => alt || control,
        "Delete" => alt && control && !shift,
        _ => false,
    }
}

/// The sign that a key writes without a modifier.
pub fn sign(place: &Place) -> Option<char> {
    const DEAD: u32 = 0x8000_0000;
    let sign = unsafe { MapVirtualKeyW(code(place), MAPVK_VK_TO_CHAR) } & !DEAD;
    char::from_u32(sign).filter(|sign| *sign != '\0')
}

pub fn hold(keys: &Keys, place: &Place, pressed: Box<dyn Fn(f64) + Send>) -> Result<Held, Refusal> {
    let (sender, receiver) = channel();
    let (modifiers, code) = (modifiers(keys), code(place));
    thread::spawn(move || {
        let result = unsafe { RegisterHotKey(None, ID, modifiers, code) };
        let held = result.is_ok();
        let _ = sender.send(match result {
            Ok(()) => Ok(Held {
                thread: unsafe { GetCurrentThreadId() },
            }),
            Err(error) if error.code() == ERROR_HOTKEY_ALREADY_REGISTERED.to_hresult() => {
                Err(Refusal::Taken)
            }
            Err(error) => Err(Refusal::Other(error.code().0)),
        });
        let mut message = MSG::default();
        while held && unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
            if message.message == WM_HOTKEY {
                pressed(f64::from(message.time) / 1000.0);
            }
        }
        if held {
            let _ = unsafe { UnregisterHotKey(None, ID) };
        }
    });
    receiver.recv().unwrap_or(Err(Refusal::Other(0)))
}
