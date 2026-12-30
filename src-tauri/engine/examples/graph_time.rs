use engine::{Above, Row, Stop, View, paste};
use std::time::{Duration, Instant};
fn main() {
    for text in std::env::args().skip(1) {
        let stop = Stop::after(Duration::from_secs(20));
        let above = Above::default();
        let row = Row {
            id: 1,
            above: &above,
            degrees: false,
            stop: &stop,
        };
        let statement = row.read(&paste(&text).concat()).unwrap().unwrap();
        let drawing = row.drawing(&statement).unwrap();
        for half in [0.01, 1.0, 11.0, 500.0] {
            for step in [2.0, 6.0] {
                let view = View {
                    left: -half,
                    right: half,
                    bottom: -half,
                    top: half,
                    width: 880.0,
                    height: 880.0,
                    step,
                };
                let begin = Instant::now();
                let plot = drawing.plot(&view, &stop);
                println!(
                    "{text:<16} {half:>6} step {step}: {:>7.1} ms, {} lines, {} points, {} areas, {} dots",
                    begin.elapsed().as_secs_f64() * 1e3,
                    plot.lines.len(),
                    plot.lines.iter().map(|l| l.points.len()).sum::<usize>(),
                    plot.areas.len(),
                    plot.dots.len()
                );
            }
        }
    }
}
