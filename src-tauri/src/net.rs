use std::time::Duration;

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
    Begin { status: u16, length: Option<u64> },
    Data(Vec<u8>),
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
}
