//! Reads and writes pictures with the parts of macOS, which knows every kind of a photo and is repaired by
//! Apple.

use std::{ffi::c_void, ptr};

use converter::{details::Details, message::Failed};
use objc2_core_foundation::{
    CFArray, CFData, CFDictionary, CFMutableData, CFMutableDictionary, CFNumber, CFRetained,
    CFString, CFType, CGAffineTransform, CGPoint, CGRect, CGSize,
};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGBitmapContextCreateImage, CGBitmapInfo, CGColorRenderingIntent,
    CGColorSpace, CGColorSpaceModel, CGContext, CGDataProvider, CGImage, CGImageAlphaInfo,
    CGImageByteOrderInfo, kCGColorSpaceSRGB,
};
use objc2_image_io::{
    CGImageDestination, CGImageSource, CGImageSourceStatus,
    kCGImageDestinationLossyCompressionQuality, kCGImagePropertyDPIHeight,
    kCGImagePropertyDPIWidth, kCGImagePropertyExifDateTimeDigitized,
    kCGImagePropertyExifDateTimeOriginal, kCGImagePropertyExifDictionary,
    kCGImagePropertyExifExposureBiasValue, kCGImagePropertyExifExposureTime,
    kCGImagePropertyExifFNumber, kCGImagePropertyExifFocalLenIn35mmFilm,
    kCGImagePropertyExifFocalLength, kCGImagePropertyExifISOSpeedRatings,
    kCGImagePropertyExifOffsetTimeOriginal, kCGImagePropertyOrientation,
    kCGImagePropertyTIFFCompression, kCGImagePropertyTIFFDateTime, kCGImagePropertyTIFFDictionary,
    kCGImagePropertyTIFFMake, kCGImagePropertyTIFFModel,
};

type Facts = CFDictionary<CFString, CFType>;

pub struct Picture {
    image: CFRetained<CGImage>,
    pub details: Details,
    /// The number of the camera that tells how the picture has to be turned.
    pub turn: u8,
}

/// The pixels as every other program understands them: four channels with eight bits each.
pub struct Plain {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub has_alpha: bool,
    pub profile: Option<Vec<u8>>,
}

fn text(facts: &Facts, key: &CFString) -> Option<String> {
    Some(facts.get(key)?.downcast_ref::<CFString>()?.to_string()).filter(|text| !text.is_empty())
}

fn number(facts: &Facts, key: &CFString) -> Option<f64> {
    facts.get(key)?.downcast_ref::<CFNumber>()?.as_f64()
}

fn inner(facts: &Facts, key: &CFString) -> Option<CFRetained<Facts>> {
    let inner = facts.get(key)?.downcast::<CFDictionary>().ok()?;
    Some(unsafe { CFRetained::cast_unchecked(inner) })
}

/// A number of a camera as a share, such as 0.004 as 1/250.
fn share(value: f64) -> Option<(u32, u32)> {
    if !(value.is_finite() && value > 0.0 && value < 1e6) {
        return None;
    }
    Some(if value < 0.5 {
        (1, (1.0 / value).round().min(4e9) as u32)
    } else {
        ((value * 100.0).round() as u32, 100)
    })
}

fn details(facts: &Facts) -> Details {
    let (exif, tiff) = unsafe {
        (
            inner(facts, kCGImagePropertyExifDictionary),
            inner(facts, kCGImagePropertyTIFFDictionary),
        )
    };
    let words =
        |from: &Option<CFRetained<Facts>>, key| from.as_ref().and_then(|own| text(own, key));
    let value = |key| exif.as_ref().and_then(|own| number(own, key));
    let small = |value: f64| (0.0..65_536.0).contains(&value).then_some(value as u16);
    unsafe {
        Details {
            taken: words(&exif, kCGImagePropertyExifDateTimeOriginal)
                .or_else(|| words(&tiff, kCGImagePropertyTIFFDateTime)),
            offset: words(&exif, kCGImagePropertyExifOffsetTimeOriginal),
            maker: words(&tiff, kCGImagePropertyTIFFMake),
            model: words(&tiff, kCGImagePropertyTIFFModel),
            exposure: value(kCGImagePropertyExifExposureTime).and_then(share),
            aperture: value(kCGImagePropertyExifFNumber).and_then(share),
            speed: exif.as_ref().and_then(|own| {
                let all = own.get(kCGImagePropertyExifISOSpeedRatings)?;
                let all = all.downcast::<CFArray>().ok()?;
                let all: CFRetained<CFArray<CFType>> = CFRetained::cast_unchecked(all);
                small(all.get(0)?.downcast_ref::<CFNumber>()?.as_f64()?)
            }),
            length: value(kCGImagePropertyExifFocalLength).and_then(share),
            length_35: value(kCGImagePropertyExifFocalLenIn35mmFilm).and_then(small),
            bias: value(kCGImagePropertyExifExposureBiasValue)
                .filter(|bias| bias.abs() < 100.0 && *bias != 0.0)
                .map(|bias| ((bias * 100.0).round() as i32, 100)),
        }
    }
}

