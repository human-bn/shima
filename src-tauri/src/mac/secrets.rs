use std::{
    ffi::c_void,
    ptr::{NonNull, null_mut},
};

use super::asks;
use objc2_core_foundation::{
    CFArray, CFBoolean, CFData, CFDictionary, CFRetained, CFString, CFType, kCFBooleanTrue,
};

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    static kSecClass: &'static CFString;
    static kSecClassGenericPassword: &'static CFString;
    static kSecAttrService: &'static CFString;
    static kSecAttrAccount: &'static CFString;
    static kSecAttrComment: &'static CFString;
    static kSecValueData: &'static CFString;
    static kSecReturnData: &'static CFString;
    static kSecReturnAttributes: &'static CFString;
    static kSecMatchLimit: &'static CFString;
    static kSecMatchLimitAll: &'static CFString;
    fn SecItemDelete(query: *const c_void) -> i32;
    fn SecItemAdd(item: *const c_void, result: *mut *mut c_void) -> i32;
    fn SecItemUpdate(query: *const c_void, changes: *const c_void) -> i32;
    fn SecItemCopyMatching(query: *const c_void, result: *mut *mut c_void) -> i32;
    #[cfg(feature = "test-entrance")]
    fn SecKeychainSetUserInteractionAllowed(allowed: u8) -> i32;
}

type Query = CFRetained<CFDictionary<CFString, CFType>>;

const FINE: i32 = 0;
const NOT_FOUND: i32 = -25300;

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

fn yes() -> &'static CFBoolean {
    unsafe { kCFBooleanTrue }.expect("a constant of the system")
}

/// Asks the Keychain. In a test it never shows a question of macOS, and a refusal means that it would.
fn find(query: &Query) -> Result<CFRetained<CFType>, i32> {
    let mut found = null_mut();
    #[cfg(feature = "test-entrance")]
    unsafe {
        SecKeychainSetUserInteractionAllowed(0);
    }
    let status = asks::during(|| unsafe { SecItemCopyMatching(plain(query), &mut found) });
    #[cfg(feature = "test-entrance")]
    unsafe {
        SecKeychainSetUserInteractionAllowed(1);
    }
    let found = NonNull::new(found.cast::<CFType>()).ok_or(status)?;
    Ok(unsafe { CFRetained::from_raw(found) })
}

/// Deletes everything that the program has stored in the Keychain.
pub fn clear(service: &str) {
    let query = query(service, &[]);
    while unsafe { SecItemDelete(plain(&query)) } == FINE {}
}

pub fn remove(service: &str, name: &str) {
    let name = CFString::from_str(name);
    let query = query(service, &[(unsafe { kSecAttrAccount }, &name)]);
    while unsafe { SecItemDelete(plain(&query)) } == FINE {}
}

/// Stores a secret in the place of the old one. Its end stands beside it, so that nobody has to read the
/// secret itself to show it.
pub fn store(service: &str, name: &str, secret: &str, end: &str) -> bool {
    let (name, end) = (CFString::from_str(name), CFString::from_str(end));
    let secret = CFData::from_bytes(secret.as_bytes());
    let (account, data, comment) = unsafe { (kSecAttrAccount, kSecValueData, kSecAttrComment) };
    let own = query(service, &[(account, &name)]);
    let changes: CFRetained<CFDictionary<CFString, CFType>> =
        CFDictionary::from_slices(&[data, comment], &[&*secret, &*end]);
    let status = asks::during(|| unsafe { SecItemUpdate(plain(&own), plain(&changes)) });
    if status != NOT_FOUND {
        return status == FINE;
    }
    let whole = query(
        service,
        &[(account, &name), (data, &secret), (comment, &end)],
    );
    asks::during(|| unsafe { SecItemAdd(plain(&whole), null_mut()) == FINE })
}

pub fn read(service: &str, name: &str) -> Result<String, i32> {
    let name = CFString::from_str(name);
    let (account, data) = unsafe { (kSecAttrAccount, kSecReturnData) };
    let found = find(&query(service, &[(account, &name), (data, yes())]))?;
    let secret = found.downcast_ref::<CFData>().ok_or(NOT_FOUND)?;
    Ok(String::from_utf8_lossy(&secret.to_vec()).into_owned())
}

/// The names of all stored secrets, each with its end. This never reads a secret.
pub fn all(service: &str) -> Vec<(String, String)> {
    let (attributes, limit, every) =
        unsafe { (kSecReturnAttributes, kSecMatchLimit, kSecMatchLimitAll) };
    let Ok(found) = find(&query(service, &[(attributes, yes()), (limit, every)])) else {
        return Vec::new();
    };
    let Some(list) = found.downcast_ref::<CFArray>() else {
        return Vec::new();
    };
    let list: &CFArray<CFDictionary<CFString, CFType>> = unsafe { list.cast_unchecked() };
    let text = |item: &CFDictionary<CFString, CFType>, key: &CFString| {
        Some(item.get(key)?.downcast_ref::<CFString>()?.to_string())
    };
    let (account, comment) = unsafe { (kSecAttrAccount, kSecAttrComment) };
    list.iter()
        .filter_map(|item| Some((text(&item, account)?, text(&item, comment)?)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uses the real Keychain, in a place of its own that is empty afterwards.
    #[test]
    fn a_key_is_replaced_shown_by_its_end_and_deleted_without_a_trace_jr59_jr69() {
        let service = format!("test of secrets {}", std::process::id());
        assert_eq!(all(&service), []);
        assert_eq!(read(&service, "claude"), Err(NOT_FOUND));
        assert!(store(&service, "claude", "sk-ant-first-8f3a", "8f3a"));
        assert!(store(&service, "gemini", "AIza-e61d", "e61d"));
        assert!(store(&service, "claude", "sk-ant-second-11aa", "11aa"));
        let mut found = all(&service);
        found.sort();
        let wanted = [("claude", "11aa"), ("gemini", "e61d")];
        assert_eq!(found, wanted.map(|(name, end)| (name.into(), end.into())));
        assert_eq!(
            read(&service, "claude").as_deref(),
            Ok("sk-ant-second-11aa")
        );
        remove(&service, "claude");
        assert_eq!(read(&service, "claude"), Err(NOT_FOUND));
        assert_eq!(read(&service, "gemini").as_deref(), Ok("AIza-e61d"));
        clear(&service);
        assert_eq!(all(&service), []);
    }
}
