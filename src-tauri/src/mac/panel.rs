use std::{
    cell::{Cell, OnceCell, RefCell},
    ffi::c_void,
    ptr::NonNull,
};

use block2::RcBlock;
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
    runtime::AnyObject, sel,
};
use objc2_app_kit::{
    NSApplication, NSBackingStoreType, NSColor, NSEvent, NSEventMask, NSEventModifierFlags,
    NSImage, NSPanel, NSStatusWindowLevel, NSWindow, NSWindowAnimationBehavior,
    NSWindowCollectionBehavior, NSWindowOrderingMode, NSWindowStyleMask,
};
use objc2_foundation::{NSError, NSRect, NSTimer};
use objc2_quartz_core::CATransaction;
use objc2_web_kit::{WKSnapshotConfiguration, WKWebView};

use super::{
    motion::Clock,
    screens,
    sheet::Sheet,
    stage::{Picture, Stage, shadow_reach},
};
use crate::{
    look::LOOK,
    place::{Area, Layout},
};

define_class!(
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Cell<bool>]
    struct KeyPanel;

    impl KeyPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            self.ivars().get()
        }

        /// The program has no menu bar, and with it the system would pass on these keys.
        #[unsafe(method(performKeyEquivalent:))]
        fn perform_key_equivalent(&self, event: &NSEvent) -> bool {
            let handled: bool = unsafe { msg_send![super(self), performKeyEquivalent: event] };
            handled || self.edit(event)
        }
    }
);

unsafe extern "C" {
    fn malloc_zone_pressure_relief(zone: *mut std::ffi::c_void, goal: usize) -> usize;
}

/// The system keeps freed memory for the program. While it is closed, nothing needs it.
fn give_memory_back() {
    std::thread::spawn(|| unsafe { malloc_zone_pressure_relief(std::ptr::null_mut(), 0) });
}

const STYLE: NSWindowStyleMask =
    NSWindowStyleMask(NSWindowStyleMask::Borderless.0 | NSWindowStyleMask::NonactivatingPanel.0);
const BUFFERED: NSBackingStoreType = NSBackingStoreType::Buffered;

impl KeyPanel {
    fn edit(&self, event: &NSEvent) -> bool {
        let others = NSEventModifierFlags::Shift
            | NSEventModifierFlags::Option
            | NSEventModifierFlags::Control;
        let flags = event.modifierFlags();
        if !flags.contains(NSEventModifierFlags::Command) || flags.intersects(others) {
            return false;
        }
        let action = match event
            .charactersIgnoringModifiers()
            .map(|key| key.to_string())
            .as_deref()
        {
            Some("c") => sel!(copy:),
            Some("v") => sel!(paste:),
            Some("x") => sel!(cut:),
            Some("a") => sel!(selectAll:),
            _ => return false,
        };
        let program = NSApplication::sharedApplication(self.mtm());
        unsafe { program.sendAction_to_from(action, None, Some(self)) }
    }

    fn new(main: MainThreadMarker) -> Retained<Self> {
        let panel = Self::alloc(main).set_ivars(Cell::new(true));
        let place = NSRect::ZERO;
        let panel: Retained<Self> = unsafe {
            msg_send![super(panel), initWithContentRect: place, styleMask: STYLE, backing: BUFFERED, defer: false]
        };
        dress(&panel);
        panel
    }
}

fn plain_panel(main: MainThreadMarker) -> Retained<NSPanel> {
    let place = NSRect::ZERO;
    let panel: Retained<NSPanel> = unsafe {
        msg_send![NSPanel::alloc(main), initWithContentRect: place, styleMask: STYLE, backing: BUFFERED, defer: false]
    };
    dress(&panel);
    panel
}

fn dress(window: &NSWindow) {
    unsafe { window.setReleasedWhenClosed(false) };
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setHasShadow(false);
    window.setHidesOnDeactivate(false);
    window.setAnimationBehavior(NSWindowAnimationBehavior::None);
    window.setLevel(NSStatusWindowLevel);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
}

pub struct Panel {
    front: Retained<KeyPanel>,
    back: Retained<NSPanel>,
    keyboard: Retained<KeyPanel>,
    page: Retained<WKWebView>,
    stage: Stage,
    layout: RefCell<Option<Layout>>,
    view: RefCell<String>,
    rest: RefCell<Option<Picture>>,
    loaded: Cell<bool>,
    settling: Cell<bool>,
    drawings: Cell<u64>,
    turn: Cell<u64>,
    light: Cell<Option<bool>>,
    watchers: RefCell<Vec<Retained<AnyObject>>>,
}

