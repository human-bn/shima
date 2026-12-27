use std::io;

use windows::{
    Win32::{
        Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0},
        System::Threading::{
            CreateEventW, EVENT_MODIFY_STATE, INFINITE, OpenEventW, SetEvent, WaitForSingleObject,
        },
    },
    core::HSTRING,
};

pub struct Calls(HANDLE);

unsafe impl Send for Calls {}

impl Calls {
    pub fn new(name: &str) -> io::Result<Self> {
        Ok(Self(unsafe {
            CreateEventW(None, false, false, &HSTRING::from(name))
        }?))
    }

    pub fn wait(&self) -> bool {
        unsafe { WaitForSingleObject(self.0, INFINITE) == WAIT_OBJECT_0 }
    }
}

impl Drop for Calls {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

pub fn ring(name: &str) -> io::Result<()> {
    unsafe {
        let event = OpenEventW(EVENT_MODIFY_STATE, false, &HSTRING::from(name))?;
        let result = SetEvent(event);
        let _ = CloseHandle(event);
        Ok(result?)
    }
}
