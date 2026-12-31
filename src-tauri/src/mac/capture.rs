use std::{
    ffi::c_void,
    ptr::NonNull,
    sync::{Mutex, PoisonError},
};

use block2::RcBlock;
use objc2::{AnyThread, MainThreadMarker, msg_send, rc::Retained};
use objc2_app_kit::NSScreen;
use objc2_core_foundation::{
    CFDictionary, CFNumber, CFRetained, CFString, CFType, CGPoint, CGRect, CGSize,
};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGColorSpace, CGContext, CGDataProvider, CGImage, CGImageAlphaInfo,
    CGImageByteOrderInfo, CGWindowListCopyWindowInfo, CGWindowListOption, kCGColorSpaceSRGB,
};
use objc2_foundation::{NSArray, NSError, NSNumber, ns_string};
use objc2_screen_capture_kit::{
    SCCaptureResolutionType, SCContentFilter, SCDisplay, SCRunningApplication, SCScreenshotManager,
    SCShareableContent, SCStreamConfiguration,
};

use super::screens;
use crate::{place::Area, select::Pixels};

/// Why there is no picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refusal {
    /// The permission was never given, or macOS has taken it away.
    Permission,
    Failed,
}

/// The displays and programs that the system knows. It hands them over on its own threads.
struct Known(Retained<SCShareableContent>);
unsafe impl Send for Known {}

static KNOWN: Mutex<Option<Known>> = Mutex::new(None);
const NO_PERMISSION: isize = -3801;

fn refusal(error: *mut NSError) -> Refusal {
    match NonNull::new(error).map(|error| unsafe { error.as_ref() }.code()) {
        Some(NO_PERMISSION) => Refusal::Permission,
        _ => Refusal::Failed,
    }
}

/// Asks the system for its displays and programs. This takes longer than the picture itself, so it is
/// done as soon as the mouse is pressed.
pub fn prepare() {
    learn(|_| {});
}

/// Everything is asked for again after the displays have changed.
pub fn forget() {
    *KNOWN.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

fn learn(then: impl Fn(Option<Refusal>) + 'static) {
    let done = RcBlock::new(
        move |content: *mut SCShareableContent, error: *mut NSError| match unsafe {
            Retained::retain(content)
        } {
            Some(content) => {
                *KNOWN.lock().unwrap_or_else(PoisonError::into_inner) = Some(Known(content));
                then(None);
            }
            None => then(Some(refusal(error))),
        },
    );
    unsafe {
        SCShareableContent::getShareableContentExcludingDesktopWindows_onScreenWindowsOnly_completionHandler(
            false, true, &done,
        );
    }
}

/// A display of the system with its number, its place in the space of all displays, and its scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub number: u32,
    pub place: Area,
    pub bar: f64,
    pub scale: f64,
}

pub fn all_screens(main: MainThreadMarker) -> Vec<Screen> {
    NSScreen::screens(main)
        .iter()
        .filter_map(|screen| {
            let number = screen
                .deviceDescription()
                .objectForKey(ns_string!("NSScreenNumber"))?;
            let number = number.downcast::<NSNumber>().ok()?.unsignedIntValue();
            let (place, bar) = screens::with_bar(&screen, main);
            Some(Screen {
                number,
                place,
                bar,
                scale: screen.backingScaleFactor(),
            })
        })
        .collect()
}

/// The part of a display in its real pixels, without the program. The answer comes on another thread.
pub fn take(screen: Screen, part: Area, then: impl Fn(Result<Pixels, Refusal>) + Clone + 'static) {
    #[cfg(feature = "test-entrance")]
    if std::env::var_os("TEST_REFUSED").is_some() {
        return then(Err(Refusal::Permission));
    }
    if !is_safe() {
        note(format!(
            "the cover is not certain before the picture{}",
            lying()
        ));
        return then(Err(Refusal::Failed));
    }
    if let Some(filter) = filter(screen.number) {
        return shoot(&filter, screen, part, then);
    }
    learn(move |refusal| match filter(screen.number) {
        Some(filter) if refusal.is_none() => shoot(&filter, screen, part, then.clone()),
        _ => then(Err(refusal.unwrap_or(Refusal::Failed))),
    });
}

