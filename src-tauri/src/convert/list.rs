//! The files that the user added. They are only read, and only their first bytes are looked at here.

use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

use converter::kinds::{HEAD, Kind, read};
use serde::{Deserialize, Serialize};

pub const MOST: usize = 500;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u64,
    pub path: PathBuf,
    pub size: u64,
    /// The word of its kind. Nothing means that nobody can convert it.
    pub kind: Option<String>,
    /// How many pages a PDF has. Zero means that nobody has counted them yet.
    #[serde(default)]
    pub pages: u32,
    /// A PDF that asks for its password.
    #[serde(default)]
    pub locked: bool,
    #[serde(skip)]
    pub password: Option<String>,
    /// The kinds that it was converted to.
    #[serde(default)]
    pub made: Vec<String>,
}

impl Item {
    pub fn kind(&self) -> Option<Kind> {
        Kind::of(self.kind.as_deref()?)
    }

    pub fn name(&self) -> String {
        let name = self.path.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }

    pub fn stem(&self) -> String {
        let stem = self.path.file_stem().unwrap_or_default();
        stem.to_string_lossy().into_owned()
    }

    /// Only files that somebody can convert, and no locked ones.
    pub fn is_ready(&self) -> bool {
        self.kind.is_some() && !self.locked
    }
}

pub fn look(path: &Path) -> Option<(u64, Option<Kind>)> {
    let mut file = File::open(path).ok()?;
    let facts = file.metadata().ok().filter(fs::Metadata::is_file)?;
    let mut head = Vec::with_capacity(HEAD);
    file.by_ref()
        .take(HEAD as u64)
        .read_to_end(&mut head)
        .ok()?;
    Some((facts.len(), read(&head)))
}

/// Every file at these places, also in folders inside of folders. Hidden files belong to other programs.
/// More than the list can hold are not even looked for.
pub fn files(places: &[PathBuf], most: usize) -> Vec<PathBuf> {
    let mut all = Vec::new();
    let mut left: Vec<PathBuf> = places.iter().rev().cloned().collect();
    while let Some(place) = left.pop() {
        if all.len() >= most {
            break;
        }
        // The place itself, and never the shortcut that leads there.
        let Ok(place) = place.canonicalize() else {
            continue;
        };
        if !place.is_dir() {
            all.push(place);
            continue;
        }
        let mut inside: Vec<PathBuf> = fs::read_dir(&place)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
            // A shortcut inside of a folder can lead back into it.
            .filter(|entry| entry.file_type().is_ok_and(|kind| !kind.is_symlink()))
            .map(|entry| entry.path())
            .collect();
        inside.sort_by_key(|path| path.to_string_lossy().to_lowercase());
        left.extend(inside.into_iter().rev());
    }
    all
}

/// What would happen if these places were dropped now. The page shows it while they are held over it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "what")]
pub enum Held {
    Folder,
    Files {
        count: usize,
    },
    /// Nothing of it can be converted. The word is the ending that most of them have.
    Nothing {
        ending: String,
    },
    TooMany,
}

pub fn held(places: &[PathBuf], listed: usize) -> Held {
    let all = files(places, MOST + 1);
    if listed + all.len() > MOST {
        return Held::TooMany;
    }
    let is_known = |path: &PathBuf| look(path).is_some_and(|(_, kind)| kind.is_some());
    if !all.iter().any(is_known) {
        let first = all.first().and_then(|path| path.extension());
        let ending = first.unwrap_or_default().to_string_lossy().to_uppercase();
        return Held::Nothing { ending };
    }
    if places.len() == 1 && places[0].is_dir() {
        return Held::Folder;
    }
    Held::Files { count: all.len() }
}

#[cfg(test)]
mod tests {
    use super::{super::names::tests::folder, *};

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest";

    #[test]
    fn a_folder_gives_every_file_inside_cr2() {
        let place = folder("list");
        for (path, content) in [
            ("b/two.png", PNG),
            ("a.jpg", PNG),
            ("b/c/three.dwg", b"AC1027"),
            ("b/.hidden.png", PNG),
            ("b/c/four.txt", b"words"),
        ] {
            fs::create_dir_all(place.join(path).parent().unwrap()).unwrap();
            fs::write(place.join(path), content).unwrap();
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(&place, place.join("b/back")).unwrap();
        let names = |all: Vec<PathBuf>| -> Vec<String> {
            let name = |path: PathBuf| path.file_name().unwrap().to_string_lossy().into_owned();
            all.into_iter().map(name).collect()
        };
        let own = std::slice::from_ref(&place);
        assert_eq!(
            names(files(own, 500)),
            ["a.jpg", "four.txt", "three.dwg", "two.png"]
        );
        assert_eq!(files(own, 2).len(), 2);
        // The content decides, and not the ending.
        assert_eq!(look(&place.join("a.jpg")), Some((12, Some(Kind::Png))));
        assert_eq!(held(own, 0), Held::Folder);
        assert_eq!(held(own, 497), Held::TooMany);
        assert_eq!(
            held(&[place.join("a.jpg"), place.join("b/c/four.txt")], 0),
            Held::Files { count: 2 }
        );
        assert_eq!(
            held(&[place.join("b/c/three.dwg")], 0),
            Held::Nothing {
                ending: "DWG".into()
            }
        );
        assert_eq!(
            held(&[place.join("gone")], 0),
            Held::Nothing {
                ending: String::new()
            }
        );
        let _ = fs::remove_dir_all(&place);
    }
}
