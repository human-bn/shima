//! The dialog of macOS for choosing files, and the Finder.

use std::path::{Path, PathBuf};

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSModalResponseOK, NSOpenPanel, NSPopUpMenuWindowLevel, NSWorkspace};
use objc2_foundation::{NSArray, NSURL};

pub fn choose(folder: bool, then: impl FnOnce(Vec<PathBuf>) + 'static) {
    let Some(main) = MainThreadMarker::new() else {
        return;
    };
    let panel = NSOpenPanel::openPanel(main);
    panel.setCanChooseFiles(!folder);
    panel.setCanChooseDirectories(true);
    panel.setCanCreateDirectories(folder);
    panel.setAllowsMultipleSelection(!folder);
    // The program stands above all other windows, and its dialog has to stand above the program.
    panel.setLevel(NSPopUpMenuWindowLevel + 1);
    let own = panel.clone();
    let then = std::cell::Cell::new(Some(then));
    let done = RcBlock::new(move |answer| {
        let urls = own.URLs();
        let places = urls.iter().filter_map(|url| url.to_file_path());
        if let (true, Some(then)) = (answer == NSModalResponseOK, then.take()) {
            then(places.collect());
        }
    });
    panel.beginWithCompletionHandler(&done);
    panel.makeKeyAndOrderFront(None);
}

/// Opens the folder and selects the files in it.
pub fn show(folder: &Path, files: &[PathBuf]) {
    let workspace = NSWorkspace::sharedWorkspace();
    let urls: Vec<_> = files.iter().filter_map(NSURL::from_file_path).collect();
    if urls.is_empty() {
        if let Some(folder) = NSURL::from_directory_path(folder) {
            workspace.openURL(&folder);
        }
        return;
    }
    workspace.activateFileViewerSelectingURLs(&NSArray::from_retained_slice(&urls));
}
