use engine::{Above, Drawing, Plot, Row, Spot, Stop, View, paste};
use std::time::{Duration, Instant};

const WIDTH: f64 = 880.0;
const HEIGHT: f64 = 880.0;

fn view(half: f64) -> View {
    View {
        left: -half,
        right: half,
        bottom: -half,
        top: half,
        width: WIDTH,
        height: HEIGHT,
        step: 2.0,
    }
}

fn long() -> Stop {
    Stop::after(Duration::from_secs(10))
}

/// The drawings of a sheet, one for each row.
fn sheet(rows: &[&str]) -> Vec<Drawing> {
    let stop = long();
    let mut above = Above::default();
    let mut found = Vec::new();
    for (id, text) in (1..).zip(rows) {
        let latex = if text.contains('\\') {
            (*text).to_owned()
        } else {
            paste(text).concat()
        };
        let row = Row {
            id,
            above: &above,
            degrees: false,
            stop: &stop,
        };
        let statement = row.read(&latex).expect("a row").expect("something");
        let (outcome, effect) = row.outcome(&statement).expect("an answer");
        found.push(if outcome.drawn {
            row.drawing(&statement).expect("a drawing")
        } else {
            Drawing::default()
        });
        above.apply(&effect);
    }
    found
}

fn plot(text: &str, half: f64) -> Plot {
    let drawing = sheet(&[text]).remove(0);
    assert!(!drawing.is_empty(), "{text} has no drawing");
    drawing.plot(&view(half), &long())
}

/// The numbers behind a point of the picture.
fn at(point: [f32; 2], half: f64) -> (f64, f64) {
    let scale = 2.0 * half / WIDTH;
    (
        f64::from(point[0]) * scale - half,
        half - f64::from(point[1]) * scale,
    )
}

fn points(plot: &Plot) -> impl Iterator<Item = [f32; 2]> {
    plot.lines
        .iter()
        .flat_map(|line| line.points.iter().copied())
}

fn seen(point: &[f32; 2]) -> bool {
    (0.0..=WIDTH as f32).contains(&point[0]) && (0.0..=HEIGHT as f32).contains(&point[1])
}

#[test]
fn functions_go_through_their_values_gr1() {
    type Function = fn(f64) -> f64;
    let known: [(&str, Function); 10] = [
        ("y=2x+1", |x| 2.0 * x + 1.0),
        ("y=x^2-4", |x| x * x - 4.0),
        ("y=3sin(x)", |x| 3.0 * x.sin()),
        ("x^3-x", |x| x * x * x - x),
        ("y=e^x", f64::exp),
        ("y=abs(x)", f64::abs),
        ("y=1/x", |x| 1.0 / x),
        ("y=sqrt(x)", f64::sqrt),
        ("y=ln(x)", f64::ln),
        ("x+y=5", |x| 5.0 - x),
    ];
    for half in [0.5, 11.0, 300.0] {
        for (text, value) in known {
            let plot = plot(text, half);
            assert!(plot.whole);
            let mut count = 0;
            for point in points(&plot).filter(seen) {
                let (x, y) = at(point, half);
                let point_size = 2.0 * half / WIDTH;
                // The place along the way can be wrong by the rounding of a point, and steep lines show it.
                let near = [-0.02, 0.0, 0.02].map(|away| value(x + away * point_size));
                let (low, high) = (
                    near.iter().copied().fold(f64::INFINITY, f64::min),
                    near.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                );
                assert!(
                    y >= low - 0.05 * point_size && y <= high + 0.05 * point_size,
                    "{text} at {x}: {y}, not {}",
                    value(x)
                );
                count += 1;
            }
            let places = (0..100).map(|n| half * (f64::from(n) / 50.0 - 0.99));
            let expected = places.filter(|x| value(*x).abs() < half).count();
            assert!(
                count >= 3 * expected,
                "{text} has only {count} points at {half}"
            );
        }
    }
}

