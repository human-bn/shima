//! What the small program tells the main one, line by line. A result follows its line as plain bytes.

use std::io::{self, BufRead, Read, Write};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Failed {
    Damaged,
    Unsupported,
    Password,
}

impl Failed {
    const ALL: [(Self, &str); 3] = [
        (Self::Damaged, "damaged"),
        (Self::Unsupported, "unsupported"),
        (Self::Password, "password"),
    ];
}

#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// How many results there will be.
    Count(u32),
    /// One finished result.
    Result(Vec<u8>),
    Failed(Failed),
}

/// No result is longer than this. A small program that says more is broken.
const LONGEST: usize = 2 << 30;

pub fn write(to: &mut impl Write, message: &Message) -> io::Result<()> {
    match message {
        Message::Count(count) => writeln!(to, "count {count}")?,
        Message::Result(bytes) => {
            writeln!(to, "result {}", bytes.len())?;
            to.write_all(bytes)?;
        }
        Message::Failed(failed) => {
            let word = Failed::ALL.iter().find(|(one, _)| one == failed);
            writeln!(to, "failed {}", word.map_or("damaged", |(_, word)| word))?;
        }
    }
    to.flush()
}

/// The next message. Nothing means that the other side has ended or talks nonsense.
pub fn read(from: &mut impl BufRead) -> Option<Message> {
    let mut line = String::new();
    from.by_ref().take(64).read_line(&mut line).ok()?;
    let (word, value) = line.strip_suffix('\n')?.split_once(' ')?;
    match word {
        "count" => value.parse().ok().map(Message::Count),
        "result" => {
            let length: usize = value.parse().ok().filter(|length| *length <= LONGEST)?;
            let mut bytes = Vec::new();
            from.take(length as u64).read_to_end(&mut bytes).ok()?;
            (bytes.len() == length).then_some(Message::Result(bytes))
        }
        "failed" => {
            let failed = Failed::ALL.iter().find(|(_, own)| *own == value)?;
            Some(Message::Failed(failed.0))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_message_arrives_and_nonsense_does_not() {
        let all = [
            Message::Count(3),
            Message::Result(b"one\ntwo".to_vec()),
            Message::Result(Vec::new()),
            Message::Failed(Failed::Password),
        ];
        let mut written = Vec::new();
        for one in &all {
            write(&mut written, one).unwrap();
        }
        let mut from = &written[..];
        for one in &all {
            assert_eq!(read(&mut from).as_ref(), Some(one));
        }
        assert_eq!(read(&mut from), None);
        for wrong in [
            "result 9\nshort",
            "result 99999999999\n",
            "count x\n",
            "hello\n",
            "failed no\n",
            "count 3",
        ] {
            assert_eq!(read(&mut wrong.as_bytes()), None, "{wrong}");
        }
    }
}
