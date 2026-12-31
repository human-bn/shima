use std::{
    ffi::c_void,
    sync::{
        Arc, Condvar, Mutex, OnceLock, PoisonError,
        atomic::{AtomicPtr, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use windows::{
    Win32::Networking::WinHttp::{
        URL_COMPONENTS, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ADDREQ_FLAG_ADD,
        WINHTTP_FLAG_SECURE, WINHTTP_INTERNET_SCHEME_HTTPS, WINHTTP_OPEN_REQUEST_FLAGS,
        WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_NEVER,
        WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_LOCATION, WINHTTP_QUERY_RETRY_AFTER,
        WINHTTP_QUERY_STATUS_CODE, WinHttpAddRequestHeaders, WinHttpCloseHandle, WinHttpConnect,
        WinHttpCrackUrl, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
        WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        WinHttpSetOption, WinHttpSetTimeouts,
    },
    core::{HSTRING, PCWSTR, PWSTR, w},
};

use crate::net::{Go, Lost, Part, Patience, Question, REST, Stop};

const MOST_REDIRECTS: usize = 5;
const PIECE: usize = 64 * 1024;

struct Handle(*mut c_void);

impl Handle {
    fn new(handle: *mut c_void) -> Result<Self, Lost> {
        if handle.is_null() {
            Err(Lost)
        } else {
            Ok(Self(handle))
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// The host, the port, the path and whether the address is safe.
fn parts(address: &str) -> Result<(HSTRING, u16, HSTRING, bool), Lost> {
    let wide: Vec<u16> = address.encode_utf16().collect();
    let most = u32::MAX;
    let mut found = URL_COMPONENTS {
        dwStructSize: size_of::<URL_COMPONENTS>() as u32,
        dwHostNameLength: most,
        dwUrlPathLength: most,
        dwExtraInfoLength: most,
        ..Default::default()
    };
    unsafe { WinHttpCrackUrl(&wide, 0, &mut found) }.map_err(|_| Lost)?;
    let text = |start: PWSTR, length: u32| -> String {
        if start.is_null() {
            return String::new();
        }
        String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(start.0, length as usize) })
    };
    let host = text(found.lpszHostName, found.dwHostNameLength);
    let path = text(found.lpszUrlPath, found.dwUrlPathLength)
        + &text(found.lpszExtraInfo, found.dwExtraInfoLength);
    Ok((
        host.into(),
        found.nPort,
        path.into(),
        found.nScheme == WINHTTP_INTERNET_SCHEME_HTTPS,
    ))
}

fn header(request: &Handle, kind: u32) -> Option<String> {
    header_of(request.0, kind)
}

fn header_of(request: *mut c_void, kind: u32) -> Option<String> {
    let mut data = vec![0u16; 4096];
    let mut length = (data.len() * 2) as u32;
    unsafe {
        WinHttpQueryHeaders(
            request,
            kind,
            PCWSTR::null(),
            Some(data.as_mut_ptr().cast()),
            &mut length,
            std::ptr::null_mut(),
        )
    }
    .ok()?;
    Some(String::from_utf16_lossy(&data[..length as usize / 2]))
}

/// Reads an address with the network part of Windows, which knows the proxies and the certificates
/// of the computer. It keeps no cookies and no copies.
pub fn read(address: &str, mut take: impl FnMut(Part) -> bool) -> Result<(), Lost> {
    let mut address = address.to_owned();
    for _ in 0..MOST_REDIRECTS {
        let (host, port, path, safe) = parts(&address)?;
        let session = Handle::new(unsafe {
            WinHttpOpen(
                PCWSTR::null(),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
            )
        })?;
        let rest = REST.as_millis() as i32;
        unsafe { WinHttpSetTimeouts(session.0, rest, rest, rest, rest) }.map_err(|_| Lost)?;
        let server = Handle::new(unsafe { WinHttpConnect(session.0, &host, port, 0) })?;
        let flags = if safe {
            WINHTTP_FLAG_SECURE
        } else {
            WINHTTP_OPEN_REQUEST_FLAGS(0)
        };
        let request = Handle::new(unsafe {
            WinHttpOpenRequest(
                server.0,
                w!("GET"),
                &path,
                PCWSTR::null(),
                PCWSTR::null(),
                std::ptr::null(),
                flags,
            )
        })?;
        let never = WINHTTP_OPTION_REDIRECT_POLICY_NEVER.to_ne_bytes();
        unsafe {
            WinHttpSetOption(
                Some(request.0),
                WINHTTP_OPTION_REDIRECT_POLICY,
                Some(&never),
            )
            .map_err(|_| Lost)?;
            WinHttpSendRequest(request.0, None, None, 0, 0, 0).map_err(|_| Lost)?;
            WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(|_| Lost)?;
        }
        let status = header(&request, WINHTTP_QUERY_STATUS_CODE)
            .and_then(|text| text.parse().ok())
            .ok_or(Lost)?;
        if let 301..=303 | 307 | 308 = status {
            // A redirect never leads from a safe address to an unsafe one.
            address = header(&request, WINHTTP_QUERY_LOCATION)
                .filter(|next| next.starts_with("https://"))
                .ok_or(Lost)?;
            continue;
        }
        return answer(&request, status, &mut take);
    }
    Err(Lost)
}

fn answer(request: &Handle, status: u16, take: &mut impl FnMut(Part) -> bool) -> Result<(), Lost> {
    let length: Option<u64> =
        header(request, WINHTTP_QUERY_CONTENT_LENGTH).and_then(|text| text.parse().ok());
    let wait = None;
    if !take(Part::Begin {
        status,
        length,
        wait,
    }) {
        return Err(Lost);
    }
    let mut whole = 0;
    loop {
        let mut data = vec![0u8; PIECE];
        let mut count = 0;
        unsafe {
            WinHttpReadData(
                request.0,
                data.as_mut_ptr().cast(),
                PIECE as u32,
                &mut count,
            )
        }
        .map_err(|_| Lost)?;
        if count == 0 {
            break;
        }
        data.truncate(count as usize);
        whole += u64::from(count);
        if !take(Part::Data(data)) {
            return Err(Lost);
        }
    }
    if length.is_none_or(|length| length == whole) {
        Ok(())
    } else {
        Err(Lost)
    }
}

/// All questions share one session, so that the second one finds an open connection.
struct Session(Handle);

unsafe impl Send for Session {}
unsafe impl Sync for Session {}

fn session() -> Result<*mut c_void, Lost> {
    static SESSION: OnceLock<Option<Session>> = OnceLock::new();
    let session = SESSION.get_or_init(|| {
        let handle = unsafe {
            WinHttpOpen(
                PCWSTR::null(),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
            )
        };
        Handle::new(handle).ok().map(Session)
    });
    session.as_ref().map(|session| session.0.0).ok_or(Lost)
}

/// A request that Stop can end from outside. Whoever takes the handle out closes it.
struct Open(Arc<AtomicPtr<c_void>>);

impl Open {
    fn close(place: &AtomicPtr<c_void>) {
        let handle = place.swap(std::ptr::null_mut(), Ordering::AcqRel);
        if !handle.is_null() {
            let _ = unsafe { WinHttpCloseHandle(handle) };
        }
    }

    fn now(&self) -> Result<*mut c_void, Lost> {
        let handle = self.0.load(Ordering::Acquire);
        if handle.is_null() {
            Err(Lost)
        } else {
            Ok(handle)
        }
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        Self::close(&self.0);
    }
}

/// Closes a request as soon as its time is over. Windows measures its own times too coarsely.
struct Watch(Arc<(Mutex<Option<Instant>>, Condvar)>);

impl Watch {
    fn new(place: Arc<AtomicPtr<c_void>>, time: Duration) -> Self {
        let until = Mutex::new(Some(Instant::now() + time));
        let shared = Arc::new((until, Condvar::new()));
        let own = shared.clone();
        thread::spawn(move || {
            let (until, changed) = &*own;
            let mut held = until.lock().unwrap_or_else(PoisonError::into_inner);
            while let Some(end) = *held {
                let left = end.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    return Open::close(&place);
                }
                let waited = changed.wait_timeout(held, left);
                held = waited.unwrap_or_else(PoisonError::into_inner).0;
            }
        });
        Self(shared)
    }

    fn set(&self, until: Option<Instant>) {
        let (held, changed) = &*self.0;
        *held.lock().unwrap_or_else(PoisonError::into_inner) = until;
        changed.notify_one();
    }

    fn rest(&self, time: Duration) {
        self.set(Some(Instant::now() + time));
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.set(None);
    }
}

fn open(address: &str, method: PCWSTR, patience: Patience) -> Result<(Open, Handle), Lost> {
    let (host, port, path, safe) = parts(address)?;
    let server = Handle::new(unsafe { WinHttpConnect(session()?, &host, port, 0) })?;
    let flags = if safe {
        WINHTTP_FLAG_SECURE
    } else {
        WINHTTP_OPEN_REQUEST_FLAGS(0)
    };
    let request = unsafe {
        WinHttpOpenRequest(
            server.0,
            method,
            &path,
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            flags,
        )
    };
    if request.is_null() {
        return Err(Lost);
    }
    let request = Open(Arc::new(AtomicPtr::new(request)));
    let (open, rest) = (millis(patience.open), millis(patience.rest));
    let never = WINHTTP_OPTION_REDIRECT_POLICY_NEVER.to_ne_bytes();
    unsafe {
        WinHttpSetTimeouts(request.now()?, open, open, rest, rest).map_err(|_| Lost)?;
        WinHttpSetOption(
            Some(request.now()?),
            WINHTTP_OPTION_REDIRECT_POLICY,
            Some(&never),
        )
        .map_err(|_| Lost)?;
    }
    Ok((request, server))
}

fn millis(time: Duration) -> i32 {
    i32::try_from(time.as_millis()).unwrap_or(i32::MAX)
}

pub fn send(
    question: Question,
    patience: Patience,
    stop: &Stop,
    mut take: impl FnMut(Part) -> Go,
) -> Result<(), Lost> {
    let method = if question.body.is_some() {
        w!("POST")
    } else {
        w!("GET")
    };
    let (request, _server) = open(&question.address, method, patience)?;
    let place = request.0.clone();
    let watch = Watch::new(place.clone(), patience.open);
    stop.on_press(move || Open::close(&place));
    for (name, value) in &question.headers {
        let line: Vec<u16> = format!("{name}: {value}").encode_utf16().collect();
        unsafe { WinHttpAddRequestHeaders(request.now()?, &line, WINHTTP_ADDREQ_FLAG_ADD) }
            .map_err(|_| Lost)?;
    }
    let body = question.body.unwrap_or_default();
    let length = u32::try_from(body.len()).map_err(|_| Lost)?;
    unsafe {
        WinHttpSendRequest(
            request.now()?,
            None,
            (length > 0).then(|| body.as_ptr().cast()),
            length,
            length,
            0,
        )
        .map_err(|_| Lost)?;
    }
    watch.rest(patience.rest);
    unsafe {
        WinHttpReceiveResponse(request.now()?, std::ptr::null_mut()).map_err(|_| Lost)?;
    }
    let read = |kind| header_of(request.now().ok()?, kind);
    let status = read(WINHTTP_QUERY_STATUS_CODE)
        .and_then(|text| text.parse().ok())
        .ok_or(Lost)?;
    let begin = Part::Begin {
        status,
        length: read(WINHTTP_QUERY_CONTENT_LENGTH).and_then(|text| text.parse().ok()),
        wait: read(WINHTTP_QUERY_RETRY_AFTER).and_then(|text| text.trim().parse().ok()),
    };
    if take(begin) == Go::End {
        return Ok(());
    }
    watch.rest(patience.rest);
    loop {
        let mut ready = 0;
        unsafe { WinHttpQueryDataAvailable(request.now()?, &mut ready) }.map_err(|_| Lost)?;
        if ready == 0 {
            return Ok(());
        }
        let mut data = vec![0u8; ready as usize];
        let mut count = 0;
        unsafe { WinHttpReadData(request.now()?, data.as_mut_ptr().cast(), ready, &mut count) }
            .map_err(|_| Lost)?;
        data.truncate(count as usize);
        match take(Part::Data(data)) {
            Go::End => return Ok(()),
            Go::Word => watch.rest(patience.rest),
            Go::On => {}
        }
    }
}

pub fn connect(address: &str) {
    let address = address.to_owned();
    std::thread::spawn(move || {
        let patience = Patience {
            open: REST,
            rest: REST,
        };
        if let Ok((request, _server)) = open(&address, w!("HEAD"), patience)
            && let Ok(handle) = request.now()
        {
            unsafe {
                let sent = WinHttpSendRequest(handle, None, None, 0, 0, 0);
                if sent.is_ok() {
                    let _ = WinHttpReceiveResponse(handle, std::ptr::null_mut());
                }
            }
        }
    });
}
