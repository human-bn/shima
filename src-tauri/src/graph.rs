use std::{
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use engine::{Drawing, Math, Plot, Spot, Stop, View};
use serde::{Deserialize, Serialize};

/// A curve that needs longer is drawn as far as it is known.
const LONGEST: Duration = Duration::from_secs(2);

/// The part of the plane that the graph shows, as the page tells it.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Seen {
    left: f64,
    right: f64,
    bottom: f64,
    top: f64,
    width: f64,
    height: f64,
    step: f64,
}

/// The largest picture. A larger one could only come from a fault of the page.
const LARGEST: f64 = 20_000.0;

impl Seen {
    fn view(self) -> Option<View> {
        let fits = |size: f64| (1.0..=LARGEST).contains(&size);
        (fits(self.width) && fits(self.height) && self.step >= 0.5).then_some(View {
            left: self.left,
            right: self.right,
            bottom: self.bottom,
            top: self.top,
            width: self.width,
            height: self.height,
            step: self.step,
        })
    }
}

/// A place on a curve as the graph shows and copies it.
#[derive(Debug, Serialize)]
pub struct Point {
    x: f64,
    y: f64,
    text: String,
    copy: String,
}

impl From<Spot> for Point {
    fn from(spot: Spot) -> Self {
        Self {
            x: spot.x,
            y: spot.y,
            text: spot.text,
            copy: spot.copy,
        }
    }
}

/// Lets a newer question of the same kind stop the older one.
#[derive(Default)]
struct Latest(Mutex<Arc<AtomicBool>>);

impl Latest {
    fn next(&self) -> Stop {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        last.store(true, Ordering::Relaxed);
        *last = Arc::new(AtomicBool::new(false));
        Stop::with(last.clone(), LONGEST)
    }
}

#[derive(Default)]
pub struct Graph {
    lines: Latest,
    points: Latest,
    value: Latest,
}

/// The rows of a sheet that can be drawn, without those that the user has hidden.
fn shown(math: &Math, hidden: &[u64], stop: &Stop) -> Vec<(u64, Arc<Drawing>)> {
    let mut all = math.drawings(stop);
    all.retain(|(id, _)| !hidden.contains(id));
    all
}

impl Graph {
    /// Everything that the rows draw, in the order of the rows, as one block of numbers.
    pub fn lines(&self, math: &Math, hidden: &[u64], seen: Seen) -> Vec<u8> {
        let stop = self.lines.next();
        let Some(view) = seen.view() else {
            return Vec::new();
        };
        let rows = shown(math, hidden, &stop);
        let next = Mutex::new(rows.iter().enumerate());
        let done = Mutex::new(vec![Plot::default(); rows.len()]);
        let hold = |place: usize, plot: Plot| {
            done.lock().unwrap_or_else(PoisonError::into_inner)[place] = plot;
        };
        let work = |stop: Stop| {
            loop {
                let row = next.lock().unwrap_or_else(PoisonError::into_inner).next();
                let Some((place, (_, drawing))) = row else {
                    return;
                };
                hold(place, drawing.plot(&view, &stop));
            }
        };
        // One or two curves are ready before another thread has begun.
        let helpers = if rows.len() > 2 {
            thread::available_parallelism().map_or(0, |count| count.get().clamp(1, 4) - 1)
        } else {
            0
        };
        thread::scope(|scope| {
            for _ in 0..helpers {
                let stop = stop.clone();
                scope.spawn(|| work(stop));
            }
            work(stop.clone());
        });
        let plots = done.into_inner().unwrap_or_else(PoisonError::into_inner);
        let mut block = Block::default();
        block.count(rows.len());
        for ((id, _), plot) in rows.iter().zip(&plots) {
            block.row(*id, plot);
        }
        block.0
    }

    pub fn points(&self, math: &Math, hidden: &[u64], id: u64, seen: Seen) -> Vec<Point> {
        let stop = self.points.next();
        let Some(view) = seen.view() else {
            return Vec::new();
        };
        let rows = shown(math, hidden, &stop);
        let Some((_, own)) = rows.iter().find(|(other, _)| *other == id) else {
            return Vec::new();
        };
        let others: Vec<&Drawing> = rows
            .iter()
            .filter(|(other, _)| *other != id)
            .map(|(_, drawing)| &**drawing)
            .collect();
        let found = own.points(&others, &view, &stop);
        found.into_iter().map(Point::from).collect()
    }

