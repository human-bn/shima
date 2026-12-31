use serde_json::{Value, json};
use tauri::{App, AppHandle, Manager, WebviewWindow};

use super::{
    displays_changed, icon_clicked, icon_clicked_right, icon_moved, left, look_changed,
    pressed_elsewhere,
};
use crate::{
    mac::{icon, memory, panel, recording, screens, wishes},
    notes::{self, Setup},
    place::{Area, Display, Layout},
    settings::{Accent, Background, Settings},
};

pub use crate::mac::install::install;
pub use memory::{display_sleeps, seconds_without_input};
pub use wishes::{boot, version};

pub fn build(app: &App, window: &WebviewWindow, accent: Accent) -> tauri::Result<()> {
    let handle = app.handle().clone();
    window.with_webview(move |page| unsafe {
        panel::build(
            page.inner(),
            Box::new(move || {
                let app = handle.clone();
                super::on_main(&handle, move |_| pressed_elsewhere(&app));
            }),
        );
    })?;
    let call = |work: fn(&AppHandle)| {
        let app = app.handle().clone();
        Box::new(move || work(&app)) as Box<dyn Fn()>
    };
    let calls = icon::Calls {
        clicked: call(icon_clicked),
        second: call(icon_clicked_right),
        displays_changed: call(displays_changed),
        moved: call(icon_moved),
        look_changed: call(look_changed),
    };
    icon::build(&app.package_info().name, accent.color(), calls);
    Ok(())
}

pub fn display(_: &AppHandle) -> Option<Display> {
    screens::in_use(crate::mac::Main::new()?)
}

pub fn prepare(_: &AppHandle, layout: &Layout, view: &str) {
    panel::with(|panel| panel.place(layout, view));
}

pub fn look(_: &AppHandle, light: Option<bool>, solid: bool, accent: Accent) {
    #[cfg(feature = "test-entrance")]
    let light = light.or(wishes::trial(0));
    panel::with(|panel| panel.look(light, solid));
    icon::paint(accent.color());
}

pub fn wake(_: &AppHandle) {
    panel::with(panel::Panel::wake);
}

pub fn rest(_: &AppHandle) {
    panel::with(panel::Panel::rest);
}

pub fn swept(_: &AppHandle) {
    panel::with(panel::Panel::swept);
}

/// The memory of the program with its page, in bytes.
pub fn memory(_: &AppHandle) -> Option<u64> {
    let own = i32::try_from(std::process::id()).ok()?;
    let page = panel::with(panel::Panel::processes)?;
    Some(memory::of(own) + page.map(memory::of).iter().sum::<u64>())
}

/// Ends the process of the page. The system tells it like a crash, and then the page starts anew.
pub fn end_page(_: &AppHandle) {
    if let Some([page, _]) = panel::with(panel::Panel::processes) {
        memory::end(page);
    }
}

pub fn show(_: &AppHandle, first: bool) {
    panel::with(|panel| panel.open(first));
    icon::mark(true);
}

/// The icon is colored while the program or the right-click panel is open.
pub fn mark(_: &AppHandle, open: bool) {
    icon::mark(open);
}

pub fn open_tray(_: &AppHandle, place: Area) {
    panel::with(|panel| panel.open_tray(place));
}

pub fn close_tray(_: &AppHandle, then: impl Fn() + 'static) {
    panel::with(|panel| panel.close_tray(then));
}

pub fn take_keyboard(_: &AppHandle) {
    panel::with(panel::Panel::take_keyboard);
}

pub fn leave(app: &AppHandle, run: u64) {
    let app = app.clone();
    panel::with(|panel| panel.close(move || left(&app, run)));
    icon::mark(false);
}

pub fn widen(_: &AppHandle, layout: &Layout, view: &str, moves: bool) {
    panel::with(|panel| panel.widen(layout, view, moves));
}

pub fn change_view(_: &AppHandle, view: &str) {
    panel::with(|panel| panel.change_view(view));
}

pub fn state(_: &AppHandle) -> (bool, bool) {
    panel::with(panel::Panel::state).unwrap_or_default()
}

pub fn copy(text: &str) {
    crate::mac::clipboard::copy(text);
}

pub fn open_link(_: &AppHandle, address: &str) {
    wishes::open(address);
}

/// Where the icon is. macOS has no place for it if too many others stand in the bar.
pub fn icon(_: &AppHandle) -> &'static str {
    if icon::place().is_some() {
        "shown"
    } else {
        "missing"
    }
}

/// macOS always has the glass, but the user can turn off transparency in the system.
pub fn has_glass() -> bool {
    true
}

pub fn is_solid(settings: &Settings) -> bool {
    settings.background == Background::Solid || wishes::is_opaque()
}

pub fn is_still() -> bool {
    wishes::is_still()
}

pub fn login(_: &AppHandle, on: bool) {
    #[cfg(feature = "test-entrance")]
    if std::env::var_os("TEST_LOGIN").is_none() {
        return;
    }
    crate::mac::login::set(on);
}

/// The ways to select work only after the setup of Juno.
pub fn switch_off(app: &AppHandle) {
    let off = setup(app)["step"] != "done";
    panel::with(|panel| panel.switch_off(off));
}

/// The step at which the setup of Juno stands. A permission that is there already skips its step.
pub fn setup(app: &AppHandle) -> Value {
    let step = app.state::<notes::Held>().now().setup;
    let step = if step == Setup::Allow && recording::is_allowed() {
        Setup::Connect
    } else {
        step
    };
    json!({ "steps": ["allow", "restart", "connect"], "step": step })
}

/// Deletes the API keys in the Keychain. Tests have a place of their own there.
pub fn clear_secrets(identifier: &str) {
    crate::mac::secrets::clear(&service(identifier));
}

pub fn service(identifier: &str) -> String {
    if cfg!(feature = "test-entrance") {
        format!("{identifier}.test")
    } else {
        identifier.into()
    }
}

pub fn ask_for_recording(_: &AppHandle) {
    #[cfg(not(feature = "test-entrance"))]
    recording::ask();
}
