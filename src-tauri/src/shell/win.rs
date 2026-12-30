use tauri::{
    App, AppHandle, LogicalPosition, LogicalSize, Manager, WebviewWindow,
    image::Image,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

use super::{PROGRAM, icon_clicked};
use crate::place::{Area, Display, Edge, Layout};

const ICON: &str = "icon";

pub fn build(app: &App, _: &WebviewWindow) -> tauri::Result<()> {
    TrayIconBuilder::with_id(ICON)
        .icon(picture(false))
        .tooltip(&app.package_info().name)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|icon, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                icon_clicked(icon.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

fn picture(open: bool) -> Image<'static> {
    if open {
        tauri::include_image!("icons/tray-open.png")
    } else {
        tauri::include_image!("icons/tray.png")
    }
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

pub fn wake(_: &AppHandle) {}

pub fn rest(app: &AppHandle) {
    if let Some(window) = window(app) {
        let _ = window.hide();
    }
}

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

fn mark(app: &AppHandle, open: bool) {
    if let Some(icon) = app.tray_by_id(ICON) {
        let _ = icon.set_icon(Some(picture(open)));
    }
}

pub fn change_view(_: &AppHandle, _: &str) {}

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
