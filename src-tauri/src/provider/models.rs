//! The models that a key offers, and the short rules that find the default one among them. A provider
//! names no default in its list, so the program knows only the lines, and never a version.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub name: String,
    /// Whether the user can choose how much the model thinks.
    pub efforts: bool,
    pub sees: bool,
    /// The tool that searches the web, if the model can use one.
    pub search: Option<String>,
    /// Whether the model answers without thinking first, if the question wants it.
    #[serde(default)]
    pub skips_thinking: bool,
    /// How many tokens fit into a question and its answer.
    pub room: u64,
    /// Only good for comparing it with other models of the same provider.
    pub made: u64,
}

/// The lines of a provider. Auto takes the newest model of its line, or a weaker one, and never a
/// stronger one, because that would cost more.
#[derive(Clone, Copy)]
pub struct Lines {
    pub strong: &'static str,
    pub auto: &'static str,
    pub light: &'static str,
}

impl Lines {
    /// The models on a computer belong to no line.
    pub const NONE: Self = Self {
        strong: "",
        auto: "",
        light: "",
    };
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Choice {
    pub auto: Option<Model>,
    pub suggested: Vec<Model>,
    pub others: Vec<Model>,
}

/// The first number of a name, such as 6.2 in “GPT-6.2 Sol”.
pub fn version(name: &str) -> (u32, u32) {
    let from = name.find(|one: char| one.is_ascii_digit());
    let digits = name[from.unwrap_or(name.len())..]
        .split(|one: char| !one.is_ascii_digit() && one != '.')
        .next()
        .unwrap_or_default();
    let mut parts = digits.split('.').map(|part| part.parse().unwrap_or(0));
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0))
}

/// The newest model of a line.
fn newest(models: &[Model], line: &str) -> Option<Model> {
    let is_own = |model: &&Model| {
        let mut words = model.name.split(' ');
        words.any(|word| word.eq_ignore_ascii_case(line))
    };
    let own = models.iter().filter(is_own);
    own.max_by_key(|model| version(&model.name)).cloned()
}

pub fn light(models: &[Model], lines: Lines) -> Option<Model> {
    newest(models, lines.light).or_else(|| newest(models, lines.auto))
}

pub fn sort(mut models: Vec<Model>, lines: Lines) -> Choice {
    models.sort_by(|one, two| {
        let age = |model: &Model| (model.made, version(&model.name));
        age(two)
            .cmp(&age(one))
            .then_with(|| one.name.cmp(&two.name))
    });
    models.dedup_by(|one, two| one.name == two.name);
    let suggested: Vec<Model> = [lines.strong, lines.auto, lines.light]
        .into_iter()
        .filter_map(|line| newest(&models, line))
        .collect();
    let auto = newest(&models, lines.auto).or_else(|| newest(&models, lines.light));
    models.retain(|model| !suggested.contains(model));
    Choice {
        auto,
        suggested,
        others: models,
    }
}

/// Makes a name out of the words of an address, such as “Mistral Medium 3.5” out of mistral-medium-3-5.
pub fn spoken(id: &str) -> String {
    let mut name = String::new();
    let mut number = false;
    for word in id.split('-') {
        let digits = word.bytes().all(|byte| byte.is_ascii_digit());
        if !name.is_empty() {
            name.push(if digits && number { '.' } else { ' ' });
        }
        let mut letters = word.chars();
        name.extend(letters.next().map(|first| first.to_ascii_uppercase()));
        name.push_str(letters.as_str());
        number = digits;
    }
    name
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn model(name: &str, made: u64) -> Model {
        Model {
            id: name.to_lowercase().replace([' ', '.'], "-"),
            name: name.into(),
            efforts: true,
            sees: true,
            search: Some("web_search".into()),
            skips_thinking: false,
            room: 1_000_000,
            made,
        }
    }

    fn names(models: &[Model]) -> Vec<&str> {
        models.iter().map(|model| model.name.as_str()).collect()
    }

    const CLAUDE: Lines = Lines {
        strong: "opus",
        auto: "sonnet",
        light: "haiku",
    };

    #[test]
    fn the_models_stand_as_on_the_board_jr57() {
        let list = [
            ("Sonnet 5", 3),
            ("Opus 5", 4),
            ("Haiku 5.5", 9),
            ("Fable 5.1", 7),
            ("Opus 5.6", 11),
            ("Sonnet 5.5", 5),
            ("Opus 5.5", 6),
            ("Fable 5.2", 8),
            ("Sonnet 5.6", 10),
        ];
        let choice = sort(list.map(|(name, made)| model(name, made)).to_vec(), CLAUDE);
        assert_eq!(choice.auto.unwrap().name, "Sonnet 5.6");
        assert_eq!(
            names(&choice.suggested),
            ["Opus 5.6", "Sonnet 5.6", "Haiku 5.5"]
        );
        assert_eq!(
            names(&choice.others),
            [
                "Fable 5.2",
                "Fable 5.1",
                "Opus 5.5",
                "Sonnet 5.5",
                "Opus 5",
                "Sonnet 5"
            ]
        );
    }

    #[test]
    fn auto_never_takes_a_stronger_model_j19() {
        let auto = |list: &[&str]| {
            let list = list.iter().map(|name| model(name, 1)).collect();
            sort(list, CLAUDE).auto.map(|model| model.name)
        };
        assert_eq!(
            auto(&["Opus 5.6", "Sonnet 5.5", "Haiku 5.5"]).unwrap(),
            "Sonnet 5.5"
        );
        assert_eq!(auto(&["Opus 5.6", "Haiku 5.5"]).unwrap(), "Haiku 5.5");
        assert_eq!(auto(&["Opus 5.6", "Fable 5.2"]), None);
        assert_eq!(
            auto(&["Sonnet 5.6", "Sonnet 5.10", "Sonnet 6"]).unwrap(),
            "Sonnet 6"
        );
        assert_eq!(auto(&["Sonnet 5.6", "Sonnet 5.10"]).unwrap(), "Sonnet 5.10");
        assert_eq!(auto(&[]), None);
    }

    #[test]
    fn a_name_is_made_of_the_words_of_an_address() {
        for (id, name) in [
            ("mistral-medium-3-5", "Mistral Medium 3.5"),
            ("mistral-5-flash", "Mistral 5 Flash"),
            ("mistral-large-4", "Mistral Large 4"),
        ] {
            assert_eq!(spoken(id), name);
        }
    }
}
