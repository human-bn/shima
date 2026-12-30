use std::{
    env,
    ffi::{CString, c_char, c_int, c_void},
    os::unix::ffi::OsStrExt,
    path::Path,
    ptr::{null, null_mut},
    sync::OnceLock,
    sync::atomic::{AtomicBool, Ordering},
};

use crate::crash::may_return;

/// Everything that the handler needs. It may not reserve memory, so all of it is made before.
struct Ready {
    file: CString,
    head: Vec<u8>,
    program: CString,
    arguments: Vec<*const c_char>,
    third_from: u64,
    base: usize,
}

unsafe impl Send for Ready {}
unsafe impl Sync for Ready {}

static READY: OnceLock<Ready> = OnceLock::new();
static ENTERED: AtomicBool = AtomicBool::new(false);

const SIGNALS: [c_int; 7] = [4, 5, 6, 8, 10, 11, 12];
const ON_OWN_STACK: c_int = 0x0001;
const WITH_INFO: c_int = 0x0040;
const STACK: usize = 128 * 1024;
const APPEND: c_int = 0x0001 | 0x0008 | 0x0200;
const DEPTH: usize = 40;

#[repr(C)]
struct Action {
    handler: usize,
    mask: u32,
    flags: c_int,
}

#[repr(C)]
struct Stack {
    place: *mut c_void,
    size: usize,
    flags: c_int,
}

unsafe extern "C" {
    fn sigaction(signal: c_int, action: *const Action, old: *mut Action) -> c_int;
    fn sigaltstack(stack: *const Stack, old: *mut Stack) -> c_int;
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn write(file: c_int, data: *const c_void, length: usize) -> isize;
    fn close(file: c_int) -> c_int;
    fn time(place: *mut i64) -> i64;
    fn backtrace(places: *mut *mut c_void, most: c_int) -> c_int;
    fn fork() -> c_int;
    fn setsid() -> c_int;
    fn execv(program: *const c_char, arguments: *const *const c_char) -> c_int;
    fn usleep(time: u32) -> c_int;
    fn _exit(status: c_int) -> !;
    fn _dyld_get_image_header(place: u32) -> *const c_void;
}

/// Writes a number without reserving memory.
fn number(file: c_int, mut value: u64, base: u64) {
    let mut digits = [0u8; 24];
    let mut place = digits.len();
    loop {
        place -= 1;
        digits[place] = b"0123456789abcdef"[(value % base) as usize];
        value /= base;
        if value == 0 {
            break;
        }
    }
    text(file, &digits[place..]);
}

fn text(file: c_int, text: &[u8]) {
    unsafe { write(file, text.as_ptr().cast(), text.len()) };
}

extern "C" fn crashed(signal: c_int, _: *mut c_void, _: *mut c_void) {
    if ENTERED.swap(true, Ordering::SeqCst) {
        unsafe { _exit(1) };
    }
    let Some(ready) = READY.get() else {
        unsafe { _exit(1) };
    };
    let now = u64::try_from(unsafe { time(null_mut()) }).unwrap_or(0);
    let file = unsafe { open(ready.file.as_ptr(), APPEND, 0o600 as c_int) };
    if file >= 0 {
        text(file, b"crash ");
        number(file, now, 10);
        text(file, b" signal ");
        number(file, u64::try_from(signal).unwrap_or(0), 10);
        text(file, &ready.head);
        let mut places = [null_mut(); DEPTH];
        let count = unsafe { backtrace(places.as_mut_ptr(), DEPTH as c_int) };
        for place in &places[..usize::try_from(count).unwrap_or(0).min(DEPTH)] {
            text(file, b"  ");
            number(file, (*place as usize).wrapping_sub(ready.base) as u64, 16);
            text(file, b"\n");
        }
        unsafe { close(file) };
    }
    if may_return(ready.third_from, now) && unsafe { fork() } == 0 {
        // The new program begins after this one has ended and has given its files back.
        unsafe {
            setsid();
            usleep(300_000);
            execv(ready.program.as_ptr(), ready.arguments.as_ptr());
        }
    }
    unsafe { _exit(1) };
}

/// No message appears after a crash, and nothing is sent. The program notes it and starts again.
pub fn watch(file: &Path, third_from: u64, version: &str, os: &str) {
    let plain = |path: &Path| CString::new(path.as_os_str().as_bytes()).ok();
    let own = env::current_exe().ok();
    let (Some(file), Some(program)) = (plain(file), own.as_deref().and_then(plain)) else {
        return;
    };
    let arguments = vec![program.as_ptr(), null()];
    let ready = Ready {
        file,
        head: format!(" version {version} macOS {os}\n").into_bytes(),
        arguments,
        program,
        third_from,
        base: unsafe { _dyld_get_image_header(0) } as usize,
    };
    if READY.set(ready).is_err() {
        return;
    }
    // The first call loads what it needs, so that it is there in a crash.
    unsafe { backtrace([null_mut(); 1].as_mut_ptr(), 1) };
    let stack = Stack {
        place: Box::leak(vec![0u8; STACK].into_boxed_slice())
            .as_mut_ptr()
            .cast(),
        size: STACK,
        flags: 0,
    };
    let action = Action {
        handler: crashed as *const () as usize,
        mask: 0,
        flags: ON_OWN_STACK | WITH_INFO,
    };
    unsafe {
        sigaltstack(&stack, null_mut());
        for signal in SIGNALS {
            sigaction(signal, &action, null_mut());
        }
    }
}
