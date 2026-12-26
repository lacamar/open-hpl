use super::driver::Gui;
use super::natives::{core_at, host};
use crate::gui::g1_set::{Pub, ohpl_g1_set_clear_render_objects};
use crate::math::bv::{Bv, Frustum};
use crate::math::{clamp, dot3, geom::OUTSIDE, len3, sub3, tan, v3};
use crate::render::ffi as rf;
use crate::render::funcs::{CLEAR_COLOR, State, TEXTURE_UNITS};
use crate::scene::{cxx_camera::camera_frustum, h10::CamState};
use crate::somaui::{ffi_s8c::GUI_PROGRAMS, ffi_s8d as imgui, s8d::ImGui};
use std::ffi::c_void;

type P = *mut c_void;
type Screen = (P, *mut ImGui, *mut Target);

#[repr(C)]
#[derive(Default)]
pub struct Target {
    pub texture: usize,
    pub buffer: usize,
    pub size: [i32; 2],
    pub gui_calls: i32,
    pub gui_active: bool,
}

fn in_view(set: &Pub, frustum: &Frustum) -> bool {
    let edge = (len3(set.size_3d) + 0.1) * 2.0;
    let mut bv = Bv::new();
    bv.set_position(v3(set.mtx_3d[3], set.mtx_3d[7], set.mtx_3d[11]));
    bv.set_size(v3(edge, edge, edge));
    frustum.collide_bv(&mut bv) != OUTSIDE
}

fn cache_frozen(ent: P, cam: &CamState, cache_at: f32) -> bool {
    let (min, max) = unsafe { &mut *(host().screen_bounds)(ent) }.world_min_max();
    let (eye, ext) = (cam.position, sub3(max, min));
    let (x, y) = (clamp(eye.x, min.x, max.x), clamp(eye.y, min.y, max.y));
    let dist = sub3(eye, v3(x, y, clamp(eye.z, min.z, max.z)));
    let smallest = ext.x.min(ext.y).min(ext.z);
    let size = tan(cam.fov * 0.5) * (ext.x + ext.y + ext.z - smallest) * 0.5;
    cache_at > 0.0 && dot3(dist, dist) * cache_at * cache_at > size * size
}

