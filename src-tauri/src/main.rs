#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(feature = "test-entrance")]
mod entrance;
mod shell;

fn main() {
    shell::run();
}
