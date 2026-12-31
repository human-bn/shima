use std::sync::{Arc, atomic::Ordering};

use converter::kinds::Kind;
use serde::Deserialize;
use serde_json::{Value, json};
use tauri::{
    AppHandle, Manager, State,
    ipc::{Channel, Response},
};

use super::{
    Order, Program, Target, apply, asking, care, chooser, chosen, converting, go, held, leave,
    left, local, on_main, open_first, opened, renew, return_to_start, start_again, system,
    take_shortcut, tell, tray_drawn,
};
use crate::{
    chats::Desk,
    convert::work::Work as Converting,
    details,
    gate::{self, Work},
    graph::{Point, Seen},
    keyring,
    keys::Keys,
    local::Chosen,
    math::{self, Given, Row, Rows},
    notes::{self, Setup},
    place::Area,
    provider::{Failure, Name},
    settings,
    updates::Updates,
};

/// The page follows the program again after it was started anew.
#[tauri::command]
pub fn follow_program(app: AppHandle, program: State<Program>, orders: Channel<Order>) {
    *held(&program.orders) = Some(orders);
    if let Some(kept) = held(&program.kept).take() {
        program.send(Order::Kept { kept });
    }
    on_main(&app, |app| {
        tell(app);
        let program = app.state::<Program>();
        program.tray.store(false, Ordering::Release);
        let layout = held(&program.layout).clone();
        match layout {
            Some(plan) if program.is_open() => {
                let view = held(&program.view).clone();
                program.send(Order::Show {
                    run: program.run.load(Ordering::Acquire),
                    began: 0.0,
                    plan,
                    target: Some(Target {
                        view,
                        tab: None,
                        item: None,
                    }),
                    tip: false,
                });
            }
            _ => return_to_start(app),
        }
    });
}

#[tauri::command]
pub fn change_view(app: AppHandle, program: State<Program>, view: String, run: u64) {
    let known = held(&program.layout)
        .as_ref()
        .is_some_and(|layout| layout.views.contains_key(&view));
    if known && program.is_open() && run == program.run.load(Ordering::Acquire) {
        held(&program.view).clone_from(&view);
        on_main(&app, move |app| {
            system::change_view(app, &view);
            if view != chooser::APP {
                chooser::stop(app);
            }
            opened(app, &view);
        });
    }
}

#[tauri::command]
pub fn close(app: AppHandle) {
    on_main(&app, leave);
}

/// The page tells that its own closing movement is over. Only Windows needs this.
#[tauri::command]
pub fn closed(app: AppHandle, run: u64) {
    on_main(&app, move |app| left(app, run));
}

/// The page has cleaned up after the program was closed.
#[tauri::command]
pub fn swept(app: AppHandle, run: u64) {
    on_main(&app, move |app| {
        let program = app.state::<Program>();
        if !program.is_open() && run == program.run.load(Ordering::Acquire) {
            system::swept(app);
        }
    });
}

/// The page tells what only it knows, and then it starts anew.
#[tauri::command]
pub fn handed_over(app: AppHandle, kept: String) {
    on_main(&app, |app| renew::handed_over(app, kept));
}

/// The page has nothing more to show. A click can open the panel until this runs, so it is asked here.
#[tauri::command]
pub fn rested(app: AppHandle, run: u64) {
    on_main(&app, move |app| {
        let program = app.state::<Program>();
        let tray = program.tray.load(Ordering::Acquire);
        if program.is_open() || tray || run != program.run.load(Ordering::Acquire) {
            return;
        }
        system::rest(app);
        let first = !program.ready.swap(true, Ordering::AcqRel);
        if first {
            open_first(app);
        }
        care::remind(app);
        renew::rested(app);
    });
}

#[tauri::command]
pub fn quit(app: AppHandle) {
    app.exit(0);
}

/// Changes one setting of the program, or of an app if one is named.
#[tauri::command]
pub fn change_setting(app: AppHandle, of: Option<String>, key: String, value: Value) {
    let settings = app.state::<settings::Held>();
    let next = match &of {
        Some(own) => settings.change_own(own, &key, value),
        None => settings.change(&key, value),
    };
    if let Some(next) = next {
        on_main(&app, move |app| {
            if of.as_deref() == Some(math::APP) {
                app.state::<Rows>().follow_settings(&next);
            }
            apply(app, &next);
            chooser::follow_settings(app);
            system::login(app, next.login);
            tell(app);
        });
    }
}

