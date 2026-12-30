use super::driver::{Gui, Text};
use super::natives::{core_at, host};
use crate::gui::g1_set::{Pub, ohpl_g1_set_clear_render_objects};
use crate::material::h7::MatState;
use crate::math::bv::{Bv, Frustum};
use crate::math::{clamp, dot3, geom::OUTSIDE, len3, sub3, tan, v3};
use crate::render::ffi as rf;
use crate::render::funcs::{CLEAR_COLOR, State, TEXTURE_UNITS};
use crate::scene::{cxx_camera::camera_frustum, h10::CamState};
use crate::somaui::{ffi_s8c::GUI_PROGRAMS, ffi_s8d as imgui, s8d::ImGui};
use std::ffi::c_void;

type P = *mut c_void;
type Screen = (P, *mut ImGui, usize, usize);

mod tex {
    pub const USE_MIPMAPS: i32 = 0;
    pub const SRGB: i32 = 1;
    pub const ALLOCATE_RGBA_CLAMPED: i32 = 2;
    pub const FILTER: i32 = 3;
    pub const ANISOTROPY: i32 = 4;
}

const FILTER_TRILINEAR: i32 = 2;
const ANISOTROPY: i32 = 8;
const NEVER_DRAWN: i32 = -1;
const DIFFUSE: usize = 0;

#[derive(Default)]
pub struct Target {
    pub(super) texture: usize,
    pub(super) buffer: usize,
    pub(super) size: [i32; 2],
    pub(super) gui_calls: i32,
    pub(super) gui_active: bool,
}

impl Drop for Target {
    fn drop(&mut self) {
        if self.buffer != 0 {
            unsafe { (host().screen_destroy)(self.texture, self.buffer) };
        }
    }
}

impl Target {
    fn create(name: &[u8], size: [i32; 2], gui_active: bool) -> Target {
        let (h, [w, height]) = (host(), size);
        let texture = unsafe { (h.screen_texture)(Text::new(name)) };
        let set = |op, x, y| unsafe { (h.screen_texture_set)(texture, op, x, y) };
        set(tex::USE_MIPMAPS, 1, 0);
        set(tex::SRGB, 1, 0);
        set(tex::ALLOCATE_RGBA_CLAMPED, w, height);
        set(tex::FILTER, FILTER_TRILINEAR, 0);
        set(tex::ANISOTROPY, ANISOTROPY, 0);
        let buffer = unsafe { (h.screen_buffer)(Text::new(name), texture) };
        Target {
            texture,
            buffer,
            size,
            gui_calls: NEVER_DRAWN,
            gui_active,
        }
    }
}

fn set_screen_material(sub_mesh: P, texture: usize, name: &[u8]) {
    let h = host();
    unsafe {
        let mut mat = (h.material)(sub_mesh, true);
        if mat.is_null() || !(h.material_named)(mat, Text::new(name)) {
            let original = (h.material)(sub_mesh, false);
            if original.is_null() {
                return;
            }
            mat = (h.material_new)(Text::new(name), original);
            let from = &*(h.material_state)(original);
            let to = &mut *(h.material_state)(mat);
            to.auto_destroy_textures = false;
            to.set_depth_test(from.depth_test);
            to.set_blend(from.blend);
            to.set_alpha(from.alpha);
            to.textures = from.textures;
            let values = from.vars_object();
            to.load_vars(values);
            (h.free_vars)(values);
            to.enable_fade_color();
            (h.material_set)(sub_mesh, mat);
        }
        let state: &mut MatState = &mut *(h.material_state)(mat);
        state.textures[DIFFUSE] = texture as P;
        state.compile();
    }
}

