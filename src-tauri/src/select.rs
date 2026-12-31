//! Selecting an area of the screen: everything that does not depend on the system.

use serde::{Deserialize, Serialize};

use crate::place::Area;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Box,
    Freeform,
    Screen,
}

pub type Point = (f64, f64);

/// A movement that is shorter than this selects nothing.
const LEAST: f64 = 4.0;
/// The longer side of a picture, in real pixels.
pub const LONGEST: u32 = 1568;

/// The area between two points, in any direction, and never beyond the display.
pub fn between(from: Point, to: Point, within: Area) -> Area {
    let inside = |(x, y): Point| {
        (
            x.clamp(within.x, within.right()),
            y.clamp(within.y, within.bottom()),
        )
    };
    let (from, to) = (inside(from), inside(to));
    Area::new(
        from.0.min(to.0),
        from.1.min(to.1),
        (from.0 - to.0).abs(),
        (from.1 - to.1).abs(),
    )
}

/// The smallest area around all points.
pub fn around(points: &[Point], within: Area) -> Area {
    let edge =
        |pick: fn(&Point) -> f64, best: fn(f64, f64) -> f64| points.iter().map(pick).reduce(best);
    let corner = |best: fn(f64, f64) -> f64| {
        (
            edge(|point| point.0, best).unwrap_or(within.x),
            edge(|point| point.1, best).unwrap_or(within.y),
        )
    };
    between(corner(f64::min), corner(f64::max), within)
}

/// Whether the mouse has hardly moved, so that the press was only a click.
pub fn is_click(points: &[Point]) -> bool {
    let Some(first) = points.first() else {
        return true;
    };
    points
        .iter()
        .all(|point| (point.0 - first.0).hypot(point.1 - first.1) < LEAST)
}

/// Whether both sides of an area are large enough for a picture.
pub fn has_room(area: Area) -> bool {
    area.width >= 1.0 && area.height >= 1.0
}

/// What the mouse holds of an area that can still be changed: an edge on each axis, or all of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hold {
    /// -1 is the left or upper edge, 1 is the right or lower one, and 0 is neither.
    Edge(i8, i8),
    Whole,
}

/// The places of the eight handles, each with what it holds.
pub fn handles(area: Area) -> [(Point, Hold); 8] {
    let at = |x: i8, y: i8| {
        let place = |side: i8, from: f64, length: f64| from + length * f64::from(side + 1) / 2.0;
        (
            (place(x, area.x, area.width), place(y, area.y, area.height)),
            Hold::Edge(x, y),
        )
    };
    [
        at(-1, -1),
        at(0, -1),
        at(1, -1),
        at(-1, 0),
        at(1, 0),
        at(-1, 1),
        at(0, 1),
        at(1, 1),
    ]
}

/// What a press at a point holds. A handle counts a little beyond its own size.
pub fn hold_at(area: Area, (x, y): Point, reach: f64) -> Option<Hold> {
    let near = |((left, top), hold): &(Point, Hold)| {
        ((x - left).abs() <= reach && (y - top).abs() <= reach).then_some(*hold)
    };
    let inside = x >= area.x && x <= area.right() && y >= area.y && y <= area.bottom();
    handles(area)
        .iter()
        .find_map(near)
        .or(inside.then_some(Hold::Whole))
}

/// The area after the mouse has moved what it holds. Beyond the opposite edge, the area turns over.
pub fn moved(area: Area, hold: Hold, (x, y): Point, within: Area) -> Area {
    match hold {
        Hold::Whole => {
            let shift = |by: f64, low: f64, high: f64| by.clamp(low, high.max(low));
            Area {
                x: area.x + shift(x, within.x - area.x, within.right() - area.right()),
                y: area.y + shift(y, within.y - area.y, within.bottom() - area.bottom()),
                ..area
            }
        }
        Hold::Edge(across, down) => {
            let pull = |side: i8, own: i8, place: f64, by: f64| {
                if side == own { place + by } else { place }
            };
            between(
                (pull(across, -1, area.x, x), pull(down, -1, area.y, y)),
                (
                    pull(across, 1, area.right(), x),
                    pull(down, 1, area.bottom(), y),
                ),
                within,
            )
        }
    }
}