/// How far apart two neighbors of a line are, in points of the display.
fn longest_step(plot: &Plot) -> f32 {
    let steps = plot.lines.iter().flat_map(|line| line.points.windows(2));
    steps
        .filter(|pair| seen(&pair[0]) || seen(&pair[1]))
        .map(|pair| (pair[0][1] - pair[1][1]).abs())
        .fold(0.0, f32::max)
}

#[test]
fn no_false_upright_line_stands_at_a_jump_gr10() {
    for half in [0.1, 2.0, 11.0, 60.0, 1000.0] {
        for text in [
            "y=1/x",
            "y=tan(x)",
            "y=1/(x-1)",
            "y=floor(x)",
            "y=x/abs(x)",
            "y=ln(abs(x))",
        ] {
            let plot = plot(text, half);
            for line in &plot.lines {
                let (mut low, mut high) = (f32::MAX, f32::MIN);
                for point in line.points.iter().filter(|point| seen(point)) {
                    low = low.min(point[1]);
                    high = high.max(point[1]);
                }
                let crosses = line.points.windows(2).any(|pair| {
                    let jump = |a: f32, b: f32| a < 0.0 && b > HEIGHT as f32;
                    jump(pair[0][1], pair[1][1]) || jump(pair[1][1], pair[0][1])
                });
                // With a hundred waves in the picture, a real wave is as steep as a false line.
                assert!(
                    !crosses || (text == "y=tan(x)" && half > 100.0),
                    "{text} at {half}"
                );
            }
        }
        let steps = plot("y=floor(x)", half);
        if half < 100.0 {
            assert!(longest_step(&steps) < 0.5, "floor at {half}");
        }
    }
    let half = 2.0;
    let line = plot("y=1/x", half);
    assert_eq!(line.lines.len(), 2);
}

#[test]
fn difficult_curves_are_drawn_in_time_gr7_gr12() {
    for text in [
        "y=1/x",
        "y=tan(x)",
        "y=sin(1/x)",
        "y=sqrt(x)",
        "y=abs(x)",
        "y=x^(1/3)",
        "x^2+y^2=0",
        "y=x^x",
        "y=sin(x^2)",
        "y=e^(-x^2)",
        "y=ln(x)",
        "x^2+y^2=25",
        "xy=1",
        "sin(xy)=0.5",
        "x^3+y^3=6xy",
        "y^2=x^3-x",
        "(x-y)^2=0",
        "x^2=y^2",
        "abs(x)+abs(y)=4",
        "tan(xy)=1",
        "y=x^1000",
        "y=1000^x",
        "sin(x)=cos(y)",
        "sin(x^2+y^2)=0",
        "y=floor(x)",
        "y=x sin(1/x)",
    ] {
        for half in [0.01, 1.0, 11.0, 500.0] {
            let drawing = sheet(&[text]).remove(0);
            let begin = Instant::now();
            let plot = drawing.plot(&view(half), &Stop::after(Duration::from_secs(2)));
            let time = begin.elapsed().as_millis();
            // Hundreds of lines at each place are drawn as far as they are known after two seconds.
            let endless = text == "tan(xy)=1" && half > 5.0;
            let limit = if endless { 2_020 } else { 150 };
            let limit = if cfg!(debug_assertions) {
                20 * limit
            } else {
                limit
            };
            assert!(
                (plot.whole || endless) && time < limit,
                "{text} at {half}: {time} ms"
            );
        }
    }
}

#[test]
fn equations_with_both_letters_are_drawn_gr7() {
    let circle = plot("x^2+y^2=25", 11.0);
    assert_eq!(circle.lines.len(), 1, "the circle is one line");
    for point in points(&circle) {
        let (x, y) = at(point, 11.0);
        assert!((x.hypot(y) - 5.0).abs() < 0.003, "{x}, {y}");
    }
    let single = plot("x^2+y^2=0", 11.0);
    assert!(single.lines.is_empty());
    assert!(!single.dots.is_empty());
    for dot in &single.dots {
        let (x, y) = at(*dot, 11.0);
        assert!(x.hypot(y) < 0.05, "{x}, {y}");
    }
    let double = plot("(x-y)^2=0", 11.0);
    assert!(double.dots.len() > 300);
    for dot in &double.dots {
        let (x, y) = at(*dot, 11.0);
        assert!((x - y).abs() < 0.001);
    }
    // A pole of the formula is no line.
    let poles = plot("1/(x-y)=0", 11.0);
    assert!(poles.lines.is_empty() && poles.dots.is_empty());
    let hyperbola = plot("xy=1", 11.0);
    assert_eq!(hyperbola.lines.len(), 2);
}

