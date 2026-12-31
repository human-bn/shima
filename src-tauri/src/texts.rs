use std::sync::LazyLock;

use serde::Deserialize;

/// The words that the system part draws by itself. They stand in the same file as those of the page.
#[derive(Deserialize)]
pub struct Texts {
    pub cancel: String,
    pub select: Select,
    pub converter: Converter,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Select {
    pub hint: String,
    pub display: String,
    pub display_size: String,
    pub display_name: String,
    pub upload: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Converter {
    pub runs: String,
    pub done: String,
    pub one: String,
    pub damaged: String,
    pub unsupported: String,
    pub unsaved: String,
    pub password_needed: String,
    pub slow: String,
}

pub static TEXTS: LazyLock<Texts> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../src/texts.json")).expect("texts.json is damaged")
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_of_the_layer_are_there_jr2_jr5() {
        assert_eq!(TEXTS.select.hint, "Drag to select");
        assert!(TEXTS.select.display_size.contains("{number}"));
    }
}
