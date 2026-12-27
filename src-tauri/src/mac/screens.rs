use objc2::MainThreadMarker;
use objc2_app_kit::{NSEvent, NSScreen, NSStatusBar};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::icon;
use crate::place::{Area, Display, Edge};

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

fn holds(area: Area, x: f64, y: f64) -> bool {
    (area.x..area.right()).contains(&x) && (area.y..area.bottom()).contains(&y)
}

pub fn pointer(main: MainThreadMarker) -> (f64, f64) {
    let pointer = NSEvent::mouseLocation();
    (pointer.x, top(main) - pointer.y)
}

pub fn in_use(main: MainThreadMarker) -> Option<Display> {
    let screens: Vec<_> = NSScreen::screens(main)
        .iter()
        .map(|screen| {
            (
                area(screen.frame(), main),
                area(screen.visibleFrame(), main),
            )
        })
        .collect();
    let (x, y) = pointer(main);
    let (screen, free) = *screens
        .iter()
        .find(|(screen, _)| holds(*screen, x, y))
        .or(screens.first())?;
    let icon = icon::place().map(|rect| area(rect, main));
    let own = icon.and_then(|icon| {
        let center = icon.x + icon.width / 2.0;
        screens
            .iter()
            .find(|(screen, _)| holds(*screen, center, icon.y + icon.height / 2.0))
            .map(|(from, _)| from.right() - center)
    });
    let bar_size = if free.y > screen.y {
        free.y - screen.y
    } else {
        NSStatusBar::systemStatusBar().thickness()
    };
    Some(Display {
        area: screen,
        bar: Edge::Top,
        bar_size,
        icon: own.map(|from_right| (screen.right() - from_right, screen.y)),
    })
}
