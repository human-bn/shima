#![allow(deprecated)]

use std::{
    ffi::c_void,
    ptr,
    thread::sleep,
    time::{Duration, Instant},
};

use objc2::{AnyThread, MainThreadMarker, MainThreadOnly, rc::Retained};
use objc2_app_kit::{
    NSBackingStoreType, NSBitmapImageFileType, NSBitmapImageRep, NSColor, NSImage, NSImageScaling,
    NSImageView, NSScreen, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_core_foundation::{
    CFArray, CFDictionary, CFNumber, CFRetained, CFString, CFType, CGPoint, CGRect, CGSize,
};
use objc2_core_graphics::{
    CGDataProvider, CGDisplayBounds, CGError, CGGetActiveDisplayList, CGImage,
    CGRectMakeWithDictionaryRepresentation, CGShieldingWindowLevel, CGWindowImageOption,
    CGWindowListCopyWindowInfo, CGWindowListCreateImage, CGWindowListCreateImageFromArray,
    CGWindowListOption,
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

/// Lies on every display, above everything that other programs and the system show, also above their
/// notifications. The windows of the program are lifted over it as long as it is there.
pub struct Backdrop {
    covers: Vec<Retained<NSWindow>>,
    lifted: Vec<(Retained<NSWindow>, isize)>,
}

fn cover(screen: &NSScreen, image: &NSImage, main: MainThreadMarker) -> Retained<NSWindow> {
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(main),
            screen.frame(),
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    unsafe { window.setReleasedWhenClosed(false) };
    window.setLevel(CGShieldingWindowLevel() as isize);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary,
    );
    window.setBackgroundColor(Some(&NSColor::blackColor()));
    let view = NSImageView::imageViewWithImage(image, main);
    view.setImageScaling(NSImageScaling::ScaleAxesIndependently);
    window.setContentView(Some(&view));
    window.orderFrontRegardless();
    window
}

/// Every picture is taken over these windows, so nothing of the user's screen is ever in it.
pub fn backdrop(picture: &str, program: Vec<Retained<NSWindow>>) -> Option<Backdrop> {
    let main = MainThreadMarker::new()?;
    let image = NSImage::initWithContentsOfFile(NSImage::alloc(), &NSString::from_str(picture))?;
    let covers = NSScreen::screens(main)
        .iter()
        .map(|screen| cover(&screen, &image, main))
        .collect();
    let lifted = program
        .into_iter()
        .map(|window| {
            let level = window.level();
            window.setLevel(CGShieldingWindowLevel() as isize + 1);
            (window, level)
        })
        .collect();
    Some(Backdrop { covers, lifted })
}

/// A window as the window server lists it, from front to back.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Listed {
    number: i64,
    own: bool,
    alpha: f64,
    place: Area,
}

/// Whether every display is hidden: its cover fills it completely, and nothing of another program or of
/// the system lies above it. In any doubt, the answer is no.
fn is_certain(windows: &[Listed], covers: &[i64], displays: &[Area]) -> bool {
    let is_cover = |window: &Listed| covers.contains(&window.number);
    let hides = |display: &Area| {
        let mut above = windows
            .iter()
            .take_while(|window| !(is_cover(window) && window.place == *display));
        let count = above.clone().count();
        above.all(|window| window.own)
            && windows
                .get(count)
                .is_some_and(|window| window.own && window.alpha >= 1.0)
    };
    !displays.is_empty() && covers.len() == displays.len() && displays.iter().all(hides)
}

fn listed() -> Option<Vec<Listed>> {
    let all = CGWindowListCopyWindowInfo(CGWindowListOption::OptionOnScreenOnly, 0)?;
    let all: CFRetained<CFArray<CFDictionary<CFString, CFType>>> =
        unsafe { CFRetained::cast_unchecked(all) };
    let own = i64::from(std::process::id());
    all.iter()
        .map(|window| {
            let value = |name: &str| window.get(&CFString::from_str(name));
            let number = |name: &str| value(name)?.downcast_ref::<CFNumber>()?.as_f64();
            let place = value("kCGWindowBounds")?;
            let place = place.downcast_ref::<CFDictionary>()?;
            let mut rect = CGRect::ZERO;
            let read = unsafe { CGRectMakeWithDictionaryRepresentation(Some(place), &mut rect) };
            read.then_some(Listed {
                number: number("kCGWindowNumber")? as i64,
                own: number("kCGWindowOwnerPID")? as i64 == own,
                alpha: number("kCGWindowAlpha")?,
                place: Area::new(
                    rect.origin.x,
                    rect.origin.y,
                    rect.size.width,
                    rect.size.height,
                ),
            })
        })
        .collect()
}

