use objc2::{class, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::NSError;

#[link(name = "ServiceManagement", kind = "framework")]
unsafe extern "C" {}

/// Opens the program at every login, or no longer. macOS shows it to the user under Login Items.
pub fn set(on: bool) -> bool {
    unsafe {
        let service: Retained<NSObject> = msg_send![class!(SMAppService), mainAppService];
        let result: Result<(), Retained<NSError>> = if on {
            msg_send![&service, registerAndReturnError: _]
        } else {
            msg_send![&service, unregisterAndReturnError: _]
        };
        result.is_ok()
    }
}

/// 0 is not registered, 1 is on, 2 waits for the user, and 3 was not found.
#[cfg(feature = "test-entrance")]
pub fn status() -> isize {
    unsafe {
        let service: Retained<NSObject> = msg_send![class!(SMAppService), mainAppService];
        msg_send![&service, status]
    }
}
