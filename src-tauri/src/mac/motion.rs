use objc2::{rc::Retained, runtime::AnyObject};
use objc2_app_kit::NSWorkspace;
use objc2_foundation::NSString;
use objc2_quartz_core::{
    CABasicAnimation, CALayer, CAMediaTiming, CAMediaTimingFunction, kCAFillModeBoth,
};

use crate::look::LOOK;

#[derive(Clone, Copy)]
pub struct Clock {
    pub begin: f64,
    pub time: u32,
}

impl Clock {
    pub fn lasting(self, time: u32) -> Self {
        Self { time, ..self }
    }
}

/// Whether the system asks for less motion. Then nothing moves, and parts only fade.
pub fn is_still() -> bool {
    #[cfg(feature = "test-entrance")]
    if let Some(still) = super::wishes::trial(1) {
        return still;
    }
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

pub fn curve() -> Retained<CAMediaTimingFunction> {
    let [a, b, c, d] = LOOK.curve;
    CAMediaTimingFunction::functionWithControlPoints(a, b, c, d)
}

/// The value that the user sees now. Only a movement makes it differ from the value that was set.
pub fn shown(layer: &CALayer, key: &NSString) -> Option<Retained<AnyObject>> {
    let moving =
        unsafe { layer.animationForKey(key) }.and_then(|_| unsafe { layer.presentationLayer() });
    match moving {
        Some(shown) => unsafe { objc2::msg_send![&*shown, valueForKeyPath: key] },
        None => unsafe { objc2::msg_send![layer, valueForKeyPath: key] },
    }
}

/// Moves one value from where it is now. Without a clock, the value stands there at once.
pub fn animate(layer: &CALayer, key: &NSString, to: &AnyObject, clock: Option<Clock>) {
    let Some(clock) = clock else {
        layer.removeAnimationForKey(key);
        return;
    };
    let from = shown(layer, key);
    run(layer, key, from.as_deref(), to, clock, false);
}

pub fn run(
    layer: &CALayer,
    key: &NSString,
    from: Option<&AnyObject>,
    to: &AnyObject,
    clock: Clock,
    stays: bool,
) {
    let change = CABasicAnimation::animationWithKeyPath(Some(key));
    unsafe {
        change.setFromValue(from);
        change.setToValue(Some(to));
    }
    change.setBeginTime(clock.begin);
    // Without a duration, the system would take one of its own.
    change.setDuration(f64::from(clock.time.max(1)) / 1000.0);
    change.setTimingFunction(Some(&curve()));
    change.setFillMode(unsafe { kCAFillModeBoth });
    change.setRemovedOnCompletion(!stays);
    layer.addAnimation_forKey(&change, Some(key));
}
