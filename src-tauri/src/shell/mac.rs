use tauri::{App, AppHandle, WebviewWindow};

use super::{displays_changed, icon_clicked, left, theme_changed};
use crate::{
    mac::{icon, panel, screens},
    place::{Display, Layout},
};

pub fn build(app: &App, window: &WebviewWindow) -> tauri::Result<()> {
    window.with_webview(|page| unsafe { panel::build(page.inner()) })?;
    let (clicked, displays, theme) = (
        app.handle().clone(),
        app.handle().clone(),
        app.handle().clone(),
    );
    icon::build(
        &app.package_info().name,
        move || icon_clicked(&clicked),
        move || displays_changed(&displays),
        move || theme_changed(&theme),
    );
    Ok(())
}

pub fn display(_: &AppHandle) -> Option<Display> {
    screens::in_use(crate::mac::Main::new()?)
}

pub fn prepare(_: &AppHandle, layout: &Layout, view: &str) {
    panel::with(|panel| panel.place(layout, view));
}

pub fn wake(_: &AppHandle) {
    panel::with(panel::Panel::wake);
}

pub fn rest(_: &AppHandle) {
    panel::with(panel::Panel::rest);
}

pub fn show(_: &AppHandle, first: bool) {
    panel::with(|panel| panel.open(first));
    icon::mark(true);
}

pub fn take_keyboard(_: &AppHandle) {
    panel::with(panel::Panel::take_keyboard);
}

pub fn leave(app: &AppHandle, run: u64) {
    let app = app.clone();
    panel::with(|panel| panel.close(move || left(&app, run)));
    icon::mark(false);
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
