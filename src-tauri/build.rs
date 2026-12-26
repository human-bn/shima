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
    tauri_build::build();
}