/// Reads the first picture of a file. A picture that is not whole counts as damaged.
pub fn read(file: &[u8]) -> Result<Picture, Failed> {
    let data = CFData::from_bytes(file);
    unsafe {
        let source = CGImageSource::with_data(&data, None).ok_or(Failed::Damaged)?;
        let count = source.count();
        if count == 0 {
            return Err(match source.status() {
                CGImageSourceStatus::StatusUnknownType => Failed::Unsupported,
                _ => Failed::Damaged,
            });
        }
        let first = source.primary_image_index().min(count - 1);
        if source.status_at_index(first) != CGImageSourceStatus::StatusComplete {
            return Err(Failed::Damaged);
        }
        let image = source.image_at_index(first, None).ok_or(Failed::Damaged)?;
        let facts: Option<CFRetained<Facts>> = source
            .properties_at_index(first, None)
            .map(|facts| CFRetained::cast_unchecked(facts));
        let turn = facts
            .as_ref()
            .and_then(|facts| number(facts, kCGImagePropertyOrientation))
            .map_or(1, |turn| turn as u8);
        Ok(Picture {
            image,
            details: facts.map(|facts| details(&facts)).unwrap_or_default(),
            turn: if (1..=8).contains(&turn) { turn } else { 1 },
        })
    }
}

fn has_alpha(image: &CGImage) -> bool {
    !matches!(
        CGImage::alpha_info(Some(image)),
        CGImageAlphaInfo::None | CGImageAlphaInfo::NoneSkipFirst | CGImageAlphaInfo::NoneSkipLast
    )
}

/// The colors in which the picture is drawn anew: its own ones, if macOS can draw in them.
fn space(image: &CGImage) -> Option<CFRetained<CGColorSpace>> {
    let own = CGImage::color_space(Some(image)).filter(|space| {
        CGColorSpace::supports_output(space)
            && CGColorSpace::model(Some(space)) == CGColorSpaceModel::RGB
    });
    own.or_else(|| CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB })))
}

/// Draws a picture upright on an empty or white ground. Returns the ground with its pixels.
fn draw(
    image: &CGImage,
    turn: u8,
    bits: usize,
    white: bool,
    pixels: *mut c_void,
    alpha: CGImageAlphaInfo,
) -> Option<CFRetained<CGContext>> {
    let (width, height) = (CGImage::width(Some(image)), CGImage::height(Some(image)));
    let (wide, high) = if turn >= 5 {
        (height, width)
    } else {
        (width, height)
    };
    let space = space(image)?;
    let order = if bits == 16 {
        CGImageByteOrderInfo::Order16Little.0
    } else {
        CGImageByteOrderInfo::Order32Big.0
    };
    let ground = unsafe {
        CGBitmapContextCreate(
            pixels,
            wide,
            high,
            bits,
            wide * 4 * bits / 8,
            Some(&space),
            alpha.0 | order,
        )
    }?;
    let (w, h) = (wide as f64, high as f64);
    let all = |w, h| CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(w, h));
    if white {
        CGContext::set_rgb_fill_color(Some(&ground), 1.0, 1.0, 1.0, 1.0);
        CGContext::fill_rect(Some(&ground), all(w, h));
    }
    let [a, b, c, d, x, y] = match turn {
        2 => [-1.0, 0.0, 0.0, 1.0, w, 0.0],
        3 => [-1.0, 0.0, 0.0, -1.0, w, h],
        4 => [1.0, 0.0, 0.0, -1.0, 0.0, h],
        5 => [0.0, -1.0, -1.0, 0.0, w, h],
        6 => [0.0, -1.0, 1.0, 0.0, 0.0, h],
        7 => [0.0, 1.0, 1.0, 0.0, 0.0, 0.0],
        8 => [0.0, 1.0, -1.0, 0.0, w, 0.0],
        _ => [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
    };
    CGContext::concat_ctm(
        Some(&ground),
        CGAffineTransform {
            a,
            b,
            c,
            d,
            tx: x,
            ty: y,
        },
    );
    CGContext::draw_image(Some(&ground), all(width as f64, height as f64), Some(image));
    Some(ground)
}

