#![allow(deprecated)]

use std::{
    ffi::c_void,
    ptr,
    sync::atomic::{AtomicI64, Ordering},
    thread::sleep,
    time::{Duration, Instant},
};

use objc2::{AnyThread, MainThreadMarker, MainThreadOnly, rc::Retained};
use objc2_app_kit::{
    NSBackingStoreType, NSBitmapImageFileType, NSBitmapImageRep, NSColor, NSCursor, NSImage,
    NSImageScaling, NSImageView, NSScreen, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_core_foundation::{
    CFArray, CFDictionary, CFNumber, CFRetained, CFString, CFType, CGPoint, CGRect, CGSize,
};
use objc2_core_graphics::{
    CGDataProvider, CGDisplayBounds, CGError, CGGetActiveDisplayList, CGImage,
    CGRectMakeWithDictionaryRepresentation, CGShieldingWindowLevel, CGWindowImageOption,
    CGWindowLevelForKey, CGWindowLevelKey, CGWindowListCopyWindowInfo, CGWindowListCreateImage,
    CGWindowListCreateImageFromArray, CGWindowListOption,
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
    // Those of the program keep their order: the lowest one stands right above the cover.
    let lowest = program
        .iter()
        .map(|window| window.level())
        .min()
        .unwrap_or(0);
    let lifted = program
        .into_iter()
        .map(|window| {
            let level = window.level();
            window.setLevel(CGShieldingWindowLevel() as isize + 1 + level - lowest);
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
    /// Whether it belongs to the process whose windows a test has laid over every display.
    cover: bool,
    /// Whether it belongs to the window server itself.
    system: bool,
    /// Whether it is the pointer. A computer without its own graphics draws it as a window.
    pointer: bool,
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
        above.all(|window| window.own || window.pointer)
            && windows
                .get(count)
                .is_some_and(|window| window.own && window.alpha >= 1.0)
    };
    !displays.is_empty() && covers.len() == displays.len() && displays.iter().all(hides)
}

/// The process whose windows a test has laid over every display.
static COVER: AtomicI64 = AtomicI64::new(0);

pub fn trust_cover(process: i64) {
    COVER.store(process, Ordering::Release);
}

/// The level of the program above the cover. The layer stands between both, as it does without a cover.
pub fn above_cover() -> Option<isize> {
    (COVER.load(Ordering::Acquire) != 0).then(|| CGShieldingWindowLevel() as isize + 2)
}

pub fn is_cover(process: i64) -> bool {
    process != 0 && COVER.load(Ordering::Acquire) == process
}

/// The sign of macOS for a running recording. It stands above everything as long as one runs, and it
/// holds nothing of the user.
fn is_recording_sign(window: &Listed, display: &Area) -> bool {
    window.system
        && (window.place.width, window.place.height) == (28.0, 28.0)
        && window.place.y < display.y + 10.0
        && window.place.x > display.right() - 40.0
}

/// Whether the windows of the test lie on every display, completely and above everything foreign.
fn is_hidden(windows: &[Listed], displays: &[Area]) -> bool {
    let touches = |one: &Area, other: &Area| {
        one.x < other.right()
            && other.x < one.right()
            && one.y < other.bottom()
            && other.y < one.bottom()
    };
    let hides = |display: &Area| {
        let first = windows
            .iter()
            .filter(|window| touches(&window.place, display))
            .find(|window| !window.own && !window.pointer && !is_recording_sign(window, display));
        first.is_some_and(|window| window.cover && window.alpha >= 1.0 && window.place == *display)
    };
    !displays.is_empty() && displays.iter().all(hides)
}

pub fn is_covered() -> bool {
    COVER.load(Ordering::Acquire) != 0
        && listed().is_some_and(|windows| is_hidden(&windows, &displays()))
}

/// What lies above the cover, if it is not certain. Only the name of the program and the size are told.
pub fn above() -> Vec<(String, f64, f64)> {
    let windows = read_windows(|window, name| (window, name)).unwrap_or_default();
    windows
        .into_iter()
        .take_while(|(window, _)| !window.cover)
        .filter(|(window, _)| !window.own && !window.pointer)
        .map(|(window, name)| (name, window.place.width, window.place.height))
        .collect()
}

fn listed() -> Option<Vec<Listed>> {
    read_windows(|window, _| window)
}

fn read_windows<T>(make: impl Fn(Listed, String) -> T) -> Option<Vec<T>> {
    let all = CGWindowListCopyWindowInfo(CGWindowListOption::OptionOnScreenOnly, 0)?;
    let all: CFRetained<CFArray<CFDictionary<CFString, CFType>>> =
        unsafe { CFRetained::cast_unchecked(all) };
    let own = i64::from(std::process::id());
    let trusted = COVER.load(Ordering::Acquire);
    let pointer = f64::from(CGWindowLevelForKey(CGWindowLevelKey::CursorWindowLevelKey));
    all.iter()
        .map(|window| {
            let value = |name: &str| window.get(&CFString::from_str(name));
            let number = |name: &str| value(name)?.downcast_ref::<CFNumber>()?.as_f64();
            let place = value("kCGWindowBounds")?;
            let place = place.downcast_ref::<CFDictionary>()?;
            let mut rect = CGRect::ZERO;
            let read = unsafe { CGRectMakeWithDictionaryRepresentation(Some(place), &mut rect) };
            let owner = number("kCGWindowOwnerPID")? as i64;
            let name = value("kCGWindowOwnerName")
                .and_then(|name| Some(name.downcast_ref::<CFString>()?.to_string()));
            let is_system = name.as_deref() == Some("Window Server");
            let known = Listed {
                number: number("kCGWindowNumber")? as i64,
                own: owner == own,
                cover: owner == trusted,
                system: is_system,
                pointer: is_system && number("kCGWindowLayer") == Some(pointer),
                alpha: number("kCGWindowAlpha")?,
                place: Area::new(
                    rect.origin.x,
                    rect.origin.y,
                    rect.size.width,
                    rect.size.height,
                ),
            };
            read.then(|| make(known, name.unwrap_or_default()))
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

/// Puts the pointer somewhere else. This is no event of the mouse and needs no permission.
pub fn move_cursor((x, y): (f64, f64)) {
    let _ = objc2_core_graphics::CGWarpMouseCursorPosition(CGPoint::new(x, y));
}

/// Whether the pointer on the screen looks like this one, whichever program is active.
pub fn is_cursor(wanted: &NSCursor) -> bool {
    NSCursor::currentSystemCursor().is_some_and(|now| {
        now.hotSpot() == wanted.hotSpot() && now.image().size() == wanted.image().size()
    })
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
            cover: false,
            system: false,
            pointer: false,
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

    #[test]
    fn a_picture_of_the_screen_needs_the_cover_of_the_test_a42() {
        let (first, second) = (
            Area::new(0.0, 0.0, 1440.0, 900.0),
            Area::new(1440.0, 0.0, 1920.0, 1080.0),
        );
        let plain = |place| Listed {
            number: 1,
            own: false,
            cover: false,
            system: false,
            pointer: false,
            alpha: 1.0,
            place,
        };
        let cover = |place| Listed {
            cover: true,
            ..plain(place)
        };
        let own = Listed {
            own: true,
            ..plain(first)
        };
        let sign = Listed {
            system: true,
            ..plain(Area::new(1418.0, -6.0, 28.0, 28.0))
        };
        let note = plain(Area::new(1100.0, 40.0, 320.0, 80.0));
        assert!(is_hidden(
            &[sign, own, cover(first), note, plain(first)],
            &[first]
        ));
        assert!(is_hidden(
            &[own, cover(second), cover(first), note],
            &[first, second]
        ));
        let pointer = Listed {
            system: true,
            pointer: true,
            ..plain(Area::new(700.0, 400.0, 22.0, 22.0))
        };
        assert!(is_hidden(&[pointer, own, cover(first), note], &[first]));
        assert!(!is_hidden(&[pointer, note, cover(first)], &[first]));
        assert!(!is_hidden(&[own, note, cover(first)], &[first]));
        assert!(!is_hidden(&[own, cover(first)], &[first, second]));
        assert!(!is_hidden(
            &[own, plain(second), cover(first), cover(second)],
            &[first, second]
        ));
        assert!(
            !is_hidden(&[own, plain(first)], &[first])
                && !is_hidden(&[own], &[first])
                && !is_hidden(&[], &[])
        );
        assert!(!is_hidden(
            &[Listed {
                alpha: 0.9,
                ..cover(first)
            }],
            &[first]
        ));
        assert!(!is_hidden(
            &[cover(Area {
                height: 870.0,
                ..first
            })],
            &[first]
        ));
        // Only the small sign in the corner may stand above the cover, and only that of the system.
        assert!(!is_hidden(
            &[
                Listed {
                    system: true,
                    ..note
                },
                cover(first)
            ],
            &[first]
        ));
        assert!(!is_hidden(
            &[
                Listed {
                    system: false,
                    ..sign
                },
                cover(first)
            ],
            &[first]
        ));
    }
}
