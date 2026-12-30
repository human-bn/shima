use std::sync::{
    Mutex,
    mpsc::{Sender, channel},
};

use serde_json::{Value, json};
use tauri::{AppHandle, Manager, State, ipc::Channel};

#[cfg(windows)]
use super::icon_clicked;
use super::{HeldShortcut, Ordering, Program, held, on_main, shortcut_pressed, system};
use crate::{
    entrance::{Request, open},
    work::Job,
};

#[derive(Default)]
pub struct Trials {
    orders: Mutex<Option<Channel<Value>>>,
    results: Mutex<Option<Sender<Value>>>,
    job: Mutex<Option<Job>>,
}

impl Trials {
    fn run(&self, order: Value) -> Option<Value> {
        let (sender, receiver) = channel();
        *held(&self.results) = Some(sender);
        held(&self.orders).as_ref()?.send(order).ok()?;
        receiver.recv().ok()
    }
}

#[tauri::command]
pub fn follow_trials(trials: State<Trials>, orders: Channel<Value>) {
    *held(&trials.orders) = Some(orders);
}

#[tauri::command]
pub fn trial_result(trials: State<Trials>, result: Value) {
    if let Some(sender) = held(&trials.results).take() {
        let _ = sender.send(result);
    }
}

fn ask<T: Send + 'static>(
    app: &AppHandle,
    work: impl FnOnce(&AppHandle) -> T + Send + 'static,
) -> Option<T> {
    let (sender, receiver) = channel();
    on_main(app, move |app| {
        let _ = sender.send(work(app));
    });
    receiver.recv().ok()
}

fn state(app: &AppHandle) -> Value {
    let program = app.state::<Program>();
    let (visible, keyboard) = ask(app, system::state).unwrap_or_default();
    #[cfg(target_os = "macos")]
    let active = ask(app, |_| {
        crate::mac::panel::with(crate::mac::panel::Panel::active)
    })
    .flatten()
    .unwrap_or_default();
    #[cfg(target_os = "macos")]
    let present = ask(app, |_| {
        crate::mac::panel::with(crate::mac::panel::Panel::present)
    })
    .flatten()
    .unwrap_or_default();
    #[cfg(windows)]
    let (active, present) = (keyboard, visible);
    json!({
        "active": active,
        "name": app.package_info().name,
        "identifier": app.config().identifier,
        "pageReady": program.ready.load(Ordering::Acquire),
        "shortcut": held(&app.state::<HeldShortcut>()._shortcut).is_some(),
        "open": program.is_open(),
        "visible": visible,
        "present": present,
        "keyboard": keyboard,
    })
}

#[cfg(target_os = "macos")]
mod only_here {
    use std::time::{Duration, Instant};

    use super::*;
    use crate::{
        mac::{icon, measure, panel},
        place::{self, Area},
    };

    fn spots(
        app: &AppHandle,
        view: &str,
        more: Option<(f64, f64)>,
    ) -> Option<(u32, Vec<(Area, f64)>)> {
        let view = view.to_owned();
        ask(app, move |app| {
            let layout = place::layout(system::display(app)?);
            let number = panel::with(panel::Panel::number)?;
            let spot =
                |x: f64, y: f64| Area::new(layout.canvas.x + x, layout.canvas.y + y, 1.0, 1.0);
            let (row, window) = (layout.row, layout.views.get(&view)?.window);
            let middle = row.y + row.height / 2.0;
            let mut spots = vec![
                (spot(row.x + 6.0, middle), 0.5),
                (
                    spot(
                        window.x + window.width / 2.0,
                        window.y + window.height / 2.0,
                    ),
                    0.5,
                ),
            ];
            spots.extend(more.map(|(x, y)| (spot(x, y), -1.0)));
            Some((u32::try_from(number).ok()?, spots))
        })?
    }

