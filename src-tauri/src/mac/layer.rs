//! The selection layer. A second page would need about 30 MB all the time, so macOS draws it itself.
//! Every display has two windows: one takes the mouse, below the menu bar, and one only shows.

use std::{
    cell::{Cell, OnceCell, RefCell},
    ffi::{c_char, c_void},
    ptr::NonNull,
};

use block2::RcBlock;
use objc2::{
    AnyThread, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
    runtime::AnyObject,
};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSCursor, NSEvent, NSEventMask, NSImage, NSPanel,
    NSStatusWindowLevel, NSTrackingArea, NSTrackingAreaOptions, NSView, NSWindowCollectionBehavior,
    NSWindowStyleMask,
};
use objc2_core_foundation::{CFBoolean, CFRetained, CFString, CGAffineTransform, CGPoint, CGSize};
use objc2_core_graphics::{CGColor, CGMutablePath};
use objc2_foundation::{NSArray, NSData, NSNumber, NSPoint, NSRect, NSTimer, ns_string};
use objc2_quartz_core::{
    CACurrentMediaTime, CALayer, CAShapeLayer, CATransaction, kCAFillRuleEvenOdd, kCALineCapButt,
    kCALineCapRound,
};

use super::{
    capture::{self, Screen},
    motion::{Clock, animate},
    panel,
    screens::{self, plain},
    sheet::Sheet,
    skin::{Skin, color},
    text::{self, Text},
};
use crate::{
    look::LOOK,
    place::{self, Area},
    select::{self, Hold, Mode, Point},
    settings::{Font, times},
    texts::TEXTS,
};

const ESCAPE: u16 = 53;
/// How long the layer lets the page scroll after its last turn of the wheel.
const SCROLLS: f64 = 0.25;

/// What the user has done.
pub enum Event {
    /// The mouse was pressed, wherever and in every mode.
    Pressed,
    /// The mouse was pressed, and an area is being drawn.
    Draws,
    /// The drawing or the area was given up. Everything is as before.
    Back,
    /// A click without an area turns the mode off.
    Off,
    /// The area is there, but it can still be changed.
    Waits,
    Chosen(Choice),
}

/// The area that a picture is taken of.
#[derive(Clone, Debug)]
pub struct Choice {
    pub mode: Mode,
    pub screen: Screen,
    /// The number of the display, counted from 1.
    pub display: usize,
    pub area: Area,
    /// The free line, in the space of all displays.
    pub line: Vec<Point>,
}

/// The larger state exists only once.
#[allow(clippy::large_enum_variant)]
#[derive(Default)]
enum State {
    #[default]
    Rests,
    Draws {
        sight: usize,
        points: Vec<Point>,
    },
    /// With Auto-upload off, the area waits until it is uploaded or given up.
    Waits {
        choice: Choice,
        held: Option<(Hold, Point, Choice)>,
    },
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    struct Ground;

    impl Ground {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            let at = self.point(event);
            with(|layer| layer.press(at));
        }

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, event: &NSEvent) {
            let at = self.point(event);
            with(|layer| layer.drag(at));
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            let at = self.point(event);
            with(|layer| layer.release(at));
        }

        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, _: &NSEvent) {
            with(Layer::let_scroll);
        }

        #[unsafe(method(mouseEntered:))]
        fn mouse_entered(&self, _: &NSEvent) {
            with(Layer::show_cursor);
        }

        // It can also arrive late, from a layer that is gone while a new one is already there.
        #[unsafe(method(mouseExited:))]
        fn mouse_exited(&self, _: &NSEvent) {
            with(Layer::show_cursor);
        }

        #[unsafe(method(mouseMoved:))]
        fn mouse_moved(&self, _: &NSEvent) {
            with(Layer::show_cursor);
        }
    }
);

impl Ground {
    fn new(main: MainThreadMarker) -> Retained<Self> {
        let ground = Self::alloc(main).set_ivars(());
        let ground: Retained<Self> = unsafe { msg_send![super(ground), init] };
        let wish = NSTrackingAreaOptions::MouseMoved
            | NSTrackingAreaOptions::MouseEnteredAndExited
            | NSTrackingAreaOptions::ActiveAlways
            | NSTrackingAreaOptions::InVisibleRect;
        let area = unsafe {
            NSTrackingArea::initWithRect_options_owner_userInfo(
                NSTrackingArea::alloc(),
                NSRect::ZERO,
                wish,
                Some(&ground),
                None,
            )
        };
        ground.addTrackingArea(&area);
        ground
    }

    /// The place of the pointer in the space of all displays.
    fn point(&self, event: &NSEvent) -> Point {
        let own = event.locationInWindow();
        let on_screen = self
            .window()
            .map_or(own, |window| window.convertPointToScreen(own));
        screens::from_below(on_screen, self.mtm())
    }
}

#[cfg(feature = "test-entrance")]
fn level() -> isize {
    super::measure::above_cover().map_or(NSStatusWindowLevel - 1, |level| level - 1)
}

#[cfg(not(feature = "test-entrance"))]
fn level() -> isize {
    NSStatusWindowLevel - 1
}

fn window(place: Area, main: MainThreadMarker) -> Retained<NSPanel> {
    let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
    let window: Retained<NSPanel> = unsafe {
        msg_send![
            NSPanel::alloc(main),
            initWithContentRect: screens::rect(place, main),
            styleMask: style,
            backing: NSBackingStoreType::Buffered,
            defer: false
        ]
    };
    unsafe { window.setReleasedWhenClosed(false) };
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setHasShadow(false);
    window.setHidesOnDeactivate(false);
    // The layer lies over every window of others, and directly below the program.
    window.setLevel(level());
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    window
}