fn screens_to_draw(ents: &[P], frustum: &Frustum, cam: &CamState) -> Vec<Screen> {
    let (h, mut screens) = (host(), Vec::new());
    for &ent in ents {
        let mut g = std::mem::MaybeUninit::<Gui>::uninit();
        unsafe { (h.gui)(ent, g.as_mut_ptr()) };
        let (c, g) = (core_at(ent), unsafe { g.assume_init() });
        if !g.has_sub_mesh || g.imgui.is_null() || !c.mbActive {
            continue;
        }
        let set = unsafe { &*(imgui::ohpl_s8d_set(g.imgui) as *const Pub) };
        if !in_view(set, frustum) {
            continue;
        }
        let size = set.virtual_size;
        let t = unsafe { &mut *(h.screen_target)(ent, size.x as i32, size.y as i32) };
        let may_freeze = t.gui_calls != -1 && !c.mbGuiCacheForced;
        let frozen = || may_freeze && cache_frozen(ent, cam, c.mfGuiCacheAtScreenSize);
        if t.gui_active == c.mbGuiActive && (t.gui_calls == c.mlGuiCalls || frozen()) {
            continue;
        }
        c.mbGuiCacheForced = false;
        (t.gui_calls, t.gui_active) = (c.mlGuiCalls, c.mbGuiActive);
        screens.push((ent, g.imgui, &raw mut *t));
    }
    screens
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn ohpl_se_draw_screens(
    ents: *const P,
    n: usize,
    cam: *const CamState,
    frustum: *const Frustum,
    functions: P,
    state: *mut State,
    backend: *const rf::Backend,
) {
    unsafe {
        if cam.is_null() || frustum != camera_frustum(cam.cast()).cast() {
            return;
        }
        let screens = screens_to_draw(crate::string_ffi::units(ents, n), &*frustum, &*cam);
        if screens.is_empty() {
            return;
        }
        let (h, programs) = (host(), *GUI_PROGRAMS);
        let previous = (h.frame_buffer)(functions);
        rf::ohpl_rf_set_program(state, backend, 0);
        rf::ohpl_rf_set_texture_range(state, backend, 0, 0, TEXTURE_UNITS as i32 - 1);
        rf::ohpl_rf_set_vertex_buffer(state, backend, 0);
        for &(ent, im, target) in &screens {
            let active = core_at(ent).mbGuiActive;
            let clear = imgui::ohpl_s8d_screen_clear(im, !active);
            (h.bind)(functions, (*target).buffer, false, clear);
            rf::ohpl_rf_clear_frame_buffer(state, backend, CLEAR_COLOR, false, <_>::default());
            if active {
                let set = imgui::ohpl_s8d_set(im) as *mut Pub;
                ((*set).is_3d, (*set).flip_y, (*set).programs) = (false, true, programs);
                ohpl_g1_set_clear_render_objects(set.cast());
                imgui::ohpl_s8d_draw_all(im);
                (h.render_set)(functions, set);
                ((*set).is_3d, (*set).flip_y, (*set).programs) = (true, false, [0; 2]);
                core_at(ent).mlGuiDraws += 1;
            }
        }
        (h.bind)(functions, previous, true, [0.0; 4].as_ptr());
        for (_, _, target) in screens {
            (h.mipmaps)((*target).texture as P);
        }
        rf::ohpl_rf_resend(state, backend);
        (h.reset_projection)(functions);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::g1_set::create;
    use crate::scene::cxx_camera::ohpl_h10_cam_init;
    use crate::somaent::{driver::tests::take, fake::FakeEnt};
    use crate::somaui::s8d_tests::detached_im;
    use std::ptr::{from_mut, null_mut};

    fn screen(z: f32) -> FakeEnt {
        let (im, n) = (detached_im(), null_mut::<c_void>());
        im.set = unsafe { create(n.cast(), n, b"", n.cast(), n, n, n, n) } as usize;
        unsafe { (*(im.set as *mut Pub)).mtx_3d[11] = z };
        (im.screen_clear[0], im.screen_offline_clear[0]) = (0.5, 0.25);
        let mut e = FakeEnt::new();
        (e.imgui, e.has_sub_mesh) = (from_mut(im) as usize, true);
        (e.target.buffer, e.target.gui_calls) = (8, -1);
        e.bounds.set_size(v3(2.0, 2.0, 0.0));
        e.bounds.set_position(v3(0.0, 0.0, z));
        e
    }

    fn frame(e: &mut FakeEnt, main_pass: bool) -> String {
        let (ent, n) = (e.ptr(), null_mut::<c_void>());
        let cam = vec![0usize; 256].leak().as_mut_ptr().cast();
        unsafe {
            ohpl_h10_cam_init(cam);
            let own = camera_frustum(cam.cast()).cast();
            let seen = if main_pass { own } else { null_mut() };
            ohpl_se_draw_screens(&ent, 1, cam, seen, n, n.cast(), n.cast());
        }
        take().join("; ")
    }

    #[test]
    fn a_screen_is_drawn_once_per_gui_call_and_cleared_when_its_gui_turns_off() {
        let mut e = screen(-5.0);
        let drawn = "bind 8 false 0.5; render (false, true); bind 77 true 0; fx; fx";
        let cleared = "bind 8 false 0.25; bind 77 true 0; fx; fx";
        assert_eq!(frame(&mut e, true), drawn);
        assert!(frame(&mut e, true).is_empty());
        e.core.mlGuiCalls = 1;
        assert_eq!(frame(&mut e, true), drawn);
        e.core.mbGuiActive = false;
        assert_eq!(frame(&mut e, true), cleared);
        assert!(frame(&mut e, true).is_empty());
        let set = unsafe { &*(imgui::ohpl_s8d_set(e.imgui as _) as *const Pub) };
        assert!(set.is_3d && !set.flip_y && e.core.mlGuiDraws == 2);
    }

    #[test]
    fn reflections_and_screens_behind_inactive_or_without_a_sub_mesh_draw_nothing() {
        assert!(frame(&mut screen(-5.0), false).is_empty());
        assert!(frame(&mut screen(5.0), true).is_empty());
        let mut e = screen(-5.0);
        e.core.mbActive = false;
        assert!(frame(&mut e, true).is_empty());
        (e.core.mbActive, e.has_sub_mesh) = (true, false);
        assert!(frame(&mut e, true).is_empty());
    }

    #[test]
    fn only_a_far_screen_keeps_its_cached_image_until_forced() {
        for (z, limit, keeps) in [(-5.0, 0.1, false), (-50.0, 0.1, true), (-50.0, -0.1, false)] {
            let mut e = screen(z);
            (e.core.mfGuiCacheAtScreenSize, e.target.gui_active) = (limit, true);
            assert!(!frame(&mut e, true).is_empty());
            e.core.mlGuiCalls = 1;
            assert_eq!(frame(&mut e, true).is_empty(), keeps);
            (e.core.mlGuiCalls, e.core.mbGuiCacheForced) = (2, true);
            assert!(!frame(&mut e, true).is_empty() && !e.core.mbGuiCacheForced);
        }
    }
}
