use std::{
    cell::{Cell, OnceCell, RefCell},
    ffi::c_void,
    ptr::NonNull,
    rc::Rc,
};

use block2::RcBlock;
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
    runtime::AnyObject, sel,
};
use objc2_app_kit::{
    NSAnimationContext, NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua,
    NSAppearanceNameDarkAqua, NSApplication, NSBackingStoreType, NSColor, NSEvent, NSEventMask,
    NSEventModifierFlags, NSEventType, NSImage, NSNormalWindowLevel, NSPanel, NSStatusWindowLevel,
    NSWindow, NSWindowAnimationBehavior, NSWindowCollectionBehavior, NSWindowOrderingMode,
    NSWindowStyleMask,
};
use objc2_foundation::{NSError, NSObjectProtocol, NSRect, NSTimer};
use objc2_quartz_core::CATransaction;
use objc2_web_kit::{WKSnapshotConfiguration, WKWebView};

use super::{
    asks, layer, memory,
    motion::{Clock, curve},
    screens,
    sheet::Sheet,
    stage::{Picture, Stage, shadow_reach},
};
use crate::{
    look::LOOK,
    place::{Area, Layout, Seen},
    settings::times,
};

/// Behind which program the own one stands, after one of its links was opened.
#[derive(Clone, Copy, Default, PartialEq)]
enum Behind {
    #[default]
    Nobody,
    /// The program of the link has not come forward yet.
    Any,
    Of(i32),
    /// The window in which macOS asks the user.
    Asked(isize),
}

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

        /// Whoever uses the program again wants to see it.
        #[unsafe(method(becomeKeyWindow))]
        fn become_key_window(&self) {
            let _: () = unsafe { msg_send![super(self), becomeKeyWindow] };
            with(Panel::step_forward);
        }

        /// The program has no menu bar, and with it the system would pass on these keys.
        #[unsafe(method(performKeyEquivalent:))]
        fn perform_key_equivalent(&self, event: &NSEvent) -> bool {
            let handled: bool = unsafe { msg_send![super(self), performKeyEquivalent: event] };
            handled || self.edit(event)
        }
    }
);

/// How many changes of a single field can be taken back. The rows of Math have their own memory.
const UNDO_STEPS: usize = 50;

/// How many times longer than usual the invisible window waits for the clean-up of the page.
const LONGEST_SWEEP: u32 = 5;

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
    /// Holds the surfaces and the page.
    sheet: Retained<Sheet>,
    stage: Stage,
    layout: RefCell<Option<Layout>>,
    view: RefCell<String>,
    rest: RefCell<Option<Picture>>,
    loaded: Cell<bool>,
    settling: Cell<bool>,
    drawings: Cell<u64>,
    /// The drawing whose second in the invisible window is over.
    waited: Cell<Option<u64>>,
    /// Whether the page has cleaned up after the last drawing.
    swept: Cell<bool>,
    turn: Cell<u64>,
    /// The theme and whether the background is solid, as they were drawn last.
    drawn: Cell<Option<(bool, bool)>>,
    solid: Cell<bool>,
    program: Cell<bool>,
    /// Whether the program is hidden because an area is being drawn.
    gone: Cell<bool>,
    level: Cell<isize>,
    behind: Cell<Behind>,
    tray: Cell<Option<Area>>,
    /// A menu that reaches out of the window.
    floating: Cell<Option<Area>>,
    /// Is told about every press of the mouse in another program.
    pressed: Box<dyn Fn()>,
    watchers: RefCell<Vec<Retained<AnyObject>>>,
    _constant: Option<Retained<AnyObject>>,
}

/// With the first watcher of a program, macOS opens a connection, and closes it with the last one. It keeps
/// a note of both for good. This watcher stays, so that the others come and go without a new connection. It
/// hears only of a pen that comes near a tablet, and so it never wakes the closed program.
fn constant_watcher() -> Option<Retained<AnyObject>> {
    let nothing = RcBlock::new(|_: NonNull<NSEvent>| {});
    NSEvent::addGlobalMonitorForEventsMatchingMask_handler(NSEventMask::TabletProximity, &nothing)
}