#[test]
fn equations_with_one_letter_are_upright_lines_gr9() {
    let places = |plot: &Plot, half: f64| -> Vec<f64> {
        let mut found: Vec<f64> = plot
            .lines
            .iter()
            .map(|line| {
                assert!(
                    line.points
                        .iter()
                        .all(|point| point[0] == line.points[0][0])
                );
                at(line.points[0], half).0
            })
            .collect();
        found.sort_by(f64::total_cmp);
        found
    };
    let known = |text: &str, half: f64, wanted: &[f64]| {
        let found = places(&plot(text, half), half);
        assert_eq!(found.len(), wanted.len(), "{text}: {found:?}");
        for (one, two) in found.iter().zip(wanted) {
            assert!((one - two).abs() < half / 400.0, "{text}: {found:?}");
        }
    };
    known("x^2-9=0", 11.0, &[-3.0, 3.0]);
    known("x=3", 11.0, &[3.0]);
    known("x^2=0", 11.0, &[0.0]);
    let quarter = std::f64::consts::FRAC_PI_4;
    known("tan(x)=1", 3.0, &[-3.0 * quarter, quarter]);
    for half in [1.0, 2.5, 7.0] {
        let step = std::f64::consts::PI / 10.0;
        let most = (half / step).floor() as i32;
        let wanted: Vec<f64> = (-most..=most).map(|n| f64::from(n) * step).collect();
        known("sin(10x)=0", half, &wanted);
    }
    let flat = plot("y^2=4", 11.0);
    assert_eq!(flat.lines.len(), 2);
    assert!(
        flat.lines[0]
            .points
            .iter()
            .all(|point| point[1] == flat.lines[0].points[0][1])
    );
}

fn covered(plot: &Plot, x: f64, y: f64, half: f64) -> bool {
    let place = [
        ((x + half) / (2.0 * half) * WIDTH) as f32,
        ((half - y) / (2.0 * half) * HEIGHT) as f32,
    ];
    plot.areas.iter().any(|area| {
        let mut inside = false;
        for n in 0..area.len() {
            let (a, b) = (area[n], area[(n + 1) % area.len()]);
            if (a[1] > place[1]) != (b[1] > place[1])
                && place[0] < (b[0] - a[0]) * (place[1] - a[1]) / (b[1] - a[1]) + a[0]
            {
                inside = !inside;
            }
        }
        inside
    })
}

#[test]
fn inequalities_are_shaded_gr5() {
    type Rule = fn(f64, f64) -> bool;
    let known: [(&str, bool, Rule); 8] = [
        ("y>x^2-4", true, |x, y| y > x * x - 4.0),
        ("y<=x+1", false, |x, y| y <= x + 1.0),
        ("y<2sin(x)", true, |x, y| y < 2.0 * x.sin()),
        ("y>=1/x", false, |x, y| y >= 1.0 / x),
        ("x^2+y^2<25", true, |x, y| x * x + y * y < 25.0),
        ("x>3", true, |x, _| x > 3.0),
        ("-2<=x<4", true, |x, _| (-2.0..4.0).contains(&x)),
        ("1<y<3", true, |_, y| 1.0 < y && y < 3.0),
    ];
    for (text, dashed, rule) in known {
        let plot = plot(text, 11.0);
        assert!(
            plot.lines.iter().any(|line| line.dashed) == dashed,
            "{text}"
        );
        for n in 0..60 {
            for m in 0..60 {
                let (x, y) = (f64::from(n) * 0.3613 - 10.7, f64::from(m) * 0.3571 - 10.6);
                let away = 0.03;
                let near = [(-away, 0.0), (away, 0.0), (0.0, away), (0.0, -away)];
                let border = near
                    .iter()
                    .any(|(right, up)| rule(x + right, y + up) != rule(x, y));
                assert!(
                    border || covered(&plot, x, y, 11.0) == rule(x, y),
                    "{text} at {x}, {y}"
                );
            }
        }
    }
    let both = plot("-2<=x<4", 11.0);
    assert_eq!(both.lines.len(), 2);
    assert_eq!(both.lines.iter().filter(|line| line.dashed).count(), 1);
}

