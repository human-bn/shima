use std::{collections::HashMap, sync::LazyLock};

use serde::Deserialize;

#[derive(Deserialize)]
pub struct Shadow {
    pub down: f64,
    pub blur: f64,
    pub strength: [f64; 2],
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Times {
    pub small: u32,
    pub medium: u32,
    pub large: u32,
    #[cfg_attr(windows, allow(dead_code))]
    pub settle: u32,
    pub follow: u32,
    #[cfg_attr(windows, allow(dead_code))]
    pub permission: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Closed {
    pub fan: f64,
    pub up: f64,
    pub window_scale: f64,
    pub extras_up: f64,
    #[cfg_attr(windows, allow(dead_code))]
    pub tray_up: f64,
}

/// The small, medium and large times of the other speeds.
#[derive(Deserialize)]
pub struct Speeds {
    pub slow: [u32; 3],
    pub medium: [u32; 3],
    pub instant: [u32; 3],
}

#[derive(Clone, Copy, Deserialize)]
pub struct Size {
    pub width: f64,
    pub height: f64,
    pub least: f64,
    #[serde(default)]
    pub extras: bool,
}

#[derive(Deserialize)]
pub struct Shadows {
    pub button: Shadow,
    pub window: Shadow,
    #[cfg_attr(windows, allow(dead_code))]
    pub tip: Shadow,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Color {
    Same(String),
    Themes([String; 2]),
}

#[derive(Deserialize)]
pub struct Look {
    colors: HashMap<String, Color>,
    pub shadows: Shadows,
    pub times: Times,
    pub speeds: Speeds,
    pub accents: HashMap<String, String>,
    pub curve: [f32; 4],
    sizes: HashMap<String, f64>,
    pub closed: Closed,
    pub settings: Size,
    /// How much of a part is seen that cannot be used.
    #[cfg_attr(windows, allow(dead_code))]
    pub off: f32,
}

impl Look {
    pub fn size(&self, name: &str) -> f64 {
        self.sizes[name]
    }

    pub fn color(&self, name: &str, light: bool) -> &str {
        match &self.colors[name] {
            Color::Same(color) => color,
            Color::Themes(colors) => &colors[usize::from(light)],
        }
    }

    /// The parts of an accent color: red, green and blue.
    #[cfg_attr(windows, allow(dead_code))]
    pub fn accent(&self, color: &str) -> [f64; 3] {
        let [red, green, blue, _] = parts(color);
        [red, green, blue]
    }

    pub fn parts(&self, name: &str, light: bool) -> [f64; 4] {
        parts(self.color(name, light))
    }
}

fn parts(color: &str) -> [f64; 4] {
    if let Some(hex) = color.strip_prefix('#') {
        let part = |at: usize| {
            u8::from_str_radix(&hex[at..at + 2], 16).map_or(0.0, |value| f64::from(value) / 255.0)
        };
        return [part(0), part(2), part(4), 1.0];
    }
    let mut found = [0.0; 4];
    let inside = color.trim_start_matches("rgba(").trim_end_matches(')');
    for (index, part) in inside.split(',').take(4).enumerate() {
        let value: f64 = part.trim().parse().unwrap_or_default();
        found[index] = if index < 3 { value / 255.0 } else { value };
    }
    found
}

pub static LOOK: LazyLock<Look> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../src/look.json")).expect("look.json is damaged")
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_forms_of_a_color_are_read() {
        assert_eq!(parts("#ff0000"), [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(parts("rgba(255, 0, 51, 0.86)"), [1.0, 0.0, 0.2, 0.86]);
    }
}
