//! C ABI for the player and move states, mirrored in `amnesia/src/game/RustLuxPlayer.h`.

use super::states_base::Action;
use super::states_grab::{
    GrabEnterIn, GrabEnterOut, GrabPost, GrabPostOut, PushBegin, PushBeginOut, PushDrive,
    PushDriveOut, PushEnterIn, PushEnterOut, SlideIn, SlideOut,
};
use super::states_ladder::{
    self as sl, LadderAttachOut, LadderEnterIn, LadderEnterOut, LadderState,
};
use super::states_rotate::{JointGeom, RotateTorqueIn};
use super::states_vec::Pid3;

const _: () = {
    use std::mem::size_of;
    assert!(size_of::<Pid3>() == 368);
    assert!(size_of::<Action>() == 16);
    assert!(size_of::<GrabEnterIn>() == 156);
    assert!(size_of::<GrabEnterOut>() == 92);
    assert!(size_of::<GrabPost>() == 304);
    assert!(size_of::<GrabPostOut>() == 28);
    assert!(size_of::<PushEnterIn>() == 124);
    assert!(size_of::<PushEnterOut>() == 32);
    assert!(size_of::<PushBegin>() == 148);
    assert!(size_of::<PushBeginOut>() == 32);
    assert!(size_of::<PushDrive>() == 132);
    assert!(size_of::<PushDriveOut>() == 100);
    assert!(size_of::<SlideIn>() == 168);
    assert!(size_of::<SlideOut>() == 16);
    assert!(size_of::<RotateTorqueIn>() == 104);
    assert!(size_of::<JointGeom>() == 144);
    assert!(size_of::<LadderEnterIn>() == 40);
    assert!(size_of::<LadderEnterOut>() == 24);
    assert!(size_of::<LadderState>() == 56);
    assert!(size_of::<LadderAttachOut>() == 12);
};

macro_rules! ffi {
    ($(#[$m:meta])* fn $name:ident($($a:ident: $t:ty),* $(,)?) $(-> $r:ty)? $body:block) => {
        $(#[$m])*
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: $t),*) $(-> $r)? $body
    };
}

ffi!(
    /// # Safety
    /// `out` holds four floats.
    fn ohpl_ga2b_ladder_head_limits(yaw: f32, pitch: f32, out: *mut f32) {
        // SAFETY: caller contract.
        unsafe {
            for (k, v) in sl::ladder_head_limits(yaw, pitch).into_iter().enumerate() {
                *out.add(k) = v;
            }
        }
    }
);
