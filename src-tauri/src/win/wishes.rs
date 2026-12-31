use std::{ffi::c_void, fs, path::Path, process::Command, sync::mpsc::channel, thread};

use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        System::{
            LibraryLoader::GetModuleHandleW,
            Registry::{
                HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_SZ, REG_VALUE_TYPE,
                RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
            },
        },
        UI::{
            Shell::ShellExecuteW,
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DispatchMessageW, ENDSESSION_LOGOFF, GetMessageW,
                MSG, RegisterClassW, SPI_GETCLIENTAREAANIMATION, SW_SHOWNORMAL,
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW, WINDOW_EX_STYLE,
                WINDOW_STYLE, WM_ENDSESSION, WNDCLASSW,
            },
        },
    },
    core::{BOOL, HSTRING, PCWSTR, w},
};

fn number(root: HKEY, key: &str, name: &str) -> Option<u32> {
    let (mut value, mut size) = (0u32, size_of::<u32>() as u32);
    let status = unsafe {
        RegGetValueW(
            root,
            &HSTRING::from(key),
            &HSTRING::from(name),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut size),
        )
    };
    status.is_ok().then_some(value)
}

fn text(root: HKEY, key: &str, name: &str) -> Option<String> {
    let mut data = [0u16; 512];
    let mut size = size_of_val(&data) as u32;
    let status = unsafe {
        RegGetValueW(
            root,
            &HSTRING::from(key),
            &HSTRING::from(name),
            RRF_RT_REG_SZ,
            None,
            Some(data.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    let end = (size as usize / 2).saturating_sub(1).min(data.len());
    status
        .is_ok()
        .then(|| String::from_utf16_lossy(&data[..end]))
}

/// A number that Windows raises at every start of the computer.
pub fn boot() -> String {
    const KEY: &str =
        r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters";
    number(HKEY_LOCAL_MACHINE, KEY, "BootId").map_or_else(String::new, |id| id.to_string())
}

/// The version of Windows, such as 10.0.26100.
pub fn version() -> String {
    const KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build = text(HKEY_LOCAL_MACHINE, KEY, "CurrentBuildNumber").unwrap_or_default();
    format!("10.0.{build}")
}

pub fn is_still() -> bool {
    let mut moves = BOOL(1);
    let place: *mut c_void = (&raw mut moves).cast();
    let none = SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0);
    let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(place), none) };
    read.is_ok() && !moves.as_bool()
}

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// Opens the program at every login, or no longer.
pub fn login(name: &str, on: bool) {
    let (key, name) = (HSTRING::from(RUN), HSTRING::from(name));
    let own = std::env::current_exe().unwrap_or_default();
    let value: Vec<u16> = format!("\"{}\"\0", own.display()).encode_utf16().collect();
    let _ = unsafe {
        if on {
            let size = size_of_val(value.as_slice()) as u32;
            let kind: REG_VALUE_TYPE = REG_SZ;
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                &key,
                &name,
                kind.0,
                Some(value.as_ptr().cast()),
                size,
            )
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, &key, &name)
        }
    };
}

pub fn open(address: &str) {
    // A test never opens the browser of the user.
    if cfg!(feature = "test-entrance") {
        return;
    }
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(address),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
}

/// Starts the installer of the new version. It ends this program, installs and starts the new one.
pub fn install(package: &Path) -> bool {
    let installer = package.with_extension("exe");
    fs::copy(package, &installer).is_ok()
        && Command::new(installer)
            .args(["/S", "/R", "/UPDATE"])
            .spawn()
            .is_ok()
}

type Told = std::sync::mpsc::Sender<()>;
static TOLD: std::sync::Mutex<Option<Told>> = std::sync::Mutex::new(None);

unsafe extern "system" fn hear(window: HWND, kind: u32, first: WPARAM, second: LPARAM) -> LRESULT {
    let signs_out = second.0 as u32 & ENDSESSION_LOGOFF != 0;
    if kind == WM_ENDSESSION
        && first.0 != 0
        && !signs_out
        && let Ok(told) = TOLD.lock()
        && let Some(told) = &*told
    {
        let _ = told.send(());
        // Windows may end the program as soon as this returns, so the note has to be written before.
        thread::sleep(std::time::Duration::from_millis(100));
    }
    unsafe { DefWindowProcW(window, kind, first, second) }
}

/// Hears that the computer turns off. With the fast start of Windows, nothing else tells it.
pub fn hear_shutdown(work: impl Fn() + Send + 'static) {
    let (sender, receiver) = channel();
    if let Ok(mut told) = TOLD.lock() {
        *told = Some(sender);
    }
    thread::spawn(move || receiver.iter().for_each(|()| work()));
    thread::spawn(|| unsafe {
        let own = GetModuleHandleW(PCWSTR::null()).unwrap_or_default();
        let class = WNDCLASSW {
            lpfnWndProc: Some(hear),
            hInstance: own.into(),
            lpszClassName: w!("session"),
            ..Default::default()
        };
        RegisterClassW(&class);
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("session"),
            PCWSTR::null(),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(own.into()),
            None,
        );
        if window.is_err() {
            return;
        }
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            DispatchMessageW(&message);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_of_the_computer_has_a_number_mr40() {
        assert!(boot().parse::<u32>().is_ok(), "{}", boot());
        assert!(version().starts_with("10.0."));
    }
}
