use std::sync::atomic::{AtomicBool, Ordering};

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    #[cfg(not(feature = "test-entrance"))]
    fn CGPreflightScreenCaptureAccess() -> bool;
    #[cfg(not(feature = "test-entrance"))]
    fn CGRequestScreenCaptureAccess() -> bool;
}

/// macOS can take the permission away while the program runs, and tells it only when a picture fails.
static TAKEN_AWAY: AtomicBool = AtomicBool::new(false);

/// The answer of the system depends on the program that starts a test, so a test gives its own.
#[cfg(feature = "test-entrance")]
pub static TRIAL: std::sync::LazyLock<AtomicBool> =
    std::sync::LazyLock::new(|| AtomicBool::new(std::env::var_os("TEST_ALLOWED").is_some()));

pub fn take_away() {
    TAKEN_AWAY.store(true, Ordering::Release);
}

pub fn is_allowed() -> bool {
    !TAKEN_AWAY.load(Ordering::Acquire) && was_given()
}

fn was_given() -> bool {
    #[cfg(feature = "test-entrance")]
    return TRIAL.load(Ordering::Acquire);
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
        super::asks::soon();
        super::asks::on_panel(super::panel::Panel::step_behind);
        super::wishes::open(SETTINGS);
    });
}
