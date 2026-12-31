use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

/// A saved file with its second copy. A new one is written completely before it takes the place of the
/// old one, and the old one becomes the second copy. So one good copy exists at any time.
pub struct Store {
    newest: PathBuf,
    second: PathBuf,
    draft: PathBuf,
    /// The number of the form in which this version writes the file.
    form: u64,
}

fn open(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

#[derive(Serialize, Deserialize)]
struct Copy<Content> {
    form: u64,
    content: Content,
}

/// Only a complete copy counts. Everything else is damaged.
fn read(path: &Path) -> Option<Copy<Value>> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

impl Store {
    pub fn new(folder: &Path, name: &str, form: u64) -> Self {
        let path = |ending: &str| folder.join(format!("{name}{ending}"));
        Self {
            newest: path(".json"),
            second: path(".second.json"),
            draft: path(".draft"),
            form,
        }
    }

    pub fn folder(&self) -> &Path {
        self.newest.parent().unwrap_or(&self.newest)
    }

    pub fn save(&self, content: &impl Serialize) -> io::Result<()> {
        let copy = Copy {
            form: self.form,
            content,
        };
        let mut draft = open(&self.draft)?;
        draft.write_all(&serde_json::to_vec(&copy)?)?;
        draft.sync_all()?;
        drop(draft);
        if read(&self.newest).is_some() {
            fs::rename(&self.newest, &self.second)?;
        }
        fs::rename(&self.draft, &self.newest)
    }

    /// The newest copy that can be read. The step from an older form belongs to the caller.
    pub fn load<Content: DeserializeOwned>(
        &self,
        renew: impl Fn(u64, Value) -> Option<Value>,
    ) -> Option<Content> {
        [&self.newest, &self.second].into_iter().find_map(|path| {
            let Copy { form, content } = read(path)?;
            let content = if form == self.form {
                content
            } else {
                renew(form, content)?
            };
            serde_json::from_value(content).ok()
        })
    }

    pub fn clear(&self) {
        for path in [&self.newest, &self.second, &self.draft] {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("store-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn none(_: u64, _: Value) -> Option<Value> {
        None
    }

    #[test]
    fn a_damaged_file_leaves_the_second_copy_a93() {
        let folder = folder("damaged");
        let store = Store::new(&folder, "math", 1);
        store.save(&["one"]).unwrap();
        store.save(&["two"]).unwrap();
        let load = || store.load::<Vec<String>>(none).map(|list| list.join(","));
        assert_eq!(load().as_deref(), Some("two"));
        for damage in [
            &b""[..],
            b"{\"form\":1,\"cont",
            b"[]",
            b"\0\0\0\0",
            b"{\"form\":1}",
        ] {
            fs::write(folder.join("math.json"), damage).unwrap();
            assert_eq!(load().as_deref(), Some("one"), "{damage:?}");
        }
        // A damaged newest file never replaces the good second copy.
        store.save(&["three"]).unwrap();
        fs::write(folder.join("math.json"), b"").unwrap();
        assert_eq!(load().as_deref(), Some("one"));
        fs::remove_file(folder.join("math.json")).unwrap();
        assert_eq!(load().as_deref(), Some("one"));
        store.clear();
        assert_eq!(load(), None);
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn every_file_carries_the_number_of_its_form_b16() {
        let folder = folder("form");
        Store::new(&folder, "math", 1).save(&["old"]).unwrap();
        let text = fs::read_to_string(folder.join("math.json")).unwrap();
        assert!(text.contains("\"form\":1"), "{text}");
        let newer = Store::new(&folder, "math", 2);
        let renew = |form: u64, content: Value| (form == 1).then(|| json!([content[0], "renewed"]));
        assert_eq!(
            newer.load::<Vec<String>>(renew).unwrap(),
            ["old", "renewed"]
        );
        // A form that this version does not know is left alone, and the second copy is tried.
        Store::new(&folder, "math", 9).save(&["future"]).unwrap();
        assert_eq!(
            newer.load::<Vec<String>>(renew).unwrap(),
            ["old", "renewed"]
        );
        fs::remove_dir_all(folder).unwrap();
    }
}