/// Everything on a display, except what belongs to the program.
fn filter(number: u32) -> Option<Retained<SCContentFilter>> {
    let known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    let content = &known.as_ref()?.0;
    let own = std::process::id() as i32;
    let is_own = |program: &SCRunningApplication| {
        let process: i32 = unsafe { msg_send![program, processID] };
        process == own
    };
    unsafe {
        let display: Retained<SCDisplay> = content
            .displays()
            .iter()
            .find(|display| display.displayID() == number)?;
        let program = content.applications().iter().find(|one| is_own(one))?;
        Some(
            SCContentFilter::initWithDisplay_excludingApplications_exceptingWindows(
                SCContentFilter::alloc(),
                &display,
                &NSArray::from_retained_slice(&[program]),
                &NSArray::new(),
            ),
        )
    }
}

fn shoot(
    filter: &SCContentFilter,
    screen: Screen,
    part: Area,
    then: impl Fn(Result<Pixels, Refusal>) + 'static,
) {
    let pixels = |length: f64| (length * screen.scale).round().max(1.0) as usize;
    let (width, height) = (pixels(part.width), pixels(part.height));
    let done = RcBlock::new(move |image: *mut CGImage, error: *mut NSError| {
        let picture =
            NonNull::new(image).and_then(|image| read(unsafe { image.as_ref() }, width, height));
        if picture.is_none() {
            note(format!("macOS gave no picture: {}", reason(error)));
        }
        let picture = picture.filter(|_| {
            let safe = is_safe();
            if !safe {
                note(format!(
                    "the cover is not certain after the picture{}",
                    lying()
                ));
            }
            safe
        });
        then(picture.ok_or_else(|| refusal(error)));
    });
    unsafe {
        let wish = SCStreamConfiguration::new();
        wish.setShowsCursor(false);
        wish.setSourceRect(CGRect::new(
            CGPoint::new(part.x - screen.place.x, part.y - screen.place.y),
            CGSize::new(part.width, part.height),
        ));
        wish.setWidth(width);
        wish.setHeight(height);
        wish.setCaptureResolution(SCCaptureResolutionType::Best);
        wish.setColorSpaceName(kCGColorSpaceSRGB);
        SCScreenshotManager::captureImageWithFilter_configuration_completionHandler(
            filter,
            &wish,
            Some(&done),
        );
    }
}

fn read(image: &CGImage, width: usize, height: usize) -> Option<Pixels> {
    direct(image, width, height).or_else(|| drawn(image, width, height))
}

/// Reads the pixels as they are. macOS keeps a copy of every image that is drawn, about 18 MB for a whole
/// display, so an image is drawn only if it has another form than expected.
fn direct(image: &CGImage, width: usize, height: usize) -> Option<Pixels> {
    let image = Some(image);
    let is_known = (CGImage::width(image), CGImage::height(image)) == (width, height)
        && CGImage::bits_per_pixel(image) == 32
        && CGImage::byte_order_info(image) == CGImageByteOrderInfo::Order32Little
        && [
            CGImageAlphaInfo::PremultipliedFirst,
            CGImageAlphaInfo::NoneSkipFirst,
        ]
        .contains(&CGImage::alpha_info(image));
    let long = CGImage::bytes_per_row(image);
    if !is_known || long < width * 4 {
        return None;
    }
    let data = CGDataProvider::data(CGImage::data_provider(image).as_deref())?;
    let data = unsafe { data.as_bytes_unchecked() };
    let mut bytes = Vec::with_capacity(width * height * 4);
    for line in data.chunks(long).take(height) {
        for [blue, green, red, _] in line.get(..width * 4)?.as_chunks::<4>().0 {
            bytes.extend([*red, *green, *blue, u8::MAX]);
        }
    }
    (bytes.len() == width * height * 4).then_some(Pixels {
        width: width as u32,
        height: height as u32,
        bytes,
    })
}

