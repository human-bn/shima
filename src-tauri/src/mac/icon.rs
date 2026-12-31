use std::cell::{Cell, OnceCell, RefCell};

use objc2::{
    AnyThread, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
    runtime::AnyObject, sel,
};
use objc2_app_kit::{
    NSAccessibility, NSApplication, NSApplicationDidChangeScreenParametersNotification,
    NSEventMask, NSEventModifierFlags, NSEventType, NSImage, NSStatusBar, NSStatusItem,
    NSWindowDidMoveNotification, NSWorkspace,
    NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification,
    NSWorkspaceDidActivateApplicationNotification, NSWorkspaceScreensDidWakeNotification,
};
use objc2_foundation::{
    NSData, NSDistributedNotificationCenter, NSNotificationCenter, NSObject, NSRect, NSString,
    ns_string,
};
use objc2_quartz_core::{CAMediaTiming, CATransition};

use super::capture::{Screen, all_screens};
use crate::{look::LOOK, settings::times};

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    struct Listener;

    impl Listener {
        #[unsafe(method(clicked:))]
        fn clicked(&self, _: Option<&AnyObject>) {
            let second = self.is_second_click();
            with(|icon| if second { (icon.calls.second)() } else { (icon.calls.clicked)() });
        }

        #[unsafe(method(displaysChanged:))]
        fn displays_changed(&self, _: Option<&AnyObject>) {
            let now = all_screens(self.mtm());
            with(|icon| {
                if *icon.screens.borrow() != now {
                    icon.screens.replace(now);
                    (icon.calls.displays_changed)();
                }
            });
        }

        #[unsafe(method(programUsed:))]
        fn program_used(&self, _: Option<&AnyObject>) {
            let process: Option<i32> = NSWorkspace::sharedWorkspace()
                .frontmostApplication()
                .map(|program| unsafe { msg_send![&*program, processIdentifier] });
            if let Some(process) = process.filter(|process| *process != std::process::id() as i32) {
                super::panel::with(|panel| panel.used_elsewhere(process));
            }
        }

        #[unsafe(method(displaysWoke:))]
        fn displays_woke(&self, _: Option<&AnyObject>) {
            with(|icon| (icon.calls.displays_woke)());
        }

        /// The system moves the icon when others come or go, and a moment after the start.
        #[unsafe(method(moved:))]
        fn moved(&self, _: Option<&AnyObject>) {
            with(|icon| (icon.calls.moved)());
        }

        #[unsafe(method(themeChanged:))]
        fn theme_changed(&self, _: Option<&AnyObject>) {
            with(|icon| (icon.calls.look_changed)());
        }
    }
);

impl Listener {
    /// A right click, or Control and a click.
    fn is_second_click(&self) -> bool {
        let program = NSApplication::sharedApplication(self.mtm());
        program.currentEvent().is_some_and(|event| {
            let kind = event.r#type();
            kind == NSEventType::RightMouseUp
                || kind == NSEventType::LeftMouseUp
                    && event
                        .modifierFlags()
                        .contains(NSEventModifierFlags::Control)
        })
    }
}

pub struct Calls {
    pub clicked: Box<dyn Fn()>,
    /// A right click, or Control and a click.
    pub second: Box<dyn Fn()>,
    pub displays_changed: Box<dyn Fn()>,
    pub displays_woke: Box<dyn Fn()>,
    pub moved: Box<dyn Fn()>,
    /// The theme of the system, or its wish for less motion or less transparency.
    pub look_changed: Box<dyn Fn()>,
}

struct Icon {
    item: Retained<NSStatusItem>,
    rest: Option<Retained<NSImage>>,
    open: RefCell<Option<Retained<NSImage>>>,
    is_open: Cell<bool>,
    calls: Calls,
    /// macOS also tells every step of the brightness as a change of the displays.
    screens: RefCell<Vec<Screen>>,
    _listener: Retained<Listener>,
}

thread_local! {
    static ICON: OnceCell<Icon> = const { OnceCell::new() };
}

fn with<T>(work: impl FnOnce(&Icon) -> T) -> Option<T> {
    ICON.with(|cell| cell.get().map(work))
}

fn picture(accent: Option<&str>) -> Option<Retained<NSImage>> {
    let size = |name| LOOK.size(name);
    let (width, height, side) = (
        size("bar-icon-width"),
        size("bar-icon-height"),
        size("bar-icon-drawing"),
    );
    let ground = accent.map(|accent| {
        format!(
            r#"<rect width="{width}" height="{height}" rx="{}" fill="{}"/>"#,
            size("bar-icon-corner"),
            accent
        )
    });
    let ground = ground.unwrap_or_default();
    let color = if accent.is_some() {
        LOOK.color("on-accent", false)
    } else {
        "#000000"
    };
    let drawing = include_str!("../../../src/logo.svg").trim();
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">{ground}<g transform="translate({} {}) scale({})" fill="none" stroke="{color}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round">{}</g></svg>"#,
        (width - side) / 2.0,
        (height - side) / 2.0,
        side / 24.0,
        size("icon-line"),
        drawing.replace("currentColor", color),
    );
    let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(svg.as_bytes()))?;
    image.setTemplate(accent.is_none());
    Some(image)
}