impl Picture {
    pub fn has_alpha(&self) -> bool {
        has_alpha(&self.image)
    }

    /// The picture turned upright, on white if it may have no transparent parts. It stays untouched if
    /// nothing has to be done.
    fn upright(&self, white: bool) -> Option<CFRetained<CGImage>> {
        let white = white && self.has_alpha();
        let model =
            CGImage::color_space(Some(&self.image)).map(|own| CGColorSpace::model(Some(&own)));
        let is_plain = matches!(
            model,
            Some(CGColorSpaceModel::RGB | CGColorSpaceModel::Monochrome)
        );
        if self.turn == 1 && !white && is_plain {
            return Some(self.image.clone());
        }
        let bits = if CGImage::bits_per_component(Some(&self.image)) > 8 {
            16
        } else {
            8
        };
        let alpha = if self.has_alpha() && !white {
            CGImageAlphaInfo::PremultipliedLast
        } else {
            CGImageAlphaInfo::NoneSkipLast
        };
        let ground = draw(&self.image, self.turn, bits, white, ptr::null_mut(), alpha)?;
        CGBitmapContextCreateImage(Some(&ground))
    }

    /// The pixels of the upright picture. Transparent parts are kept, or become white.
    pub fn plain(&self, white: bool) -> Option<Plain> {
        let (width, height) = (
            CGImage::width(Some(&self.image)),
            CGImage::height(Some(&self.image)),
        );
        let (wide, high) = if self.turn >= 5 {
            (height, width)
        } else {
            (width, height)
        };
        let has_alpha = self.has_alpha() && !white;
        let alpha = if has_alpha {
            CGImageAlphaInfo::PremultipliedLast
        } else {
            CGImageAlphaInfo::NoneSkipLast
        };
        let mut pixels = vec![0u8; wide * high * 4];
        let ground = draw(
            &self.image,
            self.turn,
            8,
            white,
            pixels.as_mut_ptr().cast(),
            alpha,
        )?;
        drop(ground);
        if has_alpha {
            for pixel in pixels.as_chunks_mut::<4>().0 {
                let [red, green, blue, alpha] = pixel;
                if !matches!(*alpha, 0 | 255) {
                    let whole = u32::from(*alpha);
                    for color in [red, green, blue] {
                        *color = ((u32::from(*color) * 255 + whole / 2) / whole).min(255) as u8;
                    }
                }
            }
        }
        let profile = space(&self.image).and_then(|space| CGColorSpace::icc_data(Some(&space)));
        Some(Plain {
            width: wide as u32,
            height: high as u32,
            pixels,
            has_alpha,
            profile: profile.map(|data| data.to_vec()),
        })
    }
}

/// A finished picture out of plain pixels, such as a page of a PDF.
pub fn of_plain(plain: &Plain) -> Option<Picture> {
    let Plain { width, height, .. } = *plain;
    let (wide, high) = (width as usize, height as usize);
    let data = CFData::from_bytes(&plain.pixels);
    let provider = CGDataProvider::with_cf_data(Some(&data))?;
    let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
    let alpha = if plain.has_alpha {
        CGImageAlphaInfo::Last
    } else {
        CGImageAlphaInfo::NoneSkipLast
    };
    let info = CGBitmapInfo(alpha.0 | CGImageByteOrderInfo::Order32Big.0);
    let image = unsafe {
        CGImage::new(
            wide,
            high,
            8,
            32,
            wide * 4,
            Some(&space),
            info,
            Some(&provider),
            ptr::null(),
            false,
            CGColorRenderingIntent::RenderingIntentDefault,
        )
    }?;
    Some(Picture {
        image,
        details: Details::default(),
        turn: 1,
    })
}