impl Panel {
    /// # Safety
    /// `page` must point to the living web view of the program window.
    pub unsafe fn new(page: *mut c_void, main: MainThreadMarker) -> Option<Self> {
        let page: Retained<WKWebView> = unsafe { Retained::retain(page.cast()) }?;
        let (front, back) = (KeyPanel::new(main), plain_panel(main));
        let (stage, sheet) = (Stage::new(main), Sheet::new(main));
        back.setIgnoresMouseEvents(true);
        back.setContentView(Some(&stage.back));
        front.setContentView(Some(&sheet));
        front.setAcceptsMouseMovedEvents(true);
        sheet.addSubview(&stage.front);
        sheet.addSubview(&page);
        Some(Self {
            front,
            back,
            keyboard: KeyPanel::new(main),
            page,
            stage,
            layout: RefCell::default(),
            view: RefCell::default(),
            rest: RefCell::default(),
            loaded: Cell::default(),
            settling: Cell::default(),
            drawings: Cell::default(),
            turn: Cell::default(),
            light: Cell::default(),
            watchers: RefCell::default(),
        })
    }

    pub fn place(&self, layout: &Layout, view: &str) {
        let light = Some(self.stage.light());
        let same = self.layout.borrow().as_ref() == Some(layout) && *self.view.borrow() == view;
        if same && self.light.get() == light {
            return;
        }
        self.light.set(light);
        self.loaded.set(false);
        let main = self.front.mtm();
        let (canvas, far) = (layout.canvas, shadow_reach());
        let wider = Area::new(
            canvas.x - far,
            canvas.y - far,
            canvas.width + 2.0 * far,
            canvas.height + 2.0 * far,
        );
        self.back
            .setFrame_display(screens::rect(wider, main), false);
        self.front
            .setFrame_display(screens::rect(canvas, main), false);
        let own = screens::plain(Area::new(0.0, 0.0, canvas.width, canvas.height));
        self.stage.front.setFrame(own);
        self.page.setFrame(own);
        self.stage.paint();
        self.stage.place(layout, view, None);
        *self.layout.borrow_mut() = Some(layout.clone());
        view.clone_into(&mut self.view.borrow_mut());
    }

    /// Every new drawing keeps the window there, so that an older one cannot remove it too early.
    fn next_drawing(&self) -> u64 {
        self.drawings.set(self.drawings.get() + 1);
        self.drawings.get()
    }

    fn next_turn(&self) -> u64 {
        self.turn.set(self.turn.get() + 1);
        self.turn.get()
    }

    /// The movement needs no page. It shows the picture that was taken at the last closing, and the
    /// page takes over when everything has arrived.
    pub fn open(&self, first: bool) {
        let turn = self.next_turn();
        let layout = self.layout.borrow();
        let Some(layout) = &*layout else { return };
        self.load_rest(layout);
        self.settling.set(false);
        self.stage.picture_seen(true);
        self.page.setAlphaValue(0.0);
        self.movement(layout, true, first, move |panel| {
            if panel.turn.get() == turn {
                panel.page.setAlphaValue(1.0);
                panel.stage.picture_seen(false);
            }
        });
        self.bring_forward();
        self.take_keyboard();
        self.watch();
    }

    /// The page may draw only while its window is there, also when nothing of it can be seen.
    pub fn wake(&self) {
        self.next_drawing();
        if !self.front.isVisible() {
            self.settling.set(true);
            self.bring_forward();
        }
    }

    fn bring_forward(&self) {
        self.front.orderFrontRegardless();
        self.back
            .orderWindow_relativeTo(NSWindowOrderingMode::Below, self.front.windowNumber());
    }

    fn load_rest(&self, layout: &Layout) {
        if !self.loaded.replace(true) {
            self.stage.load_picture(self.rest.borrow().as_ref(), layout);
        }
    }

    fn movement(&self, layout: &Layout, open: bool, first: bool, then: impl Fn(&Self) + 'static) {
        let view = self.view.borrow().clone();
        CATransaction::begin();
        let done = RcBlock::new(move || {
            with(&then);
        });
        unsafe { CATransaction::setCompletionBlock(Some(&done)) };
        self.stage
            .open(layout, &view, open, first, self.stage.now());
        CATransaction::commit();
    }