fn texts(spots: &[Spot]) -> Vec<String> {
    let mut spots = spots.to_vec();
    spots.sort_by(|one, two| (one.x, one.y).partial_cmp(&(two.x, two.y)).unwrap());
    spots.into_iter().map(|spot| spot.text).collect()
}

#[test]
fn points_are_the_numbers_of_the_solver_gr3_gr8() {
    let spots = |rows: &[&str], half: f64| {
        let all = sheet(rows);
        let (own, others) = all.split_last().unwrap();
        texts(&own.points(&others.iter().collect::<Vec<_>>(), &view(half), &long()))
    };
    assert_eq!(
        spots(&["y=2x+1", "y=x^2-4"], 11.0),
        [
            "(−2, 0)",
            "(−1.44949, −1.89898)",
            "(0, −4)",
            "(2, 0)",
            "(3.44949, 7.89898)"
        ]
    );
    assert_eq!(spots(&["x^2+y^2=25", "x=3"], 11.0), ["(3, −4)", "(3, 4)"]);
    assert_eq!(spots(&["y=x^3"], 11.0), ["(0, 0)"]);
    assert_eq!(spots(&["y=x^4+1"], 11.0), ["(0, 1)"]);
    assert_eq!(
        spots(&["y=abs(x)-1"], 11.0),
        ["(−1, 0)", "(0, −1)", "(1, 0)"]
    );
    assert_eq!(
        spots(&["y=2-abs(x-3)"], 11.0),
        ["(1, 0)", "(3, 2)", "(5, 0)"]
    );
    assert_eq!(
        spots(&["y=abs(x^2-4)"], 11.0),
        ["(−2, 0)", "(0, 4)", "(2, 0)"]
    );
    assert_eq!(spots(&["y=1/x^2"], 11.0), Vec::<String>::new());
    assert_eq!(spots(&["y=sqrt(x)"], 11.0), ["(0, 0)"]);
    assert_eq!(spots(&["y=sqrt(3-x)"], 11.0), ["(3, 0)"]);
    assert_eq!(spots(&["y=sqrt(x-sqrt(2))"], 11.0), ["(1.41421, 0)"]);
    assert_eq!(
        spots(&["y=sqrt(9-x^2)"], 11.0),
        ["(−3, 0)", "(0, 3)", "(3, 0)"]
    );
    assert_eq!(
        spots(&["y=x sqrt(x)-x"], 11.0),
        ["(0, 0)", "(0.444444, −0.148148)", "(1, 0)"]
    );
    assert_eq!(spots(&["y=x+abs(x)/2"], 11.0), ["(0, 0)"]);
    assert_eq!(spots(&["x+y=5", "x-y=1"], 11.0), ["(1, 0)", "(3, 2)"]);
    assert_eq!(spots(&["y=1/x"], 11.0), Vec::<String>::new());
    assert_eq!(
        spots(&["sin(10x)=0"], 1.0),
        [
            "−0.942478",
            "−0.628319",
            "−0.314159",
            "0",
            "0.314159",
            "0.628319",
            "0.942478"
        ]
    );
    assert_eq!(
        spots(&["y=sin(x)"], 3.5),
        [
            "(−3.14159, 0)",
            "(−1.5708, −1)",
            "(0, 0)",
            "(1.5708, 1)",
            "(3.14159, 0)"
        ]
    );
    assert_eq!(spots(&["x^2+y^2=25", "x^2-y^2=7"], 11.0).len(), 6);
}

