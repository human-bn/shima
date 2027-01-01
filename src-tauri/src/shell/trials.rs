use std::sync::{
    Mutex,
    mpsc::{Sender, channel},
};

use serde_json::{Value, json};
use tauri::{AppHandle, Manager, State, ipc::Channel};

#[cfg(windows)]
use super::icon_clicked;
use super::{
    HeldShortcut, Ordering, Program, chooser, facts, held, icon_clicked_right, on_main,
    pressed_elsewhere, shortcut_pressed, system, tell,
};
#[cfg(target_os = "macos")]
use super::{first_view, look_changed};
use crate::{
    details::{self, Button, Detail},
    entrance::{Request, open},
    gate, settings,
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
    // A page that has started again cannot answer what the one before was asked.
    held(&trials.results).take();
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
    // On Windows, the panel stands in the window of the program, whose other parts are hidden then.
    #[cfg(windows)]
    let (active, present, visible) = {
        let alone = program.tray.load(Ordering::Acquire) && !program.is_open();
        (keyboard, visible, visible && !alone)
    };
    json!({
        "active": active,
        "name": app.package_info().name,
        "identifier": app.config().identifier,
        "quiet": super::care::is_quiet(app),
        "links": super::LINKS.lock().map(|links| links.clone()).unwrap_or_default(),
        "pageReady": program.ready.load(Ordering::Acquire),
        "shortcut": held(&app.state::<HeldShortcut>().shortcut).is_some(),
        "tray": program.tray.load(Ordering::Acquire),
        "tip": program.tip.load(Ordering::Acquire),
        "view": held(&program.view).clone(),
        "facts": ask(app, facts),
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
        mac::{icon, layer, measure, panel},
        place::{self, Area},
    };

    fn spots(
        app: &AppHandle,
        view: &str,
        more: Option<(f64, f64)>,
    ) -> Option<(u32, Vec<(Area, f64)>)> {
        let view = view.to_owned();
        ask(app, move |app| {
            let layout = place::layout(system::display(app)?, false, super::super::beside(app));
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
        let first = first_view(app);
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
            let tip = app.state::<Program>().tip.load(Ordering::Acquire);
            let layout = place::layout(display, tip, super::super::beside(app));
            Some(json!({
                "canvas": layout.canvas, "row": layout.row, "panes": layout.views, "tray": layout.tray,
                "tip": layout.tip, "icon": display.icon, "bar": display.bar_size,
                "ground": panel::with(panel::Panel::ground), "extras": panel::with(panel::Panel::extras),
                "panel": panel::with(panel::Panel::tray_shown),
                "processes": panel::with(panel::Panel::processes),
                "gone": panel::with(panel::Panel::is_gone),
                "floating": panel::with(panel::Panel::floating).flatten(),
            }))
        }).flatten() })
    }

    pub fn click_icon(app: &AppHandle) {
        ask(app, |_| icon::click());
    }

    pub fn theme(app: &AppHandle, light: bool) {
        ask(app, move |app| {
            if let Ok(mut trial) = crate::mac::wishes::TRIAL.lock() {
                trial[0] = Some(light);
            }
            look_changed(app);
        });
    }

    pub fn wishes(app: &AppHandle, still: Option<bool>, opaque: Option<bool>) {
        ask(app, move |app| {
            if let Ok(mut trial) = crate::mac::wishes::TRIAL.lock() {
                (trial[1], trial[2]) = (still, opaque);
            }
            look_changed(app);
        });
    }

    pub fn press_icon(app: &AppHandle, right: bool, control: bool) -> Value {
        json!({ "pressed": ask(app, move |_| icon::press(right, control)) })
    }

    pub fn question() -> Value {
        crate::mac::asks::NEXT.store(true, Ordering::Release);
        Value::Null
    }

    pub fn allow(on: bool) -> Value {
        crate::mac::recording::TRIAL.store(on, Ordering::Release);
        Value::Null
    }

    pub fn brightness(app: &AppHandle) -> Value {
        ask(app, |_| icon::brightness());
        Value::Null
    }

    pub fn secret(app: &AppHandle, store: Option<&str>) -> Value {
        use crate::mac::secrets;
        let service = system::service(&app.config().identifier);
        // macOS holds this work, and the next orders must not wait for it.
        if crate::mac::asks::NEXT.load(Ordering::Acquire) {
            std::thread::spawn(move || secrets::read(&service, "key"));
            return Value::Null;
        }
        match store {
            Some(secret) => {
                json!({ "status": if secrets::store(&service, "key", secret, "") { 0 } else { 1 } })
            }
            None => match secrets::read(&service, "key") {
                Ok(secret) => json!({ "secret": secret }),
                Err(status) => json!({ "status": status }),
            },
        }
    }

    pub fn login(on: Option<bool>) -> Value {
        let changed = on.map(crate::mac::login::set);
        json!({ "changed": changed, "status": crate::mac::login::status() })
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
            let canvas =
                place::layout(system::display(app)?, false, super::super::beside(app)).canvas;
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
                // The old one goes first, so that the windows of the program get back their level.
                cell.borrow_mut().take();
                let mut windows = layer::with(layer::Layer::windows).unwrap_or_default();
                windows.extend(panel::with(panel::Panel::windows).unwrap_or_default());
                *cell.borrow_mut() = picture.and_then(|picture| measure::backdrop(&picture, windows));
                cell.borrow().is_some()
            })
        }) })
    }

    pub fn keep(app: &AppHandle, path: String) -> Value {
        json!({ "kept": ask(app, move |_| {
            BACKDROP.with(|cell| Some(cell.borrow().as_ref()?.keep(&path)))
        }).flatten() })
    }

    pub fn cover(app: &AppHandle, process: i64) -> Value {
        measure::trust_cover(process);
        ask(app, |_| {
            panel::with(|panel| measure::above_cover().map(|level| panel.lift(level)))
        });
        let covered = measure::is_covered();
        let above = if covered {
            Vec::new()
        } else {
            measure::above()
        };
        json!({ "covered": covered, "above": above })
    }

    pub fn mouse(app: &AppHandle, kind: String, at: (f64, f64)) -> Value {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let sent = ask(app, move |_| layer::with(|layer| layer.play(&kind, at))).flatten();
        json!({ "sent": sent, "moment": now.unwrap_or_default().as_secs_f64() * 1000.0 })
    }

    pub fn layer(app: &AppHandle) -> Value {
        json!({ "layer": ask(app, |_| layer::with(layer::Layer::shown)).flatten() })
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

    pub fn wishes(_: &AppHandle, _: Option<bool>, _: Option<bool>) {}

    pub fn press_icon(_: &AppHandle, _: bool, _: bool) -> Value {
        missing()
    }

    pub fn question() -> Value {
        missing()
    }

    pub fn allow(_: bool) -> Value {
        missing()
    }

    pub fn brightness(_: &AppHandle) -> Value {
        missing()
    }

    pub fn secret(_: &AppHandle, _: Option<&str>) -> Value {
        missing()
    }

    pub fn login(_: Option<bool>) -> Value {
        missing()
    }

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

    pub fn cover(_: &AppHandle, _: i64) -> Value {
        missing()
    }

    pub fn mouse(_: &AppHandle, _: String, _: (f64, f64)) -> Value {
        missing()
    }

    pub fn layer(_: &AppHandle) -> Value {
        missing()
    }
}

