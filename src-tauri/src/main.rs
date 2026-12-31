#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod apps;
mod chats;
mod convert;
mod crash;
mod details;
#[cfg(feature = "test-entrance")]
mod entrance;
mod events;
mod gate;
mod graph;
mod keyring;
mod keys;
mod local;
#[cfg_attr(windows, allow(dead_code))]
mod look;
#[cfg(target_os = "macos")]
mod mac;
mod math;
mod net;
mod notes;
#[cfg_attr(windows, allow(dead_code))]
mod place;
mod provider;
#[cfg_attr(windows, allow(dead_code))]
mod select;
mod settings;
mod shell;
mod single;
mod sixtyfour;
mod store;
#[cfg(target_os = "macos")]
mod texts;
mod updates;
#[cfg(windows)]
mod win;
#[cfg(feature = "test-entrance")]
mod work;

#[cfg(target_os = "macos")]
#[global_allocator]
static MEMORY: mac::memory::Direct = mac::memory::Direct;

fn main() {
    shell::run();
}
