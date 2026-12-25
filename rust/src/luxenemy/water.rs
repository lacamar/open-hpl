use super::a4_state::{H, Io, OP_ANIM_PREV_TIME, OP_ANIM_TIME};
use super::host::Host;
use crate::physics::cxx_surface::impact_of;
use std::ffi::CString;

pub const OP_WATER: u32 = 149;
pub const OP_ANIM_EVENT_COUNT: u32 = 150;
pub const OP_ANIM_EVENT: u32 = 151;
pub const OP_WATER_SPLASH: u32 = 152;

pub const EVENT_STEP: i32 = 2;
pub const SPLASH_SOUND: i32 = 0;
pub const SPLASH_PS: i32 = 1;
const IMPACT_SPEED: f32 = 3.0;

pub fn splash_on_step(a4: &H, ga3: &mut dyn Host) {
    let mut water = Io::new();
    let in_water = a4.call(OP_WATER, &mut water) != 0;
    let [anim, surface, _] = water.p;
    if !in_water || surface.is_null() || anim.is_null() {
        return;
    }
    let (from, to) = (a4.pq(OP_ANIM_PREV_TIME, anim), a4.pq(OP_ANIM_TIME, anim));
    let stepped = (0..a4.qp(OP_ANIM_EVENT_COUNT, anim)).any(|i| {
        let mut io = Io::new();
        (io.p[0], io.i[0]) = (anim, i);
        a4.call(OP_ANIM_EVENT, &mut io) == EVENT_STEP && io.f[0] >= from && io.f[0] < to
    });
    let impact = unsafe { impact_of(surface.cast(), IMPACT_SPEED) };
    let (true, Some(impact)) = (stepped, impact) else {
        return;
    };
    let pos = ga3.body_pos();
    let [sound, ps] = &impact.strs;
    for (kind, name) in [(SPLASH_PS, ps), (SPLASH_SOUND, sound)] {
        if name.is_empty() {
            continue;
        }
        let name = CString::new(name.as_slice()).unwrap_or_default();
        let mut io = Io::new();
        (io.p[0], io.i[0]) = (name.as_ptr().cast_mut().cast(), kind);
        io.p[1] = c"Splash".as_ptr().cast_mut().cast();
        io.f[..3].copy_from_slice(&[pos.x, water.f[0] + 0.01, pos.z]);
        a4.call(OP_WATER_SPLASH, &mut io);
    }
}
