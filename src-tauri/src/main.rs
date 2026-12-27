#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(feature = "test-entrance")]
mod entrance;
mod keys;
mod look;
#[cfg(target_os = "macos")]
mod mac;
mod place;
mod shell;
mod single;
#[cfg(windows)]
mod win;
#[cfg(feature = "test-entrance")]
mod work;

fn main() {
    shell::run();
}
