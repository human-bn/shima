//! Converts one single file. The file is already open when this program starts, and the results go back
//! through a pipe, so the program needs no access to any folder. It runs in a sandbox without internet.
//!
//! converter <from> <to> <FFmpeg> <PDFium>, the file as number 3, and a password as the first line.

use std::{
    fs::File,
    io::{self, BufWriter, Read, Write},
    os::fd::FromRawFd,
    path::PathBuf,
    process::exit,
};

use converter::{
    containers::{clean_jpg, full_webp, is_whole, jpg_facts, jpg_profile},
    kinds::Kind,
    message::{Failed, Message, write},
    pdf,
};

mod coder;
mod drawing;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
mod pdfium;

use coder::Way;
use mac::{Picture, Plain};

/// How fine the pages of a PDF are drawn.
const DOTS: f32 = 200.0;
const QUALITY: f64 = 0.9;
/// The best setting of macOS.
const BEST: f64 = 1.0;

struct Parts {
    ffmpeg: PathBuf,
    pdfium: PathBuf,
}

type Tell<'a> = &'a mut dyn FnMut(Message);

fn main() {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let [from, to, ffmpeg, pdfium] = &all[..] else {
        exit(2);
    };
    let Some(from) = Kind::of(from) else {
        exit(2);
    };
    let mut password = String::new();
    let _ = io::stdin().take(4096).read_to_string(&mut password);
    let file = unsafe { File::from_raw_fd(3) };
    let mut out = BufWriter::new(io::stdout().lock());
    let mut tell = |message| {
        // Nobody listens any more, so there is nothing left to do.
        if write(&mut out, &message).is_err() {
            exit(1);
        }
    };
    let parts = Parts {
        ffmpeg: ffmpeg.into(),
        pdfium: pdfium.into(),
    };
    let result = match (from, Kind::of(to)) {
        (Kind::Pdf, to) => document(file, password.trim_end_matches('\n'), to, &parts, &mut tell),
        (_, None) => Err(Failed::Unsupported),
        (Kind::Svg, Some(to)) => whole(file)
            .and_then(|file| svg(&file, to, &parts))
            .map(|one| tell(Message::Result(one))),
        (from, Some(to)) => whole(file)
            .and_then(|file| picture(&file, from, to, &parts))
            .map(|one| tell(Message::Result(one))),
    };
    if let Err(failed) = result {
        tell(Message::Failed(failed));
    }
    let _ = out.flush();
}

fn whole(mut file: File) -> Result<Vec<u8>, Failed> {
    let mut all = Vec::new();
    file.read_to_end(&mut all).map_err(|_| Failed::Damaged)?;
    Ok(all)
}

/// Without a kind for the results, only the pages are counted.
fn document(
    file: File,
    password: &str,
    to: Option<Kind>,
    parts: &Parts,
    tell: Tell,
) -> Result<(), Failed> {
    let document = pdfium::Document::open(&parts.pdfium, file, password)?;
    let count = document.count();
    if count == 0 {
        return Err(Failed::Damaged);
    }
    if to == Some(Kind::Txt) {
        let pages: Result<Vec<_>, _> = (0..count).map(|number| document.text(number)).collect();
        tell(Message::Result(
            pages?.join("\n\n").replace("\r\n", "\n").into_bytes(),
        ));
        return Ok(());
    }
    tell(Message::Count(count));
    let Some(to) = to else {
        return Ok(());
    };
    if !matches!(to, Kind::Png | Kind::Jpg) {
        return Err(Failed::Unsupported);
    }
    for number in 0..count {
        let page = document.draw(number, DOTS)?;
        let plain = Plain {
            width: page.width,
            height: page.height,
            pixels: page.pixels,
            has_alpha: false,
            profile: None,
        };
        let one = if to == Kind::Jpg {
            drawn_jpg(plain, parts)?
        } else {
            let picture = mac::of_plain(&plain).ok_or(Failed::Unsupported)?;
            mac::write(&picture, "public.png", None, Some(DOTS.into()))
                .ok_or(Failed::Unsupported)?
        };
        tell(Message::Result(one));
    }
    Ok(())
}

/// A JPG whose thin lines keep their colors.
fn drawn_jpg(plain: Plain, parts: &Parts) -> Result<Vec<u8>, Failed> {
    let size = (plain.width, plain.height);
    let jpg = coder::write(&parts.ffmpeg, size, plain.pixels, false, &Way::Jpg);
    jpg.and_then(|jpg| clean_jpg(&jpg, plain.profile.as_deref(), None))
        .ok_or(Failed::Unsupported)
}