impl Panel {
    /// # Safety
    /// `page` must point to the living web view of the program window.
    pub unsafe fn new(
        page: *mut c_void,
        pressed: Box<dyn Fn()>,
        main: MainThreadMarker,
    ) -> Option<Self> {
        let page: Retained<WKWebView> = unsafe { Retained::retain(page.cast()) }?;
        let (front, back) = (KeyPanel::new(main), plain_panel(main));
        let (stage, sheet) = (Stage::new(main), Sheet::new(main));
        back.setIgnoresMouseEvents(true);
        back.setContentView(Some(&stage.back));
        front.setContentView(Some(&sheet));
        front.setAcceptsMouseMovedEvents(true);
        sheet.addSubview(&stage.front);
        sheet.addSubview(&page);
        // Nothing can be seen before the first opening, although the window is already there.
        page.setAlphaValue(0.0);
        stage.hide_all();
        Some(Self {
            front,
            back,
            keyboard: KeyPanel::new(main),
            page,
            sheet,
            stage,
            layout: RefCell::default(),
            view: RefCell::default(),
            rest: RefCell::default(),
            loaded: Cell::default(),
            settling: Cell::default(),
            drawings: Cell::default(),
            waited: Cell::default(),
            swept: Cell::default(),
            turn: Cell::default(),
            drawn: Cell::default(),
            solid: Cell::default(),
            program: Cell::default(),
            gone: Cell::default(),
            level: Cell::new(NSStatusWindowLevel),
            behind: Cell::default(),
            tray: Cell::default(),
            floating: Cell::default(),
            pressed,
            watchers: RefCell::default(),
            _constant: constant_watcher(),
        })
    }

    pub fn place(&self, layout: &Layout, view: &str) {
        let look = Some((self.stage.light(), self.solid.get()));
        let same = self.layout.borrow().as_ref() == Some(layout) && *self.view.borrow() == view;
        if same && self.drawn.get() == look {
            return;
        }
        self.drawn.set(look);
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
        self.stage.paint(self.solid.get(), None);
        self.stage.place(layout, view, None);
        *self.layout.borrow_mut() = Some(layout.clone());
        view.clone_into(&mut self.view.borrow_mut());
    }

    /// Gives the view on display another size. Its room is kept free, so the windows themselves stay.
    pub fn widen(&self, layout: &Layout, view: &str, moves: bool) {
        let same = self
            .layout
            .borrow()
            .as_ref()
            .is_some_and(|old| old.canvas == layout.canvas);
        if !same {
            return self.place(layout, view);
        }
        let clock = moves.then(|| Clock {
            begin: self.stage.now(),
            time: times().large,
        });
        self.loaded.set(false);
        self.stage.place(layout, view, clock);
        *self.layout.borrow_mut() = Some(layout.clone());
        self.follow_pointer();
    }

    /// Takes the theme and the background. Without a theme, that of the system counts. Tells whether it
    /// is light now.
    pub fn look(&self, light: Option<bool>, solid: bool) -> bool {
        let name = |light| unsafe {
            if light {
                NSAppearanceNameAqua
            } else {
                NSAppearanceNameDarkAqua
            }
        };
        let look = light.and_then(|light| NSAppearance::appearanceNamed(name(light)));
        let before = self.stage.light();
        self.front.setAppearance(look.as_deref());
        self.back.setAppearance(look.as_deref());
        self.solid.set(solid);
        let changes = self.front.isVisible() && self.stage.light() != before;
        let clock = changes.then(|| Clock {
            begin: self.stage.now(),
            time: times().medium,
        });
        self.stage.paint(solid, clock);
        self.stage.light()
    }

