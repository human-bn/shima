use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{App, State, WebviewUrl, WebviewWindowBuilder, generate_context, generate_handler};

const PROGRAM: &str = "program";

#[derive(Default)]
struct Page {
    ready: AtomicBool,
}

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
    WebviewWindowBuilder::new(app, PROGRAM, WebviewUrl::default())
        .visible(false)
        .focused(false)
        .skip_taskbar(true)
        .build()?;
    Ok(())
}

#[cfg(feature = "test-entrance")]
fn open_entrance(app: tauri::AppHandle) {
    use crate::entrance::{Request, open};
    use serde_json::json;
    use tauri::Manager;

    open(move |request| match request {
        Request::State => json!({
            "name": app.package_info().name,
            "identifier": app.config().identifier,
            "pageReady": app.state::<Page>().ready.load(Ordering::Acquire),
            "visible": app
                .get_webview_window(PROGRAM)
                .and_then(|window| window.is_visible().ok()),
        }),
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
