#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(feature = "test-entrance")]
mod entrance;
mod keys;
#[cfg_attr(windows, allow(dead_code))]
mod look;
#[cfg(target_os = "macos")]
mod mac;
mod math;
#[cfg_attr(windows, allow(dead_code))]
mod place;
mod shell;
mod single;
mod store;
#[cfg(windows)]
mod win;
#[cfg(feature = "test-entrance")]
mod work;

fn main() {
    shell::run();
}
