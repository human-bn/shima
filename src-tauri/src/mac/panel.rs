use std::{cell::OnceCell, ffi::c_void};

use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSEvent, NSPanel, NSScreen, NSStatusWindowLevel, NSView,
    NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{NSPoint, NSRect, NSSize};

define_class!(
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    struct KeyPanel;

    impl KeyPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            true
        }
    }
);

pub struct Panel {
    panel: Retained<KeyPanel>,
    page: Retained<NSView>,
}

fn frame(x: f64, y: f64, width: f64, height: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
}

impl Panel {
    /// # Safety
    /// `page` must point to the living web view of the program window.
    pub unsafe fn new(page: *mut c_void, main: MainThreadMarker) -> Option<Self> {
        let page: Retained<NSView> = unsafe { Retained::retain(page.cast()) }?;
        let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
        let panel: Retained<KeyPanel> = unsafe {
            msg_send![
                KeyPanel::alloc(main),
                initWithContentRect: page.frame(),
                styleMask: style,
                backing: NSBackingStoreType::Buffered,
                defer: false,
            ]
        };
        unsafe { panel.setReleasedWhenClosed(false) };
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(false);
        panel.setHidesOnDeactivate(false);
        panel.setLevel(NSStatusWindowLevel);
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        panel.setContentView(Some(&page));
        Some(Self { panel, page })
    }

    pub fn show(&self, x: f64, y: f64, width: f64, height: f64) {
        let main = self.panel.mtm();
        let pointer = NSEvent::mouseLocation();
        let screens = NSScreen::screens(main);
        let screen = screens
            .iter()
            .map(|screen| screen.frame())
            .find(|area| {
                (area.origin.x..area.origin.x + area.size.width).contains(&pointer.x)
                    && (area.origin.y..=area.origin.y + area.size.height).contains(&pointer.y)
            })
            .or_else(|| screens.iter().next().map(|screen| screen.frame()));
        if let Some(area) = screen {
            let top = area.origin.y + area.size.height;
            let place = frame(area.origin.x + x, top - y - height, width, height);
            self.panel.setFrame_display(place, false);
        }
        self.panel.orderFrontRegardless();
        self.panel.makeKeyWindow();
        self.panel.makeFirstResponder(Some(&self.page));
    }

    pub fn hide(&self) {
        self.panel.orderOut(None);
    }

    pub fn state(&self) -> (bool, bool) {
        (self.panel.isVisible(), self.panel.isKeyWindow())
    }
}

thread_local! {
    static PANEL: OnceCell<Panel> = const { OnceCell::new() };
}

/// # Safety
/// `page` must point to the living web view of the program window.
pub unsafe fn build(page: *mut c_void) {
    let main = MainThreadMarker::new().expect("the panel is built on the main thread");
    if let Some(panel) = unsafe { Panel::new(page, main) } {
        PANEL.with(|cell| cell.set(panel).ok());
    }
}

pub fn with<T>(work: impl FnOnce(&Panel) -> T) -> Option<T> {
    PANEL.with(|cell| cell.get().map(work))
}
