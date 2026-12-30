use objc2::{MainThreadMarker, rc::Retained, runtime::AnyObject};
use objc2_app_kit::{
    NSVisualEffectBlendingMode, NSVisualEffectMaterial, NSVisualEffectState, NSVisualEffectView,
};
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGColor, CGMutablePath, CGPath};
use objc2_foundation::{NSNumber, NSString, NSValue, ns_string};
use objc2_quartz_core::{CALayer, CAShapeLayer, kCAFillRuleEvenOdd};

#[cfg(feature = "test-entrance")]
use super::motion::shown;
use super::{
    motion::{Clock, animate},
    screens::plain,
    sheet::Sheet,
};
use crate::{
    look::{LOOK, Shadow},
    place::Area,
};

const FAR: f64 = 4000.0;

/// One glass surface: the blur of the system, the color, the border and the shadow.
pub struct Skin {
    pub clip: Retained<Sheet>,
    pub shadow: Retained<CALayer>,
    blur: Retained<NSVisualEffectView>,
    tint: Retained<Sheet>,
    highlight: Option<(Retained<CAShapeLayer>, Retained<CAShapeLayer>)>,
    hole: Retained<CAShapeLayer>,
    corner: f64,
    look: &'static Shadow,
}

pub fn color(name: &str, light: bool) -> CFRetained<CGColor> {
    let [red, green, blue, alpha] = LOOK.parts(name, light);
    CGColor::new_srgb(red, green, blue, alpha)
}

fn rounded(place: Area, corner: f64) -> CFRetained<CGPath> {
    let corner = corner
        .min(place.width / 2.0)
        .min(place.height / 2.0)
        .max(0.0);
    unsafe { CGPath::with_rounded_rect(plain(place), corner, corner, std::ptr::null()) }
}

fn without(place: Area, corner: f64) -> CFRetained<CGMutablePath> {
    let path = CGMutablePath::new();
    let all = CGRect::new(CGPoint::new(-FAR, -FAR), CGSize::new(FAR * 3.0, FAR * 3.0));
    unsafe {
        CGMutablePath::add_rect(Some(&path), std::ptr::null(), all);
        CGMutablePath::add_path(Some(&path), std::ptr::null(), Some(&rounded(place, corner)));
    }
    path
}

fn object(path: &CGPath) -> &AnyObject {
    unsafe { &*std::ptr::from_ref(path).cast() }
}

impl Skin {
    pub fn new(corner: f64, look: &'static Shadow, edge: bool, main: MainThreadMarker) -> Self {
        let clip = Sheet::new(main);
        let blur = NSVisualEffectView::new(main);
        blur.setMaterial(NSVisualEffectMaterial::HUDWindow);
        blur.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
        blur.setState(NSVisualEffectState::Active);
        let tint = Sheet::new(main);
        let large = plain(Area::new(0.0, 0.0, 1000.0, 1000.0));
        blur.setFrame(large);
        tint.setFrame(large);
        clip.addSubview(&blur);
        clip.addSubview(&tint);
        let layer = clip.own_layer();
        layer.setCornerRadius(corner);
        layer.setMasksToBounds(true);
        layer.setBorderWidth(LOOK.size("border"));
        let highlight = edge.then(|| {
            let (line, mask) = (CAShapeLayer::new(), CAShapeLayer::new());
            line.setFillRule(unsafe { kCAFillRuleEvenOdd });
            unsafe { line.setMask(Some(&mask)) };
            tint.own_layer().addSublayer(&line);
            (line, mask)
        });
        let (shadow, hole) = (CALayer::new(), CAShapeLayer::new());
        hole.setFillRule(unsafe { kCAFillRuleEvenOdd });
        unsafe { shadow.setMask(Some(&hole)) };
        shadow.setShadowColor(Some(&CGColor::new_srgb(0.0, 0.0, 0.0, 1.0)));
        shadow.setShadowOffset(CGSize::new(0.0, look.down));
        shadow.setShadowRadius(look.blur / 2.0);
        Self {
            clip,
            shadow,
            blur,
            tint,
            highlight,
            hole,
            corner,
            look,
        }
    }

    /// With a clock, the new colors arrive as softly as those of the page.
    pub fn paint(&self, light: bool, solid: bool, clock: Option<Clock>) {
        self.blur.setHidden(solid);
        let change = |layer: &CALayer, key: &NSString, name: &str| {
            let to = color(name, light);
            let to: &AnyObject = unsafe { &*std::ptr::from_ref(&*to).cast() };
            animate(layer, key, to, clock);
            let _: () = unsafe { objc2::msg_send![layer, setValue: to, forKey: key] };
        };
        let ground = if solid { "solid" } else { "glass" };
        change(
            &self.tint.own_layer(),
            ns_string!("backgroundColor"),
            ground,
        );
        let border = ns_string!("borderColor");
        change(&self.clip.own_layer(), border, "window-border");
        if let Some((line, _)) = &self.highlight {
            change(line, ns_string!("fillColor"), "highlight");
        }
        let strength = self.look.strength[usize::from(light)] as f32;
        let key = ns_string!("shadowOpacity");
        animate(
            &self.shadow,
            key,
            &NSNumber::numberWithFloat(strength),
            clock,
        );
        self.shadow.setShadowOpacity(strength);
    }

    /// How far the color of the ground has come, from 0 to 1, as its red part.
    #[cfg(feature = "test-entrance")]
    pub fn ground(&self) -> f64 {
        let layer = self.tint.own_layer();
        let color = shown(&layer, ns_string!("backgroundColor"));
        color.map_or(0.0, |color| {
            let color: &CGColor = unsafe { &*std::ptr::from_ref(&*color).cast() };
            unsafe { *CGColor::components(Some(color)) }
        })
    }

    #[cfg(feature = "test-entrance")]
    pub fn is_solid(&self) -> bool {
        self.blur.isHidden()
    }

    /// `own` is the place inside its piece, and `outer` the place inside the shadow window.
    pub fn place(&self, own: Area, outer: Area, clock: Option<Clock>) {
        let layer = self.clip.own_layer();
        let position = unsafe { NSValue::valueWithPoint(plain(own).origin) };
        let whole = plain(Area {
            x: 0.0,
            y: 0.0,
            ..own
        });
        let bounds = unsafe { NSValue::valueWithRect(whole) };
        animate(&layer, ns_string!("position"), &position, clock);
        animate(&layer, ns_string!("bounds"), &bounds, clock);
        self.clip.setFrame(plain(own));
        let outline = rounded(outer, self.corner);
        self.path(&self.shadow, ns_string!("shadowPath"), &outline, clock);
        self.path(
            &self.hole,
            ns_string!("path"),
            &without(outer, self.corner),
            clock,
        );
        if let Some((line, mask)) = &self.highlight {
            let border = LOOK.size("border");
            let inside = Area::new(
                border,
                border,
                own.width - 2.0 * border,
                own.height - 2.0 * border,
            );
            let lower = Area {
                y: inside.y + border,
                ..inside
            };
            let corner = self.corner - border;
            self.path(mask, ns_string!("path"), &rounded(inside, corner), clock);
            self.path(line, ns_string!("path"), &without(lower, corner), clock);
        }
    }

    fn path(&self, layer: &CALayer, key: &NSString, path: &CGPath, clock: Option<Clock>) {
        animate(layer, key, object(path), clock);
        unsafe {
            let _: () = objc2::msg_send![layer, setValue: object(path), forKey: key];
        }
    }
}
