use std::ffi::c_void;

use objc2_core_foundation::{CFDictionary, CFRetained, CFString, CFType};

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    static kSecClass: &'static CFString;
    static kSecClassGenericPassword: &'static CFString;
    static kSecAttrService: &'static CFString;
    fn SecItemDelete(query: *const c_void) -> i32;
}

type Query = CFRetained<CFDictionary<CFString, CFType>>;

fn query(service: &str, more: &[(&CFString, &CFType)]) -> Query {
    let service = CFString::from_str(service);
    let (class, password, of): (&CFString, &CFType, &CFString) =
        unsafe { (kSecClass, kSecClassGenericPassword, kSecAttrService) };
    let mut keys = vec![class, of];
    let mut values: Vec<&CFType> = vec![password, &service];
    for (key, value) in more {
        keys.push(key);
        values.push(value);
    }
    CFDictionary::from_slices(&keys, &values)
}

fn plain(query: &Query) -> *const c_void {
    std::ptr::from_ref(&**query).cast()
}

/// Deletes everything that the program has stored in the Keychain.
pub fn clear(service: &str) {
    const FINE: i32 = 0;
    let query = query(service, &[]);
    while unsafe { SecItemDelete(plain(&query)) } == FINE {}
}

/// Round 9 stores the API keys. Until then, only tests write into the Keychain.
#[cfg(feature = "test-entrance")]
pub mod trial {
    use std::{ffi::c_void, ptr::null_mut};

    use objc2_core_foundation::{CFBoolean, CFData, CFRetained, CFString, CFType, kCFBooleanTrue};

    use super::{plain, query};

    unsafe extern "C" {
        static kSecAttrAccount: &'static CFString;
        static kSecValueData: &'static CFString;
        static kSecReturnData: &'static CFString;
        fn SecItemAdd(item: *const c_void, result: *mut *mut c_void) -> i32;
        fn SecItemCopyMatching(query: *const c_void, result: *mut *mut c_void) -> i32;
        fn SecKeychainSetUserInteractionAllowed(allowed: u8) -> i32;
    }

    pub fn store(service: &str, name: &str, secret: &str) -> i32 {
        let (name, secret) = (
            CFString::from_str(name),
            CFData::from_bytes(secret.as_bytes()),
        );
        let more: [(&CFString, &CFType); 2] =
            unsafe { [(kSecAttrAccount, &**name), (kSecValueData, &**secret)] };
        unsafe { SecItemAdd(plain(&query(service, &more)), null_mut()) }
    }

    /// Reads a secret without ever asking the user. A refusal means that macOS would have asked.
    pub fn read(service: &str, name: &str) -> Result<String, i32> {
        let name = CFString::from_str(name);
        let yes: &CFBoolean = unsafe { kCFBooleanTrue }.expect("a constant of the system");
        let more: [(&CFString, &CFType); 2] =
            unsafe { [(kSecAttrAccount, &**name), (kSecReturnData, yes)] };
        let mut found = null_mut();
        let status = unsafe {
            SecKeychainSetUserInteractionAllowed(0);
            let status = SecItemCopyMatching(plain(&query(service, &more)), &mut found);
            SecKeychainSetUserInteractionAllowed(1);
            status
        };
        let data = std::ptr::NonNull::new(found.cast::<CFData>()).ok_or(status)?;
        let data = unsafe { CFRetained::from_raw(data) };
        Ok(String::from_utf8_lossy(&data.to_vec()).into_owned())
    }
}
