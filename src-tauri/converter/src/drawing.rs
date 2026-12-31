//! Draws an SVG. Nothing outside of the file is ever opened, neither from the disk nor from the internet.

use std::sync::Arc;

use converter::message::Failed;
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg::{ImageHrefResolver, Options, Tree},
};

/// The longer side of the picture of a drawing has at least so many pixels.
const LEAST: f32 = 2048.0;
const MOST: f32 = 10_000.0;

fn read(file: &[u8]) -> Result<Tree, Failed> {
    let mut options = Options {
        image_href_resolver: ImageHrefResolver {
            resolve_string: Box::new(|_, _| None),
            ..ImageHrefResolver::default()
        },
        ..Options::default()
    };
    // Finding all fonts takes a while, and most drawings have no text.
    if file
        .windows(5)
        .any(|part| part == b"<text" || part == b":text")
    {
        Arc::make_mut(&mut options.fontdb).load_system_fonts();
    }
    Tree::from_data(file, &options).map_err(|_| Failed::Damaged)
}

/// The width, the height, and four bytes for each pixel.
pub fn draw(file: &[u8]) -> Result<(u32, u32, Vec<u8>), Failed> {
    let tree = read(file)?;
    let size = tree.size();
    let longest = size.width().max(size.height());
    let scale = (LEAST / longest).max(1.0).min(MOST / longest);
    let side = |length: f32| (length * scale).round().max(1.0) as u32;
    let mut picture =
        Pixmap::new(side(size.width()), side(size.height())).ok_or(Failed::Unsupported)?;
    resvg::render(
        &tree,
        Transform::from_scale(scale, scale),
        &mut picture.as_mut(),
    );
    let (width, height) = (picture.width(), picture.height());
    let pixels = picture.pixels().iter().flat_map(|pixel| {
        let own = pixel.demultiply();
        [own.red(), own.green(), own.blue(), own.alpha()]
    });
    Ok((width, height, pixels.collect()))
}

pub fn pdf(file: &[u8]) -> Result<Vec<u8>, Failed> {
    let mut options = svg2pdf::usvg::Options {
        image_href_resolver: ImageHrefResolver {
            resolve_string: Box::new(|_, _| None),
            ..ImageHrefResolver::default()
        },
        ..svg2pdf::usvg::Options::default()
    };
    options.fontdb_mut().load_system_fonts();
    let tree = svg2pdf::usvg::Tree::from_data(file, &options).map_err(|_| Failed::Damaged)?;
    svg2pdf::to_pdf(
        &tree,
        svg2pdf::ConversionOptions::default(),
        svg2pdf::PageOptions::default(),
    )
    .map_err(|_| Failed::Unsupported)
}
