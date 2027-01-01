use std::cell::Cell;

use objc2::{MainThreadMarker, rc::Retained};
use objc2_app_kit::{NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua};
use objc2_core_foundation::CFRetained;
use objc2_core_graphics::CGImage;
use objc2_foundation::{NSArray, NSNumber, NSValue, ns_string};
use objc2_quartz_core::{CACurrentMediaTime, CALayer, CATransaction, CATransform3D};

use super::{
    motion::{Clock, is_still, run, shown},
    screens::plain,
    sheet::Sheet,
    skin::Skin,
};
use crate::{
    look::LOOK,
    place::{Area, Layout, button_count, button_places, divider_place},
    settings::times,
};

/// One piece moves as a whole. Its glass, its picture and its shadow share one clock.
struct Piece {
    holder: Retained<Sheet>,
    shade: Retained<CALayer>,
    picture: Retained<CALayer>,
    skins: Vec<Skin>,
}

pub struct Picture {
    pub image: CFRetained<CGImage>,
    pub scale: f64,
    pub layout: Layout,
}

pub struct Stage {
    pub front: Retained<Sheet>,
    pub back: Retained<Sheet>,
    /// Every button, the line between them, and the window with the row above it.
    pieces: Vec<Piece>,
    tray: Piece,
    /// Whether the row above the window cannot be used yet.
    off: Cell<bool>,
}

pub fn shadow_reach() -> f64 {
    let look = &LOOK.shadows.window;
    look.down + look.blur
}

fn shift(place: Area, x: f64, y: f64) -> Area {
    Area::new(place.x + x, place.y + y, place.width, place.height)
}

impl Piece {
    fn new(stage: (&Sheet, &Sheet), skins: Vec<Skin>, main: MainThreadMarker) -> Self {
        let holder = Sheet::new(main);
        let shade = CALayer::new();
        shade.setAnchorPoint(objc2_core_foundation::CGPoint::new(0.0, 0.0));
        for skin in &skins {
            holder.addSubview(&skin.clip);
            shade.addSublayer(&skin.shadow);
        }
        let above = Sheet::new(main);
        holder.addSubview(&above);
        let picture = CALayer::new();
        above.own_layer().addSublayer(&picture);
        stage.0.addSubview(&holder);
        stage.1.own_layer().addSublayer(&shade);
        Self {
            holder,
            shade,
            picture,
            skins,
        }
    }

    fn hide(&self, hidden: bool) {
        self.holder.setHidden(hidden);
        self.shade.setHidden(hidden);
    }

    fn moves(&self, open: bool, from: CATransform3D, clock: Clock, first: bool) {
        let (seen, hidden) = (
            NSNumber::numberWithFloat(1.0),
            NSNumber::numberWithFloat(0.0),
        );
        let identity = unsafe { objc2_quartz_core::CATransform3DIdentity };
        let (rest, away) = (transform(identity), transform(from));
        for layer in [self.holder.own_layer(), self.shade.clone()] {
            for (key, near, far) in [
                (
                    ns_string!("opacity"),
                    &*seen as &objc2::runtime::AnyObject,
                    &*hidden as _,
                ),
                (ns_string!("transform"), &*rest as _, &*away as _),
            ] {
                let begin = if first { None } else { shown(&layer, key) };
                let (to, start) = if open { (near, far) } else { (far, near) };
                run(
                    &layer,
                    key,
                    Some(begin.as_deref().unwrap_or(start)),
                    to,
                    clock,
                    true,
                );
            }
        }
    }

    fn load_picture(&self, picture: Option<&Picture>, from: Area, own: Area) {
        let slice = picture.and_then(|picture| {
            let scale = picture.scale;
            let place = Area::new(
                from.x * scale,
                from.y * scale,
                from.width * scale,
                from.height * scale,
            );
            CGImage::with_image_in_rect(Some(&picture.image), plain(place))
        });
        self.picture.setFrame(plain(own));
        unsafe {
            self.picture.setContents(
                slice
                    .as_deref()
                    .map(|image| &*std::ptr::from_ref(image).cast()),
            );
        }
    }
}

fn transform(value: CATransform3D) -> Retained<NSValue> {
    unsafe { objc2::msg_send![objc2::class!(NSValue), valueWithCATransform3D: value] }
}

fn moved(x: f64, y: f64, scale: f64) -> CATransform3D {
    CATransform3D {
        m11: scale,
        m22: scale,
        m41: x,
        m42: y,
        ..unsafe { objc2_quartz_core::CATransform3DIdentity }
    }
}

