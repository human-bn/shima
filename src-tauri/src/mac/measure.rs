#![allow(deprecated)]

use std::{
    thread::sleep,
    time::{Duration, Instant},
};

use objc2::{AnyThread, MainThreadMarker, MainThreadOnly, rc::Retained};
use objc2_app_kit::{
    NSBackingStoreType, NSBitmapImageFileType, NSBitmapImageRep, NSImage, NSImageScaling,
    NSImageView, NSScreen, NSStatusWindowLevel, NSWindow, NSWindowStyleMask,
};
use objc2_core_foundation::{
    CFArray, CFDictionary, CFNumber, CFRetained, CFString, CFType, CGPoint, CGRect, CGSize,
};
use objc2_core_graphics::{
    CGDataProvider, CGImage, CGWindowImageOption, CGWindowListCopyWindowInfo,
    CGWindowListCreateImage, CGWindowListOption,
};
use objc2_foundation::{NSDictionary, NSPoint, NSString};

use crate::place::Area;

fn alphas(window: u32, spots: &[(f64, f64)]) -> Vec<f64> {
    let edge = |pick: fn(&(f64, f64)) -> f64, best: fn(f64, f64) -> f64| {
        spots.iter().map(pick).reduce(best).unwrap_or_default()
    };
    let (left, top) = (edge(|spot| spot.0, f64::min), edge(|spot| spot.1, f64::min));
    let (right, bottom) = (edge(|spot| spot.0, f64::max), edge(|spot| spot.1, f64::max));
    let rect = CGRect::new(
        CGPoint::new(left, top),
        CGSize::new(right - left + 1.0, bottom - top + 1.0),
    );
    let image = CGWindowListCreateImage(
        rect,
        CGWindowListOption::OptionIncludingWindow,
        window,
        CGWindowImageOption::BoundsIgnoreFraming | CGWindowImageOption::NominalResolution,
    );
    let line = CGImage::bytes_per_row(image.as_deref());
    let provider = CGImage::data_provider(image.as_deref());
    let data = CGDataProvider::data(provider.as_deref()).map(|data| data.to_vec());
    let alpha = |x: f64, y: f64| {
        let at = (y - top) as usize * line + (x - left) as usize * 4 + 3;
        data.as_ref()
            .and_then(|data| data.get(at).copied())
            .map_or(0.0, |value| f64::from(value) / 255.0)
    };
    spots.iter().map(|(x, y)| alpha(*x, *y)).collect()
}

pub struct Watch {
    pub seen: Option<f64>,
    pub looks: Vec<(f64, Vec<f64>)>,
}

/// Looks at the picture that the window server shows, until every spot has reached its strength.
pub fn watch(window: u32, spots: &[(Area, f64)], from: Instant, longer: Duration) -> Watch {
    let places: Vec<_> = spots.iter().map(|(place, _)| (place.x, place.y)).collect();
    let mut found = Watch {
        seen: None,
        looks: Vec::new(),
    };
    while from.elapsed() < Duration::from_secs(5) {
        let looks = alphas(window, &places);
        let now = from.elapsed().as_secs_f64() * 1000.0;
        let all = looks
            .iter()
            .zip(spots)
            .all(|(seen, (_, least))| seen > least);
        found.looks.push((now, looks));
        if all && found.seen.is_none() {
            found.seen = Some(now);
        }
        if found
            .seen
            .is_some_and(|seen| now >= seen + longer.as_secs_f64() * 1000.0)
        {
            break;
        }
        sleep(Duration::from_micros(300));
    }
    found
}

pub fn window_at(x: f64, y: f64) -> isize {
    let main = MainThreadMarker::new().expect("asked on the main thread");
    let top = NSScreen::screens(main)
        .iter()
        .next()
        .map_or(0.0, |screen| screen.frame().size.height);
    NSWindow::windowNumberAtPoint_belowWindowWithWindowNumber(NSPoint::new(x, top - y), 0, main)
}

pub struct Backdrop(Retained<NSWindow>);

/// Every picture is taken over this window, so nothing of the user's screen is ever in it.
pub fn backdrop(picture: &str) -> Option<Backdrop> {
    let main = MainThreadMarker::new()?;
    let image = NSImage::initWithContentsOfFile(NSImage::alloc(), &NSString::from_str(picture))?;
    let place = NSScreen::screens(main).iter().next()?.frame();
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(main),
            place,
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    unsafe { window.setReleasedWhenClosed(false) };
    window.setLevel(NSStatusWindowLevel);
    let view = NSImageView::imageViewWithImage(&image, main);
    view.setImageScaling(NSImageScaling::ScaleAxesIndependently);
    window.setContentView(Some(&view));
    window.orderFrontRegardless();
    Some(Backdrop(window))
}

impl Backdrop {
    /// Whether the backdrop lies behind the window of the program and covers the whole screen, with
    /// nothing of another program between them. Otherwise the user's screen would be in the picture.
    fn is_behind(&self, program: u32) -> bool {
        const OWN: usize = 2;
        let Some(below) =
            CGWindowListCopyWindowInfo(CGWindowListOption::OptionOnScreenBelowWindow, program)
        else {
            return false;
        };
        let below: CFRetained<CFArray<CFDictionary<CFString, CFType>>> =
            unsafe { CFRetained::cast_unchecked(below) };
        let number = |window: &CFDictionary<CFString, CFType>, name: &str| {
            window
                .get(&CFString::from_str(name))
                .and_then(|value| value.downcast_ref::<CFNumber>()?.as_i64())
        };
        let own = i64::from(std::process::id());
        let backdrop = self.0.windowNumber() as i64;
        for (seen, window) in below.iter().enumerate() {
            if number(&window, "kCGWindowNumber") == Some(backdrop) {
                return seen < OWN;
            }
            if number(&window, "kCGWindowOwnerPID") != Some(own) {
                return false;
            }
        }
        false
    }

    pub fn keep(&self, program: u32, path: &str) -> bool {
        if !self.0.isVisible() || !self.0.isOpaque() || !self.is_behind(program) {
            return false;
        }
        let size = self.0.frame().size;
        let image = CGWindowListCreateImage(
            CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(size.width, size.height)),
            CGWindowListOption::OptionIncludingWindow
                | CGWindowListOption::OptionOnScreenBelowWindow,
            program,
            CGWindowImageOption::BoundsIgnoreFraming | CGWindowImageOption::BestResolution,
        );
        let Some(image) = image else { return false };
        let picture = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &image);
        unsafe {
            picture.representationUsingType_properties(
                NSBitmapImageFileType::PNG,
                &NSDictionary::new(),
            )
        }
        .is_some_and(|data| data.writeToFile_atomically(&NSString::from_str(path), true))
    }
}

impl Drop for Backdrop {
    fn drop(&mut self) {
        self.0.orderOut(None);
    }
}
