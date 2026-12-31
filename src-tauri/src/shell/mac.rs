use serde_json::{Value, json};
use tauri::{App, AppHandle, Manager, WebviewWindow};

use super::{
    chooser, displays_changed, displays_woke, icon_clicked, icon_clicked_right, icon_moved, left,
    look_changed, pressed_elsewhere,
};
use crate::{
    look::LOOK,
    mac::{
        capture::{self, Refusal},
        icon,
        layer::{self, Choice, Event, Look},
        memory, panel, recording, screens, wishes,
    },
    notes::{self, Setup},
    place::{Area, Display, Layout},
    select::{LONGEST, Mode, Pixels, fitted},
    settings::{Accent, Background, Settings},
    texts::TEXTS,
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
        displays_woke: call(displays_woke),
        moved: call(icon_moved),
        look_changed: call(look_changed),
    };
    icon::build(&app.package_info().name, accent.color(), calls);
    let handle = app.handle().clone();
    layer::build(Box::new(move |event| heard(&handle, event)));
    Ok(())
}

/// What the user does on the selection layer.
fn heard(app: &AppHandle, event: Event) {
    match event {
        Event::Pressed => chooser::pressed(app),
        Event::Draws => chooser::draws(app, true),
        Event::Back | Event::Waits => chooser::draws(app, false),
        Event::Off => chooser::turned_off(app),
        Event::Chosen(choice) => {
            // The program comes back while the picture is taken, because it is never in it.
            let middle = |from: f64, length: f64| from + length / 2.0;
            let title = if choice.mode == Mode::Screen {
                let number = choice.display.to_string();
                Some(TEXTS.select.display_name.replace("{number}", &number))
            } else {
                capture::title_at(
                    middle(choice.area.x, choice.area.width),
                    middle(choice.area.y, choice.area.height),
                )
            };
            let handle = app.clone();
            let own = choice.clone();
            capture::take(choice.screen, choice.area, move |picture| match picture {
                Ok(pixels) => {
                    let size = (own.area.width, own.area.height);
                    let ready = finished(pixels, &own);
                    chooser::arrived(&handle, own.mode, title.clone(), size, ready);
                }
                Err(refusal) => chooser::failed(&handle, refusal == Refusal::Permission),
            });
            chooser::chosen_area(app);
        }
    }
}

/// Removes everything outside of a free line, and makes the picture as small as every provider wants it.
fn finished(mut pixels: Pixels, choice: &Choice) -> Pixels {
    if choice.mode == Mode::Freeform {
        let scale = f64::from(pixels.width) / choice.area.width;
        let line: Vec<_> = choice
            .line
            .iter()
            .map(|(x, y)| ((x - choice.area.x) * scale, (y - choice.area.y) * scale))
            .collect();
        pixels.keep_inside(&line);
    }
    let (width, height) = fitted(pixels.width, pixels.height, LONGEST);
    pixels.scaled(width, height)
}

pub fn set_mode(_: &AppHandle, mode: Option<Mode>) {
    layer::with(|layer| layer.set_mode(mode));
}

pub fn renew_layer(_: &AppHandle) {
    layer::with(layer::Layer::displays_changed);
}

pub fn set_goes(_: &AppHandle, goes: bool) {
    layer::with(|layer| layer.set_goes(goes));
}

pub fn vanish(_: &AppHandle, gone: bool) {
    panel::with(|panel| panel.vanish(gone));
}

pub fn may_record() -> bool {
    recording::is_allowed()
}

pub fn forget_permission(_: &AppHandle) {
    recording::take_away();
}

/// Whether pictures are allowed now, after a restart, or not yet.
pub fn recording(app: &AppHandle) -> &'static str {
    let asked = app.state::<notes::Held>().now().setup == Setup::Restart;
    match (recording::is_allowed(), asked) {
        (true, _) => "allowed",
        (_, true) => "restart",
        _ => "missing",
    }
}

pub fn display(_: &AppHandle) -> Option<Display> {
    screens::in_use(crate::mac::Main::new()?)
}

pub fn prepare(_: &AppHandle, layout: &Layout, view: &str) {
    panel::with(|panel| panel.place(layout, view));
}

pub fn look(app: &AppHandle, light: Option<bool>, solid: bool, accent: Accent) {
    let font = super::chosen(app).font;
    #[cfg(feature = "test-entrance")]
    let light = light.or(wishes::trial(0));
    let light = panel::with(|panel| panel.look(light, solid));
    icon::paint(accent.color());
    let [red, green, blue] = LOOK.accent(accent.color());
    layer::with(|layer| {
        layer.look(Look {
            light: light.unwrap_or_default(),
            solid,
            accent: [red, green, blue, 1.0],
            font,
        });
    });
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

pub fn set_floating(menu: Option<Area>) {
    panel::with(|panel| panel.set_floating(menu));
}

pub fn state(_: &AppHandle) -> (bool, bool) {
    panel::with(panel::Panel::state).unwrap_or_default()
}

pub fn copy(text: &str) {
    crate::mac::clipboard::copy(text);
}

pub fn open_link(_: &AppHandle, address: &str) {
    panel::with(panel::Panel::step_behind);
    // A test must not open the browser of the user.
    #[cfg(feature = "test-entrance")]
    if super::notes_link(address) {
        return;
    }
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
/// Until round 10 connects a model, only tests show the steps of the setup. Everyone else can use the
/// chat.
pub fn setup(app: &AppHandle) -> Value {
    if !cfg!(feature = "test-entrance") || std::env::var_os("TEST_CHAT").is_some() {
        return json!({ "steps": [], "step": "done" });
    }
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
