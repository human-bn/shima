use std::{sync::Mutex, thread, time::Duration};

use serde_json::{Value, json};
use tauri::{
    App, AppHandle, LogicalPosition, LogicalSize, Manager, Theme, WebviewWindow, WindowEvent,
    image::Image,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

use super::{PROGRAM, icon_clicked, icon_clicked_right, on_main, pressed_elsewhere};
use crate::{
    notes::{self, Setup},
    place::{Area, Display, Edge, Layout},
    select::Mode,
    settings::{Accent, Settings, times},
    win::wishes,
};

pub use wishes::{boot, install, version};

const ICON: &str = "icon";

/// The accent color with which the icon is drawn while the program is open.
static ACCENT: Mutex<Accent> = Mutex::new(Accent::Orange);

pub fn build(app: &App, window: &WebviewWindow, accent: Accent) -> tauri::Result<()> {
    set_accent(accent);
    let handle = app.handle().clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Focused(false) = event {
            on_main(&handle, pressed_elsewhere);
        }
    });
    let handle = app.handle().clone();
    wishes::hear_shutdown(move || {
        handle
            .state::<notes::Held>()
            .change(|notes| notes.turned_off += 1);
    });
    TrayIconBuilder::with_id(ICON)
        .icon(picture(false))
        .tooltip(&app.package_info().name)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|icon, event| {
            if let TrayIconEvent::Click {
                button,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                match button {
                    MouseButton::Left => icon_clicked(icon.app_handle()),
                    MouseButton::Right => icon_clicked_right(icon.app_handle()),
                    MouseButton::Middle => {}
                }
            }
        })
        .build(app)?;
    Ok(())
}

fn set_accent(accent: Accent) {
    if let Ok(mut own) = ACCENT.lock() {
        *own = accent;
    }
}

fn picture(open: bool) -> Image<'static> {
    if !open {
        return tauri::include_image!("icons/tray.png");
    }
    let orange = tauri::include_image!("icons/tray-open.png");
    let accent = ACCENT.lock().map_or(Accent::Orange, |accent| *accent);
    let (width, height) = (orange.width(), orange.height());
    Image::new_owned(painted(orange.rgba(), accent.color()), width, height)
}

/// The picture is white on orange. Each point keeps its share of white and gets another ground.
fn painted(points: &[u8], color: &str) -> Vec<u8> {
    let part = |color: &str, at: usize| u8::from_str_radix(&color[at..at + 2], 16).unwrap_or(0);
    let blue_of_orange = f64::from(part(Accent::Orange.color(), 5));
    let mut own = points.to_vec();
    for point in own.as_chunks_mut::<4>().0 {
        let white = ((f64::from(point[2]) - blue_of_orange) / (255.0 - blue_of_orange)).max(0.0);
        for (place, value) in point.iter_mut().take(3).enumerate() {
            let ground = f64::from(part(color, 1 + 2 * place));
            *value = (ground + (255.0 - ground) * white).round() as u8;
        }
    }
    own
}

fn window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(PROGRAM)
}

pub fn display(app: &AppHandle) -> Option<Display> {
    let pointer = app.cursor_position().ok()?;
    let screen = app
        .monitor_from_point(pointer.x, pointer.y)
        .ok()
        .flatten()
        .or(app.primary_monitor().ok().flatten())?;
    let scale = screen.scale_factor();
    let (origin, size, free) = (screen.position(), screen.size(), screen.work_area());
    let plain = |x: i32, y: i32, width: u32, height: u32| {
        Area::new(
            f64::from(x) / scale,
            f64::from(y) / scale,
            f64::from(width) / scale,
            f64::from(height) / scale,
        )
    };
    let area = plain(origin.x, origin.y, size.width, size.height);
    let free = plain(
        free.position.x,
        free.position.y,
        free.size.width,
        free.size.height,
    );
    let (bar, bar_size) = [
        (Edge::Bottom, area.bottom() - free.bottom()),
        (Edge::Top, free.y - area.y),
        (Edge::Left, free.x - area.x),
        (Edge::Right, area.right() - free.right()),
    ]
    .into_iter()
    .find(|(_, size)| *size > 0.0)
    .unwrap_or((Edge::Bottom, 0.0));
    let icon = app
        .tray_by_id(ICON)
        .and_then(|icon| icon.rect().ok().flatten())
        .map(|rect| {
            let place = rect.position.to_logical::<f64>(scale);
            let size = rect.size.to_logical::<f64>(scale);
            (place.x + size.width / 2.0, place.y + size.height / 2.0)
        })
        .filter(|(x, y)| (area.x..area.right()).contains(x) && (area.y..area.bottom()).contains(y));
    Some(Display {
        area,
        bar,
        bar_size,
        icon,
    })
}

pub fn prepare(app: &AppHandle, layout: &Layout, _: &str) {
    if let Some(window) = window(app) {
        let canvas = layout.canvas;
        let _ = window.set_position(LogicalPosition::new(canvas.x, canvas.y));
        let _ = window.set_size(LogicalSize::new(canvas.width, canvas.height));
    }
}