/// The answers of the rows themselves, each with its letters and numbers.
fn answers(rows: &[String]) -> Vec<Vec<(Option<String>, Vec<f64>)>> {
    let (sender, reports) = std::sync::mpsc::channel();
    let math = engine::Math::new(move |report| sender.send(report).unwrap());
    let lines = (0..).zip(rows).map(|(id, text)| engine::Line {
        id,
        text: paste(text).concat(),
    });
    let mut open = math.set(lines.collect(), false, 1).len();
    let mut found = vec![Vec::new(); rows.len()];
    while open > 0 {
        for one in reports.recv_timeout(Duration::from_secs(20)).unwrap() {
            open -= 1;
            if let engine::Answer::Values(groups) = one.outcome.answer {
                found[one.id as usize] = groups
                    .into_iter()
                    .map(|group| {
                        let values = group.values.iter();
                        let numbers = values.map(|value| match value {
                            engine::Part::Value(shown) => shown.copy.parse().unwrap(),
                            engine::Part::Undefined => f64::NAN,
                        });
                        (group.name, numbers.collect())
                    })
                    .collect();
            }
        }
    }
    found
}

#[test]
fn the_crossing_of_ten_systems_is_their_answer_gr8() {
    for rows in [
        ["x+y=5", "x-y=1"],
        ["2x+3y=7", "x-y=0.5"],
        ["x+y=1", "3x-2y=4"],
        ["y-2x=1", "x+y=2"],
        ["0.1x+0.2y=0.3", "x-3y=1"],
        ["x/3+y/7=1", "x-y=2"],
        ["5x-4y=3", "7x+2y=-6"],
        ["4x=12+y", "x+y=1"],
        ["x+y=sqrt(2)", "x-y=pi"],
        ["8x=3y+1", "y-2x=2.5"],
    ] {
        let texts = rows.map(str::to_owned);
        let answer = answers(&texts).pop().unwrap();
        let number = |name: &str| {
            let group = answer.iter().find(|(own, _)| own.as_deref() == Some(name));
            group.unwrap_or_else(|| panic!("{rows:?} {answer:?}")).1[0]
        };
        let (x, y) = (number("x"), number("y"));
        let all = sheet(&rows);
        let (own, others) = all.split_last().unwrap();
        let spots = own.points(&others.iter().collect::<Vec<_>>(), &view(11.0), &long());
        let same = |spot: &Spot| (spot.x - x).abs() < 1e-12 && (spot.y - y).abs() < 1e-12;
        assert!(spots.iter().any(same), "{rows:?} {x} {y}");
    }
}

#[test]
fn a_hundred_places_on_ten_curves_have_the_value_of_the_engine_gr2() {
    let view = View {
        step: 1.0,
        ..view(11.0)
    };
    for formula in [
        "2x+1",
        "x^2-4",
        "3sin(x)",
        "x^3/40",
        "sqrt(x+12)",
        "ln(x+12)",
        "5/(x+20)",
        "abs(x)-3",
        "e^(x/8)",
        "tan(x/9)",
    ] {
        let drawing = sheet(&[&format!("y={formula}")]).remove(0);
        let read: Vec<Spot> = (0..100)
            .map(|place| {
                let column = (f64::from(place) + 0.5) / 100.0 * WIDTH;
                let spot = drawing.value(&view, column, HEIGHT / 2.0, &long());
                let spot = spot.unwrap_or_else(|| panic!("{formula} at {column}"));
                assert!(((spot.x + 11.0) / 22.0 * WIDTH - column).abs() < 1.0);
                spot
            })
            .collect();
        let rows: Vec<String> = read
            .iter()
            .map(|spot| formula.replace('x', &format!("({:.9})", spot.x)))
            .collect();
        for ((spot, row), answer) in read.iter().zip(&rows).zip(answers(&rows)) {
            let value = answer[0].1[0];
            let away = (value - spot.y).abs();
            assert!(
                away < 1e-10 * value.abs().max(1.0),
                "{row} {} {value}",
                spot.y
            );
        }
    }
}

