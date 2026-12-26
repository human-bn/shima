use std::sync::atomic::{AtomicBool, Ordering};

use serde::Deserialize;
use tauri::{
    App, AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder, generate_context,
    generate_handler,
};

use crate::keys::{FIRST, Shortcut, hold};

const PROGRAM: &str = "program";

const PICTURES: &str = include_str!("../../src/pictures/shapes.json");

#[derive(Default)]
struct Page {
    ready: AtomicBool,
}

#[derive(Clone, Copy, Deserialize)]
struct Place {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Deserialize)]
struct Pictures {
    #[cfg_attr(windows, allow(dead_code))]
    step2: Place,
    #[cfg_attr(not(windows), allow(dead_code))]
    step8: Place,
}

fn place() -> Place {
    let pictures: Pictures = serde_json::from_str(PICTURES).expect("shapes.json is damaged");
    if cfg!(windows) {
        pictures.step8
    } else {
        pictures.step2
    }
}

type HeldShortcut = std::sync::Mutex<Option<Shortcut>>;

#[tauri::command]
fn page_ready(page: State<Page>) {
    page.ready.store(true, Ordering::Release);
}

#[cfg(feature = "test-entrance")]
#[derive(Default)]
struct Trials {
    orders: std::sync::Mutex<Option<tauri::ipc::Channel<serde_json::Value>>>,
    results: std::sync::Mutex<Option<std::sync::mpsc::Sender<serde_json::Value>>>,
}

#[cfg(feature = "test-entrance")]
impl Trials {
    fn run(&self, order: serde_json::Value) -> Option<serde_json::Value> {
        let (sender, receiver) = std::sync::mpsc::channel();
        *self.results.lock().ok()? = Some(sender);
        self.orders.lock().ok()?.as_ref()?.send(order).ok()?;
        receiver.recv().ok()
    }
}

#[cfg(feature = "test-entrance")]
#[tauri::command]
fn follow_trials(trials: State<Trials>, orders: tauri::ipc::Channel<serde_json::Value>) {
    *trials.orders.lock().expect("a trial has crashed") = Some(orders);
}

#[cfg(feature = "test-entrance")]
#[tauri::command]
fn trial_result(trials: State<Trials>, result: serde_json::Value) {
    if let Some(sender) = trials.results.lock().expect("a trial has crashed").take() {
        let _ = sender.send(result);
    }
}

pub fn run() {
    let builder = tauri::Builder::default().manage(Page::default());
    #[cfg(feature = "test-entrance")]
    let builder = builder.manage(Trials::default());
    builder
        .invoke_handler(generate_handler![
            page_ready,
            #[cfg(feature = "test-entrance")]
            follow_trials,
            #[cfg(feature = "test-entrance")]
            trial_result,
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            build_window(app)?;
            #[cfg(feature = "test-entrance")]
            open_entrance(app.handle().clone());
            Ok(())
        })
        .run(generate_context!())
        .expect("the program could not start");
}

fn build_window(app: &App) -> tauri::Result<()> {
    let place = place();
    app.manage(place);
    let window = WebviewWindowBuilder::new(app, PROGRAM, WebviewUrl::default())
        .inner_size(place.width, place.height)
        .visible(false)
        .focused(false)
        .skip_taskbar(true)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .build()?;
    #[cfg(target_os = "macos")]
    window.with_webview(|page| unsafe { crate::mac::panel::build(page.inner()) })?;
    #[cfg(windows)]
    window.set_position(tauri::LogicalPosition::new(place.x, place.y))?;
    let handle = app.handle().clone();
    let shortcut = hold(FIRST, move |_| toggle(&handle)).ok();
    app.manage(HeldShortcut::new(shortcut));
    Ok(())
}

#[cfg(target_os = "macos")]
fn toggle(app: &AppHandle) {
    let place = *app.state::<Place>();
    let _ = app.run_on_main_thread(move || {
        crate::mac::panel::with(|panel| {
            if panel.state().0 {
                panel.hide();
            } else {
                panel.show(place.x, place.y, place.width, place.height);
            }
        });
    });
}

#[cfg(windows)]
fn toggle(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(PROGRAM) {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

#[cfg(all(feature = "test-entrance", target_os = "macos"))]
fn window_state(app: &AppHandle) -> (bool, bool) {
    let (sender, receiver) = std::sync::mpsc::channel();
    let _ = app.run_on_main_thread(move || {
        let _ = sender.send(crate::mac::panel::with(crate::mac::panel::Panel::state));
    });
    receiver.recv().ok().flatten().unwrap_or_default()
}

#[cfg(all(feature = "test-entrance", windows))]
fn window_state(app: &AppHandle) -> (bool, bool) {
    app.get_webview_window(PROGRAM)
        .map(|window| {
            (
                window.is_visible().unwrap_or(false),
                window.is_focused().unwrap_or(false),
            )
        })
        .unwrap_or_default()
}

#[cfg(feature = "test-entrance")]
fn open_entrance(app: AppHandle) {
    use crate::entrance::{Request, open};
    use serde_json::json;

    open(move |request| match request {
        Request::State => {
            let (visible, keyboard) = window_state(&app);
            json!({
                "name": app.package_info().name,
                "identifier": app.config().identifier,
                "pageReady": app.state::<Page>().ready.load(Ordering::Acquire),
                "shortcut": app
                    .state::<HeldShortcut>()
                    .lock()
                    .is_ok_and(|shortcut| shortcut.is_some()),
                "visible": visible,
                "keyboard": keyboard,
            })
        }
        Request::Toggle => {
            toggle(&app);
            json!({ "toggled": true })
        }
        Request::Trial { order } => app
            .state::<Trials>()
            .run(order)
            .unwrap_or_else(|| json!({ "error": "no page" })),
        Request::Quit => {
            app.exit(0);
            json!({ "quitting": true })
        }
    });
}
