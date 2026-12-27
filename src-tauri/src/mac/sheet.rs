use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained};
use objc2_app_kit::NSView;
use objc2_quartz_core::CALayer;

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    pub struct Sheet;

    impl Sheet {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }
    }
);

impl Sheet {
    pub fn new(main: MainThreadMarker) -> Retained<Self> {
        let sheet: Retained<Self> = unsafe { msg_send![Self::alloc(main), init] };
        sheet.setWantsLayer(true);
        sheet
    }

    pub fn own_layer(&self) -> Retained<CALayer> {
        self.layer().expect("a sheet has a layer")
    }
}
