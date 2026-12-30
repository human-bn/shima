use objc2::rc::Retained;
use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
use objc2_foundation::NSString;

#[cfg(not(feature = "test-entrance"))]
fn board() -> Retained<NSPasteboard> {
    NSPasteboard::generalPasteboard()
}

/// Tests never touch what the user has copied.
#[cfg(feature = "test-entrance")]
fn board() -> Retained<NSPasteboard> {
    NSPasteboard::pasteboardWithName(&NSString::from_str("test"))
}

pub fn copy(text: &str) {
    let board = board();
    board.clearContents();
    board.setString_forType(&NSString::from_str(text), unsafe { NSPasteboardTypeString });
}

#[cfg(feature = "test-entrance")]
pub fn copied() -> Option<String> {
    let text = board().stringForType(unsafe { NSPasteboardTypeString })?;
    Some(text.to_string())
}
