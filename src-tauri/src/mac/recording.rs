#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    #[cfg(not(feature = "test-entrance"))]
    fn CGPreflightScreenCaptureAccess() -> bool;
    #[cfg(not(feature = "test-entrance"))]
    fn CGRequestScreenCaptureAccess() -> bool;
}

pub fn is_allowed() -> bool {
    // The answer of the system depends on the program that starts a test.
    #[cfg(feature = "test-entrance")]
    return std::env::var_os("TEST_ALLOWED").is_some();
    #[cfg(not(feature = "test-entrance"))]
    unsafe {
        CGPreflightScreenCaptureAccess()
    }
}

/// macOS shows its question only once. If none appears, its settings open on the right page.
#[cfg(not(feature = "test-entrance"))]
pub fn ask() {
    use objc2_core_graphics::{CGWindowListCopyWindowInfo, CGWindowListOption};
    use std::{thread, time::Duration};
    const SETTINGS: &str =
        "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture";
    let windows = || {
        CGWindowListCopyWindowInfo(CGWindowListOption::OptionOnScreenOnly, 0)
            .map_or(0, |list| list.len())
    };
    let before = windows();
    if unsafe { CGRequestScreenCaptureAccess() } {
        return;
    }
    thread::spawn(move || {
        for _ in 0..10 {
            thread::sleep(Duration::from_millis(100));
            if windows() > before {
                return;
            }
        }
        super::wishes::open(SETTINGS);
    });
}