/// Another program stays active while the user selects, and macOS then ignores the crosshair. A program
/// may ask for it by a property of its connection to the window server. This function is not documented,
/// so it is looked up while the program runs. Without it, only the crosshair is missing.
fn show_cursor_in_background() {
    type Connection = unsafe extern "C" fn() -> i32;
    type Change = unsafe extern "C" fn(i32, i32, *const CFString, *const CFBoolean) -> i32;
    unsafe extern "C" {
        fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    const EVERYWHERE: *mut c_void = -2isize as *mut c_void;
    unsafe {
        let own = dlsym(EVERYWHERE, c"_CGSDefaultConnection".as_ptr());
        let change = dlsym(EVERYWHERE, c"CGSSetConnectionProperty".as_ptr());
        if own.is_null() || change.is_null() {
            return;
        }
        let own = std::mem::transmute::<*mut c_void, Connection>(own)();
        let change = std::mem::transmute::<*mut c_void, Change>(change);
        let name = CFString::from_static_str("SetsCursorInBackground");
        change(own, own, &raw const *name, CFBoolean::new(true));
    }
}

fn cross() -> Retained<NSCursor> {
    let side = LOOK.size("select-cross");
    let svg = include_str!("../../icons/cross.svg");
    let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(svg.as_bytes()));
    let image =
        image.unwrap_or_else(|| NSImage::initWithSize(NSImage::alloc(), CGSize::new(side, side)));
    image.setSize(CGSize::new(side, side));
    NSCursor::initWithImage_hotSpot(
        NSCursor::alloc(),
        &image,
        NSPoint::new(side / 2.0, side / 2.0),
    )
}

fn shape(parent: &CALayer) -> Retained<CAShapeLayer> {
    let layer = CAShapeLayer::new();
    layer.setFillColor(None);
    parent.addSublayer(&layer);
    layer
}

fn fade(layer: &CALayer, seen: bool, time: u32) {
    let to = if seen { 1.0 } else { 0.0 };
    let clock = Clock {
        begin: CACurrentMediaTime(),
        time,
    };
    animate(
        layer,
        ns_string!("opacity"),
        &NSNumber::numberWithFloat(to),
        Some(clock),
    );
    layer.setOpacity(to);
}

/// A small light sign with one line of text, as beside the pointer.
struct Sign {
    ground: Retained<CALayer>,
    text: Text,
    seen: Cell<bool>,
}

impl Sign {
    fn new(parent: &CALayer) -> Self {
        let ground = CALayer::new();
        ground.setAnchorPoint(CGPoint::new(0.0, 0.0));
        ground.setCornerRadius(LOOK.size("label-corner"));
        let shadow = &LOOK.shadows.tip;
        ground.setShadowColor(Some(&CGColor::new_srgb(0.0, 0.0, 0.0, 1.0)));
        ground.setShadowOffset(CGSize::new(0.0, shadow.down));
        ground.setShadowRadius(shadow.blur / 2.0);
        ground.setOpacity(0.0);
        parent.addSublayer(&ground);
        let text = Text::new(&ground, LOOK.size("text-small"), LOOK.size("label"), false);
        Self {
            ground,
            text,
            seen: Cell::default(),
        }
    }

    fn paint(&self, light: bool) {
        self.ground.setBackgroundColor(Some(&color("text", light)));
        self.ground
            .setShadowOpacity(LOOK.shadows.tip.strength[usize::from(light)] as f32);
        self.text.paint(&color("on-text", light));
    }

    /// Stands beside the pointer, and never over the program. False means that there is no room.
    fn place(&self, text: &str, at: Point, screen: &Screen) -> bool {
        let space = LOOK.size("space-2");
        let size = (self.text.write(text) + 2.0 * space, LOOK.size("label"));
        let by = (
            LOOK.size("select-hint-right"),
            LOOK.size("select-hint-down"),
        );
        let program = panel::with(panel::Panel::parts).unwrap_or_default();
        let Some(area) = place::beside_pointer(at, by, size, space, screen.place, &program) else {
            return false;
        };
        let (x, y) = (area.x - screen.place.x, area.y - screen.place.y);
        self.ground
            .setFrame(plain(Area::new(x, y, area.width, area.height)));
        self.text.center(space, 0.0, screen.scale);
        true
    }

    fn show(&self, seen: bool) {
        if self.seen.replace(seen) != seen {
            fade(&self.ground, seen, times().small);
        }
    }
}

/// The dark card in the middle of a display that can be chosen as a whole.
struct Card {
    edge: Retained<CALayer>,
    ground: Retained<CALayer>,
    title: Text,
    size: Text,
    /// The width and the height of the ground.
    extent: Cell<(f64, f64)>,
    seen: Cell<bool>,
}

impl Card {
    fn new(parent: &CALayer) -> Self {
        let (edge, ground) = (CALayer::new(), CALayer::new());
        edge.setBorderWidth(LOOK.size("display-edge"));
        edge.setCornerRadius(LOOK.size("display-corner"));
        ground.setCornerRadius(LOOK.size("corner"));
        ground.setBorderWidth(LOOK.size("border"));
        let shadow = &LOOK.shadows.window;
        ground.setShadowColor(Some(&CGColor::new_srgb(0.0, 0.0, 0.0, 1.0)));
        ground.setShadowOffset(CGSize::new(0.0, shadow.down));
        ground.setShadowRadius(shadow.blur / 2.0);
        for layer in [&edge, &ground] {
            layer.setOpacity(0.0);
            parent.addSublayer(layer);
        }
        let title = Text::new(
            &ground,
            LOOK.size("display-title"),
            LOOK.size("display-title-line"),
            true,
        );
        let size = Text::new(
            &ground,
            LOOK.size("display-text"),
            LOOK.size("display-text-line"),
            false,
        );
        Self {
            edge,
            ground,
            title,
            size,
            extent: Cell::default(),
            seen: Cell::default(),
        }
    }