fn displays() -> Vec<Area> {
    let mut ids = [0; 16];
    let mut count = 0;
    let done = unsafe { CGGetActiveDisplayList(16, ids.as_mut_ptr(), &mut count) };
    if done != CGError::Success {
        return Vec::new();
    }
    ids.iter()
        .take(count as usize)
        .map(|display| {
            let rect = CGDisplayBounds(*display);
            Area::new(
                rect.origin.x,
                rect.origin.y,
                rect.size.width,
                rect.size.height,
            )
        })
        .collect()
}

impl Backdrop {
    /// The own windows down to the last cover, if they hide everything.
    fn certain(&self) -> Option<Vec<i64>> {
        let covers: Vec<i64> = self
            .covers
            .iter()
            .map(|cover| cover.windowNumber() as i64)
            .collect();
        let drawn = self
            .covers
            .iter()
            .all(|cover| cover.isVisible() && cover.isOpaque());
        let windows = listed().filter(|_| drawn)?;
        is_certain(&windows, &covers, &displays()).then(|| {
            let own = windows.iter().filter(|window| window.own);
            own.map(|window| window.number).collect()
        })
    }

    /// Takes a picture of the display with the menu bar. It is written only if everything was hidden
    /// before and also after it.
    pub fn keep(&self, path: &str) -> bool {
        let Some(size) = self.covers.first().map(|cover| cover.frame().size) else {
            return false;
        };
        let Some(own) = self.certain() else {
            return false;
        };
        // Only these windows are drawn at all, and all of them are own ones.
        let mut names: Vec<*const c_void> =
            own.iter().map(|number| *number as *const c_void).collect();
        let list =
            unsafe { CFArray::new(None, names.as_mut_ptr(), names.len() as isize, ptr::null()) };
        let image = list.and_then(|list| unsafe {
            CGWindowListCreateImageFromArray(
                CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(size.width, size.height)),
                &list,
                CGWindowImageOption::BoundsIgnoreFraming | CGWindowImageOption::BestResolution,
            )
        });
        if self.certain().is_none() {
            return false;
        }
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
        for (window, level) in &self.lifted {
            window.setLevel(*level);
        }
        for cover in &self.covers {
            cover.orderOut(None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_needs_a_cover_above_everything_foreign() {
        let (first, second) = (
            Area::new(0.0, 0.0, 1440.0, 900.0),
            Area::new(1440.0, 0.0, 1920.0, 1080.0),
        );
        let window = |number, own, place| Listed {
            number,
            own,
            alpha: 1.0,
            place,
        };
        let program = window(5, true, Area::new(900.0, 30.0, 500.0, 600.0));
        let (one, two) = (window(7, true, first), window(8, true, second));
        let note = window(9, false, Area::new(1100.0, 40.0, 320.0, 80.0));
        let page = window(3, false, first);
        let certain = |windows: &[Listed], covers: &[i64], displays: &[Area]| {
            is_certain(windows, covers, displays)
        };
        assert!(certain(&[program, one, note, page], &[7], &[first]));
        assert!(certain(&[one, page], &[7], &[first]));
        assert!(certain(
            &[program, one, two, page],
            &[7, 8],
            &[first, second]
        ));
        // A notification above the cover, a missing cover, a second display, a cover that is too small
        // or lets something through, a cover of another program, and no answer of the system.
        assert!(!certain(&[note, program, one, page], &[7], &[first]));
        assert!(!certain(&[program, note, one], &[7], &[first]));
        assert!(!certain(&[program, page], &[7], &[first]));
        assert!(!certain(&[program, one, page], &[7], &[first, second]));
        assert!(!certain(&[one, note, two], &[7, 8], &[first, second]));
        assert!(!certain(
            &[window(
                7,
                true,
                Area {
                    height: 875.0,
                    ..first
                }
            )],
            &[7],
            &[first]
        ));
        assert!(!certain(&[Listed { alpha: 0.99, ..one }], &[7], &[first]));
        assert!(!certain(&[Listed { own: false, ..one }], &[7], &[first]));
        assert!(!certain(&[], &[7], &[first]) && !certain(&[one], &[7], &[]));
    }
}
