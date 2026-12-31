use std::{
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

#[cfg(target_os = "macos")]
use crate::mac::net as system;
#[cfg(windows)]
use crate::win::net as system;

/// No internet, or a connection that broke off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lost;

/// How long a silent connection is waited for.
pub const REST: Duration = Duration::from_secs(20);

pub enum Part {
    Begin {
        status: u16,
        length: Option<u64>,
        /// How many seconds the server asks to wait before the next question.
        wait: Option<u64>,
    },
    Data(Vec<u8>),
}

/// A question to a server, with headers that nobody else may see. Without a body it only reads.
pub struct Question {
    pub address: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: Option<Vec<u8>>,
}

/// How long a connection may take to open, and how long it may stay without a word.
#[derive(Clone, Copy)]
pub struct Patience {
    pub open: Duration,
    pub rest: Duration,
}

/// What a piece of an answer means for the connection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Go {
    /// The server lives, but it said nothing new.
    On,
    Word,
    End,
}

/// Ends a connection at once, also while nothing arrives.
#[derive(Clone, Default)]
pub struct Stop(Arc<Mutex<Signal>>);

#[derive(Default)]
struct Signal {
    pressed: bool,
    wake: Option<Box<dyn FnOnce() + Send>>,
}

impl Stop {
    fn with<T>(&self, work: impl FnOnce(&mut Signal) -> T) -> T {
        work(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn press(&self) {
        let wake = self.with(|signal| {
            signal.pressed = true;
            signal.wake.take()
        });
        if let Some(wake) = wake {
            wake();
        }
    }

    pub fn is_pressed(&self) -> bool {
        self.with(|signal| signal.pressed)
    }

    /// Calls this once as soon as Stop is pressed, also if that has happened before.
    pub fn on_press(&self, wake: impl FnOnce() + Send + 'static) {
        let mut wake: Option<Box<dyn FnOnce() + Send>> = Some(Box::new(wake));
        let pressed = self.with(|signal| {
            if !signal.pressed {
                signal.wake = wake.take();
            }
            signal.pressed
        });
        if let (true, Some(wake)) = (pressed, wake) {
            wake();
        }
    }
}

/// Sends a question once and reads its answer piece by piece. It never follows a redirect, because the
/// headers and the content belong only to this address.
pub fn send(
    question: Question,
    patience: Patience,
    stop: &Stop,
    take: impl FnMut(Part) -> Go,
) -> Result<(), Lost> {
    if stop.is_pressed() {
        return Err(Lost);
    }
    system::send(question, patience, stop, take)
}

/// Opens the connection to an address, so that the next question finds it ready. Nothing else is sent.
pub fn connect(address: &str) {
    system::connect(address);
}

/// Reads an address piece by piece, until `take` refuses one.
pub fn read(address: &str, take: impl FnMut(Part) -> bool) -> Result<(), Lost> {
    system::read(address, take)
}

/// Reads a short text. More than the limit is refused.
pub fn read_all(address: &str, most: usize) -> Result<Vec<u8>, Lost> {
    let (mut all, mut fine) = (Vec::new(), false);
    read(address, |part| {
        match part {
            Part::Begin { status, .. } => fine = status == 200,
            Part::Data(data) => all.extend(data),
        }
        fine = fine && all.len() <= most;
        fine
    })?;
    if fine { Ok(all) } else { Err(Lost) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    /// Answers one request with the given text and returns the address.
    fn server(answer: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/file", listener.local_addr().unwrap());
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0; 4096]);
            let _ = stream.write_all(answer.as_bytes());
        });
        address
    }

    #[test]
    fn an_answer_is_read_whole_or_not_at_all() {
        let fine = server("HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello");
        assert_eq!(read_all(&fine, 100), Ok(b"hello".to_vec()));
        let long = server("HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello");
        assert_eq!(read_all(&long, 4), Err(Lost));
        let missing =
            server("HTTP/1.1 404 Not Found\r\nContent-Length: 2\r\nConnection: close\r\n\r\nno");
        assert_eq!(read_all(&missing, 100), Err(Lost));
        let broken =
            server("HTTP/1.1 200 OK\r\nContent-Length: 50\r\nConnection: close\r\n\r\nhello");
        assert_eq!(read_all(&broken, 100), Err(Lost));
        assert_eq!(read_all("http://127.0.0.1:9/nothing", 100), Err(Lost));
        assert_eq!(read_all("not an address", 100), Err(Lost));
    }

    #[test]
    fn a_redirect_never_leads_to_an_unsafe_address() {
        let to = server("HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello");
        let answer = format!(
            "HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
        let from = server(Box::leak(answer.into_boxed_str()));
        assert_eq!(read_all(&from, 100), Err(Lost));
    }

    const QUICK: Patience = Patience {
        open: Duration::from_millis(2000),
        rest: Duration::from_millis(400),
    };

    fn question(address: &str) -> Question {
        Question {
            address: address.into(),
            headers: vec![("x-api-key", "a-key".into())],
            body: Some(b"a question".to_vec()),
        }
    }

    /// Takes one question, answers as told, and gives back what it was asked.
    fn listen(
        answer: impl FnOnce(&mut std::net::TcpStream) + Send + 'static,
    ) -> (String, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/ask", listener.local_addr().unwrap());
        let asked = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut asked = Vec::new();
            while !asked.ends_with(b"a question") {
                let mut piece = [0; 4096];
                let count = stream.read(&mut piece).unwrap();
                assert!(count > 0, "the question is not whole");
                asked.extend(&piece[..count]);
            }
            answer(&mut stream);
            String::from_utf8(asked).unwrap()
        });
        (address, asked)
    }

    const BEGIN: &[u8] = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n";

    #[test]
    fn a_question_is_sent_once_and_its_answer_arrives_in_pieces_jr32() {
        let (address, asked) = listen(|stream| {
            stream.write_all(BEGIN).unwrap();
            for piece in ["one", "two"] {
                stream
                    .write_all(format!("3\r\n{piece}\r\n").as_bytes())
                    .unwrap();
                thread::sleep(Duration::from_millis(50));
            }
            stream.write_all(b"0\r\n\r\n").unwrap();
        });
        let (mut all, mut begun) = (Vec::new(), 0);
        let result = send(question(&address), QUICK, &Stop::default(), |part| {
            match part {
                Part::Begin { status, .. } => begun = status,
                Part::Data(data) => all.extend(data),
            }
            Go::Word
        });
        assert_eq!((result, begun, all), (Ok(()), 200, b"onetwo".to_vec()));
        let asked = asked.join().unwrap().to_lowercase();
        assert!(asked.starts_with("post /ask http/1.1") && asked.contains("x-api-key: a-key"));
    }

    #[test]
    fn a_question_follows_no_redirect_jr32() {
        let (other, reached) = (
            TcpListener::bind("127.0.0.1:0").unwrap(),
            Duration::from_millis(300),
        );
        let to = other.local_addr().unwrap();
        let (address, asked) = listen(move |stream| {
            let answer = format!(
                "HTTP/1.1 307 Temporary Redirect\r\nLocation: http://{to}/\r\nContent-Length: 0\r\n\r\n"
            );
            stream.write_all(answer.as_bytes()).unwrap();
        });
        let mut begun = 0;
        let _ = send(question(&address), QUICK, &Stop::default(), |part| {
            if let Part::Begin { status, .. } = part {
                begun = status;
            }
            Go::On
        });
        assert_eq!(begun, 307);
        asked.join().unwrap();
        other.set_nonblocking(true).unwrap();
        thread::sleep(reached);
        assert!(other.accept().is_err());
    }

    #[test]
    fn a_silent_answer_counts_as_lost_jr33() {
        for alive in [false, true] {
            let (address, asked) = listen(move |stream| {
                let _ = stream.write_all(BEGIN);
                for _ in 0..30 {
                    if alive && stream.write_all(b"1\r\n.\r\n").is_err() {
                        break;
                    }
                    thread::sleep(Duration::from_millis(50));
                }
            });
            let begin = std::time::Instant::now();
            let result = send(question(&address), QUICK, &Stop::default(), |_| Go::On);
            assert_eq!(result, Err(Lost), "alive: {alive}");
            let time = begin.elapsed().as_millis();
            assert!((350..1400).contains(&time), "alive: {alive}, {time} ms");
            asked.join().unwrap();
        }
    }

    #[test]
    fn stop_ends_a_silent_answer_at_once_jr23() {
        let (address, asked) = listen(|stream| {
            let _ = stream.write_all(BEGIN);
            let mut rest = [0; 16];
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            // The connection is closed from the other side.
            assert!(matches!(stream.read(&mut rest), Ok(0) | Err(_)));
        });
        let stop = Stop::default();
        let press = stop.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(150));
            press.press();
        });
        let patience = Patience {
            rest: Duration::from_secs(60),
            ..QUICK
        };
        let begin = std::time::Instant::now();
        assert_eq!(
            send(question(&address), patience, &stop, |_| Go::On),
            Err(Lost)
        );
        assert!(begin.elapsed() < Duration::from_secs(2));
        asked.join().unwrap();
        assert_eq!(
            send(question(&address), patience, &stop, |_| Go::On),
            Err(Lost)
        );
    }

    #[test]
    fn a_server_that_nobody_reaches_counts_as_lost_jr33() {
        let nobody = question("http://127.0.0.1:9/ask");
        assert_eq!(send(nobody, QUICK, &Stop::default(), |_| Go::On), Err(Lost));
        assert_eq!(
            send(question("no address"), QUICK, &Stop::default(), |_| Go::On),
            Err(Lost)
        );
    }
}
