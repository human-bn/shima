#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(feature = "test-entrance")]
mod entrance;
mod keys;
#[cfg(target_os = "macos")]
mod mac;
mod shell;
#[cfg(windows)]
mod win;

fn main() {
    shell::run();
}