fn drawn(image: &CGImage, width: usize, height: usize) -> Option<Pixels> {
    let mut bytes = vec![0u8; width * height * 4];
    unsafe {
        let colors = CGColorSpace::with_name(Some(kCGColorSpaceSRGB))?;
        let ground = CGBitmapContextCreate(
            bytes.as_mut_ptr().cast::<c_void>(),
            width,
            height,
            8,
            width * 4,
            Some(&colors),
            CGImageAlphaInfo::PremultipliedLast.0,
        )?;
        let all = CGRect::new(CGPoint::ZERO, CGSize::new(width as f64, height as f64));
        CGContext::draw_image(Some(&ground), all, Some(image));
    }
    Some(Pixels {
        width: width as u32,
        height: height as u32,
        bytes,
    })
}

/// The title of the window that lies under a point, without the windows of the program. It stays on
/// this computer.
pub fn title_at(x: f64, y: f64) -> Option<String> {
    let all = CGWindowListCopyWindowInfo(
        CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements,
        0,
    )?;
    let all: CFRetained<objc2_core_foundation::CFArray<CFDictionary<CFString, CFType>>> =
        unsafe { CFRetained::cast_unchecked(all) };
    let own = f64::from(std::process::id());
    all.iter().find_map(|window| {
        let value = |name: &str| window.get(&CFString::from_str(name));
        let number = |name: &str| value(name)?.downcast_ref::<CFNumber>()?.as_f64();
        let text = |name: &str| Some(value(name)?.downcast_ref::<CFString>()?.to_string());
        let bounds = value("kCGWindowBounds")?;
        let mut place = CGRect::ZERO;
        let known = unsafe {
            objc2_core_graphics::CGRectMakeWithDictionaryRepresentation(
                bounds.downcast_ref::<CFDictionary>(),
                &mut place,
            )
        };
        let inside = known
            && x >= place.origin.x
            && y >= place.origin.y
            && x < place.origin.x + place.size.width
            && y < place.origin.y + place.size.height;
        let owner = number("kCGWindowOwnerPID")?;
        let is_page = number("kCGWindowLayer")? == 0.0 && owner != own && may_name(owner as i64);
        if !inside || !is_page {
            return None;
        }
        let title = text("kCGWindowName").filter(|title| !title.trim().is_empty());
        title.or_else(|| text("kCGWindowOwnerName"))
    })
}

/// A test reads no title of a window of the user.
#[cfg(feature = "test-entrance")]
fn may_name(owner: i64) -> bool {
    super::measure::is_cover(owner)
}

#[cfg(not(feature = "test-entrance"))]
fn may_name(_: i64) -> bool {
    true
}

fn reason(error: *mut NSError) -> isize {
    NonNull::new(error).map_or(0, |error| unsafe { error.as_ref() }.code())
}

/// Why pictures were refused, for the tests only.
#[cfg(feature = "test-entrance")]
pub static REFUSED: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[cfg(feature = "test-entrance")]
fn note(why: String) {
    REFUSED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(why);
}

/// The sizes of the windows above the cover, without their names.
#[cfg(feature = "test-entrance")]
fn lying() -> String {
    let windows = super::measure::above().into_iter();
    windows
        .map(|(_, width, height)| format!(", {width} × {height} lies above it"))
        .collect()
}

#[cfg(not(feature = "test-entrance"))]
fn lying() -> String {
    String::new()
}

#[cfg(not(feature = "test-entrance"))]
fn note(_: String) {}

/// A test takes a picture only if the cover of the test hides everything of the user on every display.
#[cfg(feature = "test-entrance")]
fn is_safe() -> bool {
    super::measure::is_covered()
}

#[cfg(not(feature = "test-entrance"))]
fn is_safe() -> bool {
    true
}
