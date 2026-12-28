use std::collections::BTreeMap;

use serde::Serialize;

use crate::look::{LOOK, Size};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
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
}

impl Layout {
    /// Tells whether a point of the canvas lies on a visible part. All other clicks go through.
    pub fn holds(&self, view: &str, x: f64, y: f64) -> bool {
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

pub fn button_places() -> [f64; 5] {
    let (app, gap) = (LOOK.size("app"), LOOK.size("app-gap"));
    let after = 3.0 * app + 2.0 * gap + 2.0 * LOOK.size("divider-gap") + LOOK.size("divider");
    [0.0, app + gap, 2.0 * (app + gap), after, after + app + gap]
}

pub fn divider_place() -> Area {
    let (app, height) = (LOOK.size("app"), LOOK.size("divider-height"));
    let x = button_places()[2] + app + LOOK.size("divider-gap");
    Area::new(x, (app - height) / 2.0, LOOK.size("divider"), height)
}

fn row_width() -> f64 {
    button_places()[4] + LOOK.size("app")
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

pub fn layout(display: Display) -> Layout {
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
    let views: BTreeMap<_, _> = LOOK
        .views
        .iter()
        .map(|(name, size)| (name.clone(), parts(*size, row, below, free)))
        .collect();
    let canvas = views
        .values()
        .flat_map(|parts| [Some(parts.window), parts.extras])
        .flatten()
        .fold(row, Area::join)
        .wider(LOOK.size("canvas-edge"));
    let own = |place: Area| place.moved(-canvas.x, -canvas.y);
    Layout {
        canvas,
        row: own(row),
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
        layout(Display {
            area,
            bar,
            bar_size,
            icon,
        })
    }

    fn seen(layout: &Layout, name: &str) -> (Area, Area, Option<Area>) {
        let back = |place: Area| place.moved(layout.canvas.x, layout.canvas.y);
        let parts = layout.views[name];
        (back(layout.row), back(parts.window), parts.extras.map(back))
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
        assert_eq!(button_places(), [0.0, 48.0, 96.0, 161.0, 209.0]);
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
            seen(&layout(display), "juno").0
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
        assert_eq!(seen(&layout(nowhere), "juno").0.right(), 1424.0);
    }

    #[test]
    fn a_click_between_the_parts_goes_through_a36() {
        let layout = on(1440.0, 900.0, Edge::Top, 28.0, Some((960.0, 14.0)));
        let at = |view: &str, x: f64, y: f64| {
            layout.holds(view, x - layout.canvas.x, y - layout.canvas.y)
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
                for name in LOOK.views.keys() {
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
}
