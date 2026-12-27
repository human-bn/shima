use objc2::MainThreadMarker;
use objc2_app_kit::{NSEvent, NSScreen, NSStatusBar};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::icon;
use crate::place::{self, Area, Display};

pub fn plain(place: Area) -> NSRect {
    NSRect::new(
        NSPoint::new(place.x, place.y),
        NSSize::new(place.width, place.height),
    )
}

fn top(main: MainThreadMarker) -> f64 {
    NSScreen::screens(main)
        .iter()
        .next()
        .map_or(0.0, |screen| screen.frame().size.height)
}

pub fn rect(place: Area, main: MainThreadMarker) -> NSRect {
    plain(Area {
        y: top(main) - place.y - place.height,
        ..place
    })
}

fn area(rect: NSRect, main: MainThreadMarker) -> Area {
    let (origin, size) = (rect.origin, rect.size);
    Area::new(
        origin.x,
        top(main) - origin.y - size.height,
        size.width,
        size.height,
    )
}

pub fn pointer(main: MainThreadMarker) -> (f64, f64) {
    let pointer = NSEvent::mouseLocation();
    (pointer.x, top(main) - pointer.y)
}

pub fn in_use(main: MainThreadMarker) -> Option<Display> {
    let hidden_bar = NSStatusBar::systemStatusBar().thickness();
    let displays: Vec<_> = NSScreen::screens(main)
        .iter()
        .map(|screen| {
            let whole = area(screen.frame(), main);
            let bar = area(screen.visibleFrame(), main).y - whole.y;
            (whole, if bar > 0.0 { bar } else { hidden_bar })
        })
        .collect();
    let icon = icon::place().map(|rect| {
        let icon = area(rect, main);
        (icon.x + icon.width / 2.0, icon.y + icon.height / 2.0)
    });
    place::in_use(&displays, pointer(main), icon)
}