    pub fn time_opening(app: &AppHandle, longer: u64, spot: Option<(f64, f64)>) -> Value {
        let first = held(&app.state::<Program>().apps)[0].clone();
        let Some((number, spots)) = spots(app, &first, spot) else {
            return json!({ "error": "no display" });
        };
        let begin = Instant::now();
        let (sender, receiver) = channel();
        on_main(app, move |app| {
            let started = begin.elapsed().as_secs_f64() * 1000.0;
            shortcut_pressed(app);
            let _ = sender.send((started, begin.elapsed().as_secs_f64() * 1000.0));
        });
        let watch = measure::watch(number, &spots, begin, Duration::from_millis(longer));
        let (started, ordered) = receiver.recv().unwrap_or_default();
        json!({ "ms": watch.seen, "looks": watch.looks, "started": started, "ordered": ordered })
    }

    pub fn hold(app: &AppHandle, moment: f64, open: bool, views: Option<[String; 2]>) -> Value {
        ask(app, move |_| {
            panel::with(|panel| panel.hold(moment, open, views));
        });
        ask(app, |_| panel::with(panel::Panel::shown))
            .flatten()
            .unwrap_or_default()
    }

    pub fn window_at(app: &AppHandle, x: f64, y: f64) -> Value {
        let own = ask(app, move |_| {
            panel::with(|panel| {
                panel.pointer_at(x, y);
                panel.number()
            })
        })
        .flatten();
        let begin = Instant::now();
        let mut found = Vec::new();
        while begin.elapsed().as_millis() < 60 {
            let number = ask(app, move |_| measure::window_at(x, y));
            let now = begin.elapsed().as_secs_f64() * 1000.0;
            if found.last().is_none_or(|(_, last)| *last != number) {
                found.push((now, number));
            }
        }
        let (since, number) = found.last().copied().unwrap_or_default();
        json!({ "window": { "number": number, "own": own == number, "since": since } })
    }

    pub fn layout(app: &AppHandle) -> Value {
        json!({ "layout": ask(app, |app| {
            let display = system::display(app)?;
            let layout = place::layout(display);
            Some(json!({ "canvas": layout.canvas, "row": layout.row, "panes": layout.views, "icon": display.icon, "bar": display.bar_size }))
        }).flatten() })
    }

    pub fn click_icon(app: &AppHandle) {
        ask(app, |_| icon::click());
    }

    pub fn theme(app: &AppHandle, light: bool) {
        ask(app, move |app| {
            panel::with(|panel| panel.theme(light));
            super::super::theme_changed(app);
        });
    }

    pub fn copied(app: &AppHandle) -> Option<String> {
        ask(app, |_| crate::mac::clipboard::copied()).flatten()
    }

    pub fn describe_icon(app: &AppHandle) -> Value {
        json!({
            "name": ask(app, |_| icon::name()).flatten(),
            "colored": ask(app, |_| icon::colored()).flatten(),
            "accessory": ask(app, |_| panel::with(panel::Panel::accessory)).flatten(),
        })
    }

    pub fn press(app: &AppHandle, code: u16, letters: String, command: bool) -> Value {
        json!({ "pressed": ask(app, move |_| {
            panel::with(|panel| panel.press(code, &letters, command))
        }) .flatten() })
    }

    thread_local! {
        static BACKDROP: std::cell::RefCell<Option<measure::Backdrop>> =
            const { std::cell::RefCell::new(None) };
    }

    /// Times a key until a spot of the canvas, which was empty before, shows the new app.
    pub fn time_key(app: &AppHandle, code: u16, letters: String, x: f64, y: f64) -> Value {
        let place = ask(app, move |app| {
            let canvas = place::layout(system::display(app)?).canvas;
            let number = panel::with(panel::Panel::number)?;
            let spot = Area::new(canvas.x + x, canvas.y + y, 1.0, 1.0);
            Some((u32::try_from(number).ok()?, vec![(spot, 0.5)]))
        })
        .flatten();
        let Some((number, spots)) = place else {
            return json!({ "error": "no display" });
        };
        let begin = Instant::now();
        on_main(app, move |_| {
            panel::with(|panel| panel.press(code, &letters, false));
        });
        json!({ "ms": measure::watch(number, &spots, begin, Duration::ZERO).seen })
    }