    fn paint(&self, light: bool, accent: &CGColor) {
        self.edge.setBorderColor(Some(accent));
        self.ground.setBackgroundColor(Some(&color("solid", light)));
        self.ground
            .setBorderColor(Some(&color("window-border", light)));
        self.ground
            .setShadowOpacity(LOOK.shadows.window.strength[usize::from(light)] as f32);
        self.title.paint(&color("text", light));
        self.size.paint(&color("secondary", light));
    }

    fn place(&self, number: usize, screen: &Screen) {
        let Area { width, height, .. } = screen.place;
        let title = self.title.write(&TEXTS.select.display);
        let line = TEXTS
            .select
            .display_size
            .replace("{number}", &number.to_string());
        let line = line
            .replace("{width}", &format!("{width:.0}"))
            .replace("{height}", &format!("{height:.0}"));
        let size = self.size.write(&line);
        let (side, end, gap) = (
            LOOK.size("display-side"),
            LOOK.size("space-5"),
            LOOK.size("space-2"),
        );
        let (first, second) = (
            LOOK.size("display-title-line"),
            LOOK.size("display-text-line"),
        );
        let border = LOOK.size("border");
        let wide = title.max(size) + 2.0 * (side + border);
        let high = first + gap + second + 2.0 * (end + border);
        self.edge
            .setFrame(plain(Area::new(0.0, 0.0, width, height)));
        let middle = |all: f64, own: f64| ((all - own) / 2.0 * screen.scale).round() / screen.scale;
        self.extent.set((wide, high));
        self.stand(Area::new(0.0, 0.0, width, height), screen.scale);
        self.title
            .place(middle(wide, title), border + end, screen.scale);
        self.size
            .place(middle(wide, size), border + end + first + gap, screen.scale);
    }

    /// The words stand in the middle of the free place, so that the program never covers them.
    fn stand(&self, free: Area, scale: f64) {
        let (wide, high) = self.extent.get();
        let middle =
            |from: f64, all: f64, own: f64| ((from + (all - own) / 2.0) * scale).round() / scale;
        self.ground.setFrame(plain(Area::new(
            middle(free.x, free.width, wide),
            middle(free.y, free.height, high),
            wide,
            high,
        )));
    }

    fn show(&self, seen: bool) {
        if self.seen.replace(seen) != seen {
            fade(&self.edge, seen, times().small);
            fade(&self.ground, seen, times().small);
        }
    }
}

/// The glass with Cancel and Upload below an area that still waits.
struct Bar {
    skin: Skin,
    ground: Retained<Sheet>,
    parts: Retained<Sheet>,
    under: [Retained<CALayer>; 2],
    cancel: Text,
    upload: Text,
    arrow: Retained<CAShapeLayer>,
    places: Cell<[Area; 2]>,
    over: Cell<Option<usize>>,
}

const UPLOAD: [&[Point]; 3] = [
    &[(12.0, 15.0), (12.0, 4.0)],
    &[(7.5, 8.5), (12.0, 4.0), (16.5, 8.5)],
    &[(4.0, 14.0), (4.0, 18.0)],
];

fn upload_arrow() -> CFRetained<CGMutablePath> {
    let path = CGMutablePath::new();
    unsafe {
        for line in UPLOAD {
            for (index, (x, y)) in line.iter().enumerate() {
                if index == 0 {
                    CGMutablePath::move_to_point(Some(&path), std::ptr::null(), *x, *y);
                } else {
                    CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), *x, *y);
                }
            }
        }
        // The tray: down, around both lower corners, and up again.
        let null = std::ptr::null();
        CGMutablePath::add_arc_to_point(Some(&path), null, 4.0, 20.0, 6.0, 20.0, 2.0);
        CGMutablePath::add_line_to_point(Some(&path), null, 18.0, 20.0);
        CGMutablePath::add_arc_to_point(Some(&path), null, 20.0, 20.0, 20.0, 18.0, 2.0);
        CGMutablePath::add_line_to_point(Some(&path), null, 20.0, 14.0);
    }
    path
}

impl Bar {
    fn new(parent: &Sheet, main: MainThreadMarker) -> Self {
        let skin = Skin::new(
            LOOK.size("select-bar-corner"),
            &LOOK.shadows.window,
            true,
            main,
        );
        let (ground, parts) = (Sheet::new(main), Sheet::new(main));
        ground.own_layer().addSublayer(&skin.shadow);
        ground.addSubview(&skin.clip);
        ground.addSubview(&parts);
        ground.setHidden(true);
        parent.addSubview(&ground);
        let own = parts.own_layer();
        let under = [CALayer::new(), CALayer::new()];
        for layer in &under {
            layer.setCornerRadius(LOOK.size("compact-corner"));
            own.addSublayer(layer);
        }
        let (text, line) = (LOOK.size("text"), LOOK.size("compact"));
        let (cancel, upload) = (
            Text::new(&own, text, line, false),
            Text::new(&own, text, line, true),
        );
        let arrow = shape(&own);
        let scale = LOOK.size("icon-small") / 24.0;
        arrow.setPath(Some(&upload_arrow()));
        arrow.setAffineTransform(CGAffineTransform {
            a: scale,
            b: 0.0,
            c: 0.0,
            d: scale,
            tx: 0.0,
            ty: 0.0,
        });
        arrow.setLineWidth(LOOK.size("icon-line"));
        arrow.setLineCap(unsafe { kCALineCapRound });
        arrow.setLineJoin(unsafe { objc2_quartz_core::kCALineJoinRound });
        Self {
            skin,
            ground,
            parts,
            under,
            cancel,
            upload,
            arrow,
            places: Cell::new([Area::new(0.0, 0.0, 0.0, 0.0); 2]),
            over: Cell::default(),
        }
    }

