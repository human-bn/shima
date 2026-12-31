//! Converts one single file. The file is already open when this program starts, and the results go back
//! through a pipe, so the program needs no access to any folder. It runs in a sandbox without internet.
//!
//! converter <from> <to> <FFmpeg> <PDFium>, the file as number 3, and a password as the first line.

#[cfg(target_os = "macos")]
mod coder;
#[cfg(target_os = "macos")]
mod drawing;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
mod pdfium;
#[cfg(target_os = "macos")]
mod run;

#[cfg(target_os = "macos")]
fn main() {
    run::main();
}

/// Windows has no converter yet.
#[cfg(not(target_os = "macos"))]
fn main() {}
