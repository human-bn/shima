use std::{
    alloc::{GlobalAlloc, Layout, System},
    ffi::c_void,
    ptr,
};

/// The first form of the record in which the system tells what a process uses.
#[repr(C)]
#[derive(Default)]
struct Usage {
    process: [u8; 16],
    times: [u64; 7],
    footprint: u64,
    began: [u64; 2],
}

const FIRST_FORM: i32 = 0;
const FROM_DEVICES: i32 = 1;
const ANY_INPUT: u32 = u32::MAX;
const END: i32 = 9;

unsafe extern "C" {
    fn malloc_zone_pressure_relief(zone: *mut c_void, goal: usize) -> usize;
    fn proc_pid_rusage(process: i32, form: i32, usage: *mut c_void) -> i32;
    fn kill(process: i32, signal: i32) -> i32;
    fn mmap(
        place: *mut c_void,
        size: usize,
        rights: i32,
        kind: i32,
        file: i32,
        from: i64,
    ) -> *mut c_void;
    fn munmap(place: *mut c_void, size: usize) -> i32;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventSourceSecondsSinceLastEventType(source: i32, kind: u32) -> f64;
    fn CGMainDisplayID() -> u32;
    fn CGDisplayIsAsleep(display: u32) -> u32;
}

/// The memory of a process in bytes, as the system counts it.
pub fn of(process: i32) -> u64 {
    let mut usage = Usage::default();
    let done = unsafe { proc_pid_rusage(process, FIRST_FORM, (&raw mut usage).cast()) };
    if done == 0 { usage.footprint } else { 0 }
}

pub fn end(process: i32) {
    if process > 0 {
        unsafe { kill(process, END) };
    }
}

/// How long nobody has used the keyboard or the mouse. The system tells only this time, and no keys.
pub fn seconds_without_input() -> f64 {
    unsafe { CGEventSourceSecondsSinceLastEventType(FROM_DEVICES, ANY_INPUT) }
}

pub fn display_sleeps() -> bool {
    unsafe { CGDisplayIsAsleep(CGMainDisplayID()) != 0 }
}

/// Takes large blocks directly from the system. The usual memory of macOS keeps them after their end,
/// so that pictures and long calculations would stay in the closed program.
pub struct Direct;

/// From this size on, a block is worth its own request to the system.
const LARGE: usize = 1 << 20;

const READ_AND_WRITE: i32 = 1 | 2;
const PRIVATE_AND_EMPTY: i32 = 0x0002 | 0x1000;
const REFUSED: *mut c_void = usize::MAX as *mut c_void;

/// The size of a block decides alone where it comes from, and the owner names the same size again when
/// the block ends. An alignment of more than a page is never asked for.
unsafe impl GlobalAlloc for Direct {
    unsafe fn alloc(&self, form: Layout) -> *mut u8 {
        if form.size() < LARGE {
            return unsafe { System.alloc(form) };
        }
        let place = unsafe {
            mmap(
                ptr::null_mut(),
                form.size(),
                READ_AND_WRITE,
                PRIVATE_AND_EMPTY,
                -1,
                0,
            )
        };
        if place == REFUSED {
            ptr::null_mut()
        } else {
            place.cast()
        }
    }

    unsafe fn dealloc(&self, block: *mut u8, form: Layout) {
        if form.size() < LARGE {
            unsafe { System.dealloc(block, form) };
        } else {
            unsafe { munmap(block.cast(), form.size()) };
        }
    }

    unsafe fn alloc_zeroed(&self, form: Layout) -> *mut u8 {
        if form.size() < LARGE {
            return unsafe { System.alloc_zeroed(form) };
        }
        // The system gives only empty pages.
        unsafe { self.alloc(form) }
    }

    unsafe fn realloc(&self, block: *mut u8, form: Layout, size: usize) -> *mut u8 {
        if form.size() < LARGE && size < LARGE {
            return unsafe { System.realloc(block, form, size) };
        }
        let next = unsafe { self.alloc(Layout::from_size_align_unchecked(size, form.align())) };
        if !next.is_null() {
            unsafe {
                ptr::copy_nonoverlapping(block, next, form.size().min(size));
                self.dealloc(block, form);
            }
        }
        next
    }
}

/// The system keeps freed memory for the program. While it is closed, nothing needs it.
pub fn give_back() {
    std::thread::spawn(|| unsafe { malloc_zone_pressure_relief(ptr::null_mut(), 0) });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_memory_of_a_process_is_told_a95() {
        let own = i32::try_from(std::process::id()).unwrap();
        let before = of(own);
        let block = std::hint::black_box(vec![1u8; 64 << 20]);
        let after = of(own);
        assert!(
            before > 1 << 20 && after >= before + (60 << 20),
            "{before} {after}"
        );
        assert_eq!(block.len(), 64 << 20);
        drop(block);
        let left = of(own);
        assert!(left < before + (16 << 20), "{before} {left}");
        assert_eq!(of(-1), 0);
    }
}