    pub fn change_view(&self, view: &str) {
        let layout = self.layout.borrow();
        let Some(layout) = &*layout else { return };
        let clock = Clock {
            begin: self.stage.now(),
            time: LOOK.times.large,
        };
        self.stage.place(layout, view, Some(clock));
        view.clone_into(&mut self.view.borrow_mut());
        self.follow_pointer();
    }

    pub fn close(&self, then: impl Fn() + Clone + 'static) {
        let turn = self.next_turn();
        self.unwatch();
        self.front.setIgnoresMouseEvents(true);
        self.give_keyboard_back();
        self.take_picture(move |panel, picture| {
            if panel.turn.get() != turn {
                return;
            }
            let layout = panel.layout.borrow();
            let Some(layout) = &*layout else { return };
            panel.loaded.set(false);
            panel.stage.load_picture(picture.as_ref(), layout);
            panel.stage.picture_seen(true);
            panel.page.setAlphaValue(0.0);
            let then = then.clone();
            panel.movement(layout, false, false, move |panel| {
                if panel.turn.get() == turn {
                    then();
                }
            });
        });
    }

    /// Runs once the page has returned to its start. Its picture is ready for the next opening.
    /// The page releases the memory of its last pictures only while its window is still there.
    /// Without this moment, it tries again five times a second for as long as the program is closed.
    pub fn rest(&self) {
        let turn = self.turn.get();
        let drawing = self.next_drawing();
        self.take_picture(move |panel, picture| {
            if let Some(picture) = picture {
                *panel.rest.borrow_mut() = Some(picture);
            }
            if panel.turn.get() == turn {
                if let Some(layout) = &*panel.layout.borrow() {
                    panel.loaded.set(false);
                    panel.load_rest(layout);
                }
                panel.settling.set(true);
                let leave = RcBlock::new(move |_: NonNull<NSTimer>| {
                    with(|panel| {
                        if panel.turn.get() == turn && panel.drawings.get() == drawing {
                            panel.front.orderOut(None);
                            panel.back.orderOut(None);
                            give_memory_back();
                        }
                    });
                });
                let time = f64::from(LOOK.times.settle) / 1000.0;
                unsafe {
                    NSTimer::scheduledTimerWithTimeInterval_repeats_block(time, false, &leave)
                };
            }
        });
    }

    fn take_picture(&self, then: impl Fn(&Self, Option<Picture>) + 'static) {
        let Some(layout) = self.layout.borrow().clone() else {
            return;
        };
        let scale = self.front.backingScaleFactor();
        let done = RcBlock::new(move |image: *mut NSImage, _: *mut NSError| {
            let image = NonNull::new(image).and_then(|image| unsafe { image.as_ref() }.cg_image());
            let picture = image.map(|image| Picture {
                image,
                scale,
                layout: layout.clone(),
            });
            with(|panel| then(panel, picture));
        });
        let wish = unsafe { WKSnapshotConfiguration::new(self.front.mtm()) };
        unsafe {
            wish.setAfterScreenUpdates(true);
            self.page
                .takeSnapshotWithConfiguration_completionHandler(Some(&wish), &done);
        }
    }

    pub fn take_keyboard(&self) {
        self.front.ivars().set(true);
        self.front.makeKeyWindow();
        self.front.makeFirstResponder(Some(&self.page));
    }

    /// The system gives the keyboard back only when the window that has it disappears. An empty
    /// window therefore takes it and disappears, and the program can finish its movement.
    fn give_keyboard_back(&self) {
        self.front.ivars().set(false);
        if self.front.isKeyWindow() {
            self.keyboard.orderFrontRegardless();
            self.keyboard.makeKeyWindow();
            self.keyboard.orderOut(None);
        }
    }

