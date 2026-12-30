use std::{env, fs};

use serde_json::{Value, json};

fn main() {
    println!("cargo:rerun-if-changed=../branding.json");
    let text = fs::read_to_string("../branding.json").expect("branding.json is missing");
    let brand: Value = serde_json::from_str(&text).expect("branding.json is damaged");
    let given = env::var("TAURI_CONFIG").unwrap_or_else(|_| "{}".into());
    let mut config: Value = serde_json::from_str(&given).expect("TAURI_CONFIG is damaged");
    config["productName"] = json!(brand["name"]);
    config["identifier"] = json!(brand["identifier"]);
    unsafe { env::set_var("TAURI_CONFIG", config.to_string()) };
    println!("cargo:rustc-env=TAURI_CONFIG={config}");
    describe_apps();
    println!("cargo:rustc-env=UPDATES={}", brand["updates"]);
    tauri_build::build();
}

/// Joins the descriptions of all apps. The app for tests is only in builds for tests.
fn describe_apps() {
    let mut folders = vec!["../src/apps"];
    if env::var_os("CARGO_FEATURE_TEST_ENTRANCE").is_some() {
        folders.push("../tests/apps");
    }
    let mut apps = Vec::new();
    for folder in folders {
        println!("cargo:rerun-if-changed={folder}");
        let mut paths: Vec<_> = fs::read_dir(folder)
            .expect("the apps are missing")
            .flatten()
            .map(|entry| entry.path().join("app.json"))
            .filter(|path| path.exists())
            .collect();
        paths.sort();
        for path in paths {
            println!("cargo:rerun-if-changed={}", path.display());
            let text = fs::read_to_string(&path).expect("an app cannot be read");
            apps.push(serde_json::from_str::<Value>(&text).expect("an app.json is damaged"));
        }
    }
    let out = std::path::Path::new(&env::var("OUT_DIR").unwrap()).join("apps.json");
    fs::write(out, Value::Array(apps).to_string()).expect("the apps cannot be written");
}
