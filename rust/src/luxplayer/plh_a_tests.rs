use super::helpers::CamDir;
use super::plh_a::{
    PlhHost, ohpl_plh_camdir_add, ohpl_plh_camdir_new, ohpl_plh_free, ohpl_plh_reset,
    ohpl_plh_state, ohpl_plh_update,
};
use std::ffi::c_void;

extern "C" fn sanity(ctx: *mut c_void, kind: u32, _: f32, _: f32) -> f32 {
    assert_eq!(kind, super::a2b_helpers::bq::SANITY);
    unsafe { *ctx.cast::<f32>() }
}

fn cam(p: *mut super::plh_a::Plh) -> CamDir {
    let mut n = 0;
    let s = unsafe { ohpl_plh_state(p, &mut n) };
    assert_eq!(n, size_of::<CamDir>());
    unsafe { *s.cast::<CamDir>() }
}

#[test]
fn camdir_shell_sways_at_low_sanity_and_resets() {
    let san = std::cell::Cell::new(100.0f32);
    let host = PlhHost {
        ctx: san.as_ptr().cast(),
        query: sanity,
    };
    let p = ohpl_plh_camdir_new(host, 50.0, 3);
    let k = cam(p);
    assert_eq!((k.start_max_sanity, k.max_positions), (50.0, 3));
    unsafe {
        ohpl_plh_update(p, 1.0);
        assert_eq!(cam(p).sway_active, 0);
        assert_eq!(ohpl_plh_camdir_add(p, true, 2.0), 2.0);
        san.set(10.0);
        ohpl_plh_update(p, 1.0);
        let k = cam(p);
        assert_eq!(k.sway_active, 1);
        assert!((k.sway_alpha - 0.1).abs() < 1e-6);
        ohpl_plh_camdir_add(p, true, 4.0);
        assert_eq!(cam(p).next_add.x, 4.0);
        ohpl_plh_update(p, 1.0);
        assert!((cam(p).sway_add.x - 2.0).abs() < 1e-6);
        let r = ohpl_plh_camdir_add(p, false, 1.0);
        assert!((r - 0.8).abs() < 1e-6);
        ohpl_plh_reset(p);
        let k = cam(p);
        assert_eq!((k.sway_active, k.sway_alpha), (0, 0.0));
        assert_eq!(ohpl_plh_camdir_add(p, true, 3.0), 3.0);
        ohpl_plh_free(p);
    }
}
