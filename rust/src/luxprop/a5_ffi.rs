//! C ABI of the A5 small props, mirrored in `amnesia/src/game/RustLuxPropA5.h`.
#![allow(clippy::missing_safety_doc)]

use super::a5_small::{A5Door, OilHost, PhotoHost};
use crate::types::Vector3f;
use std::ffi::c_void;

const _: () = {
    use std::mem::size_of;
    assert!(size_of::<A5Door>() == 8);
};

#[repr(C)]
pub struct PhotoHostC {
    pub ctx: *mut c_void,
    pub bounds: unsafe extern "C" fn(*mut c_void, *mut Vector3f, *mut Vector3f),
    pub light_at: unsafe extern "C" fn(*mut c_void, *const Vector3f) -> f32,
    pub illumination: unsafe extern "C" fn(*mut c_void, *mut f32) -> bool,
}

impl PhotoHost for &PhotoHostC {
    fn bounds(&mut self) -> (Vector3f, Vector3f) {
        let (mut size, mut center) = (Vector3f::default(), Vector3f::default());
        // SAFETY: the C++ side keeps the table alive for the call.
        unsafe { (self.bounds)(self.ctx, &mut size, &mut center) };
        (size, center)
    }

    fn light_at(&mut self, pos: Vector3f) -> f32 {
        // SAFETY: as above.
        unsafe { (self.light_at)(self.ctx, &pos) }
    }

    fn illumination(&mut self) -> Option<f32> {
        let mut cur = 0.0;
        // SAFETY: as above.
        unsafe { (self.illumination)(self.ctx, &mut cur) }.then_some(cur)
    }
}

#[repr(C)]
pub struct OilHostC {
    pub ctx: *mut c_void,
    pub hard_mode: unsafe extern "C" fn(*mut c_void) -> bool,
    pub lamp_oil: unsafe extern "C" fn(*mut c_void) -> f32,
    pub total_oil: unsafe extern "C" fn(*mut c_void) -> f32,
}

impl OilHost for &OilHostC {
    fn hard_mode(&mut self) -> bool {
        // SAFETY: the C++ side keeps the table alive for the call.
        unsafe { (self.hard_mode)(self.ctx) }
    }

    fn lamp_oil(&mut self) -> f32 {
        // SAFETY: as above.
        unsafe { (self.lamp_oil)(self.ctx) }
    }

    fn total_oil(&mut self) -> f32 {
        // SAFETY: as above.
        unsafe { (self.total_oil)(self.ctx) }
    }
}
