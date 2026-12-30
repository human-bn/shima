use std::ffi::c_void;

use windows::{
    Win32::Networking::WinHttp::{
        URL_COMPONENTS, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
        WINHTTP_INTERNET_SCHEME_HTTPS, WINHTTP_OPEN_REQUEST_FLAGS, WINHTTP_OPTION_REDIRECT_POLICY,
        WINHTTP_OPTION_REDIRECT_POLICY_NEVER, WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_LOCATION,
        WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect, WinHttpCrackUrl,
        WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData,
        WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts,
    },
    core::{HSTRING, PCWSTR, PWSTR, w},
};

use crate::net::{Lost, Part, REST};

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
    let mut data = vec![0u16; 4096];
    let mut length = (data.len() * 2) as u32;
    unsafe {
        WinHttpQueryHeaders(
            request.0,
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
    if !take(Part::Begin { status, length }) {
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
