//! Windows encrypts each key for the user of this computer before it is written to the disk.

use std::{fs, path::Path, slice};

use windows::{
    Win32::{
        Foundation::{HLOCAL, LocalFree},
        Security::Cryptography::{
            CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
        },
    },
    core::PCWSTR,
};

const ENDING: &str = "key";
/// The end of a key and the key itself stand in one text, and this sign cannot stand in a key.
const BETWEEN: char = '\n';

fn blob(data: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(data.len()).unwrap_or(0),
        pbData: data.as_ptr().cast_mut(),
    }
}

/// Copies what Windows has written into memory of its own, and gives that back.
fn taken(blob: &CRYPT_INTEGER_BLOB) -> Vec<u8> {
    let data = unsafe { slice::from_raw_parts_mut(blob.pbData, blob.cbData as usize) };
    let copy = data.to_vec();
    data.fill(0);
    unsafe { LocalFree(Some(HLOCAL(blob.pbData.cast()))) };
    copy
}

fn encrypted(text: &str) -> Option<Vec<u8>> {
    let mut out = CRYPT_INTEGER_BLOB::default();
    let given = blob(text.as_bytes());
    unsafe {
        CryptProtectData(
            &given,
            PCWSTR::null(),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
    }
    .ok()?;
    Some(taken(&out))
}

fn decrypted(data: &[u8]) -> Option<String> {
    let mut out = CRYPT_INTEGER_BLOB::default();
    let given = blob(data);
    unsafe {
        CryptUnprotectData(
            &given,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
    }
    .ok()?;
    String::from_utf8(taken(&out)).ok()
}

fn file(folder: &Path, name: &str) -> std::path::PathBuf {
    folder.join(name).with_extension(ENDING)
}

fn whole(folder: &Path, name: &str) -> Option<(String, String)> {
    let text = decrypted(&fs::read(file(folder, name)).ok()?)?;
    let (end, secret) = text.split_once(BETWEEN)?;
    Some((end.into(), secret.into()))
}

pub fn store(folder: &Path, name: &str, secret: &str, end: &str) -> bool {
    let write = |data: Vec<u8>| {
        fs::create_dir_all(folder)?;
        let draft = folder.join(name).with_extension("draft");
        fs::write(&draft, data)?;
        fs::rename(draft, file(folder, name))
    };
    encrypted(&format!("{end}{BETWEEN}{secret}")).is_some_and(|data| write(data).is_ok())
}

pub fn read(folder: &Path, name: &str) -> Option<String> {
    whole(folder, name).map(|(_, secret)| secret)
}

/// The names of all stored secrets, each with its end. If Windows cannot decrypt one any more, its end is
/// empty.
pub fn all(folder: &Path) -> Vec<(String, String)> {
    let files = fs::read_dir(folder).into_iter().flatten().flatten();
    files
        .filter_map(|entry| {
            let path = entry.path();
            let name = path
                .extension()
                .is_some_and(|ending| ending == ENDING)
                .then(|| path.file_stem()?.to_str().map(ToOwned::to_owned))??;
            let end = whole(folder, &name).map(|(end, _)| end).unwrap_or_default();
            Some((name, end))
        })
        .collect()
}

pub fn remove(folder: &Path, name: &str) {
    let _ = fs::remove_file(file(folder, name));
}

pub fn clear(folder: &Path) {
    let _ = fs::remove_dir_all(folder);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_encrypted_replaced_and_deleted_without_a_trace_jr59_jr69() {
        let folder = std::env::temp_dir().join(format!("secrets-{}", std::process::id()));
        clear(&folder);
        assert_eq!(all(&folder), []);
        assert!(store(&folder, "claude", "sk-ant-first-8f3a", "8f3a"));
        assert!(store(&folder, "claude", "sk-ant-second-11aa", "11aa"));
        assert_eq!(all(&folder), [("claude".to_owned(), "11aa".to_owned())]);
        assert_eq!(
            read(&folder, "claude").as_deref(),
            Some("sk-ant-second-11aa")
        );
        let raw = fs::read(file(&folder, "claude")).unwrap();
        assert!(
            !raw.windows(6)
                .any(|part| part == b"sk-ant" || part == b"second")
        );
        fs::write(file(&folder, "gemini"), b"damaged").unwrap();
        assert_eq!(read(&folder, "gemini"), None);
        assert!(all(&folder).contains(&("gemini".into(), String::new())));
        remove(&folder, "claude");
        assert_eq!(read(&folder, "claude"), None);
        clear(&folder);
        assert!(!folder.exists());
    }
}