/// While the user chooses new keys, the old ones do nothing.
#[tauri::command]
pub fn wait_for_keys(app: AppHandle, waiting: bool) {
    on_main(&app, move |app| {
        if waiting {
            held(&app.state::<super::HeldShortcut>().shortcut).take();
        } else {
            let _ = take_shortcut(app, &chosen(app).shortcut);
            tell(app);
        }
    });
}

/// Tells whether the new keys count now. If they are taken, the old ones return.
#[tauri::command]
pub async fn choose_keys(app: AppHandle, keys: Keys) -> bool {
    if !keys.is_possible() {
        return false;
    }
    let (sender, receiver) = std::sync::mpsc::channel();
    on_main(&app, move |app| {
        let works = take_shortcut(app, &keys).is_ok();
        if works {
            app.state::<settings::Held>()
                .change("shortcut", json!(keys));
        } else {
            let _ = take_shortcut(app, &chosen(app).shortcut);
        }
        tell(app);
        let _ = sender.send(works);
    });
    receiver.recv().unwrap_or(false)
}

#[tauri::command]
pub fn draw_tray(app: AppHandle, run: u64, height: f64) {
    on_main(&app, move |app| tray_drawn(app, run, height));
}

#[tauri::command]
pub fn close_tray(app: AppHandle) {
    on_main(&app, super::close_tray);
}

/// A click in the right-click panel.
#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "kebab-case")]
pub enum Choice {
    /// Opens the program, at a target if there is one.
    Open {
        target: Option<Target>,
    },
    /// Presses the button of a detail. The panel stays open.
    Press {
        app: String,
        detail: String,
    },
    /// Installs the update that is ready.
    Restart,
    Quit,
}

#[tauri::command]
pub fn choose_tray(app: AppHandle, choice: Choice) {
    on_main(&app, move |app| match choice {
        Choice::Open { target } => {
            super::close_tray(app);
            // "Check for updates" opens its row and begins at once.
            if target
                .as_ref()
                .is_some_and(|target| target.item.as_deref() == Some("update"))
            {
                app.state::<Updates>().check(true);
            }
            go(app, target);
        }
        Choice::Press { app: own, detail } => press_detail(app, &own, &detail),
        Choice::Restart => care::restart_to_update(app),
        Choice::Quit => app.exit(0),
    });
}

/// Copy works for every app. Every other button belongs to the work of the app.
fn press_detail(app: &AppHandle, own: &str, id: &str) {
    let all = app.state::<details::Held>().now();
    let Some(detail) = all
        .get(own)
        .and_then(|list| list.iter().find(|one| one.id == id))
    else {
        return;
    };
    match detail.button {
        Some(details::Button::Copy) => {
            let text = detail.copy.as_ref().or(detail.value.as_ref());
            system::copy(text.unwrap_or(&detail.name));
        }
        Some(_) => app.state::<gate::Works>().press(own, id),
        None => {}
    }
}

/// A menu of an app reaches out of the window. Without a place, it is closed.
#[tauri::command]
pub fn set_floating(app: AppHandle, place: Option<Area>) {
    on_main(&app, move |_| system::set_floating(place));
}

#[tauri::command]
pub fn end_tip(app: AppHandle) {
    on_main(&app, super::end_tip);
}

/// A step in the setup of Juno.
#[tauri::command]
pub fn setup_step(app: AppHandle, step: Setup, skip: bool) {
    on_main(&app, move |app| {
        let notes = app.state::<notes::Held>();
        match step {
            Setup::Allow if skip => notes.change(|notes| notes.setup = Setup::Connect),
            Setup::Allow => {
                system::ask_for_recording(app);
                notes.change(|notes| notes.setup = Setup::Restart);
            }
            Setup::Restart => {
                notes.change(|notes| notes.setup = Setup::Connect);
                return start_again(app);
            }
            Setup::Sign => notes.change(|notes| notes.setup = Setup::Connect),
            Setup::Connect => {}
        }
        tell(app);
    });
}

#[tauri::command]
pub fn check_updates(updates: State<Updates>) {
    updates.check(true);
}

#[tauri::command]
pub fn restart_to_update(app: AppHandle) {
    care::restart_to_update(&app);
}

#[tauri::command]
pub fn delete_all(app: AppHandle) {
    on_main(&app, care::delete_all);
}

