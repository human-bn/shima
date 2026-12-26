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

pub fn run() {
    tauri::Builder::default()
        .manage(Page::default())
        .invoke_handler(generate_handler![page_ready])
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
        Request::Quit => {
            app.exit(0);
            json!({ "quitting": true })
        }
    });
}