    /// The window is one rectangle for the system. While the pointer is between the visible parts,
    /// the window ignores it, so that every click reaches what lies behind.
    fn watch(&self) {
        self.unwatch();
        let mask = NSEventMask::MouseMoved | NSEventMask::LeftMouseDragged;
        let outside = RcBlock::new(|_: NonNull<NSEvent>| {
            with(Self::follow_pointer);
        });
        let inside = RcBlock::new(|event: NonNull<NSEvent>| {
            with(Self::follow_pointer);
            event.as_ptr()
        });
        let watchers = unsafe {
            [
                NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &outside),
                NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &inside),
            ]
        };
        *self.watchers.borrow_mut() = watchers.into_iter().flatten().collect();
        self.follow_pointer();
    }

    fn unwatch(&self) {
        for watcher in self.watchers.borrow_mut().drain(..) {
            unsafe { NSEvent::removeMonitor(&watcher) };
        }
    }

    fn follow_pointer(&self) {
        let (x, y) = screens::pointer(self.front.mtm());
        self.pointer_at(x, y);
    }

    pub fn pointer_at(&self, x: f64, y: f64) {
        if self.watchers.borrow().is_empty() {
            return;
        }
        let layout = self.layout.borrow();
        let Some(layout) = &*layout else { return };
        let on = layout.holds(
            &self.view.borrow(),
            x - layout.canvas.x,
            y - layout.canvas.y,
        );
        if self.front.ignoresMouseEvents() == on {
            self.front.setIgnoresMouseEvents(!on);
        }
    }

    pub fn state(&self) -> (bool, bool) {
        (
            self.front.isVisible() && !self.settling.get(),
            self.front.isKeyWindow(),
        )
    }

    #[cfg(feature = "test-entrance")]
    pub fn present(&self) -> bool {
        self.front.isVisible() || self.back.isVisible()
    }

    /// Shows one moment of opening, closing or changing from one view to another.
    #[cfg(feature = "test-entrance")]
    pub fn hold(&self, moment: f64, open: bool, views: Option<[String; 2]>) {
        const START: f64 = 1000.0;
        self.next_turn();
        let layout = self.layout.borrow();
        let Some(layout) = &*layout else { return };
        self.load_rest(layout);
        self.settling.set(false);
        self.stage.picture_seen(true);
        self.page.setAlphaValue(0.0);
        self.stage.hold(Some(START));
        if let Some([from, to]) = views {
            let clock = Clock {
                begin: START,
                time: LOOK.times.large,
            };
            let long_ago = START - 100.0;
            self.stage.open(layout, &from, true, true, long_ago);
            self.stage.place(layout, &from, None);
            CATransaction::flush();
            self.stage.place(layout, &to, Some(clock));
            *self.view.borrow_mut() = to;
        } else {
            let view = self.view.borrow().clone();
            self.stage.open(layout, &view, open, true, START);
        }
        self.stage.hold(Some(START + moment / 1000.0));
        self.bring_forward();
        CATransaction::flush();
    }

    #[cfg(feature = "test-entrance")]
    pub fn shown(&self) -> serde_json::Value {
        self.stage.shown()
    }

    #[cfg(feature = "test-entrance")]
    pub fn press(&self, code: u16, letters: &str, command: bool) -> Option<()> {
        use objc2_app_kit::{NSEventModifierFlags, NSEventType};
        use objc2_foundation::NSString;
        let flags = if command {
            NSEventModifierFlags::Command
        } else {
            NSEventModifierFlags::empty()
        };
        let letters = NSString::from_str(letters);
        for kind in [NSEventType::KeyDown, NSEventType::KeyUp] {
            let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
                kind,
                objc2_foundation::NSPoint::ZERO,
                flags,
                0.0,
                self.front.windowNumber(),
                None,
                &letters,
                &letters,
                false,
                code,
            )?;
            self.front.sendEvent(&event);
        }
        Some(())
    }

    #[cfg(feature = "test-entrance")]
    pub fn active(&self) -> bool {
        objc2_app_kit::NSApplication::sharedApplication(self.front.mtm()).isActive()
    }

    #[cfg(feature = "test-entrance")]
    pub fn theme(&self, light: bool) {
        use objc2_app_kit::{
            NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
        };
        let name = unsafe {
            if light {
                NSAppearanceNameAqua
            } else {
                NSAppearanceNameDarkAqua
            }
        };
        let look = NSAppearance::appearanceNamed(name);
        self.front.setAppearance(look.as_deref());
        self.back.setAppearance(look.as_deref());
    }

    #[cfg(feature = "test-entrance")]
    pub fn accessory(&self) -> bool {
        use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
        NSApplication::sharedApplication(self.front.mtm()).activationPolicy()
            == NSApplicationActivationPolicy::Accessory
    }

    #[cfg(feature = "test-entrance")]
    pub fn number(&self) -> isize {
        self.front.windowNumber()
    }
}

trait WholeImage {
    fn cg_image(&self) -> Option<objc2_core_foundation::CFRetained<objc2_core_graphics::CGImage>>;
}

impl WholeImage for NSImage {
    fn cg_image(&self) -> Option<objc2_core_foundation::CFRetained<objc2_core_graphics::CGImage>> {
        unsafe {
            self.CGImageForProposedRect_context_hints(std::ptr::null_mut(), None, None)
                .map(Into::into)
        }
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