/// A free line follows its area when the area is moved or resized.
pub fn stretched(line: &[Point], from: Area, to: Area) -> Vec<Point> {
    let share = |place: f64, start: f64, length: f64| {
        if length > 0.0 {
            (place - start) / length
        } else {
            0.0
        }
    };
    line.iter()
        .map(|(x, y)| {
            (
                to.x + share(*x, from.x, from.width) * to.width,
                to.y + share(*y, from.y, from.height) * to.height,
            )
        })
        .collect()
}

/// A picture with four bytes for each pixel: red, green, blue and strength.
#[derive(Clone, Debug, PartialEq)]
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
}

/// The size of a picture whose longer side is at most this long.
pub fn fitted(width: u32, height: u32, longest: u32) -> (u32, u32) {
    let long = width.max(height);
    if long <= longest {
        return (width, height);
    }
    let side = |length: u32| {
        let exact = f64::from(length) * f64::from(longest) / f64::from(long);
        (exact.round() as u32).max(1)
    };
    (side(width), side(height))
}

impl Pixels {
    /// Every pixel of the smaller picture is the mean of all that it covers, so that small text stays
    /// readable.
    pub fn scaled(&self, width: u32, height: u32) -> Self {
        if (width, height) == (self.width, self.height) || width == 0 || height == 0 {
            return self.clone();
        }
        let shares = |from: u32, to: u32| -> Vec<Vec<(usize, f32)>> {
            let step = f64::from(from) / f64::from(to);
            (0..to)
                .map(|place| {
                    let (low, high) = (f64::from(place) * step, f64::from(place + 1) * step);
                    let last = (high.ceil() as usize).min(from as usize);
                    (low as usize..last)
                        .map(|at| {
                            let part = (high.min(at as f64 + 1.0) - low.max(at as f64)).max(0.0);
                            (at, (part / step) as f32)
                        })
                        .collect()
                })
                .collect()
        };
        let (columns, lines) = (shares(self.width, width), shares(self.height, height));
        let row = self.width as usize * 4;
        // A color counts as much as its strength.
        let narrow = |line: usize, to: &mut [[f32; 4]]| {
            let line = &self.bytes[line * row..(line + 1) * row];
            for (sum, parts) in to.iter_mut().zip(&columns) {
                *sum = parts.iter().fold([0.0; 4], |mut sum, (at, share)| {
                    let pixel = &line[at * 4..at * 4 + 4];
                    let strength = f32::from(pixel[3]) * share;
                    for part in 0..3 {
                        sum[part] += f32::from(pixel[part]) * strength;
                    }
                    sum[3] += strength;
                    sum
                });
            }
        };
        // Only one narrow line is kept at a time. Two lines of the result can share it.
        let mut last = usize::MAX;
        let mut line = vec![[0.0f32; 4]; width as usize];
        let mut sums = line.clone();
        let mut bytes = Vec::with_capacity(width as usize * height as usize * 4);
        for parts in &lines {
            sums.fill([0.0; 4]);
            for (at, share) in parts {
                if last != *at {
                    narrow(*at, &mut line);
                    last = *at;
                }
                for (sum, pixel) in sums.iter_mut().zip(&line) {
                    for part in 0..4 {
                        sum[part] += pixel[part] * share;
                    }
                }
            }
            for sum in &sums {
                for part in 0..3 {
                    bytes.push(if sum[3] > 0.0 {
                        (sum[part] / sum[3]).round() as u8
                    } else {
                        0
                    });
                }
                bytes.push(sum[3].round() as u8);
            }
        }
        Self {
            width,
            height,
            bytes,
        }
    }

    /// Removes everything outside of a closed line, whose points are counted in pixels.
    pub fn keep_inside(&mut self, line: &[Point]) {
        let width = self.width as usize;
        for (y, row) in self.bytes.chunks_exact_mut(width * 4).enumerate() {
            let height = y as f64 + 0.5;
            let mut crossings: Vec<f64> = line
                .iter()
                .zip(line.iter().cycle().skip(1))
                .filter(|(from, to)| (from.1 <= height) != (to.1 <= height))
                .map(|(from, to)| from.0 + (height - from.1) / (to.1 - from.1) * (to.0 - from.0))
                .collect();
            crossings.sort_by(f64::total_cmp);
            let mut next = 0;
            for (x, pixel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                while crossings
                    .get(next)
                    .is_some_and(|crossing| *crossing <= x as f64 + 0.5)
                {
                    next += 1;
                }
                if next % 2 == 0 {
                    pixel.fill(0);
                }
            }
        }
    }
}

