use std::{
    path::PathBuf,
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

use serde::Serialize;
use serde_json::{Value, json};
use tauri::{
    App, AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder, generate_context,
    generate_handler, ipc::Channel, utils::config::BackgroundThrottlingPolicy,
};

use crate::{
    keys::{FIRST, Shortcut, hold},
    math::{self, Row, Rows},
    place::{self, Layout},
    single,
};

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
use mac as system;
#[cfg(windows)]
mod win;
#[cfg(windows)]
use win as system;

#[cfg(feature = "test-entrance")]
mod trials;

const PROGRAM: &str = "program";

#[derive(Clone, Serialize)]
#[serde(tag = "do", rename_all = "kebab-case")]
enum Order {
    Show {
        #[serde(rename = "turn")]
        run: u64,
        began: f64,
        apps: Vec<String>,
        plan: Layout,
    },
    Place {
        plan: Layout,
    },
    Hide {
        #[serde(rename = "turn")]
        run: u64,
    },
    Rest {
        #[serde(rename = "turn")]
        run: u64,
        apps: Vec<String>,
        plan: Layout,
    },
}

struct Program {
    ready: AtomicBool,
    open: AtomicBool,
    run: AtomicU64,
    apps: Mutex<Vec<String>>,
    view: Mutex<String>,
    layout: Mutex<Option<Layout>>,
    orders: Mutex<Option<Channel<Order>>>,
    math: Mutex<Option<Channel<Value>>>,
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Default for Program {
    fn default() -> Self {
        let apps = ["juno", "math", "converter"].map(String::from);
        Self {
            ready: AtomicBool::default(),
            open: AtomicBool::default(),
            run: AtomicU64::default(),
            view: Mutex::new(apps[0].clone()),
            apps: Mutex::new(apps.into()),
            layout: Mutex::default(),
            orders: Mutex::default(),
            math: Mutex::default(),
        }
    }
}

impl Program {
    fn is_open(&self) -> bool {
        self.open.load(Ordering::Acquire)
    }

    fn send(&self, order: Order) {
        if let Some(orders) = &*held(&self.orders) {
            let _ = orders.send(order);
        }
    }
}

struct HeldShortcut {
    _shortcut: Mutex<Option<Shortcut>>,
}

#[tauri::command]
fn follow_program(app: AppHandle, program: State<Program>, orders: Channel<Order>) {
    *held(&program.orders) = Some(orders);
    on_main(&app, return_to_start);
}

#[tauri::command]
fn change_view(app: AppHandle, program: State<Program>, view: String, run: u64) {
    let known = held(&program.layout)
        .as_ref()
        .is_some_and(|layout| layout.views.contains_key(&view));
    if known && program.is_open() && run == program.run.load(Ordering::Acquire) {
        held(&program.view).clone_from(&view);
        on_main(&app, move |app| system::change_view(app, &view));
    }
}

#[tauri::command]
fn close(app: AppHandle) {
    on_main(&app, leave);
}

/// The page tells that its own closing movement is over. Only Windows needs this.
#[tauri::command]
fn closed(app: AppHandle, run: u64) {
    on_main(&app, move |app| left(app, run));
}

#[tauri::command]
fn rested(app: AppHandle, program: State<Program>, run: u64) {
    if !program.is_open() && run == program.run.load(Ordering::Acquire) {
        on_main(&app, |app| {
            system::rest(app);
            app.state::<Program>().ready.store(true, Ordering::Release);
        });
    }
}

/// Tells the page every answer of the engine, and gives it the saved rows.
#[tauri::command]
fn follow_math(program: State<Program>, rows: State<Rows>, news: Channel<Value>) -> Vec<Row> {
    let channel = news.clone();
    *held(&program.math) = Some(news);
    rows.follow(move |reports| {
        let _ = channel.send(json!({ "reports": reports }));
    });
    rows.saved()
}

#[tauri::command]
fn set_rows(state: State<Rows>, rows: Vec<Row>, change: u64) -> Vec<u64> {
    state.set(rows, change)
}

#[tauri::command]
fn read_text(text: &str) -> Vec<String> {
    math::read(text)
}

#[tauri::command]
fn copy(app: AppHandle, text: String) {
    on_main(&app, move |_| system::copy(&text));
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

fn on_main(app: &AppHandle, work: impl FnOnce(&AppHandle) + Send + 'static) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || work(&handle));
}

fn epoch() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |time| time.as_secs_f64() * 1000.0)
}

fn enter(app: &AppHandle) {
    let program = app.state::<Program>();
    if app.state::<Rows>().forget_old()
        && let Some(math) = &*held(&program.math)
    {
        let _ = math.send(json!({ "cleared": true }));
    }
    let Some(display) = system::display(app) else {
        return;
    };
    let layout = place::layout(display);
    let run = program.run.fetch_add(1, Ordering::AcqRel) + 1;
    let first = !system::state(app).0;
    let apps = held(&program.apps).clone();
    system::prepare(app, &layout, &apps[0]);
    held(&program.view).clone_from(&apps[0]);
    *held(&program.layout) = Some(layout.clone());
    program.open.store(true, Ordering::Release);
    let began = epoch();
    system::show(app, first);
    program.send(Order::Show {
        run,
        began,
        apps,
        plan: layout,
    });
}

fn leave(app: &AppHandle) {
    let program = app.state::<Program>();
    if program.open.swap(false, Ordering::AcqRel) {
        let run = program.run.fetch_add(1, Ordering::AcqRel) + 1;
        program.send(Order::Hide { run });
        system::leave(app, run);
    }
}

fn left(app: &AppHandle, run: u64) {
    let program = app.state::<Program>();
    if !program.is_open() && run == program.run.load(Ordering::Acquire) {
        return_to_start(app);
    }
}

fn return_to_start(app: &AppHandle) {
    let program = app.state::<Program>();
    let Some(display) = system::display(app) else {
        return;
    };
    let layout = place::layout(display);
    let apps = held(&program.apps).clone();
    system::prepare(app, &layout, &apps[0]);
    held(&program.view).clone_from(&apps[0]);
    *held(&program.layout) = Some(layout.clone());
    program.send(Order::Rest {
        run: program.run.load(Ordering::Acquire),
        apps,
        plan: layout,
    });
}

fn shortcut_pressed(app: &AppHandle) {
    if !app.state::<Program>().is_open() {
        enter(app);
    } else if system::state(app).1 {
        leave(app);
    } else {
        system::take_keyboard(app);
    }
}

fn icon_clicked(app: &AppHandle) {
    if app.state::<Program>().is_open() {
        leave(app);
    } else {
        enter(app);
    }
}

fn open_again(app: &AppHandle) {
    if app.state::<Program>().is_open() {
        system::take_keyboard(app);
    } else {
        enter(app);
    }
}

#[cfg_attr(windows, allow(dead_code))]
fn displays_changed(app: &AppHandle) {
    let program = app.state::<Program>();
    if !program.is_open() {
        system::wake(app);
        return_to_start(app);
    } else if let Some(display) = system::display(app) {
        let layout = place::layout(display);
        let view = held(&program.view).clone();
        system::prepare(app, &layout, &view);
        *held(&program.layout) = Some(layout.clone());
        program.send(Order::Place { plan: layout });
    }
}

#[cfg_attr(windows, allow(dead_code))]
fn theme_changed(app: &AppHandle) {
    displays_changed(app);
}

fn folder(app: &App) -> tauri::Result<PathBuf> {
    #[cfg(feature = "test-entrance")]
    if let Some(folder) = std::env::var_os("TEST_FOLDER") {
        return Ok(folder.into());
    }
    app.path().app_local_data_dir()
}

fn sleeping() -> BackgroundThrottlingPolicy {
    #[cfg(feature = "test-entrance")]
    if std::env::var_os("TEST_AWAKE").is_some() {
        return BackgroundThrottlingPolicy::Disabled;
    }
    BackgroundThrottlingPolicy::Suspend
}

pub fn run() {
    let builder = tauri::Builder::default().manage(Program::default());
    #[cfg(target_os = "macos")]
    let builder = builder.activate_ignoring_other_apps(false);
    #[cfg(feature = "test-entrance")]
    let builder = builder.manage(trials::Trials::default());
    #[cfg_attr(windows, allow(unused_mut))]
    let mut app = builder
        .invoke_handler(generate_handler![
            follow_program,
            change_view,
            close,
            closed,
            rested,
            quit,
            follow_math,
            set_rows,
            read_text,
            copy,
            #[cfg(feature = "test-entrance")]
            trials::follow_trials,
            #[cfg(feature = "test-entrance")]
            trials::trial_result,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            match single::claim(&folder(app)?, move || on_main(&handle, open_again))? {
                Some(only) => app.manage(only),
                None => std::process::exit(0),
            };
            app.manage(Rows::new(&folder(app)?));
            build(app)?;
            #[cfg(feature = "test-entrance")]
            trials::open_entrance(app.handle().clone());
            Ok(())
        })
        .build(generate_context!())
        .expect("the program could not start");
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    app.run(|app, event| {
        if let tauri::RunEvent::Exit = event {
            app.state::<Rows>().finish();
        }
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = event {
            open_again(app);
        }
    });
}

fn build(app: &App) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, PROGRAM, WebviewUrl::default())
        .visible(false)
        .focused(false)
        .skip_taskbar(true)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .background_throttling(sleeping())
        .build()?;
    system::build(app, &window)?;
    let handle = app.handle().clone();
    let shortcut = hold(FIRST, move |_| on_main(&handle, shortcut_pressed)).ok();
    app.manage(HeldShortcut {
        _shortcut: Mutex::new(shortcut),
    });
    Ok(())
}