fn picture(app: &AppHandle, id: u64, at: &[(u32, u32)]) -> Value {
    let Some((pixels, file)) = app.state::<chooser::Pictures>().look_at(id) else {
        return json!({ "picture": null });
    };
    let color = |(x, y): &(u32, u32)| {
        let place = ((y * pixels.width + x) * 4) as usize;
        pixels.bytes.get(place..place + 4).map(<[u8]>::to_vec)
    };
    let colors: Vec<_> = at.iter().map(color).collect();
    json!({ "picture": {
        "width": pixels.width, "height": pixels.height, "file": file, "colors": colors,
    } })
}

/// Plays an app with work: Stop ends the work and takes its detail away.
fn show_details(app: &AppHandle, own: &str, list: Value) -> Value {
    let Ok(list) = serde_json::from_value::<Vec<Detail>>(list) else {
        return json!({ "refused": true });
    };
    let works = app.state::<gate::Works>();
    works.end_all(own);
    for detail in &list {
        if detail.button == Some(Button::Stop) {
            let (handle, of, id) = (app.clone(), own.to_owned(), detail.id.clone());
            let stop = move || {
                let held = handle.state::<details::Held>();
                let mut left = held.now().remove(&of).unwrap_or_default();
                left.retain(|detail| detail.id != id);
                held.set(&of, left);
                tell(&handle);
            };
            works.start(own, &detail.id, Box::new(stop));
        } else {
            works.end(own, &detail.id);
        }
    }
    app.state::<details::Held>().set(own, list);
    ask(app, tell);
    super::care::remind(app);
    json!({ "shown": true })
}