impl Stage {
    pub fn new(main: MainThreadMarker) -> Self {
        let (front, back) = (Sheet::new(main), Sheet::new(main));
        let (button, window) = (&LOOK.shadows.button, &LOOK.shadows.window);
        let mut pieces: Vec<Piece> = (0..button_count())
            .map(|_| {
                let skin = Skin::new(LOOK.size("app") / 2.0, button, false, main);
                Piece::new((&front, &back), vec![skin], main)
            })
            .collect();
        pieces.push(Piece::new((&front, &back), Vec::new(), main));
        let body = vec![
            Skin::new(LOOK.size("extras-corner"), window, true, main),
            Skin::new(LOOK.size("corner"), window, true, main),
        ];
        pieces.push(Piece::new((&front, &back), body, main));
        let skin = Skin::new(LOOK.size("tray-corner"), window, true, main);
        let tray = Piece::new((&front, &back), vec![skin], main);
        tray.hide(true);
        Self {
            front,
            back,
            pieces,
            tray,
            off: Cell::default(),
        }
    }

    pub fn light(&self) -> bool {
        let names = unsafe { [NSAppearanceNameAqua, NSAppearanceNameDarkAqua] };
        self.front
            .effectiveAppearance()
            .bestMatchFromAppearancesWithNames(&NSArray::from_slice(&names))
            .is_none_or(|name| &*name != unsafe { NSAppearanceNameDarkAqua })
    }

    fn body(&self) -> &Piece {
        &self.pieces[button_count() + 1]
    }

    pub fn paint(&self, solid: bool, clock: Option<Clock>) {
        let light = self.light();
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        let pieces = self.pieces.iter().chain([&self.tray]);
        for skin in pieces.flat_map(|piece| &piece.skins) {
            skin.paint(light, solid, clock);
        }
        CATransaction::commit();
    }

    pub fn now(&self) -> f64 {
        self.front
            .own_layer()
            .convertTime_fromLayer(CACurrentMediaTime(), None)
    }

    fn spots(layout: &Layout) -> Vec<Area> {
        let app = LOOK.size("app");
        let row = layout.row;
        button_places()
            .map(|x| Area::new(row.x + x, row.y, app, app))
            .chain([shift(divider_place(), row.x, row.y)])
            .collect()
    }

    fn body_place(layout: &Layout) -> Area {
        let (canvas, margin) = (layout.canvas, LOOK.size("focus-ring"));
        let row = layout.row;
        if row.y < canvas.height / 2.0 {
            let top = row.bottom() + margin;
            Area::new(0.0, top, canvas.width, canvas.height - top)
        } else {
            Area::new(0.0, 0.0, canvas.width, row.y - margin)
        }
    }

    pub fn load_picture(&self, picture: Option<&Picture>, layout: &Layout) {
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        let margin = LOOK.size("focus-ring");
        let source = picture.map_or(layout, |picture| &picture.layout);
        let from = Self::spots(source)
            .into_iter()
            .chain([Self::body_place(source)]);
        for (index, (piece, from)) in self.pieces.iter().zip(from).enumerate() {
            if index < button_count() {
                let wide = Area::new(
                    from.x - margin,
                    from.y - margin,
                    from.width + 2.0 * margin,
                    from.height + 2.0 * margin,
                );
                piece.load_picture(picture, wide, shift(wide, -from.x, -from.y));
            } else if index == button_count() {
                piece.load_picture(picture, from, shift(from, -from.x, -from.y));
            } else {
                piece.load_picture(picture, from, from);
            }
        }
        CATransaction::commit();
    }

    pub fn picture_seen(&self, seen: bool) {
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        for piece in &self.pieces {
            piece.picture.setHidden(!seen);
        }
        CATransaction::commit();
    }