    fn paint(&self, light: bool, solid: bool, accent: [f64; 4]) {
        self.skin.paint(light, solid, None);
        let over = self.over.get();
        let hover = (over == Some(0)).then(|| color("hover", light));
        self.under[0].setBackgroundColor(hover.as_deref());
        // The accent under the pointer is a little darker, as on every main button.
        let share = if over == Some(1) { 0.86 } else { 1.0 };
        let [red, green, blue, _] = accent.map(|part| part * share);
        self.under[1].setBackgroundColor(Some(&CGColor::new_srgb(red, green, blue, 1.0)));
        self.cancel.paint(&color(
            if over == Some(0) { "text" } else { "secondary" },
            light,
        ));
        self.upload.paint(&color("on-accent", light));
        self.arrow.setStrokeColor(Some(&color("on-accent", light)));
    }

    /// Stands below the area at its right end, and above it if there is no room.
    fn place(&self, area: Area, screen: &Screen) {
        let (gap, edge, border) = (
            LOOK.size("space-1"),
            LOOK.size("space-1"),
            LOOK.size("border"),
        );
        let (side, height, icon) = (
            LOOK.size("space-2"),
            LOOK.size("compact"),
            LOOK.size("icon-small"),
        );
        let (left, between) = (
            LOOK.size("select-bar-icon-edge"),
            LOOK.size("space-1") * 1.5,
        );
        let first = self.cancel.write(&TEXTS.cancel) + 2.0 * side;
        let second = left
            + icon
            + between
            + self.upload.write(&TEXTS.select.upload)
            + LOOK.size("compact-edge");
        let (width, high) = (
            first + gap + second + 2.0 * (edge + border),
            height + 2.0 * (edge + border),
        );
        let away = LOOK.size("select-bar-gap");
        let below = area.bottom() + away;
        let above = area.y - away - high;
        let y = if below + high + side <= screen.place.bottom() {
            below
        } else if above >= screen.place.y + screen.bar + side {
            above
        } else {
            area.bottom() - away - high
        };
        let x = (area.right() - width).max(screen.place.x + side);
        let whole = Area::new(x - screen.place.x, y - screen.place.y, width, high);
        self.ground.setFrame(plain(whole));
        let own = Area::new(0.0, 0.0, width, high);
        self.parts.setFrame(plain(own));
        self.skin.place(own, own, None);
        let start = edge + border;
        let buttons = [
            Area::new(start, start, first, height),
            Area::new(start + first + gap, start, second, height),
        ];
        for (layer, place) in self.under.iter().zip(buttons) {
            layer.setFrame(plain(place));
        }
        self.cancel.center(buttons[0].x + side, start, screen.scale);
        self.upload
            .center(buttons[1].x + left + icon + between, start, screen.scale);
        let down = start + (height - icon) / 2.0;
        self.arrow
            .setFrame(plain(Area::new(buttons[1].x + left, down, icon, icon)));
        self.places.set(
            buttons.map(|place| Area::new(place.x + x, place.y + y, place.width, place.height)),
        );
    }

    fn at(&self, (x, y): Point) -> Option<usize> {
        let holds =
            |area: &Area| x >= area.x && x < area.right() && y >= area.y && y < area.bottom();
        (!self.ground.isHidden())
            .then(|| self.places.get().iter().position(holds))
            .flatten()
    }
}

/// Everything on one display.
struct Sight {
    screen: Screen,
    ground: Retained<NSPanel>,
    front: Retained<NSPanel>,
    drawing: Retained<CALayer>,
    dim: Retained<CAShapeLayer>,
    line: Retained<CAShapeLayer>,
    handles: Vec<Retained<CALayer>>,
    sign: Sign,
    card: Card,
    bar: Bar,
}

impl Sight {
    fn new(number: usize, screen: Screen, main: MainThreadMarker) -> Self {
        let below = Area::new(
            screen.place.x,
            screen.place.y + screen.bar,
            screen.place.width,
            screen.place.height - screen.bar,
        );
        let (ground, front) = (window(below, main), window(screen.place, main));
        // Without this wish, the system lets clicks through everything that cannot be seen.
        ground.setIgnoresMouseEvents(false);
        ground.setAcceptsMouseMovedEvents(true);
        ground.setContentView(Some(&Ground::new(main)));
        front.setIgnoresMouseEvents(true);
        let sheet = Sheet::new(main);
        front.setContentView(Some(&sheet));
        let own = sheet.own_layer();
        let drawing = CALayer::new();
        drawing.setOpacity(0.0);
        own.addSublayer(&drawing);
        let (dim, line) = (shape(&drawing), shape(&drawing));
        dim.setFillRule(unsafe { kCAFillRuleEvenOdd });
        let handles = (0..8)
            .map(|_| {
                let handle = CALayer::new();
                handle.setCornerRadius(LOOK.size("select-handle-corner"));
                handle.setBorderWidth(LOOK.size("select-line"));
                handle.setHidden(true);
                drawing.addSublayer(&handle);
                handle
            })
            .collect();
        let (card, sign) = (Card::new(&own), Sign::new(&own));
        let bar = Bar::new(&sheet, main);
        card.place(number + 1, &screen);
        Self {
            screen,
            ground,
            front,
            drawing,
            dim,
            line,
            handles,
            sign,
            card,
            bar,
        }
    }