#[test]
fn a_value_on_a_curve_is_that_of_the_engine_gr2() {
    let view = View {
        step: 1.0,
        ..view(11.0)
    };
    let read = |text: &str, x: f64, y: f64| {
        let drawing = sheet(&[text]).remove(0);
        let column = (x + 11.0) / 22.0 * WIDTH;
        let line = (11.0 - y) / 22.0 * HEIGHT;
        drawing
            .value(&view, column, line, &long())
            .map(|spot| spot.text)
    };
    assert_eq!(read("y=x^2-4", 3.0, 5.0).unwrap(), "(3, 5)");
    assert_eq!(read("y=3sin(x)", 1.0, 2.5).unwrap(), "(1, 2.52441)");
    assert_eq!(read("x=y^2", 4.0, 2.0).unwrap(), "(4, 2)");
    assert_eq!(read("y=ln(x)", -3.0, 0.0), None);
}

#[test]
fn rows_with_values_from_above_use_them_mr17() {
    let last = |rows: &[&str]| sheet(rows).pop().unwrap();
    let height = |drawing: &Drawing, x: f64| {
        let plot = drawing.plot(&view(11.0), &long());
        let mut near: Vec<(f64, f64)> = points(&plot).map(|point| at(point, 11.0)).collect();
        near.sort_by(|one, two| (one.0 - x).abs().total_cmp(&(two.0 - x).abs()));
        near[0].1
    };
    assert!((height(&last(&["k=0.5", "y=kx^2-4"]), 2.0) + 2.0).abs() < 0.03);
    assert!((height(&last(&["x=3", "y=2x+1"]), 1.0) - 3.0).abs() < 0.05);
    let two = last(&["k^2=4", "y=kx"]);
    assert_eq!(two.plot(&view(11.0), &long()).lines.len(), 2);
    assert!(last(&["y=2"]).plot(&view(11.0), &long()).lines.len() == 1);
}

#[test]
fn a_stop_ends_a_drawing_soon_gr12() {
    let drawing = sheet(&["sin(x^2+y^2)=cos(xy)"]).remove(0);
    let stop = Stop::after(Duration::from_millis(5));
    let begin = Instant::now();
    let plot = drawing.plot(&view(500.0), &stop);
    assert!(!plot.whole);
    assert!(begin.elapsed().as_millis() < if cfg!(debug_assertions) { 100 } else { 20 });
}

#[test]
fn the_sheet_gives_the_drawings_of_its_rows_gr6() {
    let (sender, reports) = std::sync::mpsc::channel();
    let math = engine::Math::new(move |report| sender.send(report).unwrap());
    let line = |id, text: &str| engine::Line {
        id,
        text: text.into(),
    };
    let wait = |change: u64| {
        let mut open = 2;
        while open > 0 {
            let report = reports.recv_timeout(Duration::from_secs(5)).unwrap();
            open -= report.iter().filter(|one| one.change == change).count();
        }
    };
    let middle = |math: &engine::Math| {
        let drawings = math.drawings(&long());
        assert_eq!(drawings.iter().map(|(id, _)| *id).collect::<Vec<_>>(), [2]);
        let plot = drawings[0].1.plot(&view(11.0), &long());
        let found = points(&plot).map(|point| at(point, 11.0));
        let near = found.min_by(|one, two| (one.0 - 2.0).abs().total_cmp(&(two.0 - 2.0).abs()));
        near.unwrap().1
    };
    math.set(vec![line(1, "k=0.5"), line(2, "y=kx^{2}-4")], false, 1);
    wait(1);
    assert!((middle(&math) + 2.0).abs() < 0.05);
    math.set(vec![line(1, "k=1"), line(2, "y=kx^{2}-4")], false, 2);
    wait(2);
    assert!(middle(&math).abs() < 0.1);
}