    /// Places every surface for a view. With a clock, the window changes as on AnimMaster.
    pub fn place(&self, layout: &Layout, view: &str, clock: Option<Clock>) {
        let far = shadow_reach();
        let parts = layout.views[view];
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        for (piece, spot) in self.pieces.iter().zip(Self::spots(layout)) {
            piece.holder.setFrame(plain(spot));
            piece.shade.setFrame(plain(shift(spot, far, far)));
            let own = shift(spot, -spot.x, -spot.y);
            for skin in &piece.skins {
                skin.place(own, own, None);
            }
        }
        let body = self.body();
        let all = Area::new(0.0, 0.0, layout.canvas.width, layout.canvas.height);
        body.holder.setFrame(plain(all));
        body.shade.setFrame(plain(shift(all, far, far)));
        let extras = layout.views.values().find_map(|parts| parts.extras);
        let skin = &body.skins[0];
        if let Some(extras) = extras {
            skin.place(extras, extras, None);
        }
        self.draw_extras(
            parts.extras.is_some(),
            clock.map(|clock| clock.lasting(times().medium)),
        );
        let clock = clock
            .filter(|_| !is_still())
            .map(|clock| clock.lasting(times().large));
        body.skins[1].place(parts.window, parts.window, clock);
        CATransaction::commit();
    }

    pub fn open(&self, layout: &Layout, view: &str, open: bool, first: bool, begin: f64) {
        let first_part = layout.views[view];
        let first_part = first_part.extras.unwrap_or(first_part.window);
        let origin = (
            first_part.x + (layout.row.width / 2.0).floor(),
            first_part.y,
        );
        let still = is_still();
        let (fan, up, scale) = if still {
            (0.0, 0.0, 1.0)
        } else {
            let closed = &LOOK.closed;
            (closed.fan, closed.up, closed.window_scale)
        };
        let (short, long) = (times().medium, times().large);
        let clock = |time| Clock {
            begin,
            time: if open { time } else { short },
        };
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        let ways = button_places().chain([divider_place().x]);
        for (piece, way) in self.pieces.iter().zip(ways) {
            let from = moved(-way * fan, 0.0, 1.0);
            piece.moves(open, from, clock(long), first);
        }
        let from = moved(
            origin.0 * (1.0 - scale),
            origin.1 * (1.0 - scale) - up,
            scale,
        );
        self.body().moves(open, from, clock(short), first);
        CATransaction::commit();
    }

    /// The row above the window, which only some views have. It is dimmed while nothing can be selected.
    pub fn draw_extras(&self, seen: bool, clock: Option<Clock>) {
        let skin = &self.body().skins[0];
        let (near, far) = (
            unsafe { objc2_quartz_core::CATransform3DIdentity },
            moved(
                0.0,
                if is_still() {
                    0.0
                } else {
                    -LOOK.closed.extras_up
                },
                1.0,
            ),
        );
        let full = if self.off.get() { LOOK.off } else { 1.0 };
        let opacity = NSNumber::numberWithFloat(if seen { full } else { 0.0 });
        let to = transform(if seen { near } else { far });
        for layer in [skin.clip.own_layer(), skin.shadow.clone()] {
            for (key, to) in [
                (
                    ns_string!("opacity"),
                    &*opacity as &objc2::runtime::AnyObject,
                ),
                (ns_string!("transform"), &*to as _),
            ] {
                let still = Clock {
                    begin: 0.0,
                    time: 0,
                };
                let from = clock.and_then(|_| shown(&layer, key));
                let clock = clock.unwrap_or(still);
                run(
                    &layer,
                    key,
                    Some(from.as_deref().unwrap_or(to)),
                    to,
                    clock,
                    true,
                );
            }
        }
    }

    /// How strong the row above the window is drawn now.
    #[cfg(feature = "test-entrance")]
    pub fn extras(&self) -> f64 {
        let layer = self.body().skins[0].clip.own_layer();
        let value = shown(&layer, ns_string!("opacity"));
        value
            .and_then(|value| value.downcast::<NSNumber>().ok())
            .map_or(0.0, |value| value.doubleValue())
    }

    pub fn switch_off(&self, off: bool) -> bool {
        self.off.replace(off) != off
    }

    pub fn hide_all(&self) {
        for piece in self.pieces.iter().chain([&self.tray]) {
            piece.hide(true);
        }
    }

    /// Shows only the right-click panel, or only the program.
    pub fn only_tray(&self, only: bool) {
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        for piece in &self.pieces {
            piece.hide(only);
        }
        self.tray.hide(!only);
        CATransaction::commit();
    }