pub fn build(name: &str, accent: &str, calls: Calls) {
    let main = MainThreadMarker::new().expect("the icon is built on the main thread");
    let item = NSStatusBar::systemStatusBar().statusItemWithLength(LOOK.size("bar-icon-width"));
    let listener: Retained<Listener> = unsafe { msg_send![Listener::alloc(main), init] };
    let rest = picture(None);
    if let Some(button) = item.button(main) {
        button.setImage(rest.as_deref());
        button.setWantsLayer(true);
        button.setAccessibilityLabel(Some(&NSString::from_str(name)));
        unsafe {
            button.setTarget(Some(&listener));
            button.setAction(Some(sel!(clicked:)));
            button.sendActionOn(NSEventMask::LeftMouseUp | NSEventMask::RightMouseUp);
        }
    }
    unsafe {
        NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
            &listener,
            sel!(displaysChanged:),
            Some(NSApplicationDidChangeScreenParametersNotification),
            None,
        );
        NSDistributedNotificationCenter::defaultCenter().addObserver_selector_name_object(
            &listener,
            sel!(themeChanged:),
            Some(ns_string!("AppleInterfaceThemeChangedNotification")),
            None,
        );
    }
    unsafe {
        NSWorkspace::sharedWorkspace()
            .notificationCenter()
            .addObserver_selector_name_object(
                &listener,
                sel!(themeChanged:),
                Some(NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification),
                None,
            );
        NSWorkspace::sharedWorkspace()
            .notificationCenter()
            .addObserver_selector_name_object(
                &listener,
                sel!(displaysWoke:),
                Some(NSWorkspaceScreensDidWakeNotification),
                None,
            );
        NSWorkspace::sharedWorkspace()
            .notificationCenter()
            .addObserver_selector_name_object(
                &listener,
                sel!(programUsed:),
                Some(NSWorkspaceDidActivateApplicationNotification),
                None,
            );
    }
    if let Some(window) = item.button(main).and_then(|button| button.window()) {
        unsafe {
            NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                &listener,
                sel!(moved:),
                Some(NSWindowDidMoveNotification),
                Some(&window),
            );
        }
    }
    let icon = Icon {
        item,
        rest,
        open: RefCell::new(picture(Some(accent))),
        is_open: Cell::default(),
        calls,
        screens: RefCell::new(all_screens(main)),
        _listener: listener,
    };
    ICON.with(|cell| cell.set(icon).ok());
}

/// Takes another accent color.
pub fn paint(accent: &str) {
    let is_open = with(|icon| {
        *icon.open.borrow_mut() = picture(Some(accent));
        icon.is_open.get()
    });
    if is_open == Some(true) {
        mark(true);
    }
}

pub fn mark(open: bool) {
    let Some(main) = MainThreadMarker::new() else {
        return;
    };
    with(|icon| {
        icon.is_open.set(open);
        let button = icon.item.button(main)?;
        let fade = CATransition::new();
        fade.setDuration(f64::from(times().small.max(1)) / 1000.0);
        button.layer()?.addAnimation_forKey(&fade, None);
        let colored = icon.open.borrow();
        let picture = if open { &*colored } else { &icon.rest };
        button.setImage(picture.as_deref());
        Some(())
    });
}

pub fn place() -> Option<NSRect> {
    let main = MainThreadMarker::new()?;
    with(|icon| {
        let window = icon.item.button(main)?.window()?;
        let frame = window.frame();
        (frame.size.width > 0.0).then_some(frame)
    })?
}

#[cfg(feature = "test-entrance")]
pub fn brightness() {
    let told = unsafe { NSApplicationDidChangeScreenParametersNotification };
    unsafe { NSNotificationCenter::defaultCenter().postNotificationName_object(told, None) };
}

#[cfg(feature = "test-entrance")]
pub fn name() -> Option<String> {
    let main = MainThreadMarker::new()?;
    with(|icon| {
        let button = icon.item.button(main)?;
        Some(button.accessibilityLabel()?.to_string())
    })?
}

#[cfg(feature = "test-entrance")]
pub fn colored() -> Option<bool> {
    let main = MainThreadMarker::new()?;
    with(|icon| Some(!icon.item.button(main)?.image()?.isTemplate()))?
}

/// Sends a real press of the mouse to the icon, as the system does it.
#[cfg(feature = "test-entrance")]
pub fn press(right: bool, control: bool) -> bool {
    let Some(main) = MainThreadMarker::new() else {
        return false;
    };
    let window = with(|icon| icon.item.button(main)?.window()).flatten();
    let Some(window) = window else { return false };
    let program = NSApplication::sharedApplication(main);
    let size = window.frame().size;
    let kinds = if right {
        [NSEventType::RightMouseDown, NSEventType::RightMouseUp]
    } else {
        [NSEventType::LeftMouseDown, NSEventType::LeftMouseUp]
    };
    let flags = if control {
        NSEventModifierFlags::Control
    } else {
        NSEventModifierFlags::empty()
    };
    // The button follows the mouse until it is up, so the second event has to wait already.
    for kind in kinds {
        let event = objc2_app_kit::NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            kind,
            objc2_foundation::NSPoint::new(size.width / 2.0, size.height / 2.0),
            flags,
            0.0,
            window.windowNumber(),
            None,
            0,
            1,
            1.0,
        );
        if let Some(event) = event {
            program.postEvent_atStart(&event, false);
        }
    }
    true
}

#[cfg(feature = "test-entrance")]
pub fn click() {
    if let Some(main) = MainThreadMarker::new() {
        with(|icon| {
            icon.item
                .button(main)
                .map(|button| unsafe { button.performClick(None) })
        });
    }
}