fn crash(app: &AppHandle, kind: &str) {
    match kind {
        "panic" => on_main(app, |_| panic!("a crash for a test")),
        "memory" => on_main(app, |_| unsafe {
            std::ptr::write_volatile(std::ptr::without_provenance_mut::<u8>(8), 1);
        }),
        "abort" => std::process::abort(),
        _ => {}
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
            Request::Wishes { still, opaque } => {
                only_here::wishes(&app, still, opaque);
                json!({ "still": still, "opaque": opaque })
            }
            Request::IconPress { right, control } => only_here::press_icon(&app, right, control),
            Request::RightClick => {
                ask(&app, icon_clicked_right);
                json!({ "clicked": true })
            }
            Request::Elsewhere => {
                ask(&app, pressed_elsewhere);
                json!({ "pressed": true })
            }
            Request::Details { app: own, list } => show_details(&app, &own, list),
            Request::Converting => {
                let work = app.state::<std::sync::Arc<crate::convert::work::Work>>();
                json!({ "facts": work.facts() })
            }
            Request::Drag {
                paths: Some(paths),
                always: true,
                ..
            } => {
                super::converting::add(&app, paths);
                json!({ "dragged": true })
            }
            Request::Drag { paths, drop, .. } => {
                let position = tauri::PhysicalPosition::new(0.0, 0.0);
                let event = match (paths, drop) {
                    (Some(paths), true) => tauri::DragDropEvent::Drop { paths, position },
                    (Some(paths), false) => tauri::DragDropEvent::Enter { paths, position },
                    (None, _) => tauri::DragDropEvent::Leave,
                };
                super::converting::drag(&app, &event);
                json!({ "dragged": true })
            }
            Request::SaveTo { folder } => {
                app.state::<std::sync::Arc<crate::convert::work::Work>>()
                    .set_folder(folder);
                json!({ "saved": true })
            }
            Request::Key { provider, key } => {
                json!({ "failure": super::asking::submit(&app, provider, &key).err() })
            }
            Request::Stored { provider, clear } => {
                let held = app.state::<crate::keyring::Held>();
                if clear {
                    held.remove(provider);
                }
                json!({ "stored": held.key(provider).is_some() })
            }
            Request::Secret { store } => only_here::secret(&app, store.as_deref()),
            Request::Login { on } => only_here::login(on),
            Request::Ask { from, order } => {
                match super::commands::ask(app.clone(), from, crate::apps::LIBRARY, order) {
                    Ok(answer) => json!({ "answer": answer }),
                    Err(refusal) => json!({ "refused": refusal }),
                }
            }
            Request::Crash { kind } => {
                crash(&app, &kind);
                json!({ "crashed": kind })
            }
            Request::Clock { days } => {
                app.state::<crate::math::Rows>().shift_clock(days);
                app.state::<std::sync::Arc<crate::convert::work::Work>>()
                    .shift_clock(days);
                let shift = (days * 86_400_000.0) as u64;
                app.state::<Program>().shift.store(shift, Ordering::Release);
                ask(&app, super::care::look_after);
                json!({ "days": days })
            }
            Request::Copied => json!({ "text": only_here::copied(&app) }),
            Request::Icon => only_here::describe_icon(&app),
            Request::Brightness => only_here::brightness(&app),
            Request::Question => only_here::question(),
            Request::Allow { on } => only_here::allow(on),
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
            Request::Cover { process } => only_here::cover(&app, process),
            Request::Mouse { kind, x, y } => only_here::mouse(&app, kind, (x, y)),
            Request::Layer => only_here::layer(&app),
            Request::Picture { id, at } => picture(&app, id, &at),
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
                let next = app.state::<settings::Held>().change("apps", json!(apps));
                ask(&app, tell);
                json!({ "ordered": next.is_some() })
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
