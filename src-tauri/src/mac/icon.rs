use std::cell::OnceCell;

use objc2::{
    AnyThread, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
    runtime::AnyObject, sel,
};
use objc2_app_kit::{
    NSAccessibility, NSApplicationDidChangeScreenParametersNotification, NSImage, NSStatusBar,
    NSStatusItem,
};
use objc2_foundation::{
    NSData, NSDistributedNotificationCenter, NSNotificationCenter, NSObject, NSRect, NSString,
    ns_string,
};
use objc2_quartz_core::{CAMediaTiming, CATransition};

use crate::look::LOOK;

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    struct Listener;

    impl Listener {
        #[unsafe(method(clicked:))]
        fn clicked(&self, _: Option<&AnyObject>) {
            with(|icon| (icon.clicked)());
        }

        #[unsafe(method(displaysChanged:))]
        fn displays_changed(&self, _: Option<&AnyObject>) {
            with(|icon| (icon.displays_changed)());
        }

        #[unsafe(method(themeChanged:))]
        fn theme_changed(&self, _: Option<&AnyObject>) {
            with(|icon| (icon.theme_changed)());
        }
    }
);

struct Icon {
    item: Retained<NSStatusItem>,
    rest: Option<Retained<NSImage>>,
    open: Option<Retained<NSImage>>,
    clicked: Box<dyn Fn()>,
    displays_changed: Box<dyn Fn()>,
    theme_changed: Box<dyn Fn()>,
    _listener: Retained<Listener>,
}

thread_local! {
    static ICON: OnceCell<Icon> = const { OnceCell::new() };
}

fn with<T>(work: impl FnOnce(&Icon) -> T) -> Option<T> {
    ICON.with(|cell| cell.get().map(work))
}

fn picture(open: bool) -> Option<Retained<NSImage>> {
    let size = |name| LOOK.size(name);
    let (width, height, side) = (
        size("bar-icon-width"),
        size("bar-icon-height"),
        size("bar-icon-drawing"),
    );
    let ground = if open {
        format!(
            r#"<rect width="{width}" height="{height}" rx="{}" fill="{}"/>"#,
            size("bar-icon-corner"),
            LOOK.color("accent", false)
        )
    } else {
        String::new()
    };
    let color = if open {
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
    image.setTemplate(!open);
    Some(image)
}

pub fn build(
    name: &str,
    clicked: impl Fn() + 'static,
    displays_changed: impl Fn() + 'static,
    theme_changed: impl Fn() + 'static,
) {
    let main = MainThreadMarker::new().expect("the icon is built on the main thread");
    let item = NSStatusBar::systemStatusBar().statusItemWithLength(LOOK.size("bar-icon-width"));
    let listener: Retained<Listener> = unsafe { msg_send![Listener::alloc(main), init] };
    let rest = picture(false);
    if let Some(button) = item.button(main) {
        button.setImage(rest.as_deref());
        button.setWantsLayer(true);
        button.setAccessibilityLabel(Some(&NSString::from_str(name)));
        unsafe {
            button.setTarget(Some(&listener));
            button.setAction(Some(sel!(clicked:)));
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
    let icon = Icon {
        item,
        rest,
        open: picture(true),
        clicked: Box::new(clicked),
        displays_changed: Box::new(displays_changed),
        theme_changed: Box::new(theme_changed),
        _listener: listener,
    };
    ICON.with(|cell| cell.set(icon).ok());
}

pub fn mark(open: bool) {
    let Some(main) = MainThreadMarker::new() else {
        return;
    };
    with(|icon| {
        let button = icon.item.button(main)?;
        let fade = CATransition::new();
        fade.setDuration(f64::from(LOOK.times.small) / 1000.0);
        button.layer()?.addAnimation_forKey(&fade, None);
        let picture = if open { &icon.open } else { &icon.rest };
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
