use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    apps::{self, APPS},
    look::{LOOK, Size},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Area {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }

    fn meets(&self, other: &Self) -> bool {
        self.x < other.right()
            && self.right() > other.x
            && self.y < other.bottom()
            && self.bottom() > other.y
    }

    fn holds_rounded(&self, corner: f64, x: f64, y: f64) -> bool {
        let across = (self.x + corner - x)
            .max(x - (self.right() - corner))
            .max(0.0);
        let down = (self.y + corner - y)
            .max(y - (self.bottom() - corner))
            .max(0.0);
        across.hypot(down) <= corner
    }

    fn moved(self, x: f64, y: f64) -> Self {
        Self {
            x: self.x + x,
            y: self.y + y,
            ..self
        }
    }

    fn join(self, other: Self) -> Self {
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        Self::new(
            x,
            y,
            self.right().max(other.right()) - x,
            self.bottom().max(other.bottom()) - y,
        )
    }

    fn wider(self, by: f64) -> Self {
        Self::new(
            self.x - by,
            self.y - by,
            self.width + 2.0 * by,
            self.height + 2.0 * by,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    Top,
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    Bottom,
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    Left,
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Display {
    pub area: Area,
    pub bar: Edge,
    pub bar_size: f64,
    pub icon: Option<(f64, f64)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Parts {
    pub window: Area,
    pub extras: Option<Area>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Layout {
    #[serde(skip)]
    pub canvas: Area,
    pub row: Area,
    #[serde(rename = "panes")]
    pub views: BTreeMap<String, Parts>,
    /// The place of the right-click panel with its largest height.
    pub tray: Area,
    /// Whether the panel hangs from its upper edge. Otherwise it stands on its lower edge.
    pub hangs: bool,
    /// The place of the tip that shows once. It ends beside the icon.
    pub tip: Area,
}

impl Layout {
    /// The parts of the program on the display while this view is shown.
    pub fn parts(&self, view: &str) -> Vec<Area> {
        let parts = self.views.get(view).into_iter();
        let parts = parts.flat_map(|parts| [Some(self.row), Some(parts.window), parts.extras]);
        let moved = |one: Area| one.moved(self.canvas.x, self.canvas.y);
        parts.flatten().map(moved).collect()
    }
}

/// Where a hint stands beside the pointer: to its lower right, and on the other side where the display ends or
/// the program begins. Near an end of the display, it can also slide along it. Without room, it stands nowhere.
/// `by` is its distance, and `space` what stays free at the ends of the display.
pub fn beside_pointer(
    (x, y): (f64, f64),
    by: (f64, f64),
    (width, height): (f64, f64),
    space: f64,
    display: Area,
    covered: &[Area],
) -> Option<Area> {
    let (left, up) = (x - by.0 - width, y - by.1 - height);
    let (right, down) = (x + by.0, y + by.1);
    let sides = [(right, down), (left, down), (right, up), (left, up)];
    let inside = |(x, y): (f64, f64)| {
        let most = |end: f64, size: f64, begin: f64| (end - space - size).max(begin + space);
        (
            x.clamp(display.x + space, most(display.right(), width, display.x)),
            y.clamp(display.y + space, most(display.bottom(), height, display.y)),
        )
    };
    let free = |(x, y): (f64, f64)| {
        let one = Area::new(x, y, width, height);
        covered.iter().all(|other| !one.meets(other)).then_some(one)
    };
    let pointer = Area::new(x, y, 1.0, 1.0);
    let whole = sides.into_iter().filter(|side| inside(*side) == *side);
    whole.filter_map(free).next().or_else(|| {
        let slid = sides.into_iter().map(inside).filter_map(free);
        slid.into_iter().find(|one| !one.meets(&pointer))
    })
}

/// Where the sign of a display stands: in its middle. Only if it would come too close to the program, it moves
/// sideways to the side with more room, just as far as needed, or below the program.
pub fn sign_of_display(
    display: Area,
    parts: &[Area],
    (width, height): (f64, f64),
    distance: f64,
    edge: f64,
) -> Area {
    let middle = Area::new(
        display.x + (display.width - width) / 2.0,
        display.y + (display.height - height) / 2.0,
        width,
        height,
    );
    let around = |one: &Area| {
        Area::new(
            one.x - distance,
            one.y - distance,
            one.width + 2.0 * distance,
            one.height + 2.0 * distance,
        )
    };
    let here: Vec<Area> = parts
        .iter()
        .filter(|one| one.meets(&display))
        .map(around)
        .collect();
    if !here.iter().any(|one| one.meets(&middle)) {
        return middle;
    }
    let beside = |one: &&Area| one.y < middle.bottom() && one.bottom() > middle.y;
    let beside = here.iter().filter(beside).copied().reduce(Area::join);
    let all = here.into_iter().reduce(Area::join);
    let (Some(beside), Some(all)) = (beside, all) else {
        return middle;
    };
    let is_left = beside.x - display.x > display.right() - beside.right();
    let x = if is_left {
        beside.x - width
    } else {
        beside.right()
    };
    if x >= display.x + edge && x + width <= display.right() - edge {
        return Area { x, ..middle };
    }
    Area {
        y: all.bottom().min(display.bottom() - edge - height),
        ..middle
    }
}

/// The second part of an app, such as the graph. Its room is kept free also while it is closed, so that
/// nothing has to jump when it opens.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Beside {
    pub open: bool,
    /// The width that the user has chosen.
    pub width: Option<f64>,
}

/// What can be seen now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Seen<'a> {
    pub view: Option<&'a str>,
    pub tray: Option<Area>,
    /// A menu that reaches out of the window.
    pub floating: Option<Area>,
}

impl Layout {
    /// Tells whether a point of the canvas lies on a visible part. All other clicks go through.
    pub fn holds(&self, seen: Seen, x: f64, y: f64) -> bool {
        let tray = seen.tray.map(|tray| (tray, LOOK.size("tray-corner")));
        let floating = seen.floating.map(|menu| (menu, LOOK.size("menu-corner")));
        let mut above = tray.into_iter().chain(floating);
        if above.any(|(place, corner)| place.holds_rounded(corner, x, y)) {
            return true;
        }
        let Some(view) = seen.view else { return false };
        let app = LOOK.size("app");
        let row = self.row;
        let buttons =
            button_places().map(|place| (Area::new(row.x + place, row.y, app, app), app / 2.0));
        let parts = self.views.get(view);
        let window = parts.map(|parts| (parts.window, LOOK.size("corner")));
        let extras = parts
            .and_then(|parts| parts.extras)
            .map(|extras| (extras, LOOK.size("extras-corner")));
        buttons
            .into_iter()
            .chain(window)
            .chain(extras)
            .any(|(place, corner)| place.holds_rounded(corner, x, y))
    }
}

/// The display in use is the one with the pointer. The icon keeps its distance from the right edge,
/// because the bar looks the same on every display.
#[cfg_attr(windows, allow(dead_code))]
pub fn in_use(
    displays: &[(Area, f64)],
    pointer: (f64, f64),
    icon: Option<(f64, f64)>,
) -> Option<Display> {
    let on = |(x, y): (f64, f64)| {
        displays
            .iter()
            .find(|(area, _)| area.holds_rounded(0.0, x, y))
    };
    let (area, bar_size) = *on(pointer).or(displays.first())?;
    let from_right = icon.and_then(|icon| Some(on(icon)?.0.right() - icon.0));
    Some(Display {
        area,
        bar: Edge::Top,
        bar_size,
        icon: from_right.map(|from_right| (area.right() - from_right, area.y)),
    })
}

/// Every app, the settings and the button that closes.
pub fn button_count() -> usize {
    APPS.len() + 2
}

pub fn button_places() -> impl Iterator<Item = f64> {
    let step = LOOK.size("app") + LOOK.size("app-gap");
    let after = after_apps() + 2.0 * LOOK.size("divider-gap") + LOOK.size("divider");
    (0..APPS.len())
        .map(move |index| index as f64 * step)
        .chain([after, after + step])
}

fn after_apps() -> f64 {
    let (app, gap) = (LOOK.size("app"), LOOK.size("app-gap"));
    APPS.len() as f64 * (app + gap) - gap
}

pub fn divider_place() -> Area {
    let (app, height) = (LOOK.size("app"), LOOK.size("divider-height"));
    let x = after_apps() + LOOK.size("divider-gap");
    Area::new(x, (app - height) / 2.0, LOOK.size("divider"), height)
}

fn row_width() -> f64 {
    button_places().last().unwrap_or_default() + LOOK.size("app")
}

fn within(value: f64, least: f64, most: f64) -> f64 {
    value.min(most).max(least)
}

fn parts(size: Size, row: Area, below: bool, area: Area) -> Parts {
    let (gap, edge, extras_height) = (
        LOOK.size("part-gap"),
        LOOK.size("edge"),
        LOOK.size("extras-height"),
    );
    let extras_space = if size.extras {
        extras_height + gap
    } else {
        0.0
    };
    let free = if below {
        area.bottom() - edge - row.bottom() - gap - extras_space
    } else {
        row.y - gap - extras_space - area.y - edge
    };
    let height = within(size.height, size.least, size.height.min(free));
    let x = within(
        row.x,
        area.x + edge,
        (area.right() - edge - size.width).max(area.x + edge),
    );
    let y = if below {
        row.bottom() + gap + extras_space
    } else {
        row.y - gap - height
    };
    Parts {
        window: Area::new(x, y, size.width, height),
        extras: size
            .extras
            .then(|| Area::new(row.x, y - gap - extras_height, row.width, extras_height)),
    }
}

/// On macOS the panel begins at the icon, and on Windows it ends there.
fn tray(display: Display, row: Area, below: bool, free: Area) -> Area {
    let (edge, width) = (LOOK.size("edge"), LOOK.size("tray-width"));
    let half = LOOK.size("bar-icon-width") / 2.0;
    let (least, most) = (
        free.x + edge,
        (free.right() - edge - width).max(free.x + edge),
    );
    let x = match (display.bar, display.icon) {
        (Edge::Top, Some((center, _))) => within(center - half, least, most),
        (Edge::Bottom, Some((center, _))) => within(center + half - width, least, most),
        (Edge::Left, _) => least,
        _ => most,
    };
    let top = if display.bar == Edge::Top {
        display.area.y + display.bar_size + LOOK.size("tray-gap")
    } else {
        row.y
    };
    let room = if below {
        free.bottom() - edge - top
    } else {
        row.bottom() - free.y - edge
    };
    let height = LOOK.size("tray-most").min(room);
    let y = if below { top } else { row.bottom() - height };
    Area::new(x, y, width, height)
}

/// The tip stands in the bar itself. Without an icon, it stands beside the program.
fn tip(display: Display, row: Area) -> Area {
    let (width, height) = (LOOK.size("tip-most"), LOOK.size("tip"));
    let half = LOOK.size("bar-icon-width") / 2.0;
    let right = match display.icon {
        Some((center, _)) if matches!(display.bar, Edge::Top | Edge::Bottom) => center - half,
        _ => row.x,
    };
    let y = match display.bar {
        Edge::Top => display.area.y + LOOK.size("tip-down"),
        Edge::Bottom => display.area.bottom() - (display.bar_size + height) / 2.0,
        Edge::Left | Edge::Right => row.y + (row.height - height) / 2.0,
    };
    let x = (right - LOOK.size("tip-gap") - width).max(display.area.x + LOOK.size("tip-down"));
    Area::new(x, y, width, height)
}

/// The place of everything. The canvas reaches into the bar only while the tip is there.
pub fn layout(display: Display, with_tip: bool, beside: Beside) -> Layout {
    let Display {
        area,
        bar,
        bar_size,
        icon,
    } = display;
    let (edge, gap, app) = (LOOK.size("edge"), LOOK.size("part-gap"), LOOK.size("app"));
    let width = row_width();
    let (below, y, from, to) = match bar {
        Edge::Top => (true, area.y + bar_size + gap, area.x, area.right()),
        Edge::Bottom => (
            false,
            area.bottom() - bar_size - gap - app,
            area.x,
            area.right(),
        ),
        Edge::Left | Edge::Right => {
            let below = icon.is_some_and(|(_, y)| y < area.y + area.height / 2.0);
            let y = if below {
                area.y + edge
            } else {
                area.bottom() - edge - app
            };
            if bar == Edge::Left {
                (below, y, area.x + bar_size, area.right())
            } else {
                (below, y, area.x, area.right() - bar_size)
            }
        }
    };
    let (least, most) = (from + edge, (to - edge - width).max(from + edge));
    let x = match (bar, icon) {
        (Edge::Left, _) => least,
        (Edge::Right, _) | (_, None) => most,
        (_, Some((center, _))) => within((center - width / 2.0).round(), least, most),
    };
    let row = Area::new(x, y, width, app);
    let free = Area::new(from, area.y, to - from, area.height);
    let mut views: BTreeMap<_, _> = apps::sizes()
        .into_iter()
        .map(|(name, size)| {
            let parts = parts(size, row, below, free);
            (name, parts)
        })
        .collect();
    // On a narrow display, the second part gets narrower, and the first one keeps its width.
    let room = apps::wide().map(|(name, wide)| {
        let most = (free.width - 2.0 * edge - wide.own).max(0.0);
        let width = beside
            .width
            .unwrap_or(wide.beside)
            .max(wide.least)
            .min(most);
        let size = Size {
            width: wide.own + width.round(),
            ..apps::sizes()[name]
        };
        let parts = parts(size, row, below, free);
        if beside.open {
            views.insert(name.into(), parts);
        }
        parts.window
    });
    let (tray, tip) = (tray(display, row, below, free), tip(display, row));
    let reach = views.iter().map(|(name, parts)| {
        let right = (parts.window.right() + apps::reach(name)).min(free.right());
        let width = (right - parts.window.x).max(parts.window.width);
        Area {
            width,
            ..parts.window
        }
    });
    let all = views
        .values()
        .flat_map(|parts| [Some(parts.window), parts.extras])
        .flatten()
        .chain(room)
        .chain(reach)
        .fold(row.join(tray), Area::join);
    let all = if with_tip { all.join(tip) } else { all };
    let canvas = all.wider(LOOK.size("canvas-edge"));
    let own = |place: Area| place.moved(-canvas.x, -canvas.y);
    Layout {
        canvas,
        row: own(row),
        tray: own(tray),
        hangs: below,
        tip: own(tip),
        views: views
            .into_iter()
            .map(|(name, parts)| {
                let extras = parts.extras.map(own);
                let window = own(parts.window);
                (name, Parts { window, extras })
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(width: f64, height: f64, bar: Edge, bar_size: f64, icon: Option<(f64, f64)>) -> Layout {
        let area = Area::new(0.0, 0.0, width, height);
        layout(
            Display {
                area,
                bar,
                bar_size,
                icon,
            },
            false,
            Beside::default(),
        )
    }

    fn seen(layout: &Layout, name: &str) -> (Area, Area, Option<Area>) {
        let back = |place: Area| place.moved(layout.canvas.x, layout.canvas.y);
        let parts = layout.views[name];
        (back(layout.row), back(parts.window), parts.extras.map(back))
    }

    #[test]
    fn the_sign_of_a_display_stands_in_its_middle_and_gives_way_only_to_the_program_jr5() {
        let display = Area::new(0.0, 0.0, 1440.0, 900.0);
        let size = (220.0, 64.0);
        let program = |x: f64| {
            let row = Area::new(x, 40.0, 249.0, 40.0);
            vec![
                row,
                Area::new(x, 92.0, 249.0, 44.0),
                Area::new(x, 148.0, 420.0, 480.0),
            ]
        };
        let sign = |display, parts: &[Area]| sign_of_display(display, parts, size, 12.0, 3.0);
        let middle = Area::new(610.0, 418.0, 220.0, 64.0);
        assert_eq!(sign(display, &[]), middle);
        // At the left and at the right, the program is far enough away.
        assert_eq!(sign(display, &program(20.0)), middle);
        assert_eq!(sign(display, &program(1000.0)), middle);
        // The distance of 12 is enough, and one less is not.
        assert_eq!(sign(display, &program(842.0)), middle);
        assert_eq!(sign(display, &program(841.0)).x, 609.0);
        assert_eq!(sign(display, &program(178.0)), middle);
        assert_eq!(sign(display, &program(179.0)).x, 611.0);
        // In the middle, it moves to the side with more room, and only as far as needed.
        assert_eq!(
            sign(display, &program(500.0)),
            Area::new(932.0, 418.0, 220.0, 64.0)
        );
        assert_eq!(
            sign(display, &program(520.0)),
            Area::new(288.0, 418.0, 220.0, 64.0)
        );
        // A row that is wider than the window counts only if it is near.
        let low = [
            Area::new(300.0, 40.0, 900.0, 40.0),
            Area::new(850.0, 148.0, 420.0, 480.0),
        ];
        assert_eq!(sign(display, &low), middle);
        // On a narrow display, neither side has room.
        let narrow = Area::new(0.0, 0.0, 800.0, 900.0);
        assert_eq!(
            sign(narrow, &program(190.0)),
            Area::new(290.0, 640.0, 220.0, 64.0)
        );
        // Another display lies elsewhere, and the program covers nothing of it.
        let other = Area::new(-1000.0, 200.0, 1000.0, 600.0);
        assert_eq!(
            sign(other, &program(20.0)),
            Area::new(-610.0, 468.0, 220.0, 64.0)
        );
    }

    #[test]
    fn a_hint_beside_the_pointer_never_touches_the_program() {
        let display = Area::new(0.0, 0.0, 1440.0, 900.0);
        let window = Area::new(900.0, 100.0, 420.0, 500.0);
        let at =
            |x, y| beside_pointer((x, y), (16.0, 18.0), (100.0, 26.0), 8.0, display, &[window]);
        assert_eq!(at(300.0, 300.0), Some(Area::new(316.0, 318.0, 100.0, 26.0)));
        // It would end inside of the window, so it stands on the other side of the pointer.
        assert_eq!(at(784.0, 300.0), Some(Area::new(800.0, 318.0, 100.0, 26.0)));
        assert_eq!(at(785.0, 300.0), Some(Area::new(669.0, 318.0, 100.0, 26.0)));
        assert_eq!(
            at(1430.0, 890.0),
            Some(Area::new(1314.0, 846.0, 100.0, 26.0))
        );
        // Beside the window, there is only a strip, in which the hint slides.
        assert_eq!(
            at(1330.0, 300.0),
            Some(Area::new(1332.0, 318.0, 100.0, 26.0))
        );
        for x in 0..144 {
            for y in 0..90 {
                let point = (f64::from(x) * 10.0, f64::from(y) * 10.0);
                if let Some(hint) = at(point.0, point.1) {
                    assert!(!hint.meets(&window), "{point:?}");
                    assert!(hint.x >= 8.0 && hint.right() <= 1432.0, "{point:?}");
                }
            }
        }
    }

    #[test]
    fn mac_stands_as_on_the_board_a26() {
        let layout = on(1440.0, 900.0, Edge::Top, 28.0, Some((960.0, 14.0)));
        let row = Area::new(836.0, 40.0, 249.0, 40.0);
        let extras = Area::new(836.0, 92.0, 249.0, 44.0);
        assert_eq!(
            seen(&layout, "juno"),
            (row, Area::new(836.0, 148.0, 420.0, 480.0), Some(extras))
        );
        assert_eq!(
            seen(&layout, "math"),
            (row, Area::new(836.0, 92.0, 420.0, 440.0), None)
        );
        assert_eq!(
            seen(&layout, "settings").1,
            Area::new(824.0, 92.0, 600.0, 480.0)
        );
        assert_eq!(
            button_places().collect::<Vec<_>>(),
            [0.0, 48.0, 96.0, 161.0, 209.0]
        );
        assert_eq!(divider_place(), Area::new(148.0, 10.0, 1.0, 20.0));
    }

    #[test]
    fn windows_stands_as_on_the_board_a27_a28() {
        let layout = on(1536.0, 864.0, Edge::Bottom, 48.0, Some((1390.0, 840.0)));
        assert_eq!(
            seen(&layout, "juno"),
            (
                Area::new(1266.0, 764.0, 249.0, 40.0),
                Area::new(1100.0, 272.0, 420.0, 480.0),
                Some(Area::new(1266.0, 216.0, 249.0, 44.0))
            )
        );
        assert_eq!(
            seen(&layout, "converter").1,
            Area::new(960.0, 445.0, 560.0, 307.0)
        );
    }

    #[test]
    fn a_small_display_shortens_the_chat_a31() {
        let layout = on(1092.0, 614.0, Edge::Bottom, 48.0, Some((946.0, 590.0)));
        assert_eq!(
            seen(&layout, "juno"),
            (
                Area::new(822.0, 514.0, 249.0, 40.0),
                Area::new(656.0, 72.0, 420.0, 430.0),
                Some(Area::new(822.0, 16.0, 249.0, 44.0))
            )
        );
        let low = on(911.0, 512.0, Edge::Bottom, 48.0, Some((700.0, 490.0)));
        assert_eq!(seen(&low, "juno").1.height, 328.0);
        let lowest = on(780.0, 300.0, Edge::Top, 28.0, None);
        assert_eq!(seen(&lowest, "juno").1.height, 320.0);
        assert_eq!(seen(&lowest, "math").1.height, 240.0);
    }

    #[test]
    fn it_opens_on_the_display_with_the_pointer_a9_a10() {
        let first = (Area::new(0.0, 0.0, 1440.0, 900.0), 28.0);
        let second = (Area::new(1440.0, -180.0, 1920.0, 1080.0), 24.0);
        let icon = Some((960.0, 14.0));
        let place = |pointer| {
            let display = in_use(&[first, second], pointer, icon).unwrap();
            seen(&layout(display, false, Beside::default()), "juno").0
        };
        assert_eq!(place((700.0, 500.0)), Area::new(836.0, 40.0, 249.0, 40.0));
        let right = Area::new(3360.0 - 604.0, -180.0 + 24.0 + 12.0, 249.0, 40.0);
        assert_eq!(place((1500.0, -100.0)), right);
    }

    #[test]
    fn it_moves_to_the_display_that_is_left_a33() {
        let left = (Area::new(0.0, 0.0, 1440.0, 900.0), 28.0);
        let display = in_use(&[left], (2000.0, 300.0), Some((960.0, 14.0))).unwrap();
        assert_eq!(display.area, left.0);
        let nowhere = in_use(&[left], (2000.0, 300.0), Some((2500.0, 14.0))).unwrap();
        assert_eq!(
            seen(&layout(nowhere, false, Beside::default()), "juno")
                .0
                .right(),
            1424.0
        );
    }

    #[test]
    fn a_click_between_the_parts_goes_through_a36() {
        let layout = on(1440.0, 900.0, Edge::Top, 28.0, Some((960.0, 14.0)));
        let at = |view: &str, x: f64, y: f64| {
            layout.holds(
                Seen {
                    view: Some(view),
                    ..Seen::default()
                },
                x - layout.canvas.x,
                y - layout.canvas.y,
            )
        };
        for (x, y) in [
            (856.0, 60.0),
            (1065.0, 60.0),
            (900.0, 114.0),
            (1000.0, 300.0),
        ] {
            assert!(at("juno", x, y), "{x} {y}");
        }
        for (x, y) in [
            (880.0, 60.0),
            (984.5, 60.0),
            (837.0, 41.0),
            (900.0, 86.0),
            (900.0, 142.0),
            (1200.0, 114.0),
            (837.0, 149.0),
            (830.0, 300.0),
        ] {
            assert!(!at("juno", x, y), "{x} {y}");
        }
        assert!(at("math", 1200.0, 114.0));
    }

    #[test]
    fn everything_stays_from_the_edges_a28_a29() {
        for bar in [Edge::Top, Edge::Bottom] {
            for center in [0.0, 200.0, 720.0, 1300.0, 1440.0] {
                let layout = on(1440.0, 900.0, bar, 28.0, Some((center, 0.0)));
                for name in apps::sizes().keys() {
                    let (row, window, _) = seen(&layout, name);
                    for place in [row, window] {
                        assert!(place.x >= 16.0 && place.right() <= 1424.0);
                    }
                    assert_eq!(window.x, row.x.min(1424.0 - window.width));
                }
            }
        }
    }

    #[test]
    fn a_hidden_icon_opens_at_the_right_a30() {
        for bar in [Edge::Top, Edge::Bottom] {
            let layout = on(1440.0, 900.0, bar, 28.0, None);
            assert_eq!(seen(&layout, "juno").0.right(), 1424.0);
            assert_eq!(seen(&layout, "juno").1.right(), 1424.0);
        }
    }

    #[test]
    fn a_bar_at_the_side_uses_the_corner_of_the_icon_a34() {
        let place = |bar, y| seen(&on(1536.0, 864.0, bar, 60.0, Some((0.0, y))), "juno").0;
        assert_eq!(
            place(Edge::Left, 800.0),
            Area::new(76.0, 808.0, 249.0, 40.0)
        );
        assert_eq!(place(Edge::Left, 50.0).y, 16.0);
        assert_eq!(place(Edge::Right, 800.0).right(), 1460.0);
    }

    fn tray_and_tip(layout: &Layout) -> (Area, Area) {
        let back = |place: Area| place.moved(layout.canvas.x, layout.canvas.y);
        (back(layout.tray), back(layout.tip))
    }

    #[test]
    fn the_panel_stands_at_the_icon_as_on_the_boards_a51() {
        let icon = Some((960.0, 14.0));
        let mac = on(1440.0, 900.0, Edge::Top, 28.0, icon);
        let (tray, tip) = tray_and_tip(&mac);
        assert_eq!((tray.x, tray.y, tray.width), (946.0, 34.0, 320.0));
        assert!(mac.hangs);
        assert_eq!((tip.right(), tip.y, tip.height), (934.0, 4.0, 32.0));
        let windows = on(1536.0, 864.0, Edge::Bottom, 48.0, Some((1380.0, 840.0)));
        let (tray, tip) = tray_and_tip(&windows);
        assert_eq!((tray.right(), tray.bottom()), (1394.0, 804.0));
        assert!(!windows.hangs);
        assert_eq!((tip.right(), tip.y), (1354.0, 824.0));
        for center in [0.0, 720.0, 1440.0] {
            let layout = on(1440.0, 900.0, Edge::Top, 28.0, Some((center, 14.0)));
            let (tray, _) = tray_and_tip(&layout);
            assert!(tray.x >= 16.0 && tray.right() <= 1424.0, "{center}");
        }
        let low = on(911.0, 512.0, Edge::Bottom, 48.0, Some((700.0, 490.0)));
        assert_eq!(tray_and_tip(&low).0.y, 16.0);
    }

    #[test]
    fn the_tip_covers_no_part_of_the_program_a60() {
        for (width, height, bar, size, center) in [
            (1092.8, 614.4, Edge::Bottom, 48.0, 800.0),
            (1536.0, 864.0, Edge::Bottom, 48.0, 1380.0),
            (2560.0, 1440.0, Edge::Bottom, 48.0, 2300.0),
            (1512.0, 982.0, Edge::Top, 38.0, 1100.0),
            (2560.0, 1440.0, Edge::Top, 25.0, 2000.0),
            (1440.0, 900.0, Edge::Top, 24.0, 960.0),
            (911.0, 512.0, Edge::Bottom, 48.0, 700.0),
            (3840.0, 2160.0, Edge::Bottom, 48.0, 3600.0),
        ] {
            let area = Area::new(0.0, 0.0, width, height);
            let icon = Some((
                center,
                if bar == Edge::Top {
                    12.0
                } else {
                    height - 24.0
                },
            ));
            let display = Display {
                area,
                bar,
                bar_size: size,
                icon,
            };
            let layout = layout(display, true, Beside::default());
            let (row, tip) = (layout.row, layout.tip);
            assert!(tip.bottom() <= row.y || tip.y >= row.bottom(), "{width}");
            assert!(tip.x >= 0.0 && tip.y >= 0.0 && tip.bottom() <= layout.canvas.height);
        }
    }

    fn math_on(width: f64, icon: f64, beside: Beside) -> (Area, Area) {
        let display = Display {
            area: Area::new(0.0, 0.0, width, 900.0),
            bar: Edge::Top,
            bar_size: 30.0,
            icon: Some((icon, 0.0)),
        };
        let layout = layout(display, false, beside);
        let (row, window, _) = seen(&layout, "math");
        (row, window)
    }

    #[test]
    fn the_graph_stands_beside_the_rows_gr11_a32_a35() {
        let open = |width: Option<f64>| Beside { open: true, width };
        let (row, closed) = math_on(1440.0, 700.0, Beside::default());
        assert_eq!((closed.x, closed.width), (row.x, 420.0));
        // The board has rows of 380, a graph of 440 and two borders.
        let (_, first) = math_on(1440.0, 700.0, open(None));
        assert_eq!((first.x, first.width), (row.x, 822.0));
        assert_eq!(math_on(1440.0, 700.0, open(Some(240.0))).1.width, 622.0);
        assert_eq!(math_on(1440.0, 700.0, open(Some(10.0))).1.width, 622.0);
        let (_, widest) = math_on(1440.0, 700.0, open(Some(5000.0)));
        assert_eq!((widest.x, widest.right()), (16.0, 1424.0));
        // A display of 1366 × 768 at 175 percent is 780 wide.
        let (_, narrow) = math_on(780.0, 500.0, open(None));
        assert_eq!((narrow.x, narrow.width), (16.0, 748.0));
        // Opening the graph never moves the room of the windows.
        for icon in [100.0, 700.0, 1400.0] {
            let canvas = |beside| {
                let display = Display {
                    area: Area::new(0.0, 0.0, 1440.0, 900.0),
                    bar: Edge::Top,
                    bar_size: 30.0,
                    icon: Some((icon, 0.0)),
                };
                layout(display, false, beside).canvas
            };
            assert_eq!(canvas(Beside::default()), canvas(open(None)));
        }
    }
}
