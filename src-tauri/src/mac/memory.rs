use std::ffi::c_void;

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

/// The system keeps freed memory for the program. After large work, nothing needs it.
pub fn give_back() {
    std::thread::spawn(|| unsafe { malloc_zone_pressure_relief(std::ptr::null_mut(), 0) });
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
        assert_eq!(of(-1), 0);
    }
}
