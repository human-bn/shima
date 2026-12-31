use std::ffi::{c_char, c_int, c_void};

use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSProcessInfo, NSString, NSURL};

pub use super::motion::is_still;

unsafe extern "C" {
    fn sysctlbyname(
        name: *const c_char,
        old: *mut c_void,
        length: *mut usize,
        new: *mut c_void,
        size: usize,
    ) -> c_int;
}

/// What a test says in place of the system: the light theme, less motion and no transparency.
#[cfg(feature = "test-entrance")]
pub static TRIAL: std::sync::Mutex<[Option<bool>; 3]> = std::sync::Mutex::new([None; 3]);

#[cfg(feature = "test-entrance")]
pub fn trial(place: usize) -> Option<bool> {
    TRIAL.lock().ok().and_then(|all| all[place])
}

/// Whether the user has turned off transparency in the system.
pub fn is_opaque() -> bool {
    #[cfg(feature = "test-entrance")]
    if let Some(opaque) = trial(2) {
        return opaque;
    }
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceTransparency()
}

/// A name that macOS gives to every start of the computer. Sleep and a changed clock keep it.
pub fn boot() -> String {
    let mut name = [0u8; 64];
    let mut length = name.len();
    let status = unsafe {
        sysctlbyname(
            c"kern.bootsessionuuid".as_ptr(),
            name.as_mut_ptr().cast(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    let end = length.saturating_sub(1).min(name.len());
    if status == 0 {
        String::from_utf8_lossy(&name[..end]).into_owned()
    } else {
        String::new()
    }
}

/// The version of macOS, such as 26.5.2.
pub fn version() -> String {
    let version = NSProcessInfo::processInfo().operatingSystemVersion();
    format!(
        "{}.{}.{}",
        version.majorVersion, version.minorVersion, version.patchVersion
    )
}

pub fn open(address: &str) {
    // A test never opens the browser of the user.
    if cfg!(feature = "test-entrance") {
        return;
    }
    if let Some(address) = NSURL::URLWithString(&NSString::from_str(address)) {
        NSWorkspace::sharedWorkspace().openURL(&address);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_of_the_computer_has_a_name_mr40() {
        assert_eq!(boot().len(), 36, "{}", boot());
        assert_eq!(boot(), boot());
    }
}