    /// Dims the row above the window as long as it cannot be used.
    pub fn switch_off(&self, off: bool) {
        let layout = self.layout.borrow();
        if let (true, Some(layout)) = (self.stage.switch_off(off), &*layout) {
            let clock = Clock {
                begin: self.stage.now(),
                time: times().small,
            };
            let seen = layout.views[&*self.view.borrow()].extras.is_some();
            self.stage.draw_extras(seen, Some(clock));
        }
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
        self.come_back();
        let turn = self.next_turn();
        let layout = self.layout.borrow();
        let Some(layout) = &*layout else { return };
        self.load_rest(layout);
        self.settling.set(false);
        self.end_tray();
        self.tray.set(None);
        self.program.set(true);
        self.stage.picture_seen(true);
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
        if !self.front.isVisible() || self.settling.get() {
            self.settling.set(true);
            self.bring_forward();
        }
    }

    /// A link was opened. Its window belongs in front of the program, which otherwise stands above all.
    pub fn step_behind(&self) {
        self.behind.set(Behind::Any);
        self.back.setLevel(NSNormalWindowLevel);
        self.front.setLevel(NSNormalWindowLevel);
    }

    /// macOS asks. Its window belongs in front of the program, until the user has answered.
    pub fn stand_behind(&self, window: isize) {
        if self.behind.get() == Behind::Asked(window) || !self.front.isVisible() {
            return;
        }
        self.step_behind();
        self.behind.set(Behind::Asked(window));
        self.front
            .orderWindow_relativeTo(NSWindowOrderingMode::Below, window);
        self.back
            .orderWindow_relativeTo(NSWindowOrderingMode::Below, self.front.windowNumber());
    }

    /// System Settings have no window any more.
    pub fn left(&self, settings: i32) {
        if self.behind.get() == Behind::Of(settings) {
            self.step_forward();
        }
    }

    pub fn answered(&self) {
        if matches!(self.behind.get(), Behind::Asked(_)) {
            self.step_forward();
        }
    }

    /// As soon as another program than that of the link is used, the program stands above all again. A
    /// question of macOS can lead to System Settings, which then count like a link.
    pub fn used_elsewhere(&self, process: i32) {
        if asks::is_recent() && asks::is_settings(process) {
            self.step_behind();
            self.behind.set(Behind::Of(process));
            asks::lead(Some(process));
            return;
        }
        match self.behind.get() {
            Behind::Any => self.behind.set(Behind::Of(process)),
            Behind::Of(one) if one != process => self.step_forward(),
            _ => {}
        }
    }

    fn step_forward(&self) {
        if self.behind.replace(Behind::Nobody) != Behind::Nobody {
            asks::lead(None);
            self.back.setLevel(self.level.get());
            self.front.setLevel(self.level.get());
        }
    }