/// Checks a key with its provider and stores it. Only the settings ask for this, and no app. Nothing means
/// that the key was accepted.
#[tauri::command(async)]
pub fn submit_key(app: AppHandle, provider: Name, key: String) -> Option<Failure> {
    asking::submit(&app, provider, &key).err()
}

#[tauri::command]
pub fn delete_key(app: AppHandle, held: State<keyring::Held>, provider: Name) {
    held.remove(provider);
    on_main(&app, tell);
}

/// Looks for local models, also at an address that the user typed. True means that a program runs.
#[tauri::command(async)]
pub fn look_local(app: AppHandle, address: Option<String>, web: bool) -> &'static str {
    if address
        .as_deref()
        .is_some_and(|typed| local::read_address(typed).is_none())
    {
        return "forbidden";
    }
    if local::look(&app, address.as_deref(), web) {
        "runs"
    } else {
        "down"
    }
}

#[tauri::command(async)]
pub fn choose_local(app: AppHandle, chosen: Chosen, setup: bool) {
    local::choose(&app, chosen, setup);
}

/// The model in use reads only text, so the row above the window is dimmed.
#[tauri::command]
pub fn set_blind(app: AppHandle, blind: bool) {
    app.state::<Program>().blind.store(blind, Ordering::Release);
    on_main(&app, system::switch_off);
}

#[tauri::command(async)]
pub fn sign_in(app: AppHandle) {
    local::sign_in(&app);
}

/// The single place through which an app reaches the system.
#[tauri::command]
pub fn ask(
    app: AppHandle,
    from: String,
    library: u32,
    order: Value,
) -> Result<Value, &'static str> {
    let work = gate::check(&from, library, order)?;
    let works = app.state::<gate::Works>();
    let files = app.state::<Arc<Converting>>();
    Ok(match work {
        Work::Save { content } => json!(works.save(&from, &content)),
        Work::Load {} => works.load(&from),
        Work::Details { list } => {
            if app.state::<details::Held>().set(&from, list) {
                super::tell_soon(&app);
            }
            care::remind(&app);
            Value::Null
        }
        Work::Copy { text } => {
            on_main(&app, move |_| system::copy(&text));
            Value::Null
        }
        Work::OpenLink { address } => {
            on_main(&app, move |app| system::open_link(app, &address));
            Value::Null
        }
        Work::Capture { mode } => {
            on_main(&app, move |app| chooser::set_mode(app, mode));
            Value::Null
        }
        Work::KeepPictures { ids } => {
            app.state::<chooser::Pictures>().keep(&ids);
            Value::Null
        }
        Work::SendRequest { id, chat, question } => {
            asking::ask(&app, id, chat, question);
            Value::Null
        }
        Work::SaveChat { chat } => {
            let handle = app.clone();
            app.state::<Desk>().later(move |chats| {
                let pictures = handle.state::<chooser::Pictures>();
                chats.save(&chat, |id| Some(pictures.written(id)?.file));
            });
            Value::Null
        }
        Work::RenameChat { id, name } => {
            let desk = app.state::<Desk>();
            desk.later(move |chats| chats.rename(id, &name));
            Value::Null
        }
        Work::DeleteChat { id } => {
            app.state::<Desk>().later(move |chats| chats.delete(id));
            Value::Null
        }
        Work::Chats {}
        | Work::OpenChat { .. }
        | Work::SearchChats { .. }
        | Work::UnlockFile { .. }
        | Work::EstimateFiles { .. } => {
            return Err(gate::REFUSED);
        }
        Work::End { id } => {
            app.state::<gate::Works>().press(&from, &id);
            Value::Null
        }
        Work::Connect { question } => {
            asking::connect(&app, question);
            Value::Null
        }
        Work::ChooseFiles {} => {
            converting::choose_files(&app);
            Value::Null
        }
        Work::RemoveFile { id } => {
            files.remove(id);
            Value::Null
        }
        Work::ClearFiles {} => {
            files.clear();
            Value::Null
        }
        Work::StartFiles { to, ids } => {
            let to = Kind::of(&to).ok_or(gate::REFUSED)?;
            files.start(to, &ids);
            Value::Null
        }
        Work::JoinFiles { ids } => {
            files.join(&ids);
            Value::Null
        }
        Work::StopFiles {} => {
            files.stop();
            Value::Null
        }
        Work::ResumeFiles {} => {
            files.resume();
            Value::Null
        }
        Work::ShowResults {} => {
            converting::show(&app);
            Value::Null
        }
        Work::ChooseFolder {} => {
            converting::choose_folder(&app);
            Value::Null
        }
        Work::OpenStorage {} => {
            on_main(&app, system::open_storage);
            Value::Null
        }
        Work::ForgetPicture { id } => {
            app.state::<chooser::Pictures>().drop_one(id);
            Value::Null
        }
    })
}