/// The dashes along one side of a box, as WebKit draws the dashed border of the boards: a full corner at
/// both ends, and the dashes between them in balance. Every edge lies on a real pixel.
pub fn dashes(length: f64, thick: f64, dash: f64, scale: f64) -> Vec<(f64, f64)> {
    let corner = (2.0 * thick).min(thick.max(length / 3.0)).min(length);
    let inner = length - 2.0 * corner;
    let mut parts = vec![(0.0, corner)];
    if inner > dash + 1.0 {
        let count = (inner / dash).floor();
        let rest = inner - count * dash;
        let offset = if count % 2.0 == 1.0 {
            dash - rest / 2.0
        } else if rest > 0.0 {
            2.0 * dash - (dash + rest) / 2.0
        } else {
            1.5 * dash
        };
        let mut from = corner - offset;
        while from < length - corner {
            let (begin, end) = (from.max(corner), (from + dash).min(length - corner));
            if end > begin {
                parts.push((begin, end));
            }
            from += 2.0 * dash;
        }
    }
    parts.push((length - corner, length));
    let mut joined: Vec<(f64, f64)> = Vec::new();
    for (begin, end) in parts {
        let begin = (begin * scale - 0.5).ceil() / scale;
        let end = (end * scale + 0.5).floor() / scale;
        match joined.last_mut() {
            Some(last) if last.1 >= begin => last.1 = last.1.max(end),
            _ => joined.push((begin, end)),
        }
    }
    joined
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dashes_are_those_of_the_board_jr3() {
        let across = dashes(536.0, 1.5, 4.5, 2.0);
        assert_eq!(across[..3], [(0.0, 5.0), (9.0, 14.0), (18.0, 23.0)]);
        let down = dashes(206.0, 1.5, 4.5, 2.0);
        assert_eq!(down[..3], [(0.0, 3.0), (6.0, 11.0), (15.0, 20.0)]);
        for length in [0.0, 1.0, 4.0, 9.0, 15.5, 206.0, 1440.0] {
            let all = dashes(length, 1.5, 4.5, 2.0);
            assert_eq!((all[0].0, all.last().unwrap().1), (0.0, length), "{length}");
        }
    }

    const DISPLAY: Area = Area {
        x: 1440.0,
        y: -100.0,
        width: 1920.0,
        height: 1080.0,
    };

    #[test]
    fn a_box_is_drawn_from_all_four_corners_jr3() {
        let wanted = Area::new(1500.0, 10.0, 200.0, 90.0);
        for (from, to) in [
            ((1500.0, 10.0), (1700.0, 100.0)),
            ((1700.0, 10.0), (1500.0, 100.0)),
            ((1500.0, 100.0), (1700.0, 10.0)),
            ((1700.0, 100.0), (1500.0, 10.0)),
        ] {
            assert_eq!(between(from, to, DISPLAY), wanted);
        }
        let beyond = between((1500.0, 10.0), (9000.0, -9000.0), DISPLAY);
        assert_eq!(beyond, Area::new(1500.0, -100.0, 1860.0, 110.0));
    }

    #[test]
    fn less_than_four_units_are_a_click_jr7() {
        let moved = |by: f64| is_click(&[(10.0, 10.0), (10.0 + by, 10.0)]);
        assert!(moved(0.0) && moved(3.0) && moved(3.99) && !moved(4.0) && !moved(5.0));
        // The way counts, and not only its end.
        assert!(!is_click(&[(10.0, 10.0), (40.0, 10.0), (10.0, 10.0)]));
        assert!(is_click(&[]));
    }

    #[test]
    fn every_handle_changes_its_own_edges_jr10() {
        let area = Area::new(1500.0, 100.0, 200.0, 100.0);
        for (place, hold) in handles(area) {
            assert_eq!(hold_at(area, place, 8.0), Some(hold));
            let Hold::Edge(x, y) = hold else {
                unreachable!()
            };
            let next = moved(area, hold, (10.0, 20.0), DISPLAY);
            let edges = |area: Area| [area.x, area.y, area.right(), area.bottom()];
            let by = [
                if x == -1 { 10.0 } else { 0.0 },
                if y == -1 { 20.0 } else { 0.0 },
                if x == 1 { 10.0 } else { 0.0 },
                if y == 1 { 20.0 } else { 0.0 },
            ];
            let before = edges(area);
            let wanted: Vec<f64> = before.iter().zip(by).map(|(edge, by)| edge + by).collect();
            assert_eq!(edges(next).to_vec(), wanted, "{hold:?}");
        }
        assert_eq!(hold_at(area, (1600.0, 150.0), 8.0), Some(Hold::Whole));
        assert_eq!(hold_at(area, (1600.0, 260.0), 8.0), None);
        // The whole area stops at the display, and an edge that is pulled too far turns the area over.
        let far = moved(area, Hold::Whole, (9000.0, -9000.0), DISPLAY);
        assert_eq!(far, Area::new(3160.0, -100.0, 200.0, 100.0));
        let turned = moved(area, Hold::Edge(1, 0), (-250.0, 0.0), DISPLAY);
        assert_eq!(turned, Area::new(1450.0, 100.0, 50.0, 100.0));
    }

    #[test]
    fn a_picture_is_at_most_1568_pixels_long_jr15() {
        assert_eq!(fitted(1072, 412, LONGEST), (1072, 412));
        assert_eq!(fitted(2880, 1800, LONGEST), (1568, 980));
        assert_eq!(fitted(900, 5000, LONGEST), (282, 1568));
        assert_eq!(fitted(100_000, 1, LONGEST), (1568, 1));
    }

    #[test]
    fn a_smaller_picture_keeps_its_colors_jr15() {
        let bytes = (0..8 * 4).flat_map(|at| {
            if at % 2 == 0 {
                [255, 0, 0, 255]
            } else {
                [0, 0, 255, 255]
            }
        });
        let striped = Pixels {
            width: 8,
            height: 4,
            bytes: bytes.collect(),
        };
        let small = striped.scaled(4, 2);
        assert_eq!((small.width, small.height, small.bytes.len()), (4, 2, 32));
        assert!(
            small
                .bytes
                .as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| *pixel == [128, 0, 128, 255])
        );
        assert_eq!(striped.scaled(8, 4), striped);
        // An empty pixel gives no color to its neighbor.
        let half = Pixels {
            width: 2,
            height: 1,
            bytes: vec![200, 100, 50, 255, 0, 0, 0, 0],
        };
        assert_eq!(half.scaled(1, 1).bytes, [200, 100, 50, 128]);
    }

    #[test]
    fn everything_outside_of_a_star_is_removed_jr4() {
        let (center, count) = (50.0, 10);
        let star: Vec<Point> = (0..count)
            .map(|at| {
                let turn = std::f64::consts::TAU * f64::from(at) / f64::from(count);
                let far = if at % 2 == 0 { 45.0 } else { 18.0 };
                (center + far * turn.cos(), center + far * turn.sin())
            })
            .collect();
        let mut picture = Pixels {
            width: 100,
            height: 100,
            bytes: vec![255; 40_000],
        };
        picture.keep_inside(&star);
        let seen = |x: usize, y: usize| picture.bytes[(y * 100 + x) * 4 + 3] == 255;
        assert!(seen(50, 50) && seen(90, 50) && seen(60, 50));
        assert!(!seen(0, 0) && !seen(99, 50) && !seen(80, 70) && !seen(50, 20));
        let kept = (0..10_000).filter(|at| seen(at % 100, at / 100)).count() as f64;
        let wanted =
            0.5 * f64::from(count) * 45.0 * 18.0 * (std::f64::consts::TAU / f64::from(count)).sin();
        assert!((kept - wanted).abs() < 30.0, "{kept} {wanted}");
    }

    #[test]
    fn a_free_line_follows_its_area_jr10() {
        let line = [(0.0, 0.0), (10.0, 5.0), (5.0, 10.0)];
        let from = Area::new(0.0, 0.0, 10.0, 10.0);
        let next = stretched(&line, from, Area::new(100.0, 50.0, 20.0, 10.0));
        assert_eq!(next, [(100.0, 50.0), (120.0, 55.0), (110.0, 60.0)]);
        assert_eq!(stretched(&line, from, from), line);
    }

    #[test]
    fn a_free_line_has_an_area_around_it_jr4() {
        let line = [(1500.0, 10.0), (1600.0, 60.0), (1450.0, 40.0)];
        assert_eq!(around(&line, DISPLAY), Area::new(1450.0, 10.0, 150.0, 50.0));
    }
}
