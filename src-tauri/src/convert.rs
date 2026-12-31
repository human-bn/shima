//! File Converter: the files that the user added, the work on them, and their results. The page knows only
//! names and numbers, and never where a file lies.

use std::path::{Path, PathBuf};

mod estimate;
pub mod list;
pub mod names;
pub mod streams;
pub mod work;

/// The programs and the library that do the work. They are files of their own beside the program.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Converter,
    Ffmpeg,
    Pdfium,
}

impl Part {
    fn file(self) -> &'static str {
        match self {
            Self::Converter => "converter",
            Self::Ffmpeg => "ffmpeg",
            Self::Pdfium => "libpdfium.dylib",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Parts {
    programs: PathBuf,
    libraries: PathBuf,
}

impl Parts {
    /// In the bundle of macOS, libraries have a folder of their own.
    pub fn new(programs: PathBuf) -> Self {
        // The sandbox knows only true paths, and never a shortcut.
        let programs = programs.canonicalize().unwrap_or(programs);
        let frameworks = programs.parent().unwrap_or(&programs).join("Frameworks");
        let has_own = frameworks.join(Part::Pdfium.file()).is_file();
        Self {
            libraries: if has_own {
                frameworks
            } else {
                programs.clone()
            },
            programs,
        }
    }

    pub fn path(&self, part: Part) -> PathBuf {
        let folder: &Path = match part {
            Part::Pdfium => &self.libraries,
            _ => &self.programs,
        };
        folder.join(part.file())
    }

    pub fn word(&self, part: Part) -> String {
        self.path(part).to_string_lossy().into_owned()
    }
}