    pub fn backdrop(app: &AppHandle, picture: Option<String>) -> Value {
        json!({ "backdrop": ask(app, move |_| {
            BACKDROP.with(|cell| {
                *cell.borrow_mut() = picture.and_then(|picture| measure::backdrop(&picture));
                cell.borrow().is_some()
            })
        }) })
    }

    pub fn keep(app: &AppHandle, path: String) -> Value {
        json!({ "kept": ask(app, move |_| {
            let number = panel::with(panel::Panel::number)?;
            BACKDROP.with(|cell| {
                let backdrop = cell.borrow();
                Some(backdrop.as_ref()?.keep(u32::try_from(number).ok()?, &path))
            })
        }).flatten() })
    }
}

#[cfg(windows)]
mod only_here {
    use super::*;

    fn missing() -> Value {
        json!({ "error": "not built for this system" })
    }

    pub fn time_opening(_: &AppHandle, _: u64, _: Option<(f64, f64)>) -> Value {
        missing()
    }

    pub fn hold(_: &AppHandle, _: f64, _: bool, _: Option<[String; 2]>) -> Value {
        missing()
    }

    pub fn window_at(_: &AppHandle, _: f64, _: f64) -> Value {
        missing()
    }

    pub fn layout(_: &AppHandle) -> Value {
        missing()
    }

    pub fn click_icon(app: &AppHandle) {
        ask(app, icon_clicked);
    }

    pub fn theme(_: &AppHandle, _: bool) {}

    pub fn copied(_: &AppHandle) -> Option<String> {
        None
    }

    pub fn describe_icon(_: &AppHandle) -> Value {
        missing()
    }

    pub fn press(_: &AppHandle, _: u16, _: String, _: bool) -> Value {
        missing()
    }

    pub fn time_key(_: &AppHandle, _: u16, _: String, _: f64, _: f64) -> Value {
        missing()
    }

    pub fn backdrop(_: &AppHandle, _: Option<String>) -> Value {
        missing()
    }

    pub fn keep(_: &AppHandle, _: String) -> Value {
        missing()
    }
}

pub fn open_entrance(app: AppHandle) {
    open(move |request| {
        let trials = app.state::<Trials>();
        match request {
            Request::State => state(&app),
            Request::Toggle => {
                on_main(&app, shortcut_pressed);
                json!({ "toggled": true })
            }
            Request::Click => {
                only_here::click_icon(&app);
                json!({ "clicked": true })
            }
            Request::Theme { light } => {
                only_here::theme(&app, light);
                json!({ "light": light })
            }
            Request::Clock { days } => {
                app.state::<crate::math::Rows>().shift_clock(days);
                json!({ "days": days })
            }
            Request::Copied => json!({ "text": only_here::copied(&app) }),
            Request::Icon => only_here::describe_icon(&app),
            Request::Open { longer, spot } => only_here::time_opening(&app, longer, spot),
            Request::Hold {
                moment,
                open,
                views,
            } => only_here::hold(&app, moment, open, views),
            Request::Layout => only_here::layout(&app),
            Request::At { x, y } => only_here::window_at(&app, x, y),
            Request::Backdrop { picture } => only_here::backdrop(&app, picture),
            Request::Keep { path } => only_here::keep(&app, path),
            Request::Press {
                code,
                letters,
                command,
            } => only_here::press(&app, code, letters, command),
            Request::Time {
                code,
                letters,
                x,
                y,
            } => only_here::time_key(&app, code, letters, x, y),
            Request::Apps { apps } => {
                *held(&app.state::<Program>().apps) = apps;
                json!({ "ordered": true })
            }
            Request::Job { start } => {
                let mut job = held(&trials.job);
                if start {
                    *job = Some(Job::start());
                }
                json!({ "seconds": job.as_ref().map(Job::seconds) })
            }
            Request::Trial { order } => trials
                .run(order)
                .unwrap_or_else(|| json!({ "error": "no page" })),
            Request::Quit => {
                app.exit(0);
                json!({ "quitting": true })
            }
        }
    });
}
