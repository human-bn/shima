use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread::{sleep, spawn},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{
    App, AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent, generate_context,
    generate_handler, ipc::Channel, utils::config::BackgroundThrottlingPolicy,
};

use crate::{
    apps,
    chats::{Chats, Desk},
    convert::work::Work,
    details, gate, keyring,
    keys::{self, Keys, Refusal, Shortcut},
    look::LOOK,
    math::Rows,
    notes::{self, Setup},
    place::{self, Area, Beside, Layout},
    settings::{self, Settings, Theme},
    single, updates,
};

mod asking;
mod care;
#[cfg_attr(windows, allow(dead_code))]
mod chooser;
mod commands;
mod converting;
mod local;
#[cfg(target_os = "macos")]
mod mac;
mod renew;
#[cfg(target_os = "macos")]
use mac as system;
#[cfg(windows)]
mod win;
#[cfg(windows)]
use win as system;

#[cfg(feature = "test-entrance")]
mod trials;

pub use asking::Asked;

const PROGRAM: &str = "program";

/// What opens: an app or the settings, and the tab, the row or the entry in it.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Target {
    view: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tab: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    item: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(tag = "do", rename_all = "kebab-case")]
enum Order {
    Show {
        #[serde(rename = "turn")]
        run: u64,
        began: f64,
        plan: Layout,
        target: Option<Target>,
        /// Whether the tip of the first launch stands beside the icon.
        tip: bool,
    },
    Place {
        plan: Layout,
        /// Whether the window moves softly to its new size.
        moves: bool,
    },
    Hide {
        #[serde(rename = "turn")]
        run: u64,
    },
    Rest {
        #[serde(rename = "turn")]
        run: u64,
        plan: Layout,
    },
    Go {
        target: Target,
    },
    Tray {
        open: bool,
        #[serde(rename = "turn")]
        run: u64,
        plan: Option<Layout>,
    },
    TipOver,
    /// The user has pressed somewhere outside of the page.
    Used,
    Facts {
        facts: Value,
    },
    /// Everything was deleted, and every app begins again.
    Empty,
    /// The page will start anew and tells first what only it knows.
    HandOver,
    /// What the page before this one has handed over.
    Kept {
        kept: String,
    },
}

/// The addresses that a test has clicked, instead of a browser that opens them.
#[cfg(feature = "test-entrance")]
static LINKS: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[cfg(feature = "test-entrance")]
fn note_link(address: &str) {
    if let Ok(mut links) = LINKS.lock() {
        links.push(address.into());
    }
}

/// The folder in which everything is saved.
struct Folder(PathBuf);

