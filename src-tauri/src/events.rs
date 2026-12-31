/// Reads the stream of a provider: lines that begin with "data:" hold one piece of news each. The pieces
/// of the network end anywhere, also in the middle of a letter.
#[derive(Default)]
pub struct Events {
    rest: Vec<u8>,
    /// Every line is a piece of news, without a word before it.
    plain: bool,
}

/// A single line is never longer. A server that sends more is broken or hostile.
const LONGEST: usize = 16 << 20;

impl Events {
    pub fn of_lines() -> Self {
        Self {
            plain: true,
            ..Self::default()
        }
    }

    /// Takes the next piece and hands over every line that is complete. False means that the stream is
    /// damaged.
    pub fn read(&mut self, data: &[u8], mut take: impl FnMut(&str)) -> bool {
        self.rest.extend_from_slice(data);
        let mut from = 0;
        while let Some(length) = self.rest[from..].iter().position(|byte| *byte == b'\n') {
            let line = &self.rest[from..from + length];
            from += length + 1;
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            let news = if self.plain {
                Some(line).filter(|line| !line.is_empty())
            } else {
                line.strip_prefix(b"data:")
            };
            if let Some(text) = news {
                let Ok(text) = std::str::from_utf8(text) else {
                    return false;
                };
                take(text.strip_prefix(' ').unwrap_or(text));
            }
        }
        self.rest.drain(..from);
        self.rest.len() <= LONGEST
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stream_is_read_in_pieces_of_every_size() {
        let stream = "event: ping\ndata: {\"a\":1}\r\n\ndata:zwölf — 十二\n: note\ndata: last\n";
        for size in 1..stream.len() {
            let (mut events, mut found) = (Events::default(), Vec::new());
            for piece in stream.as_bytes().chunks(size) {
                assert!(events.read(piece, |text| found.push(text.to_owned())));
            }
            assert_eq!(found, ["{\"a\":1}", "zwölf — 十二", "last"], "{size}");
        }
    }

    #[test]
    fn a_line_without_an_end_is_refused() {
        let mut events = Events::default();
        assert!(events.read(b"data: ", |_| {}));
        assert!(!events.read(&vec![b'a'; LONGEST + 1], |_| {}));
        assert!(!Events::default().read(b"data: \xff\n", |_| {}));
    }
}