fn add(to: &CFMutableDictionary<CFString, CFType>, key: &CFString, value: &CFType) {
    to.set(key, value);
}

/// The kept details in the form that macOS writes.
fn written(details: &Details, pressed: bool) -> CFRetained<CFMutableDictionary<CFString, CFType>> {
    let all = CFMutableDictionary::<CFString, CFType>::empty();
    let (exif, tiff) = (
        CFMutableDictionary::<CFString, CFType>::empty(),
        CFMutableDictionary::<CFString, CFType>::empty(),
    );
    let words = |to: &CFMutableDictionary<CFString, CFType>, key, value: &Option<String>| {
        if let Some(value) = value {
            add(to, key, &CFString::from_str(value));
        }
    };
    let value = |key, value: Option<f64>| {
        if let Some(value) = value {
            add(&exif, key, &CFNumber::new_f64(value));
        }
    };
    let of =
        |share: Option<(u32, u32)>| share.map(|(top, bottom)| f64::from(top) / f64::from(bottom));
    unsafe {
        words(&exif, kCGImagePropertyExifDateTimeOriginal, &details.taken);
        words(&exif, kCGImagePropertyExifDateTimeDigitized, &details.taken);
        words(
            &exif,
            kCGImagePropertyExifOffsetTimeOriginal,
            &details.offset,
        );
        words(&tiff, kCGImagePropertyTIFFDateTime, &details.taken);
        words(&tiff, kCGImagePropertyTIFFMake, &details.maker);
        words(&tiff, kCGImagePropertyTIFFModel, &details.model);
        value(kCGImagePropertyExifExposureTime, of(details.exposure));
        value(kCGImagePropertyExifFNumber, of(details.aperture));
        value(kCGImagePropertyExifFocalLength, of(details.length));
        value(
            kCGImagePropertyExifFocalLenIn35mmFilm,
            details.length_35.map(f64::from),
        );
        value(
            kCGImagePropertyExifExposureBiasValue,
            details
                .bias
                .map(|(top, bottom)| f64::from(top) / f64::from(bottom)),
        );
        if let Some(speed) = details.speed {
            let speed = CFNumber::new_i32(speed.into());
            add(
                &exif,
                kCGImagePropertyExifISOSpeedRatings,
                &CFArray::from_retained_objects(&[speed]),
            );
        }
        if pressed {
            // The usual way to press a TIFF without any loss.
            add(
                &tiff,
                kCGImagePropertyTIFFCompression,
                &CFNumber::new_i32(5),
            );
        }
        if !exif.is_empty() {
            add(&all, kCGImagePropertyExifDictionary, &exif);
        }
        if !tiff.is_empty() {
            add(&all, kCGImagePropertyTIFFDictionary, &tiff);
        }
    }
    all
}

/// Writes a picture as PNG, TIFF, HEIC or JPG, with nothing but its colors and the kept details.
pub fn write(
    picture: &Picture,
    kind: &str,
    quality: Option<f64>,
    dots: Option<f64>,
) -> Option<Vec<u8>> {
    let image = picture.upright(kind == "public.jpeg")?;
    let facts = written(&picture.details, kind == "public.tiff");
    unsafe {
        if let Some(quality) = quality {
            add(
                &facts,
                kCGImageDestinationLossyCompressionQuality,
                &CFNumber::new_f64(quality),
            );
        }
        if let Some(dots) = dots {
            add(&facts, kCGImagePropertyDPIWidth, &CFNumber::new_f64(dots));
            add(&facts, kCGImagePropertyDPIHeight, &CFNumber::new_f64(dots));
        }
        let data = CFMutableData::new(None, 0)?;
        let name = CFString::from_str(kind);
        let file = CGImageDestination::with_data(&data, &name, 1, None)?;
        let facts: &CFDictionary = facts.as_opaque();
        file.add_image(&image, Some(facts));
        file.finalize().then(|| data.to_vec())
    }
}
