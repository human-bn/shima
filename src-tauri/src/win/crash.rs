use std::{
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use windows::{
    Win32::System::{
        Diagnostics::Debug::{EXCEPTION_POINTERS, SetUnhandledExceptionFilter},
        LibraryLoader::GetModuleHandleW,
        Recovery::{
            REGISTER_APPLICATION_RESTART_FLAGS, RESTART_NO_HANG, RESTART_NO_PATCH,
            RESTART_NO_REBOOT, RegisterApplicationRestart,
        },
    },
    core::PCWSTR,
};

static FILE: OnceLock<(PathBuf, String)> = OnceLock::new();

unsafe extern "system" fn crashed(info: *const EXCEPTION_POINTERS) -> i32 {
    const SEARCH_ON: i32 = 0;
    if let Some((path, head)) = FILE.get()
        && let Ok(mut file) = OpenOptions::new().append(true).create(true).open(path)
        && let Some(info) = unsafe { info.as_ref() }
        && let Some(record) = unsafe { info.ExceptionRecord.as_ref() }
    {
        let base = unsafe { GetModuleHandleW(PCWSTR::null()) }.map_or(0, |own| own.0 as usize);
        let place = (record.ExceptionAddress as usize).wrapping_sub(base);
        let _ = writeln!(
            file,
            "crash {} signal {:x} {head}\n  {place:x}",
            crate::crash::now(),
            record.ExceptionCode.0
        );
    }
    SEARCH_ON
}

/// Windows starts the program again after a crash, but not if it ran for less than a minute.
pub fn watch(file: &Path, _: u64, version: &str, os: &str) {
    let head = format!("version {version} Windows {os}");
    let _ = FILE.set((file.to_path_buf(), head));
    let flags = REGISTER_APPLICATION_RESTART_FLAGS(
        RESTART_NO_HANG.0 | RESTART_NO_PATCH.0 | RESTART_NO_REBOOT.0,
    );
    unsafe {
        SetUnhandledExceptionFilter(Some(crashed));
        let _ = RegisterApplicationRestart(PCWSTR::null(), flags);
    }
}