/// The page draws only while its window is there. Nothing of it can be seen yet.
pub fn wake(app: &AppHandle) {
    if let Some(window) = window(app) {
        let _ = window.show();
    }
}

pub fn look(app: &AppHandle, light: Option<bool>, _: bool, accent: Accent) {
    set_accent(accent);
    if let Some(window) = window(app) {
        let theme = light.map(|light| if light { Theme::Light } else { Theme::Dark });
        let _ = window.set_theme(theme);
    }
    let open = app.state::<super::Program>().is_open();
    mark(app, open);
}

pub fn open_tray(app: &AppHandle, _: Area) {
    take_keyboard(app);
}

/// The page fades the panel out by itself.
pub fn close_tray(app: &AppHandle, then: impl Fn() + Send + 'static) {
    let handle = app.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(times().small.into()));
        on_main(&handle, move |_| then());
    });
}

pub fn rest(app: &AppHandle) {
    if let Some(window) = window(app) {
        let _ = window.hide();
    }
}

/// Windows gets its own limit later. Until then, its page never starts anew.
pub fn memory(_: &AppHandle) -> Option<u64> {
    None
}

pub fn end_page(_: &AppHandle) {}

pub fn display_sleeps() -> bool {
    false
}

pub fn seconds_without_input() -> f64 {
    0.0
}

/// Selecting is built for macOS first. Until Windows has its own layer, no mode can be turned on there.
pub fn set_mode(_: &AppHandle, _: Option<Mode>) {}

pub fn renew_layer(_: &AppHandle) {}

pub fn set_goes(_: &AppHandle, _: bool) {}

pub fn vanish(_: &AppHandle, _: bool) {}

pub fn may_record() -> bool {
    false
}

pub fn forget_permission(_: &AppHandle) {}

pub fn recording(_: &AppHandle) -> &'static str {
    "allowed"
}

/// Windows goes on with the clean-up of a hidden page.
pub fn swept(_: &AppHandle) {}

pub fn show(app: &AppHandle, _: bool) {
    if let Some(window) = window(app) {
        let _ = window.show();
        let _ = window.set_focus();
    }
    mark(app, true);
}

pub fn take_keyboard(app: &AppHandle) {
    if let Some(window) = window(app) {
        let _ = window.set_focus();
    }
}

pub fn leave(app: &AppHandle, _: u64) {
    mark(app, false);
}

pub fn mark(app: &AppHandle, open: bool) {
    if let Some(icon) = app.tray_by_id(ICON) {
        let _ = icon.set_icon(Some(picture(open)));
    }
}

pub fn widen(app: &AppHandle, layout: &Layout, view: &str, _: bool) {
    prepare(app, layout, view);
}

pub fn change_view(_: &AppHandle, _: &str) {}

/// Every click on the window of Windows belongs to the page.
pub fn set_floating(_: Option<Area>) {}

pub fn state(app: &AppHandle) -> (bool, bool) {
    window(app)
        .map(|window| {
            (
                window.is_visible().unwrap_or(false),
                window.is_focused().unwrap_or(false),
            )
        })
        .unwrap_or_default()
}

/// The page itself writes to the clipboard on Windows.
pub fn copy(_: &str) {}

pub fn open_link(_: &AppHandle, address: &str) {
    // A test must not open the browser of the user.
    #[cfg(feature = "test-entrance")]
    if super::notes_link(address) {
        return;
    }
    wishes::open(address);
}

/// Windows hides new icons behind the arrow in its bar, until the user takes them out.
pub fn icon(app: &AppHandle) -> &'static str {
    let place = app
        .tray_by_id(ICON)
        .and_then(|icon| icon.rect().ok().flatten());
    if place.is_some() { "shown" } else { "hidden" }
}

/// The glass of Windows 11 still needs its own drawing layer. Until then, every part is solid.
pub fn has_glass() -> bool {
    false
}

pub fn is_solid(_: &Settings) -> bool {
    true
}

pub fn is_still() -> bool {
    wishes::is_still()
}

pub fn login(app: &AppHandle, on: bool) {
    if cfg!(feature = "test-entrance") && std::env::var_os("TEST_LOGIN").is_none() {
        return;
    }
    wishes::login(&app.package_info().name, on);
}

/// Until round 10 connects a model, only tests show the steps of the setup, as on macOS.
pub fn setup(app: &AppHandle) -> Value {
    if !cfg!(feature = "test-entrance") || std::env::var_os("TEST_CHAT").is_some() {
        return json!({ "steps": [], "step": "done" });
    }
    let step = app.state::<notes::Held>().now().setup;
    let step = if matches!(step, Setup::Allow | Setup::Restart) {
        Setup::Connect
    } else {
        step
    };
    json!({ "steps": ["connect"], "step": step })
}

pub fn switch_off(_: &AppHandle) {}

pub fn ask_for_recording(_: &AppHandle) {}

/// Round 9 stores the API keys. Windows encrypts them in the folder of the program, which is
/// deleted as a whole.
/// The encrypted keys lie in the folder of the program and leave with it.
pub fn clear_secrets(_: &str) {}

pub fn service(_: &str) -> String {
    String::new()
}