    fn holds(&self, (x, y): Point) -> bool {
        let place = self.screen.place;
        x >= place.x && x < place.right() && y >= place.y && y < place.bottom()
    }

    fn paint(&self, look: &Look) {
        let accent = CGColor::new_srgb(look.accent[0], look.accent[1], look.accent[2], 1.0);
        self.dim.setFillColor(Some(&color("dim", look.light)));
        self.line.setStrokeColor(Some(&accent));
        for handle in &self.handles {
            handle.setBackgroundColor(Some(&color("knob", look.light)));
            handle.setBorderColor(Some(&accent));
        }
        self.sign.paint(look.light);
        self.card.paint(look.light, &accent);
        self.bar.paint(look.light, look.solid, look.accent);
    }

    /// Dims everything outside of the area, and draws its line. The menu bar stays as it is.
    fn draw(&self, choice: &Choice, waits: bool) {
        let place = self.screen.place;
        let own = |(x, y): Point| (x - place.x, y - place.y);
        let hole = if choice.mode == Mode::Freeform {
            lines(
                &choice
                    .line
                    .iter()
                    .map(|point| own(*point))
                    .collect::<Vec<_>>(),
                true,
            )
        } else {
            let (x, y) = own((choice.area.x, choice.area.y));
            around(Area {
                x,
                y,
                ..choice.area
            })
        };
        let all = CGMutablePath::new();
        let whole = Area::new(
            0.0,
            self.screen.bar,
            place.width,
            place.height - self.screen.bar,
        );
        unsafe {
            CGMutablePath::add_rect(Some(&all), std::ptr::null(), plain(whole));
            CGMutablePath::add_path(Some(&all), std::ptr::null(), Some(&hole));
        }
        self.dim.setPath(Some(&all));
        if choice.mode == Mode::Freeform {
            let line = lines(
                &choice
                    .line
                    .iter()
                    .map(|point| own(*point))
                    .collect::<Vec<_>>(),
                waits,
            );
            self.line.setPath(Some(&line));
            self.line.setLineWidth(LOOK.size("select-free"));
            self.line.setLineCap(unsafe { kCALineCapRound });
            let dash = [LOOK.size("select-free-dash"), LOOK.size("select-free-gap")];
            let dash = NSArray::from_retained_slice(&dash.map(NSNumber::new_f64));
            self.line.setLineDashPattern(Some(&dash));
        } else {
            let thick = LOOK.size("select-line");
            let (x, y) = own((choice.area.x, choice.area.y));
            let inside = Area::new(
                x + thick / 2.0,
                y + thick / 2.0,
                (choice.area.width - thick).max(0.0),
                (choice.area.height - thick).max(0.0),
            );
            let path = if waits {
                around(inside)
            } else {
                dashed(inside, thick, self.screen.scale)
            };
            self.line.setPath(Some(&path));
            self.line.setLineWidth(thick);
            self.line.setLineCap(unsafe { kCALineCapButt });
            self.line.setLineDashPattern(None);
        }
        let side = LOOK.size("select-handle");
        for (handle, ((x, y), _)) in self.handles.iter().zip(select::handles(choice.area)) {
            handle.setHidden(!waits);
            let (x, y) = own((x, y));
            handle.setFrame(plain(Area::new(x - side / 2.0, y - side / 2.0, side, side)));
        }
        self.bar.ground.setHidden(!waits);
        if waits {
            self.bar.place(choice.area, &self.screen);
        }
    }

    fn show(&self, seen: bool) {
        fade(&self.drawing, seen, times().small);
        if !seen {
            self.bar.ground.setHidden(true);
        }
    }
}

/// The four sides of a box in dashes. The area lies in the middle of its line.
fn dashed(area: Area, thick: f64, scale: f64) -> CFRetained<CGMutablePath> {
    let path = CGMutablePath::new();
    let half = thick / 2.0;
    let dash = LOOK.size("select-dash");
    let line = |from: Point, to: Point| unsafe {
        CGMutablePath::move_to_point(Some(&path), std::ptr::null(), from.0, from.1);
        CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), to.0, to.1);
    };
    for (begin, end) in select::dashes(area.width + thick, thick, dash, scale) {
        let (begin, end) = (area.x - half + begin, area.x - half + end);
        line((begin, area.y), (end, area.y));
        line((begin, area.bottom()), (end, area.bottom()));
    }
    for (begin, end) in select::dashes(area.height + thick, thick, dash, scale) {
        let (begin, end) = (area.y - half + begin, area.y - half + end);
        line((area.x, begin), (area.x, end));
        line((area.right(), begin), (area.right(), end));
    }
    path
}

fn around(area: Area) -> CFRetained<CGMutablePath> {
    let path = CGMutablePath::new();
    unsafe { CGMutablePath::add_rect(Some(&path), std::ptr::null(), plain(area)) };
    path
}

fn lines(points: &[Point], closes: bool) -> CFRetained<CGMutablePath> {
    let path = CGMutablePath::new();
    for (index, (x, y)) in points.iter().enumerate() {
        unsafe {
            if index == 0 {
                CGMutablePath::move_to_point(Some(&path), std::ptr::null(), *x, *y);
            } else {
                CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), *x, *y);
            }
        }
    }
    if closes && !points.is_empty() {
        CGMutablePath::close_subpath(Some(&path));
    }
    path
}

/// How the layer looks now.
#[derive(Clone, Copy)]
pub struct Look {
    pub light: bool,
    pub solid: bool,
    pub accent: [f64; 4],
    pub font: Font,
}

