use std::cell::RefCell;

use objc2::rc::Retained;
use objc2_app_kit::{
    NSFont, NSFontAttributeName, NSFontDescriptor, NSFontWeightMedium, NSFontWeightRegular,
    NSStringDrawing,
};
use objc2_core_foundation::{CFArray, CFData, CFRetained};
use objc2_core_graphics::CGColor;
use objc2_foundation::{NSDictionary, NSString};
use objc2_quartz_core::{CALayer, CATextLayer};

use super::screens::plain;
use crate::{place::Area, settings::Font};

unsafe extern "C-unwind" {
    fn CTFontManagerCreateFontDescriptorsFromData(
        data: &CFData,
    ) -> Option<std::ptr::NonNull<CFArray>>;
}

thread_local! {
    static CHOSEN: RefCell<Font> = const { RefCell::new(Font::System) };
}

/// The layer has the same font as the program.
pub fn choose(font: Font) {
    CHOSEN.with(|chosen| *chosen.borrow_mut() = font);
}

fn file(font: Font, medium: bool) -> Option<&'static [u8]> {
    macro_rules! files {
        ($regular:literal, $medium:literal) => {
            if medium {
                include_bytes!(concat!("../../../vendor/fonts/", $medium, ".woff2"))
            } else {
                include_bytes!(concat!("../../../vendor/fonts/", $regular, ".woff2"))
            }
        };
    }
    Some(match font {
        Font::System => return None,
        Font::Geist => files!("Geist-Regular", "Geist-Medium"),
        Font::Inter => files!("inter-latin-400-normal", "inter-latin-500-normal"),
        Font::IbmPlexSans => files!("IBMPlexSans-Regular", "IBMPlexSans-Medium"),
        Font::Figtree => files!("figtree-latin-400-normal", "figtree-latin-500-normal"),
        Font::Manrope => files!("manrope-latin-400-normal", "manrope-latin-500-normal"),
    })
}

fn font(size: f64, medium: bool) -> Retained<NSFont> {
    let own = file(CHOSEN.with(|chosen| *chosen.borrow()), medium).and_then(|bytes| {
        let data = CFData::from_static_bytes(bytes);
        let list = unsafe { CTFontManagerCreateFontDescriptorsFromData(&data) }?;
        let list: CFRetained<CFArray<objc2_core_foundation::CFType>> =
            unsafe { CFRetained::cast_unchecked(CFRetained::from_raw(list)) };
        let first = list.get(0)?;
        let first: &NSFontDescriptor = unsafe { &*std::ptr::from_ref(&*first).cast() };
        NSFont::fontWithDescriptor_size(first, size)
    });
    own.unwrap_or_else(|| {
        let weight = unsafe {
            if medium {
                NSFontWeightMedium
            } else {
                NSFontWeightRegular
            }
        };
        NSFont::systemFontOfSize_weight(size, weight)
    })
}

/// One line of text, drawn as the page draws it: the letters stand in the middle of the line.
pub struct Text {
    pub layer: Retained<CATextLayer>,
    size: f64,
    line: f64,
    medium: bool,
    shown: RefCell<(String, f64)>,
}

impl Text {
    pub fn new(parent: &CALayer, size: f64, line: f64, medium: bool) -> Self {
        let layer = CATextLayer::new();
        layer.setAnchorPoint(objc2_core_foundation::CGPoint::new(0.0, 0.0));
        parent.addSublayer(&layer);
        Self {
            layer,
            size,
            line,
            medium,
            shown: RefCell::default(),
        }
    }

    /// Writes the text and tells how wide it is.
    pub fn write(&self, text: &str) -> f64 {
        if self.shown.borrow().0 == text {
            return self.shown.borrow().1;
        }
        let font = font(self.size, self.medium);
        let string = NSString::from_str(text);
        let look = NSDictionary::from_slices(&[unsafe { NSFontAttributeName }], &[&*font]);
        let look = unsafe { look.cast_unchecked::<_, objc2::runtime::AnyObject>() };
        let width = unsafe { string.sizeWithAttributes(Some(look)) }
            .width
            .ceil();
        unsafe {
            self.layer.setString(Some(&string));
            self.layer.setFont(Some(std::mem::transmute::<
                &NSFont,
                &objc2_core_foundation::CFType,
            >(&font)));
        }
        self.layer.setFontSize(self.size);
        *self.shown.borrow_mut() = (text.into(), width);
        width
    }

    /// Places the text as a line of ordinary text.
    pub fn place(&self, x: f64, y: f64, scale: f64) {
        let font = font(self.size, self.medium);
        let own = font.ascender() - font.descender();
        self.put(
            x,
            y + ((self.line - own) / 2.0 * scale).round() / scale,
            scale,
        );
    }

    /// Places the text in a control, where the height of its capitals stands in the middle.
    pub fn center(&self, x: f64, y: f64, scale: f64) {
        let font = font(self.size, self.medium);
        let down = (self.line + font.capHeight()) / 2.0 - font.ascender();
        self.put(x, y + (down * scale).floor() / scale, scale);
    }

    fn put(&self, x: f64, y: f64, scale: f64) {
        let font = font(self.size, self.medium);
        let own = font.ascender() - font.descender();
        let width = self.shown.borrow().1;
        self.layer.setContentsScale(scale);
        self.layer
            .setFrame(plain(Area::new(x, y, width, own.ceil() + 1.0)));
    }

    pub fn paint(&self, color: &CGColor) {
        self.layer.setForegroundColor(Some(color));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_font_of_the_settings_can_be_drawn_a68() {
        for (font_name, own) in [
            (Font::System, ""),
            (Font::Geist, "Geist"),
            (Font::Inter, "Inter"),
            (Font::IbmPlexSans, "IBM Plex Sans"),
            (Font::Figtree, "Figtree"),
            (Font::Manrope, "Manrope"),
        ] {
            choose(font_name);
            for medium in [false, true] {
                let found = font(12.0, medium);
                assert!((found.pointSize() - 12.0).abs() < 1e-9);
                let family = found
                    .familyName()
                    .map(|name| name.to_string())
                    .unwrap_or_default();
                assert!(family.contains(own), "{font_name:?} is {family}");
            }
        }
        choose(Font::System);
    }
}