#[derive(Default)]
struct Program {
    ready: AtomicBool,
    open: AtomicBool,
    run: AtomicU64,
    view: Mutex<String>,
    layout: Mutex<Option<Layout>>,
    orders: Mutex<Option<Channel<Order>>>,
    math: Mutex<Option<Channel<Value>>>,
    juno: Mutex<Option<Channel<Value>>>,
    files: Mutex<Option<Channel<Value>>>,
    tray: AtomicBool,
    tray_run: AtomicU64,
    tip: AtomicBool,
    /// Whether the second part of an app is open. After a new start it is closed.
    beside: AtomicBool,
    /// Whether news for the page wait already.
    telling: AtomicBool,
    /// Whether the model of the chat on display reads only text.
    blind: AtomicBool,
    /// A shift of the clock in milliseconds, for tests only.
    shift: AtomicU64,
    /// What an old page has left for the new one.
    kept: Mutex<Option<String>>,
    /// What opens as soon as the page is ready for the first time.
    first: Mutex<Option<Target>>,
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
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

/// The reserved keys. While the user chooses new ones, none are reserved.
#[derive(Default)]
struct HeldShortcut {
    shortcut: Mutex<Option<Shortcut>>,
    /// Whether the chosen keys belong to another program.
    taken: AtomicBool,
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

fn chosen(app: &AppHandle) -> Settings {
    app.state::<settings::Held>().now()
}

fn first_view(app: &AppHandle) -> String {
    chosen(app).apps.swap_remove(0)
}

/// Everything that the page shows and does not know by itself. The system answers most of it only on
/// the main thread.
fn facts(app: &AppHandle) -> Value {
    let settings = chosen(app);
    let shortcut = app.state::<HeldShortcut>();
    json!({
        "sign": settings.shortcut.sign(),
        "taken": shortcut.taken.load(Ordering::Acquire),
        "solid": system::is_solid(&settings),
        "glass": system::has_glass(),
        "still": system::is_still(),
        "icon": system::icon(app),
        "name": app.package_info().name,
        "update": app.state::<updates::Updates>().state(),
        "version": app.package_info().version.to_string(),
        "details": app.state::<details::Held>().now(),
        "setup": setup(app),
        "recording": system::recording(app),
        "models": app.state::<keyring::Held>().facts(),
        "nearby": app.state::<crate::local::Held>().facts(),
        "folder": app.state::<Arc<Work>>().folder(),
        "settings": settings,
    })
}

/// The step at which the setup of Juno stands. A permission that is there already skips its steps, and a
/// connected model ends the setup.
fn setup(app: &AppHandle) -> Value {
    if cfg!(feature = "test-entrance") && std::env::var_os("TEST_CHAT").is_some() {
        return json!({ "steps": [], "step": "done" });
    }
    let noted = app.state::<notes::Held>().now().setup;
    let mut steps = system::STEPS.to_vec();
    let is_connected = if local::is_source(app) {
        app.state::<crate::local::Held>().chosen().is_some()
    } else {
        !app.state::<keyring::Held>().is_empty()
    };
    let step = match noted {
        Setup::Sign if is_connected && local::is_source(app) => {
            steps.push(Setup::Sign);
            json!(Setup::Sign)
        }
        _ if is_connected => json!("done"),
        Setup::Allow | Setup::Restart
            if steps.contains(&noted) && system::recording(app) != "allowed" =>
        {
            json!(noted)
        }
        _ => json!(Setup::Connect),
    };
    json!({ "steps": steps, "step": step })
}

fn tell(app: &AppHandle) {
    let facts = facts(app);
    app.state::<Program>().send(Order::Facts { facts });
    // The part that the system draws changes at the same moment as the page.
    on_main(app, system::switch_off);
}

/// macOS tells nobody that the user has given the permission or taken it away.
#[cfg(target_os = "macos")]
fn watch_permission(app: &AppHandle) {
    static ONE: AtomicBool = AtomicBool::new(false);
    let mut told = system::recording(app);
    if ONE.swap(true, Ordering::AcqRel) {
        return;
    }
    let app = app.clone();
    spawn(move || {
        loop {
            while app.state::<Program>().is_open() {
                sleep(Duration::from_millis(LOOK.times.permission.into()));
                let now = system::recording(&app);
                if now != told {
                    told = now;
                    on_main(&app, tell);
                }
            }
            ONE.store(false, Ordering::Release);
            // The program can have been opened again at this very moment.
            if !app.state::<Program>().is_open() || ONE.swap(true, Ordering::AcqRel) {
                return;
            }
        }
    });
}

/// Work can report many small steps at once. The page hears of them together, a moment later.
fn tell_soon(app: &AppHandle) {
    if app.state::<Program>().telling.swap(true, Ordering::AcqRel) {
        return;
    }
    let app = app.clone();
    spawn(move || {
        sleep(Duration::from_millis(LOOK.times.follow.into()));
        on_main(&app, |app| {
            app.state::<Program>()
                .telling
                .store(false, Ordering::Release);
            tell(app);
        });
    });
}

/// Lets the settings count everywhere outside of the page.
fn apply(app: &AppHandle, settings: &Settings) {
    let light = match settings.theme {
        Theme::System => None,
        Theme::Light => Some(true),
        Theme::Dark => Some(false),
    };
    system::look(app, light, system::is_solid(settings), settings.accent);
    system::switch_off(app);
}

fn take_shortcut(app: &AppHandle, keys: &Keys) -> Result<(), Refusal> {
    let shortcut = app.state::<HeldShortcut>();
    drop(held(&shortcut.shortcut).take());
    let handle = app.clone();
    let result = keys::hold(keys, move |_| on_main(&handle, shortcut_pressed));
    let refused = result.as_ref().err().copied();
    shortcut.taken.store(refused.is_some(), Ordering::Release);
    *held(&shortcut.shortcut) = result.ok();
    refused.map_or(Ok(()), Err)
}

fn enter(app: &AppHandle, target: Option<Target>) {
    let program = app.state::<Program>();
    if app.state::<Rows>().forget_old() {
        tell_cleared(app);
    }
    converting::clear_old(app);
    let Some(display) = system::display(app) else {
        return;
    };
    let tip = program.tip.load(Ordering::Acquire);
    let layout = place::layout(display, tip, beside(app));
    let run = program.run.fetch_add(1, Ordering::AcqRel) + 1;
    let first = !system::state(app).0;
    let view = target
        .as_ref()
        .map_or_else(|| first_view(app), |target| target.view.clone());
    system::prepare(app, &layout, &view);
    held(&program.view).clone_from(&view);
    *held(&program.layout) = Some(layout.clone());
    program.tray.store(false, Ordering::Release);
    program.open.store(true, Ordering::Release);
    let began = epoch();
    system::show(app, first);
    #[cfg(target_os = "macos")]
    watch_permission(app);
    tell(app);
    program.send(Order::Show {
        run,
        began,
        plan: layout,
        target,
        tip,
    });
    opened(app, &view);
}

fn tell_cleared(app: &AppHandle) {
    if let Some(math) = &*held(&app.state::<Program>().math) {
        let _ = math.send(json!({ "cleared": true }));
    }
}

/// Finished and failed work leaves the panel when its app is opened.
fn opened(app: &AppHandle, view: &str) {
    if view == converting::APP {
        converting::seen(app);
    }
    if app.state::<details::Held>().opened(view) {
        tell(app);
    }
}

fn leave(app: &AppHandle) {
    let program = app.state::<Program>();
    end_tip(app);
    if program.open.swap(false, Ordering::AcqRel) {
        program.tray.store(false, Ordering::Release);
        chooser::stop(app);
        let run = program.run.fetch_add(1, Ordering::AcqRel) + 1;
        program.send(Order::Hide { run });
        system::leave(app, run);
        care::remind(app);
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
    let layout = place::layout(display, program.tip.load(Ordering::Acquire), beside(app));
    let view = first_view(app);
    system::prepare(app, &layout, &view);
    *held(&program.view) = view;
    *held(&program.layout) = Some(layout.clone());
    chooser::rest(app);
    program.send(Order::Rest {
        run: program.run.load(Ordering::Acquire),
        plan: layout,
    });
}

/// Shows a target, whether the program is open or not.
fn go(app: &AppHandle, target: Option<Target>) {
    let program = app.state::<Program>();
    if !program.is_open() {
        return enter(app, target);
    }
    if let Some(target) = target {
        program.send(Order::Go { target });
    }
    system::take_keyboard(app);
}

fn shortcut_pressed(app: &AppHandle) {
    if app.state::<Program>().tray.load(Ordering::Acquire) {
        close_tray(app);
    }
    if !app.state::<Program>().is_open() {
        enter(app, None);
    } else if system::state(app).1 {
        leave(app);
    } else {
        system::take_keyboard(app);
    }
}

fn icon_clicked(app: &AppHandle) {
    end_tip(app);
    if app.state::<Program>().tray.load(Ordering::Acquire) {
        close_tray(app);
    } else if app.state::<Program>().is_open() {
        leave(app);
    } else {
        enter(app, None);
    }
}

fn open_again(app: &AppHandle) {
    go(app, None);
}

/// Opens or closes the right-click panel. The page draws it first and then tells its height.
fn icon_clicked_right(app: &AppHandle) {
    let program = app.state::<Program>();
    if program.tray.load(Ordering::Acquire) {
        return close_tray(app);
    }
    end_tip(app);
    let mut plan = None;
    if !program.is_open() {
        let Some(display) = system::display(app) else {
            return;
        };
        let layout = place::layout(display, false, beside(app));
        system::wake(app);
        system::prepare(app, &layout, &first_view(app));
        *held(&program.layout) = Some(layout.clone());
        plan = Some(layout);
    }
    program.tray.store(true, Ordering::Release);
    let run = program.tray_run.fetch_add(1, Ordering::AcqRel) + 1;
    program.send(Order::Tray {
        open: true,
        run,
        plan,
    });
    system::mark(app, true);
}

fn tray_drawn(app: &AppHandle, run: u64, height: f64) {
    let program = app.state::<Program>();
    let current = run == program.tray_run.load(Ordering::Acquire);
    if !current || !program.tray.load(Ordering::Acquire) {
        return;
    }
    let place = held(&program.layout).as_ref().map(|layout| {
        let most = layout.tray;
        let height = height.min(most.height);
        let y = if layout.hangs {
            most.y
        } else {
            most.bottom() - height
        };
        Area { y, height, ..most }
    });
    if let Some(place) = place {
        system::open_tray(app, place);
    }
}

fn close_tray(app: &AppHandle) {
    let program = app.state::<Program>();
    if !program.tray.swap(false, Ordering::AcqRel) {
        return;
    }
    let run = program.tray_run.load(Ordering::Acquire);
    program.send(Order::Tray {
        open: false,
        run,
        plan: None,
    });
    system::mark(app, program.is_open());
    let handle = app.clone();
    system::close_tray(app, move || {
        let program = handle.state::<Program>();
        if !program.is_open() && !program.tray.load(Ordering::Acquire) {
            return_to_start(&handle);
        }
    });
}

/// The mouse was pressed in another program. This closes the panel and the tip, but not the program.
fn pressed_elsewhere(app: &AppHandle) {
    close_tray(app);
    end_tip(app);
}

fn end_tip(app: &AppHandle) {
    let program = app.state::<Program>();
    if program.tip.swap(false, Ordering::AcqRel) {
        program.send(Order::TipOver);
    }
}

#[cfg_attr(windows, allow(dead_code))]
fn displays_changed(app: &AppHandle) {
    system::renew_layer(app);
    let program = app.state::<Program>();
    if program.tray.load(Ordering::Acquire) {
        close_tray(app);
    }
    if !program.is_open() {
        system::wake(app);
        return_to_start(app);
    } else if let Some(display) = system::display(app) {
        let layout = place::layout(display, program.tip.load(Ordering::Acquire), beside(app));
        let view = held(&program.view).clone();
        system::prepare(app, &layout, &view);
        *held(&program.layout) = Some(layout.clone());
        program.send(Order::Place {
            plan: layout,
            moves: false,
        });
    }
}

/// Whatever the sleep of the display has interrupted begins again, above all the clean-up.
#[cfg_attr(windows, allow(dead_code))]
fn displays_woke(app: &AppHandle) {
    let program = app.state::<Program>();
    if !program.is_open() && !program.tray.load(Ordering::Acquire) {
        system::wake(app);
        return_to_start(app);
    }
}

fn beside(app: &AppHandle) -> Beside {
    Beside {
        open: app.state::<Program>().beside.load(Ordering::Acquire),
        width: app.state::<notes::Held>().now().beside,
    }
}

/// Opens or closes the second part of an app, or gives it another width.
fn set_beside(app: &AppHandle, open: bool, width: Option<f64>) {
    let program = app.state::<Program>();
    let moves = program.beside.swap(open, Ordering::AcqRel) != open;
    if let Some(width) = width.filter(|width| width.is_finite()) {
        let least = apps::wide().map_or(0.0, |(_, wide)| wide.least);
        app.state::<notes::Held>()
            .change(|notes| notes.beside = Some(width.max(least).round()));
    }
    let Some(display) = system::display(app).filter(|_| program.is_open()) else {
        return;
    };
    let layout = place::layout(display, program.tip.load(Ordering::Acquire), beside(app));
    let view = held(&program.view).clone();
    system::widen(app, &layout, &view, moves);
    *held(&program.layout) = Some(layout.clone());
    program.send(Order::Place {
        plan: layout,
        moves,
    });
}

/// The open program follows its icon. While it is closed, the next opening finds the place anyway.
#[cfg_attr(windows, allow(dead_code))]
fn icon_moved(app: &AppHandle) {
    if app.state::<Program>().is_open() {
        displays_changed(app);
    }
}

/// The theme of the system, its wish for less motion or for less transparency has changed.
#[cfg_attr(windows, allow(dead_code))]
fn look_changed(app: &AppHandle) {
    apply(app, &chosen(app));
    tell(app);
    displays_changed(app);
}

/// Opens the program by itself at its first start and after a restart.
fn open_first(app: &AppHandle) {
    let program = app.state::<Program>();
    let target = held(&program.first).take();
    if let Some(target) = target {
        let first = app.state::<notes::Held>().change(|notes| {
            notes.resume = None;
            !std::mem::replace(&mut notes.started, true)
        });
        if first {
            system::login(app, chosen(app).login);
        }
        enter(app, Some(target));
    }
}

fn remember_view(app: &AppHandle) {
    let view = held(&app.state::<Program>().view).clone();
    app.state::<notes::Held>()
        .change(|notes| notes.resume = Some(view));
}

/// Ends the program and starts it again. It then opens by itself in the same view.
fn start_again(app: &AppHandle) {
    remember_view(app);
    app.state::<Rows>().finish();
    held(&app.state::<Mutex<Option<single::Only>>>()).take();
    if let Ok(own) = std::env::current_exe() {
        let _ = std::process::Command::new(own).spawn();
    }
    app.exit(0);
}

fn folder(app: &impl Manager<tauri::Wry>) -> tauri::Result<PathBuf> {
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

/// Most tests begin with a program that was used before.
fn is_first_start(notes: &notes::Notes) -> bool {
    !notes.started && (!cfg!(feature = "test-entrance") || std::env::var_os("TEST_FIRST").is_some())
}

pub fn run() {
    let builder = tauri::Builder::default()
        .manage(Program::default())
        .manage(HeldShortcut::default())
        .manage(details::Held::default());
    #[cfg(target_os = "macos")]
    let builder = builder
        .activate_ignoring_other_apps(false)
        // A page that crashed starts again and asks for everything anew.
        .on_web_content_process_terminate(|page| {
            let _ = page.reload();
        });
    #[cfg(feature = "test-entrance")]
    let builder = builder.manage(trials::Trials::default());
    #[cfg_attr(windows, allow(unused_mut))]
    let mut app = builder
        .invoke_handler(generate_handler![
            commands::follow_program,
            commands::change_view,
            commands::close,
            commands::closed,
            commands::rested,
            commands::swept,
            commands::handed_over,
            commands::quit,
            commands::change_setting,
            commands::wait_for_keys,
            commands::choose_keys,
            commands::submit_key,
            commands::delete_key,
            commands::look_local,
            commands::choose_local,
            commands::sign_in,
            commands::set_blind,
            commands::draw_tray,
            commands::close_tray,
            commands::choose_tray,
            commands::end_tip,
            commands::set_floating,
            commands::setup_step,
            commands::check_updates,
            commands::restart_to_update,
            commands::delete_all,
            commands::ask,
            commands::read,
            commands::follow_math,
            commands::follow_selecting,
            commands::follow_converting,
            commands::picture,
            commands::set_rows,
            commands::read_text,
            commands::set_beside,
            commands::graph_lines,
            commands::graph_points,
            commands::graph_value,
            #[cfg(feature = "test-entrance")]
            trials::follow_trials,
            #[cfg(feature = "test-entrance")]
            trials::trial_result,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            let folder = folder(app)?;
            let _ = std::fs::create_dir_all(&folder);
            match single::claim(&folder, move || on_main(&handle, open_again)) {
                Some(only) => app.manage(Mutex::new(Some(only))),
                None => std::process::exit(0),
            };
            care::finish_deletion(&folder, &app.config().identifier);
            care::watch_crashes(app.handle(), &folder);
            let settings = settings::Held::new(&folder);
            let notes = notes::Held::new(&folder);
            let boot = format!("{} {}", system::boot(), notes.now().turned_off);
            app.manage(Rows::new(&folder, boot.clone(), &settings.now()));
            converting::begin(app.handle(), &folder, boot);
            app.manage(settings);
            app.manage(notes);
            app.manage(gate::Works::new(&folder));
            let chats = Arc::new(Chats::new(&folder));
            app.manage(chooser::Pictures::new(chats.clone()));
            app.manage(Desk::new(chats.clone()));
            app.manage(chats);
            app.manage(crate::local::Held::new(&folder));
            app.manage(keyring::Held::new(
                &folder,
                system::service(&app.config().identifier),
            ));
            let handle = app.handle().clone();
            spawn(move || {
                handle.state::<keyring::Held>().load();
                tell_soon(&handle);
            });
            care::begin(app.handle(), &folder);
            renew::begin(app.handle());
            app.manage(Folder(folder));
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
            app.state::<Desk>().finish();
            app.state::<Arc<Work>>().finish();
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
        .incognito(cfg!(target_os = "macos"))
        .build()?;
    let handle = app.handle();
    let settings = chosen(handle);
    let own = handle.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::DragDrop(drag) = event {
            converting::drag(&own, drag);
        }
    });
    system::build(app, &window, settings.accent)?;
    apply(handle, &settings);
    let notes = app.state::<notes::Held>().now();
    let first_start = is_first_start(&notes);
    let program = app.state::<Program>();
    program.tip.store(first_start, Ordering::Release);
    let view = notes
        .resume
        .filter(|view| view == apps::SETTINGS || apps::find(view).is_some())
        .or(first_start.then(|| "juno".into()));
    *held(&program.first) = view.map(|view| Target {
        view,
        tab: None,
        item: None,
    });
    let _ = take_shortcut(handle, &settings.shortcut);
    Ok(())
}