fn target<'a>(ent: P, sub_mesh: P, size: [i32; 2]) -> &'a mut Target {
    let names = unsafe { &mut *(host().names)(ent) };
    if names.screen.buffer == 0 || names.screen.size != size {
        let active = names.screen.gui_active;
        let name = [b"SomaScreen_", names.name()].concat();
        names.screen = Target::default();
        names.screen = Target::create(&name, size, active);
        set_screen_material(sub_mesh, names.screen.texture, &name);
    }
    &mut names.screen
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
        if g.sub_mesh.is_null() || g.imgui.is_null() || !c.mbActive {
            continue;
        }
        let set = unsafe { &*(imgui::ohpl_s8d_set(g.imgui) as *const Pub) };
        if !in_view(set, frustum) {
            continue;
        }
        let size = set.virtual_size;
        let t = target(ent, g.sub_mesh, [size.x as i32, size.y as i32]);
        let may_freeze = t.gui_calls != NEVER_DRAWN && !c.mbGuiCacheForced;
        let frozen = || may_freeze && cache_frozen(ent, cam, c.mfGuiCacheAtScreenSize);
        if t.gui_active == c.mbGuiActive && (t.gui_calls == c.mlGuiCalls || frozen()) {
            continue;
        }
        c.mbGuiCacheForced = false;
        (t.gui_calls, t.gui_active) = (c.mlGuiCalls, c.mbGuiActive);
        screens.push((ent, g.imgui, t.buffer, t.texture));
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
        for &(ent, im, buffer, _) in &screens {
            let active = core_at(ent).mbGuiActive;
            let clear = imgui::ohpl_s8d_screen_clear(im, !active);
            (h.bind)(functions, buffer, false, clear);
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
        for (_, _, _, texture) in screens {
            (h.mipmaps)(texture as P);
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
    use crate::somaent::driver::tests::take;
    use crate::somaent::fake::{FakeEnt, SUB, name_own_material, new_material, use_materials};
    use crate::somaui::s8d_tests::detached_im;
    use std::ptr::{from_mut, null_mut};

    fn screen(z: f32) -> FakeEnt {
        let (im, n) = (detached_im(), null_mut::<c_void>());
        im.set = unsafe { create(n.cast(), n, b"", n.cast(), n, n, n, n) } as usize;
        unsafe { (*(im.set as *mut Pub)).mtx_3d[11] = z };
        (im.screen_clear[0], im.screen_offline_clear[0]) = (0.5, 0.25);
        let mut e = FakeEnt::new();
        (e.imgui, e.sub_mesh) = (from_mut(im) as usize, SUB);
        e.names.set_name(b"tv");
        e.materials = [new_material(), new_material()];
        e.bounds.set_size(v3(2.0, 2.0, 0.0));
        e.bounds.set_position(v3(0.0, 0.0, z));
        e
    }

    fn frame(e: &mut FakeEnt, main_pass: bool) -> String {
        use_materials(e);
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
        assert!(frame(&mut e, true).ends_with(drawn));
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
    fn a_target_is_rebuilt_for_a_new_size_and_destroyed_with_its_entity() {
        let mut e = screen(-5.0);
        let made = frame(&mut e, true);
        let built = "texture SomaScreen_tv; tex 0 1 0; tex 1 1 0; tex 2";
        assert!(
            made.starts_with(built) && made.contains("buffer SomaScreen_tv 5"),
            "{made}"
        );
        let [w, h] = e.names.screen.size;
        let sized = format!("tex 2 {w} {h}; tex 3 2 0; tex 4 8 0");
        assert!(made.contains(&sized), "{made}");
        e.core.mlGuiCalls = 1;
        assert!(!frame(&mut e, true).contains("texture"));
        e.names.screen.size = [1, 1];
        let rebuilt = frame(&mut e, true);
        assert!(rebuilt.starts_with("destroy 5 8; texture"), "{rebuilt}");
        assert_eq!(unsafe { (*e.materials[1]).textures[DIFFUSE] } as usize, 6);
        drop(e);
        assert_eq!(take(), ["destroy 6 8"]);
    }

    #[test]
    fn the_screen_gets_one_own_material_that_copies_the_original() {
        let mut e = screen(-5.0);
        let [original, own] = e.materials;
        unsafe {
            (*original).textures[3] = 9 as P;
            (*original).alpha = 1;
            (*original).depth_test = false;
            (*original).blend = 2;
        }
        let first = frame(&mut e, true);
        assert!(first.contains("new material SomaScreen_tv; free vars; set material"));
        let own = unsafe { &*own };
        assert_eq!(
            (own.textures[DIFFUSE] as usize, own.textures[3] as usize),
            (5, 9)
        );
        assert_eq!((own.alpha, own.auto_destroy_textures), (1, false));
        assert_eq!((own.blend, own.depth_test), (2, false));
        e.names.screen.size = [1, 1];
        assert!(!frame(&mut e, true).contains("new material"));
        name_own_material("lamp glass");
        e.names.screen.size = [1, 1];
        assert!(frame(&mut e, true).contains("new material"));
        let mut bare = screen(-5.0);
        bare.materials[0] = null_mut();
        name_own_material("lamp glass");
        assert!(!frame(&mut bare, true).contains("new material"));
    }

    #[test]
    fn reflections_and_screens_behind_inactive_or_without_a_sub_mesh_draw_nothing() {
        assert!(frame(&mut screen(-5.0), false).is_empty());
        assert!(frame(&mut screen(5.0), true).is_empty());
        let mut e = screen(-5.0);
        e.core.mbActive = false;
        assert!(frame(&mut e, true).is_empty());
        (e.core.mbActive, e.sub_mesh) = (true, 0);
        assert!(frame(&mut e, true).is_empty());
    }

    #[test]
    fn only_a_far_screen_keeps_its_cached_image_until_forced() {
        for (z, limit, keeps) in [(-5.0, 0.1, false), (-50.0, 0.1, true), (-50.0, -0.1, false)] {
            let mut e = screen(z);
            (e.core.mfGuiCacheAtScreenSize, e.names.screen.gui_active) = (limit, true);
            assert!(!frame(&mut e, true).is_empty());
            e.core.mlGuiCalls = 1;
            assert_eq!(frame(&mut e, true).is_empty(), keeps);
            (e.core.mlGuiCalls, e.core.mbGuiCacheForced) = (2, true);
            assert!(!frame(&mut e, true).is_empty() && !e.core.mbGuiCacheForced);
        }
    }
}