fn webp(plain: Plain, way: &Way, exif: Option<&[u8]>, parts: &Parts) -> Result<Vec<u8>, Failed> {
    let size = (plain.width, plain.height);
    // The form of WEBP has no larger pictures.
    if size.0.max(size.1) > 16_383 {
        return Err(Failed::Unsupported);
    }
    let webp = coder::write(&parts.ffmpeg, size, plain.pixels, plain.has_alpha, way);
    webp.and_then(|webp| full_webp(&webp, size, plain.has_alpha, plain.profile.as_deref(), exif))
        .ok_or(Failed::Unsupported)
}

fn svg(file: &[u8], to: Kind, parts: &Parts) -> Result<Vec<u8>, Failed> {
    if to == Kind::Pdf {
        return drawing::pdf(file);
    }
    if !matches!(to, Kind::Png | Kind::Jpg | Kind::Webp) {
        return Err(Failed::Unsupported);
    }
    let (width, height, pixels) = drawing::draw(file)?;
    let plain = Plain {
        width,
        height,
        pixels,
        has_alpha: true,
        profile: None,
    };
    if to == Kind::Webp {
        return webp(plain, &Way::Webp, None, parts);
    }
    let picture = mac::of_plain(&plain).ok_or(Failed::Unsupported)?;
    if to == Kind::Jpg {
        return drawn_jpg(picture.plain(true).ok_or(Failed::Unsupported)?, parts);
    }
    mac::write(&picture, "public.png", None, None).ok_or(Failed::Unsupported)
}

fn picture(file: &[u8], from: Kind, to: Kind, parts: &Parts) -> Result<Vec<u8>, Failed> {
    if !is_whole(from, file) {
        return Err(Failed::Damaged);
    }
    let picture = mac::read(file)?;
    let plain = |white| picture.plain(white).ok_or(Failed::Unsupported);
    let written =
        |kind, quality| mac::write(&picture, kind, quality, None).ok_or(Failed::Unsupported);
    match to {
        Kind::Png => written("public.png", None),
        Kind::Tiff => written("public.tiff", None),
        Kind::Heic => written("public.heic", Some(BEST)),
        Kind::Jpg if from.is_drawn() => drawn_jpg(plain(true)?, parts),
        Kind::Jpg => written("public.jpeg", Some(QUALITY)),
        Kind::Webp => {
            let is_whole = matches!(from, Kind::Png | Kind::Gif);
            let way = if is_whole { Way::WholeWebp } else { Way::Webp };
            webp(
                plain(false)?,
                &way,
                picture.details.exif().as_deref(),
                parts,
            )
        }
        Kind::Pdf => page(file, from, &picture),
        _ => Err(Failed::Unsupported),
    }
}

/// One page with this picture. A JPG keeps its quality, and only a HEIC becomes a new one.
fn page(file: &[u8], from: Kind, picture: &Picture) -> Result<Vec<u8>, Failed> {
    let jpg = match from {
        Kind::Jpg => clean_jpg(file, None, None).map(|jpg| (jpg, picture.turn)),
        Kind::Heic => {
            let jpg = mac::write(picture, "public.jpeg", Some(QUALITY), None);
            jpg.and_then(|jpg| clean_jpg(&jpg, None, None))
                .map(|jpg| (jpg, 1))
        }
        _ => None,
    };
    if let Some((jpg, turn)) = jpg {
        let (width, height, channels, inverted) = jpg_facts(&jpg).ok_or(Failed::Damaged)?;
        let profile = jpg_profile(&jpg);
        return Ok(pdf::write(&pdf::Picture {
            width,
            height,
            channels,
            profile: profile.as_deref(),
            pixels: pdf::Pixels::Jpg {
                file: &jpg,
                inverted,
            },
            turn,
        }));
    }
    let plain = picture.plain(false).ok_or(Failed::Unsupported)?;
    let (pixels, _) = plain.pixels.as_chunks::<4>();
    let colors: Vec<u8> = pixels
        .iter()
        .flat_map(|[red, green, blue, _]| [*red, *green, *blue])
        .collect();
    let alpha: Option<Vec<u8>> = plain
        .has_alpha
        .then(|| pixels.iter().map(|pixel| pixel[3]).collect());
    Ok(pdf::write(&pdf::Picture {
        width: plain.width,
        height: plain.height,
        channels: 3,
        profile: plain.profile.as_deref(),
        pixels: pdf::Pixels::Plain {
            colors: &colors,
            alpha: alpha.as_deref(),
        },
        turn: 1,
    }))
}
