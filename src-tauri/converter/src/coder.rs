//! Lets FFmpeg write the two kinds of pictures that macOS cannot: a WEBP, and a JPG with its full colors.
//! It runs inside of the same sandbox and gets only pixels.

use std::{
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
    thread,
};

pub enum Way {
    /// Quality 90 with the full color of every pixel.
    Jpg,
    Webp,
    /// Without any loss.
    WholeWebp,
}

/// The pixels have four bytes each: red, green, blue, and how much of them is seen.
pub fn write(
    ffmpeg: &Path,
    (width, height): (u32, u32),
    pixels: Vec<u8>,
    has_alpha: bool,
    way: &Way,
) -> Option<Vec<u8>> {
    let size = format!("{width}x{height}");
    let form = if has_alpha { "rgba" } else { "rgb0" };
    let ways: &[&str] = match way {
        Way::Jpg => &[
            "-vf",
            "scale=out_range=full:out_color_matrix=bt601:flags=accurate_rnd+full_chroma_int",
            "-c:v",
            "mjpeg",
            "-pix_fmt",
            "yuvj444p",
            "-q:v",
            "2",
            "-huffman",
            "optimal",
        ],
        Way::Webp if has_alpha => &["-c:v", "libwebp", "-pix_fmt", "yuva420p", "-quality", "85"],
        Way::Webp => &["-c:v", "libwebp", "-pix_fmt", "yuv420p", "-quality", "85"],
        Way::WholeWebp => &[
            "-c:v",
            "libwebp",
            "-pix_fmt",
            "bgra",
            "-lossless",
            "1",
            "-quality",
            "75",
        ],
    };
    let mut child = Command::new(ffmpeg)
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "rawvideo",
            "-pix_fmt",
            form,
            "-s",
            &size,
            "-i",
            "pipe:0",
        ])
        .args(ways)
        .args(["-frames:v", "1", "-f", "rawvideo", "pipe:1"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut to = child.stdin.take()?;
    let writes = thread::spawn(move || to.write_all(&pixels).is_ok());
    let mut all = Vec::new();
    let is_read = child.stdout.take()?.read_to_end(&mut all).is_ok();
    let is_written = writes.join().unwrap_or(false);
    let is_fine = child.wait().is_ok_and(|status| status.success());
    (is_read && is_written && is_fine && !all.is_empty()).then_some(all)
}