pub struct Layer {
    sights: RefCell<Vec<Sight>>,
    mode: Cell<Option<Mode>>,
    state: RefCell<State>,
    look: Cell<Look>,
    /// Whether an area goes into the chat at once.
    goes: Cell<bool>,
    cursor: Retained<NSCursor>,
    keys: RefCell<Option<Retained<AnyObject>>>,
    scrolls: Cell<u64>,
    tell: Box<dyn Fn(Event)>,
}

thread_local! {
    static LAYER: OnceCell<Layer> = const { OnceCell::new() };
}

pub fn build(tell: Box<dyn Fn(Event)>) {
    show_cursor_in_background();
    let layer = Layer {
        sights: RefCell::default(),
        mode: Cell::default(),
        state: RefCell::default(),
        look: Cell::new(Look {
            light: false,
            solid: false,
            accent: LOOK.parts("accent", false),
            font: Font::System,
        }),
        goes: Cell::new(true),
        cursor: cross(),
        keys: RefCell::default(),
        scrolls: Cell::default(),
        tell,
    };
    LAYER.with(|cell| cell.set(layer).ok());
}

pub fn with<T>(work: impl FnOnce(&Layer) -> T) -> Option<T> {
    LAYER.with(|cell| cell.get().map(work))
}

/// Changes many layers at once, without the movements that the system would add by itself.
fn at_once<T>(work: impl FnOnce() -> T) -> T {
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    let done = work();
    CATransaction::commit();
    done
}

impl Layer {
    /// Turns a mode on or off. The layer exists only while one is on.
    pub fn set_mode(&self, mode: Option<Mode>) {
        if self.mode.replace(mode) == mode {
            return;
        }
        *self.state.borrow_mut() = State::Rests;
        self.follow_keys();
        let Some(_) = mode else {
            return self.leave();
        };
        let Some(main) = MainThreadMarker::new() else {
            return;
        };
        capture::prepare();
        if self.sights.borrow().is_empty() {
            let look = self.look.get();
            let sights: Vec<Sight> = at_once(|| {
                let screens = capture::all_screens(main).into_iter().enumerate();
                screens
                    .map(|(number, screen)| {
                        let sight = Sight::new(number, screen, main);
                        sight.paint(&look);
                        sight
                    })
                    .collect()
            });
            for sight in &sights {
                sight.ground.orderFrontRegardless();
                sight.front.orderFrontRegardless();
            }
            *self.sights.borrow_mut() = sights;
        }
        self.follow(screens::pointer(main));
        self.show_cursor();
    }

    /// Whether the mouse at this place belongs to the layer, and not to the menu bar or the program.
    fn is_over(sight: &Sight, at: Point) -> bool {
        let on_program = panel::with(|panel| panel.is_at(at.0, at.1)).unwrap_or_default();
        !on_program && sight.holds(at) && at.1 >= sight.screen.place.y + sight.screen.bar
    }

    /// macOS would ask for the look of the pointer only when it moves, but a mode can begin while it
    /// rests.
    fn show_cursor(&self) {
        let Some(main) = MainThreadMarker::new() else {
            return;
        };
        let at = screens::pointer(main);
        let sights = self.sights.borrow();
        if self.crosses() && sights.iter().any(|sight| Self::is_over(sight, at)) {
            self.cursor.set();
        } else {
            NSCursor::arrowCursor().set();
        }
    }

    fn leave(&self) {
        let sights = std::mem::take(&mut *self.sights.borrow_mut());
        for sight in sights {
            sight.ground.orderOut(None);
            sight.front.orderOut(None);
        }
        NSCursor::arrowCursor().set();
    }

    /// The displays have changed. The layer is built again for the new ones.
    pub fn displays_changed(&self) {
        capture::forget();
        let mode = self.mode.replace(None);
        self.leave();
        self.set_mode(mode);
    }

    pub fn look(&self, look: Look) {
        self.look.set(look);
        text::choose(look.font);
        at_once(|| {
            self.sights
                .borrow()
                .iter()
                .for_each(|sight| sight.paint(&look))
        });
    }

    /// With Auto-upload off, an area can be changed before it goes into the chat.
    pub fn set_goes(&self, goes: bool) {
        self.goes.set(goes);
    }

    fn crosses(&self) -> bool {
        self.mode.get().is_some_and(|mode| mode != Mode::Screen)
            && !matches!(*self.state.borrow(), State::Waits { .. })
    }

    /// Shows beside the pointer what it does. Over the program, it shows nothing.
    pub fn follow(&self, at: Point) {
        let rests = matches!(*self.state.borrow(), State::Rests);
        let mode = self.mode.get();
        at_once(|| {
            for sight in self.sights.borrow().iter() {
                let here = rests && Self::is_over(sight, at);
                let hint = here
                    && mode != Some(Mode::Screen)
                    && sight.sign.place(&TEXTS.select.hint, at, &sight.screen);
                sight.sign.show(hint);
                let card = here && mode == Some(Mode::Screen);
                if card && !sight.card.seen.get() {
                    let screen = &sight.screen;
                    let covered = panel::with(panel::Panel::covers).flatten();
                    let free = place::free(screen.place, covered);
                    let own = Area::new(
                        free.x - screen.place.x,
                        free.y - screen.place.y,
                        free.width,
                        free.height,
                    );
                    sight.card.stand(own, screen.scale);
                }
                sight.card.show(card);
                let over = sight.bar.at(at);
                if sight.bar.over.replace(over) != over {
                    let look = self.look.get();
                    sight.bar.paint(look.light, look.solid, look.accent);
                }
            }
        });
    }

    fn sight_at(&self, at: Point) -> Option<usize> {
        self.sights
            .borrow()
            .iter()
            .position(|sight| sight.holds(at))
    }