    fn bring_forward(&self) {
        self.step_forward();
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

    #[cfg(feature = "test-entrance")]
    pub fn floating(&self) -> Option<Area> {
        self.floating.get()
    }

    pub fn set_floating(&self, menu: Option<Area>) {
        self.floating.set(menu);
        self.follow_pointer();
    }

    pub fn change_view(&self, view: &str) {
        let layout = self.layout.borrow();
        let Some(layout) = &*layout else { return };
        let clock = Clock {
            begin: self.stage.now(),
            time: times().large,
        };
        self.stage.place(layout, view, Some(clock));
        view.clone_into(&mut self.view.borrow_mut());
        self.follow_pointer();
    }

    /// Puts the program above the cover of a test. WebKit stops the movements of a hidden window.
    #[cfg(feature = "test-entrance")]
    pub fn lift(&self, level: isize) {
        self.level.set(level);
        self.back.setLevel(level);
        self.front.setLevel(level);
    }

    #[cfg(feature = "test-entrance")]
    pub fn is_gone(&self) -> bool {
        self.gone.get()
    }

    /// Hides the program while an area is drawn, and shows it again. It keeps the keyboard, so that Esc
    /// still arrives.
    pub fn vanish(&self, gone: bool) {
        if self.gone.replace(gone) == gone {
            return;
        }
        let (time, alpha) = if gone {
            (times().small, 0.0)
        } else {
            (times().medium, 1.0)
        };
        NSAnimationContext::beginGrouping();
        let context = NSAnimationContext::currentContext();
        context.setDuration(f64::from(time) / 1000.0);
        context.setTimingFunction(Some(&curve()));
        let windows: [&NSWindow; 2] = [&self.front, &self.back];
        for window in windows {
            let moved: Retained<AnyObject> = unsafe { msg_send![window, animator] };
            let _: () = unsafe { msg_send![&*moved, setAlphaValue: alpha] };
        }
        NSAnimationContext::endGrouping();
        self.follow_pointer();
    }

    fn come_back(&self) {
        self.gone.set(false);
        self.front.setAlphaValue(1.0);
        self.back.setAlphaValue(1.0);
    }

    pub fn close(&self, then: impl Fn() + Clone + 'static) {
        self.come_back();
        let turn = self.next_turn();
        self.program.set(false);
        self.tray.set(None);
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

    /// Shows the right-click panel at a place of the canvas. While the program is open, the page draws
    /// it by itself, and only the pointer has to know its place.
    pub fn open_tray(&self, place: Area) {
        let before = self.tray.replace(Some(place));
        if self.program.get() {
            return self.follow_pointer();
        }
        // Its rows can change while it is open. It only gets another height then.
        if before.is_some() {
            self.stage.grow_tray(place);
            return self.follow_pointer();
        }
        self.next_turn();
        self.next_drawing();
        self.settling.set(true);
        self.stage.only_tray(true);
        self.page.setAlphaValue(1.0);
        self.stage.open_tray(&self.sheet, place, true);
        self.bring_forward();
        self.take_keyboard();
        self.watch();
    }

    pub fn close_tray(&self, then: impl Fn() + 'static) {
        let Some(place) = self.tray.take() else {
            return;
        };
        if self.program.get() {
            return self.follow_pointer();
        }
        let turn = self.next_turn();
        self.unwatch();
        self.front.setIgnoresMouseEvents(true);
        self.give_keyboard_back();
        CATransaction::begin();
        let done = RcBlock::new(move || {
            let ends = with(|panel| {
                let ends = panel.turn.get() == turn;
                if ends {
                    panel.end_tray();
                }
                ends
            });
            if ends == Some(true) {
                then();
            }
        });
        unsafe { CATransaction::setCompletionBlock(Some(&done)) };
        self.stage.open_tray(&self.sheet, place, false);
        CATransaction::commit();
    }

    fn end_tray(&self) {
        self.page.setAlphaValue(0.0);
        self.stage.only_tray(false);
        self.stage.end_tray(&self.sheet);
    }

    /// Runs once the page has returned to its start. Its picture is ready for the next opening.
    /// The page releases the memory of its last pictures only while its window is still there.
    /// Without this moment, it tries again five times a second for as long as the program is closed.
    pub fn rest(&self) {
        let turn = self.turn.get();
        let drawing = self.next_drawing();
        self.swept.set(false);
        self.forget_edits();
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
                let after = |times: u32, sweeps: bool| {
                    let leave = RcBlock::new(move |_: NonNull<NSTimer>| {
                        with(|panel| {
                            if panel.drawings.get() == drawing {
                                panel.waited.set(Some(drawing));
                                panel.swept.set(panel.swept.get() || sweeps);
                                panel.leave();
                            }
                        });
                    });
                    let time = f64::from(LOOK.times.settle * times) / 1000.0;
                    unsafe {
                        NSTimer::scheduledTimerWithTimeInterval_repeats_block(time, false, &leave)
                    };
                };
                after(1, false);
                // A page that hangs never tells that it has cleaned up.
                after(LONGEST_SWEEP, true);
            }
        });
    }

    /// WebKit can take back every sign that was typed, and for this it keeps all parts of the page in
    /// which it stood. Fields need this only while the program is open.
    fn forget_edits(&self) {
        if let Some(edits) = self.front.undoManager() {
            edits.removeAllActions();
            edits.setLevelsOfUndo(UNDO_STEPS);
        }
    }

    /// The processes of the page and of its graphics. WebKit tells them only under names that it does
    /// not promise to keep. Without them, the page never starts anew.
    pub fn processes(&self) -> [i32; 2] {
        let page = &*self.page;
        let knows = |name| page.respondsToSelector(name);
        unsafe {
            [
                if knows(sel!(_webProcessIdentifier)) {
                    msg_send![page, _webProcessIdentifier]
                } else {
                    0
                },
                if knows(sel!(_gpuProcessIdentifier)) {
                    msg_send![page, _gpuProcessIdentifier]
                } else {
                    0
                },
            ]
        }
    }

    /// The page has given back what it no longer needs.
    pub fn swept(&self) {
        self.swept.set(true);
        self.leave();
    }

    /// WebKit stops a page as soon as its window is gone, so the clean-up has to be over before.
    fn leave(&self) {
        let is_over = self.waited.get() == Some(self.drawings.get()) && self.swept.get();
        if is_over && self.settling.get() && self.front.isVisible() {
            self.front.orderOut(None);
            self.back.orderOut(None);
            memory::give_back();
        }
    }

    /// While the display sleeps, WebKit never finishes a picture. After a moment, everything goes on
    /// without it.
    fn take_picture(&self, then: impl Fn(&Self, Option<Picture>) + 'static) {
        let Some(layout) = self.layout.borrow().clone() else {
            return;
        };
        let scale = self.front.backingScaleFactor();
        let waits = Rc::new(Cell::new(true));
        let then = Rc::new(then);
        let (late, without) = (waits.clone(), then.clone());
        let over = RcBlock::new(move |_: NonNull<NSTimer>| {
            if late.replace(false) {
                with(|panel| without(panel, None));
            }
        });
        let longest = f64::from(LOOK.times.settle) / 1000.0;
        unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(longest, false, &over) };
        #[cfg(feature = "test-entrance")]
        if std::env::var_os("TEST_NO_PICTURES").is_some() {
            return;
        }
        let done = RcBlock::new(move |image: *mut NSImage, _: *mut NSError| {
            let image = NonNull::new(image).and_then(|image| unsafe { image.as_ref() }.cg_image());
            let picture = image.map(|image| Picture {
                image,
                scale,
                layout: layout.clone(),
            });
            if waits.replace(false) {
                with(|panel| then(panel, picture));
            }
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
        let outside = RcBlock::new(|event: NonNull<NSEvent>| {
            if unsafe { event.as_ref() }.r#type() == NSEventType::ScrollWheel {
                layer::with(layer::Layer::scrolled);
                return;
            }
            layer::with(layer::Layer::catch_again);
            Self::follow_everywhere();
        });
        let inside = RcBlock::new(|event: NonNull<NSEvent>| {
            Self::follow_everywhere();
            event.as_ptr()
        });
        let elsewhere = RcBlock::new(|_: NonNull<NSEvent>| {
            with(|panel| (panel.pressed)());
        });
        let press = NSEventMask::LeftMouseDown | NSEventMask::RightMouseDown;
        let watchers = unsafe {
            [
                NSEvent::addGlobalMonitorForEventsMatchingMask_handler(
                    mask | NSEventMask::ScrollWheel,
                    &outside,
                ),
                NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &inside),
                NSEvent::addGlobalMonitorForEventsMatchingMask_handler(press, &elsewhere),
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

    /// The hint beside the pointer belongs to the layer below the program.
    fn follow_everywhere() {
        with(Self::follow_pointer);
        if let Some(main) = MainThreadMarker::new() {
            layer::with(|layer| layer.follow(screens::pointer(main)));
        }
    }

    pub fn pointer_at(&self, x: f64, y: f64) {
        if self.watchers.borrow().is_empty() {
            return;
        }
        let layout = self.layout.borrow();
        let Some(layout) = &*layout else { return };
        let view = self.view.borrow();
        let on = !self.gone.get()
            && layout.holds(
                Seen {
                    view: self.program.get().then_some(&*view),
                    tray: self.tray.get(),
                    floating: self.floating.get().filter(|_| self.program.get()),
                },
                x - layout.canvas.x,
                y - layout.canvas.y,
            );
        if self.front.ignoresMouseEvents() == on {
            self.front.setIgnoresMouseEvents(!on);
        }
    }

    /// Whether a part of the program that can be used lies at a point of the display.
    pub fn is_at(&self, x: f64, y: f64) -> bool {
        self.pointer_at(x, y);
        !self.watchers.borrow().is_empty() && !self.front.ignoresMouseEvents()
    }

    /// The parts of the open program on its display.
    pub fn parts(&self) -> Vec<Area> {
        let layout = self.layout.borrow();
        let seen = layout
            .as_ref()
            .filter(|_| self.program.get() && !self.gone.get());
        seen.map_or_else(Vec::new, |layout| layout.parts(&self.view.borrow()))
    }

    /// Whether the program can be seen, and whether the keyboard belongs to it or to the panel.
    pub fn state(&self) -> (bool, bool) {
        (
            self.front.isVisible() && !self.settling.get(),
            self.front.isKeyWindow(),
        )
    }

    #[cfg(feature = "test-entrance")]
    pub fn extras(&self) -> f64 {
        self.stage.extras()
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
        self.end_tray();
        self.stage.picture_seen(true);
        self.stage.hold(Some(START));
        if let Some([from, to]) = views {
            let clock = Clock {
                begin: START,
                time: times().large,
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

    /// The opacity, the way and the height of the right-click panel, as they are seen now.
    #[cfg(feature = "test-entrance")]
    pub fn tray_shown(&self) -> Option<[f64; 4]> {
        self.stage.tray_shown(&self.sheet)
    }

    #[cfg(feature = "test-entrance")]
    pub fn ground(&self) -> f64 {
        self.stage.ground()
    }

    #[cfg(feature = "test-entrance")]
    pub fn press(&self, code: u16, letters: &str, command: bool) -> Option<()> {
        use objc2_app_kit::{NSEventModifierFlags, NSEventType};
        use objc2_foundation::{NSProcessInfo, NSString};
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
                NSProcessInfo::processInfo().systemUptime(),
                self.front.windowNumber(),
                None,
                &letters,
                &letters,
                false,
                code,
            )?;
            // Like a real key, it passes the program first and then reaches the window.
            objc2_app_kit::NSApplication::sharedApplication(self.front.mtm()).sendEvent(&event);
        }
        Some(())
    }

    #[cfg(feature = "test-entrance")]
    pub fn active(&self) -> bool {
        objc2_app_kit::NSApplication::sharedApplication(self.front.mtm()).isActive()
    }

    #[cfg(feature = "test-entrance")]
    pub fn accessory(&self) -> bool {
        use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
        NSApplication::sharedApplication(self.front.mtm()).activationPolicy()
            == NSApplicationActivationPolicy::Accessory
    }

    /// The windows of the program, from back to front.
    #[cfg(feature = "test-entrance")]
    pub fn windows(&self) -> Vec<Retained<NSWindow>> {
        let front: &NSWindow = &self.front;
        let back: &NSWindow = &self.back;
        vec![objc2::Message::retain(back), objc2::Message::retain(front)]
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
pub unsafe fn build(page: *mut c_void, pressed: Box<dyn Fn()>) {
    let main = MainThreadMarker::new().expect("the panel is built on the main thread");
    if let Some(panel) = unsafe { Panel::new(page, pressed, main) } {
        PANEL.with(|cell| cell.set(panel).ok());
    }
}

pub fn with<T>(work: impl FnOnce(&Panel) -> T) -> Option<T> {
    PANEL.with(|cell| cell.get().map(work))
}