/// What an app reads can take a moment, and it waits for everything that was saved before.
#[tauri::command(async)]
pub fn read(
    app: AppHandle,
    from: String,
    library: u32,
    order: Value,
) -> Result<Value, &'static str> {
    let desk = app.state::<Desk>();
    let read = match gate::check(&from, library, order)? {
        Work::Chats {} => {
            desk.now(|chats| json!({ "list": chats.list(), "last": chats.interrupted() }))
        }
        Work::OpenChat { id } => desk.now(move |chats| json!(chats.open(id))),
        Work::SearchChats { text } => desk.now(move |chats| json!(chats.search(&text))),
        Work::UnlockFile { id, password } => {
            let files = app.state::<Arc<Converting>>();
            Some(json!(files.unlock(id, &password)))
        }
        Work::EstimateFiles { to, ids } => {
            let to = Kind::of(&to).ok_or(gate::REFUSED)?;
            Some(app.state::<Arc<Converting>>().estimate(to, &ids))
        }
        _ => return Err(gate::REFUSED),
    };
    Ok(read.unwrap_or_default())
}

/// Tells the page which mode is on, and every picture that was taken.
#[tauri::command]
pub fn follow_selecting(program: State<Program>, news: Channel<Value>) {
    *held(&program.juno) = Some(news);
}

/// Tells the page everything about the files and their results, at once and after every change.
#[tauri::command]
pub fn follow_converting(
    program: State<Program>,
    files: State<Arc<Converting>>,
    news: Channel<Value>,
) {
    let _ = news.send(json!({ "facts": files.facts() }));
    *held(&program.files) = Some(news);
}

/// The pixels of a picture that waits in the chat: its width, its height, and four bytes for each one.
#[tauri::command]
pub fn picture(
    pictures: State<chooser::Pictures>,
    from: String,
    id: u64,
    width: u32,
    height: u32,
) -> Result<Response, &'static str> {
    let bytes = chooser::may(&from).then(|| pictures.preview(id, width, height));
    bytes.flatten().map(Response::new).ok_or(gate::REFUSED)
}

/// Tells the page every answer of the engine, and gives it the saved rows.
#[tauri::command]
pub fn follow_math(app: AppHandle, program: State<Program>, news: Channel<Value>) -> Vec<Row> {
    let channel = news.clone();
    *held(&program.math) = Some(news);
    let rows = app.state::<Rows>();
    let handle = app.clone();
    rows.follow(
        move |reports| {
            let _ = channel.send(json!({ "reports": reports }));
        },
        move |detail| {
            let list = detail.into_iter().collect();
            if handle.state::<details::Held>().set(math::APP, list) {
                super::tell_soon(&handle);
            }
        },
    );
    rows.saved()
}

#[tauri::command]
pub fn set_rows(state: State<Rows>, rows: Vec<Given>, change: u64) -> Option<Vec<u64>> {
    Some(state.set(state.complete(rows)?, change))
}

/// Opens or closes the second part of an app. While its edge is dragged, only the width changes.
#[tauri::command]
pub fn set_beside(app: AppHandle, open: bool, width: Option<f64>) {
    on_main(&app, move |app| super::set_beside(app, open, width));
}

/// The curves of all rows in one block of numbers. It is calculated apart from the window.
#[tauri::command(async)]
pub fn graph_lines(state: State<Rows>, seen: Seen) -> Response {
    Response::new(state.lines(seen))
}

#[tauri::command(async)]
pub fn graph_points(state: State<Rows>, id: u64, seen: Seen) -> Vec<Point> {
    state.points(id, seen)
}

#[tauri::command(async)]
pub fn graph_value(
    state: State<Rows>,
    id: u64,
    column: f64,
    line: f64,
    seen: Seen,
) -> Option<Point> {
    state.value(id, (column, line), seen)
}

#[tauri::command]
pub fn read_text(text: &str) -> Vec<String> {
    math::read(text)
}