    /// Moves the panel and everything on it, as on AnimMaster.
    pub fn open_tray(&self, sheet: &Sheet, place: Area, open: bool) {
        let far = shadow_reach();
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.tray.holder.setFrame(plain(place));
        self.tray.shade.setFrame(plain(shift(place, far, far)));
        let own = shift(place, -place.x, -place.y);
        self.tray.skins[0].place(own, own, None);
        let up = if open && !is_still() {
            -LOOK.closed.tray_up
        } else {
            0.0
        };
        let number = NSNumber::numberWithFloat;
        let identity = unsafe { objc2_quartz_core::CATransform3DIdentity };
        let ends = |near, far| if open { (far, near) } else { (near, far) };
        let (seen, hidden) = (number(1.0), number(0.0));
        let (rest, away) = (transform(identity), transform(moved(0.0, up, 1.0)));
        let clock = Clock {
            begin: self.now(),
            time: if open { times().medium } else { times().small },
        };
        for layer in [sheet.own_layer(), self.back.own_layer()] {
            for (key, (from, to)) in [
                (
                    ns_string!("opacity"),
                    ends(&*seen as &objc2::runtime::AnyObject, &*hidden as _),
                ),
                (ns_string!("transform"), ends(&*rest as _, &*away as _)),
            ] {
                run(&layer, key, Some(from), to, clock, !open);
            }
        }
        CATransaction::commit();
    }

    /// Gives the open panel another height, as long as its rows on the page need for theirs.
    pub fn grow_tray(&self, place: Area) {
        let far = shadow_reach();
        let clock = Clock {
            begin: self.now(),
            time: times().medium,
        };
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.tray.holder.setFrame(plain(place));
        self.tray.shade.setFrame(plain(shift(place, far, far)));
        let own = shift(place, -place.x, -place.y);
        self.tray.skins[0].place(own, own, Some(clock));
        CATransaction::commit();
    }

    /// Ends the movement of the panel, so that the program can be seen again.
    pub fn end_tray(&self, sheet: &Sheet) {
        for layer in [sheet.own_layer(), self.back.own_layer()] {
            layer.removeAllAnimations();
        }
    }

    /// Tells where every piece is shown now: way to the side, way down, scale, opacity.
    #[cfg(feature = "test-entrance")]
    pub fn shown(&self) -> serde_json::Value {
        let read = |layer: &CALayer| {
            let layer = unsafe { layer.presentationLayer() };
            layer.map(|layer| {
                let way = layer.transform();
                [way.m41, way.m42, way.m11, f64::from(layer.opacity())]
            })
        };
        let place = |layer: &CALayer| {
            let layer = unsafe { layer.presentationLayer() };
            layer.map(|layer| {
                let (at, size) = (layer.position(), layer.bounds().size);
                [at.x, at.y, size.width, size.height]
            })
        };
        let body = self.body();
        let (extras, window) = (&body.skins[0], &body.skins[1]);
        let skins = || {
            let pieces = self.pieces.iter().chain([&self.tray]);
            pieces.flat_map(|piece| &piece.skins)
        };
        serde_json::json!({
            "pieces": self
                .pieces
                .iter()
                .map(|piece| [read(&piece.holder.own_layer()), read(&piece.shade)])
                .collect::<Vec<_>>(),
            "extras": [read(&extras.clip.own_layer()), read(&extras.shadow)],
            "window": place(&window.clip.own_layer()),
            "solid": skins().all(Skin::is_solid),
            "glass": !skins().any(Skin::is_solid),
        })
    }

    #[cfg(feature = "test-entrance")]
    pub fn tray_shown(&self, sheet: &Sheet) -> Option<[f64; 4]> {
        let whole = unsafe { sheet.own_layer().presentationLayer() }?;
        let skin = unsafe { self.tray.skins[0].clip.own_layer().presentationLayer() }?;
        let way = whole.transform().m42;
        // A movement that has not begun yet still shows its end.
        let moves = sheet
            .own_layer()
            .animationKeys()
            .map_or(0, |keys| keys.count());
        let high = skin.bounds().size.height;
        Some([f64::from(whole.opacity()), way, high, moves as f64])
    }

    #[cfg(feature = "test-entrance")]
    pub fn ground(&self) -> f64 {
        self.body().skins[1].ground()
    }

    /// Holds every movement at one moment, so that a test can compare it with the board.
    #[cfg(feature = "test-entrance")]
    pub fn hold(&self, moment: Option<f64>) {
        use objc2_quartz_core::CAMediaTiming;
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        for layer in [self.front.own_layer(), self.back.own_layer()] {
            layer.setSpeed(if moment.is_some() { 0.0 } else { 1.0 });
            layer.setTimeOffset(moment.unwrap_or(0.0));
        }
        CATransaction::commit();
    }
}