    pub fn value(&self, math: &Math, id: u64, at: (f64, f64), seen: Seen) -> Option<Point> {
        let stop = self.value.next();
        let view = seen.view()?;
        let rows = math.drawings(&stop);
        let (_, own) = rows.iter().find(|(other, _)| *other == id)?;
        own.value(&view, at.0, at.1, &stop).map(Point::from)
    }
}

/// Numbers for the page, each with four bytes. This is much faster than text.
///
/// The count of rows comes first. Each row has its number in two parts, whether it is whole, and the
/// counts of its lines, dots and areas. Each line has whether it is dashed and its count of points,
/// each area only the count, and each point its two places.
#[derive(Default)]
struct Block(Vec<u8>);

impl Block {
    fn count(&mut self, count: usize) {
        let count = u32::try_from(count).unwrap_or(0);
        self.0.extend(count.to_le_bytes());
    }

    fn points(&mut self, points: &[[f32; 2]]) {
        for number in points.iter().flatten() {
            self.0.extend(number.to_le_bytes());
        }
    }

    fn row(&mut self, id: u64, plot: &Plot) {
        self.0.extend(id.to_le_bytes());
        self.count(usize::from(plot.whole));
        self.count(plot.lines.len());
        self.count(plot.dots.len());
        self.count(plot.areas.len());
        for line in &plot.lines {
            self.count(usize::from(line.dashed));
            self.count(line.points.len());
            self.points(&line.points);
        }
        self.points(&plot.dots);
        for area in &plot.areas {
            self.count(area.len());
            self.points(area);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{sync::mpsc::channel, time::Instant};

    use engine::Line;

    use super::*;

    fn seen(half: f64) -> Seen {
        Seen {
            left: -half,
            right: half,
            bottom: -half,
            top: half,
            width: 880.0,
            height: 880.0,
            step: 2.0,
        }
    }

    fn math(texts: &[String]) -> Math {
        let (sender, reports) = channel();
        let math = Math::new(move |report| sender.send(report.len()).unwrap());
        let lines = (1..).zip(texts).map(|(id, text)| Line {
            id,
            text: text.clone(),
        });
        math.set(lines.collect(), false, 1);
        let mut open = texts.len();
        while open > 0 {
            open -= reports.recv_timeout(Duration::from_secs(10)).unwrap();
        }
        math
    }

    #[test]
    fn twenty_curves_are_ready_within_a_picture_gr12() {
        let texts: Vec<String> = (0..20)
            .map(|n| {
                format!(
                    "y={}\\sin\\left({}x\\right)+\\frac{{x^{{2}}}}{{{}}}",
                    n % 5 + 1,
                    n % 7 + 1,
                    n + 10
                )
            })
            .collect();
        let math = math(&texts);
        let graph = Graph::default();
        graph.lines(&math, &[], seen(11.0));
        let mut times: Vec<u128> = (0..40)
            .map(|n| {
                let begin = Instant::now();
                let block = graph.lines(&math, &[], seen(11.0 + f64::from(n) / 100.0));
                assert_eq!(block[..4], 20u32.to_le_bytes());
                begin.elapsed().as_millis()
            })
            .collect();
        times.sort_unstable();
        let limit = if cfg!(debug_assertions) { 400 } else { 16 };
        assert!(times[38] < limit, "{times:?}");
    }

    #[test]
    fn hidden_rows_draw_nothing_and_have_no_crossings_gr1() {
        let math = math(&["y=2x+1".into(), "y=x^{2}-4".into(), "5".into()]);
        let graph = Graph::default();
        let count = |hidden: &[u64]| graph.lines(&math, hidden, seen(11.0))[0];
        assert_eq!((count(&[]), count(&[1]), count(&[1, 2])), (2, 1, 0));
        let points = |hidden: &[u64]| graph.points(&math, hidden, 2, seen(11.0)).len();
        assert_eq!((points(&[]), points(&[1]), points(&[2])), (5, 3, 0));
        let read = graph.value(&math, 2, (560.0, 240.0), seen(11.0)).unwrap();
        assert_eq!(read.text, "(3, 5)");
    }

    #[test]
    fn a_wrong_view_draws_nothing_gr12() {
        let math = math(&["y=x".into()]);
        let graph = Graph::default();
        for (width, step) in [(0.0, 2.0), (f64::NAN, 2.0), (1e9, 2.0), (880.0, 0.0)] {
            let wrong = Seen {
                width,
                step,
                ..seen(11.0)
            };
            assert!(graph.lines(&math, &[], wrong).is_empty());
        }
        let same = Seen {
            right: -11.0,
            ..seen(11.0)
        };
        assert_eq!(graph.lines(&math, &[], same)[..4], 1u32.to_le_bytes());
    }
}