    pub fn press(&self, at: Point) {
        let Some(index) = self.sight_at(at) else {
            return;
        };
        let Some(mode) = self.mode.get() else { return };
        (self.tell)(Event::Pressed);
        if let State::Waits { choice, held } = &mut *self.state.borrow_mut() {
            let button = self.sights.borrow()[index].bar.at(at);
            let hold = select::hold_at(choice.area, at, LOOK.size("select-handle-reach"));
            if button.is_none() {
                *held = hold.map(|hold| (hold, at, choice.clone()));
            }
            return;
        }
        capture::prepare();
        *self.state.borrow_mut() = State::Draws {
            sight: index,
            points: vec![at],
        };
        if mode == Mode::Screen {
            return;
        }
        self.follow_keys();
        let choice = self.drawn(index, &[at]);
        at_once(|| {
            for sight in self.sights.borrow().iter() {
                sight.sign.show(false);
            }
            let sight = &self.sights.borrow()[index];
            sight.draw(&choice, false);
            sight.sign.place(&size(choice.area), at, &sight.screen);
        });
        self.sights.borrow()[index].show(true);
        (self.tell)(Event::Draws);
    }

    fn drawn(&self, index: usize, points: &[Point]) -> Choice {
        let mode = self.mode.get().unwrap_or(Mode::Box);
        let screen = self.sights.borrow()[index].screen;
        let whole = screen.place;
        let within = Area::new(
            whole.x,
            whole.y + screen.bar,
            whole.width,
            whole.height - screen.bar,
        );
        let (first, last) = (points[0], points[points.len() - 1]);
        let area = match mode {
            Mode::Box => select::between(first, last, within),
            Mode::Freeform => select::around(points, within),
            Mode::Screen => whole,
        };
        let inside = |(x, y): &Point| {
            (
                x.clamp(within.x, within.right()),
                y.clamp(within.y, within.bottom()),
            )
        };
        let line = if mode == Mode::Freeform {
            points.iter().map(inside).collect()
        } else {
            Vec::new()
        };
        Choice {
            mode,
            screen,
            display: index + 1,
            area,
            line,
        }
    }

    pub fn drag(&self, at: Point) {
        let mut waits = None;
        let mut draws = None;
        match &mut *self.state.borrow_mut() {
            State::Draws { sight, points } => {
                points.push(at);
                draws = Some((*sight, points.clone()));
            }
            State::Waits {
                choice,
                held: Some((hold, from, before)),
            } => {
                let screen = before.screen;
                let within = Area::new(
                    screen.place.x,
                    screen.place.y + screen.bar,
                    screen.place.width,
                    screen.place.height - screen.bar,
                );
                let by = (at.0 - from.0, at.1 - from.1);
                let area = select::moved(before.area, *hold, by, within);
                *choice = Choice {
                    area,
                    line: select::stretched(&before.line, before.area, area),
                    ..before.clone()
                };
                waits = Some(choice.clone());
            }
            _ => {}
        }
        if let Some((index, points)) = draws {
            if self.mode.get() == Some(Mode::Screen) {
                return;
            }
            let choice = self.drawn(index, &points);
            at_once(|| {
                let sight = &self.sights.borrow()[index];
                sight.draw(&choice, false);
                let box_only = choice.mode == Mode::Box && select::has_room(choice.area);
                let fits = box_only && sight.sign.place(&size(choice.area), at, &sight.screen);
                sight.sign.show(fits);
            });
        }
        if let Some(choice) = waits {
            self.redraw(&choice);
        }
    }

    fn redraw(&self, choice: &Choice) {
        let sights = self.sights.borrow();
        if let Some(sight) = sights.iter().find(|sight| sight.screen == choice.screen) {
            at_once(|| sight.draw(choice, true));
        }
    }

    pub fn release(&self, at: Point) {
        let state = self.state.take();
        match state {
            State::Rests => {}
            State::Waits { choice, held } => {
                let index = self.sight_at(at);
                let button = index.and_then(|index| self.sights.borrow()[index].bar.at(at));
                *self.state.borrow_mut() = State::Waits {
                    choice: choice.clone(),
                    held: None,
                };
                match button {
                    Some(0) if held.is_none() => self.cancel(),
                    Some(1) if held.is_none() => self.upload(),
                    _ => {}
                }
            }
            State::Draws { sight, mut points } => {
                points.push(at);
                self.finish(sight, &points);
            }
        }
    }

    fn finish(&self, index: usize, points: &[Point]) {
        self.follow_keys();
        let choice = self.drawn(index, points);
        if choice.mode == Mode::Screen {
            // The press and the release have to be on the same display.
            if self.sight_at(points[points.len() - 1]) == Some(index) {
                self.sights.borrow()[index].card.show(false);
                (self.tell)(Event::Chosen(choice));
            }
            return;
        }
        let sight = |work: &dyn Fn(&Sight)| work(&self.sights.borrow()[index]);
        sight(&|sight| sight.sign.show(false));
        if select::is_click(points) || !select::has_room(choice.area) {
            sight(&|sight| sight.show(false));
            return (self.tell)(Event::Off);
        }
        if self.goes.get() {
            sight(&|sight| sight.show(false));
            return (self.tell)(Event::Chosen(choice));
        }
        self.redraw(&choice);
        *self.state.borrow_mut() = State::Waits { choice, held: None };
        self.follow_keys();
        NSCursor::arrowCursor().set();
        (self.tell)(Event::Waits);
    }

    /// Esc and Cancel give up the drawing or the area, and nothing else changes.
    pub fn cancel(&self) {
        let state = self.state.take();
        if matches!(state, State::Rests) {
            return;
        }
        self.follow_keys();
        for sight in self.sights.borrow().iter() {
            sight.show(false);
            sight.sign.show(false);
        }
        (self.tell)(Event::Back);
        if let Some(main) = MainThreadMarker::new() {
            self.follow(screens::pointer(main));
        }
    }

