//! What every provider has in common. Each one has its own adapter, and nothing else knows its interface.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

pub mod claude;

/// The fixed instructions of Juno, word for word as in the plan.
pub const INSTRUCTIONS: &str = include_str!("provider/instructions.txt");

/// An answer may use this many tokens, so that thinking does not cut it off.
pub const LONGEST_ANSWER: u32 = 32_000;

/// How often the model may search the web for one answer.
pub const MOST_SEARCHES: u32 = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Effort {
    Low,
    #[default]
    Medium,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum From {
    User,
    Model,
}

/// A picture as it is saved and sent, with its size in pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub file: Arc<Vec<u8>>,
    pub width: u32,
    pub height: u32,
}

/// Earlier answers hold only their visible text, and never what the model thought.
#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub from: From,
    pub text: String,
    pub pictures: Vec<Picture>,
}

/// One question with everything that was said before.
#[derive(Clone, Debug)]
pub struct Chat {
    /// Without a name, the default model of the provider answers.
    pub model: Option<String>,
    pub effort: Effort,
    pub search: bool,
    /// Nothing of a temporary chat stays at the provider, wherever it allows that.
    pub temporary: bool,
    pub messages: Vec<Message>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Source {
    pub title: String,
    pub address: String,
}

/// What arrives while a model answers.
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    /// The model has begun to search the web, or it has the results.
    Searches(bool),
    Text(String),
    Source(Source),
    End(End),
}

#[derive(Clone, Debug, PartialEq)]
pub enum End {
    Done,
    /// The provider paused a long answer. The same question goes on with these parts of its answer.
    Paused(serde_json::Value),
    Failed(Failure),
}

/// Why there is no answer, or only a part of it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "why")]
pub enum Failure {
    Lost,
    Overloaded,
    Limited { seconds: u64 },
    Empty,
    Failed,
    Key,
    Model,
    Credit,
    Large,
}

pub trait Provider: Sync {
    /// The address that a question goes to, and nothing else.
    fn address(&self) -> String;
    /// The headers with the key, and the body. Earlier messages always look exactly the same.
    fn question(&self, chat: &Chat, paused: &[serde_json::Value], key: &str) -> Written;
    fn reader(&self) -> Box<dyn Reader>;
    /// What an answer without the status 200 means.
    fn failure(&self, status: u16, wait: Option<u64>, body: &[u8]) -> Failure;
    /// How many tokens a question may have altogether.
    fn room(&self) -> u64;
    /// How many tokens a picture needs.
    fn weight(&self, picture: &Picture) -> u64;
}

pub struct Written {
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

pub trait Reader {
    /// Reads the next piece and tells what is new. False means that the stream is damaged.
    fn read(&mut self, data: &[u8], tell: &mut dyn FnMut(News)) -> bool;
}

/// A token holds at least this many bytes of text. A smaller guess would leave out too little.
const BYTES_OF_A_TOKEN: u64 = 2;
/// Every message needs a few tokens for itself.
const FRAME: u64 = 8;

/// A chat that is too long leaves out its oldest pictures first, and then its oldest questions with their
/// answers. The newest question always stays whole.
pub fn fit(chat: &mut Chat, provider: &dyn Provider) {
    let words = |text: &str| (text.len() as u64).div_ceil(BYTES_OF_A_TOKEN);
    let weigh = |message: &Message| {
        let pictures: u64 = message
            .pictures
            .iter()
            .map(|one| provider.weight(one))
            .sum();
        words(&message.text) + pictures + FRAME
    };
    let room = provider
        .room()
        .saturating_sub(u64::from(LONGEST_ANSWER) + words(INSTRUCTIONS));
    let mut all: u64 = chat.messages.iter().map(weigh).sum();
    let newest = chat.messages.len().saturating_sub(1);
    for message in &mut chat.messages[..newest] {
        while all > room && !message.pictures.is_empty() {
            all -= provider.weight(&message.pictures.remove(0));
        }
    }
    let mut from = 0;
    while all > room && from < newest {
        all -= weigh(&chat.messages[from]);
        from += 1;
        while from < newest && chat.messages[from].from == From::Model {
            all -= weigh(&chat.messages[from]);
            from += 1;
        }
    }
    chat.messages.drain(..from);
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn says(from: From, text: &str) -> Message {
        Message {
            from,
            text: text.into(),
            pictures: Vec::new(),
        }
    }

    pub fn picture(side: u32) -> Picture {
        Picture {
            file: Arc::new(vec![1, 2, 3]),
            width: side,
            height: side,
        }
    }

    pub fn chat(messages: Vec<Message>) -> Chat {
        Chat {
            model: None,
            effort: Effort::Medium,
            search: true,
            temporary: false,
            messages,
        }
    }

    struct Small(u64);

    impl Provider for Small {
        fn address(&self) -> String {
            String::new()
        }

        fn question(&self, _: &Chat, _: &[serde_json::Value], _: &str) -> Written {
            Written {
                headers: Vec::new(),
                body: Vec::new(),
            }
        }

        fn reader(&self) -> Box<dyn Reader> {
            claude::Claude::default().reader()
        }

        fn failure(&self, _: u16, _: Option<u64>, _: &[u8]) -> Failure {
            Failure::Failed
        }

        fn room(&self) -> u64 {
            u64::from(LONGEST_ANSWER) + INSTRUCTIONS.len().div_ceil(2) as u64 + self.0
        }

        fn weight(&self, _: &Picture) -> u64 {
            1000
        }
    }

    #[test]
    fn a_long_chat_leaves_out_pictures_first_and_then_questions_jr31() {
        let long = || {
            let mut messages = Vec::new();
            for number in 0..100 {
                let mut question = says(From::User, &format!("question {number:02}"));
                question.pictures = vec![picture(100)];
                messages.extend([question, says(From::Model, "answer")]);
            }
            messages.push(says(From::User, "the newest"));
            chat(messages)
        };
        let pictures = |chat: &Chat| -> Vec<usize> {
            let has = |(at, one): (usize, &Message)| (!one.pictures.is_empty()).then_some(at / 2);
            chat.messages.iter().enumerate().filter_map(has).collect()
        };
        let mut whole = long();
        fit(&mut whole, &Small(1_000_000));
        assert_eq!((whole.messages.len(), pictures(&whole).len()), (201, 100));
        let mut fewer = long();
        fit(&mut fewer, &Small(53_000));
        assert_eq!(fewer.messages.len(), 201);
        assert_eq!(pictures(&fewer).first(), Some(&50));
        let mut short = long();
        fit(&mut short, &Small(300));
        assert!(pictures(&short).is_empty() && short.messages.len() < 30);
        assert_eq!(short.messages[0].from, From::User);
        assert_eq!(short.messages.last().unwrap().text, "the newest");
        let mut only = chat(vec![says(From::User, &"word ".repeat(1000))]);
        fit(&mut only, &Small(10));
        assert_eq!(only.messages.len(), 1);
    }

    #[test]
    fn the_instructions_are_those_of_the_plan() {
        let plan = include_str!("../../docs/plan/Juno.md");
        let begin = plan.find("You are Juno,").unwrap();
        let end = begin + plan[begin..].find("\n```").unwrap();
        assert_eq!(INSTRUCTIONS.trim_end(), &plan[begin..end]);
    }
}