    pub fn upload(&self) {
        if let State::Waits { choice, .. } = self.state.take() {
            self.follow_keys();
            for sight in self.sights.borrow().iter() {
                sight.show(false);
            }
            (self.tell)(Event::Chosen(choice));
        }
    }

    pub fn is_busy(&self) -> bool {
        !matches!(*self.state.borrow(), State::Rests)
    }

    /// While something is drawn or waits, Esc belongs to the layer and not to the page.
    fn follow_keys(&self) {
        if let Some(old) = self.keys.borrow_mut().take() {
            unsafe { NSEvent::removeMonitor(&old) };
        }
        if !self.is_busy() {
            return;
        }
        let press = RcBlock::new(|event: NonNull<NSEvent>| {
            if unsafe { event.as_ref() }.keyCode() == ESCAPE {
                with(Self::cancel);
                return std::ptr::null_mut();
            }
            event.as_ptr()
        });
        let watcher = unsafe {
            NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &press)
        };
        *self.keys.borrow_mut() = watcher;
    }

    /// The system sends the wheel to the window under the pointer. So the layer steps aside, and comes
    /// back as soon as the wheel rests or the pointer moves. This needs no permission.
    fn let_scroll(&self) {
        if self.is_busy() {
            return;
        }
        let turn = self.scrolls.get() + 1;
        self.scrolls.set(turn);
        for sight in self.sights.borrow().iter() {
            sight.ground.setIgnoresMouseEvents(true);
        }
        let back = RcBlock::new(move |_: NonNull<NSTimer>| {
            with(|layer| {
                if layer.scrolls.get() == turn {
                    layer.catch_again();
                }
            });
        });
        unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(SCROLLS, false, &back) };
    }

    /// The wheel still turns over the page below.
    pub fn scrolled(&self) {
        let aside = self
            .sights
            .borrow()
            .first()
            .is_some_and(|sight| sight.ground.ignoresMouseEvents());
        if aside {
            self.let_scroll();
        }
    }

    pub fn catch_again(&self) {
        for sight in self.sights.borrow().iter() {
            sight.ground.setIgnoresMouseEvents(false);
        }
    }

    #[cfg(feature = "test-entrance")]
    pub fn shown(&self) -> serde_json::Value {
        let sights = self.sights.borrow();
        let all: Vec<_> = sights
            .iter()
            .map(|sight| {
                serde_json::json!({
                    "place": sight.screen.place, "scale": sight.screen.scale, "bar": sight.screen.bar, "sign": sight.sign.seen.get(), "hint": { "x": sight.sign.ground.frame().origin.x, "y": sight.sign.ground.frame().origin.y, "width": sight.sign.ground.frame().size.width, "height": sight.sign.ground.frame().size.height },
                    "card": sight.card.seen.get(), "words": { "x": sight.card.ground.frame().origin.x, "width": sight.card.ground.frame().size.width }, "drawing": sight.drawing.opacity() > 0.0,
                    "waits": !sight.bar.ground.isHidden(), "buttons": sight.bar.places.get(),
                    "takes": !sight.ground.ignoresMouseEvents(), "number": sight.ground.windowNumber(),
                })
            })
            .collect();
        let area = match &*self.state.borrow() {
            State::Waits { choice, .. } => Some(choice.area),
            _ => None,
        };
        serde_json::json!({
            "mode": self.mode.get(), "busy": self.is_busy(), "area": area, "displays": all,
            "cross": super::measure::is_cursor(&self.cursor),
            "refused": *capture::REFUSED.lock().unwrap_or_else(std::sync::PoisonError::into_inner),
        })
    }

    /// Sends an event of the mouse through the window that would get it.
    #[cfg(feature = "test-entrance")]
    pub fn play(&self, name: &str, at: Point) -> bool {
        use objc2_app_kit::{NSEventModifierFlags, NSEventType};
        let kind = match name {
            "down" => NSEventType::LeftMouseDown,
            "drag" => NSEventType::LeftMouseDragged,
            _ => NSEventType::LeftMouseUp,
        };
        let ground = {
            let sights = self.sights.borrow();
            let here = sights
                .iter()
                .find(|sight| sight.holds(at))
                .or(sights.first());
            let Some(sight) = here else { return false };
            sight.ground.clone()
        };
        if name == "move" {
            super::measure::move_cursor(at);
            panel::with(|panel| panel.pointer_at(at.0, at.1));
            self.follow(at);
        }
        let spot = screens::rect(Area::new(at.0, at.1, 0.0, 0.0), ground.mtm()).origin;
        let event = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            kind,
            ground.convertPointFromScreen(spot),
            NSEventModifierFlags::empty(),
            CACurrentMediaTime(),
            ground.windowNumber(),
            None,
            0,
            1,
            1.0,
        );
        event.is_some_and(|event| {
            match (name, ground.contentView()) {
                ("wheel", Some(view)) => view.scrollWheel(&event),
                ("move", Some(view)) => view.mouseMoved(&event),
                _ => ground.sendEvent(&event),
            }
            true
        })
    }

    #[cfg(feature = "test-entrance")]
    pub fn windows(&self) -> Vec<Retained<objc2_app_kit::NSWindow>> {
        let sights = self.sights.borrow();
        let both = sights
            .iter()
            .flat_map(|sight| [&sight.ground, &sight.front]);
        both.map(|window| Retained::into_super(window.clone()))
            .collect()
    }
}

fn size(area: Area) -> String {
    format!("{:.0} × {:.0}", area.width, area.height)
}
