use super::effects::{self, LIQUID_MOVED, LIQUID_SNAP};
use super::ent_core::Core;
use super::interaction::{Hooks, PushConnection, PushHit, Shape};
use super::liquid::{Fog, GridVert, PushBody, PushImpact};
use super::logic::{self, STOP_CLEAR_CURRENT, STOP_FADE, STOP_OFF};
use super::names::Names;
use crate::material::h7::MatState;
use crate::somalux::roster::Roster;
use crate::somaui::s8d::ImGui;
use crate::types::{Color, Matrixf, Vector3f};
use std::ffi::c_void;

pub const CALLBACK_MOVE: i32 = 0;
pub const CALLBACK_ROTATE: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Text {
    pub p: *const u8,
    pub n: usize,
}

impl Text {
    pub fn new(s: &[u8]) -> Text {
        Text {
            p: s.as_ptr(),
            n: s.len(),
        }
    }
}

pub const ARG_FLOAT: i32 = 0;
pub const ARG_INT: i32 = 1;
pub const ARG_ADDRESS: i32 = 2;
pub const ARG_STRING: i32 = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arg {
    pub kind: i32,
    pub f: f32,
    pub i: i32,
    pub p: *mut c_void,
    pub s: Text,
}

impl Arg {
    fn of(kind: i32) -> Arg {
        Arg {
            kind,
            f: 0.0,
            i: 0,
            p: std::ptr::null_mut(),
            s: Text::new(b""),
        }
    }

    pub fn float(f: f32) -> Arg {
        Arg {
            f,
            ..Arg::of(ARG_FLOAT)
        }
    }

    pub fn int(i: i32) -> Arg {
        Arg {
            i,
            ..Arg::of(ARG_INT)
        }
    }

    pub fn address(p: *mut c_void) -> Arg {
        Arg {
            p,
            ..Arg::of(ARG_ADDRESS)
        }
    }

    pub fn string(s: &[u8]) -> Arg {
        Arg {
            s: Text::new(s),
            ..Arg::of(ARG_STRING)
        }
    }
}

#[repr(C)]
pub struct Gui {
    pub imgui: *mut ImGui,
    pub sub_mesh: *mut c_void,
    pub sub_mesh_rendered: bool,
}

const _: () = assert!(size_of::<Gui>() == 24);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Contact {
    pub normal_speed: f32,
    pub tangent_speed: f32,
    pub normal: Vector3f,
    pub position: Vector3f,
    pub force: Vector3f,
}

const _: () = assert!(size_of::<Contact>() == 44);

type CollideFn = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *const Contact, f64);

#[repr(C)]
pub struct Host {
    pub get_matrix: unsafe extern "C" fn(*mut c_void, *mut Matrixf),
    pub set_matrix_main: unsafe extern "C" fn(*mut c_void, *const Matrixf),
    pub run_callback: unsafe extern "C" fn(*mut c_void, i32),
    pub mesh: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub mesh_coverage: unsafe extern "C" fn(*mut c_void, f32),
    pub mesh_liquid: unsafe extern "C" fn(*mut c_void, f32),
    pub capture_effect_defaults: unsafe extern "C" fn(*mut c_void),
    pub apply_effects_alpha: unsafe extern "C" fn(*mut c_void),
    pub anim_count: unsafe extern "C" fn(*mut c_void) -> i32,
    pub anim_index: unsafe extern "C" fn(*mut c_void, *const u8, usize) -> i32,
    pub anim_active: unsafe extern "C" fn(*mut c_void, i32) -> bool,
    pub anim_fade_out: unsafe extern "C" fn(*mut c_void, i32, f32),
    pub anim_off: unsafe extern "C" fn(*mut c_void, i32),
    pub anim_reset: unsafe extern "C" fn(*mut c_void),
    pub for_matching: unsafe extern "C" fn(
        *const u8,
        usize,
        unsafe extern "C" fn(*mut c_void, *mut c_void),
        *mut c_void,
    ),
    pub call_entity: unsafe extern "C" fn(*mut c_void, Text, *const Arg, usize, *mut bool),
    pub call_map: unsafe extern "C" fn(usize, Text, *const Arg, usize),
    pub map_or_current: unsafe extern "C" fn(*mut c_void) -> usize,
    pub vars: unsafe extern "C" fn(*mut c_void, bool) -> *const u8,
    pub bodies: unsafe extern "C" fn(*mut c_void, *mut usize) -> *const usize,
    pub break_joints: unsafe extern "C" fn(*mut c_void),
    pub break_callback: unsafe extern "C" fn(*mut c_void) -> usize,
    pub create_entity:
        unsafe extern "C" fn(usize, Text, Text, *const Matrixf, *const Vector3f) -> *mut c_void,
    pub destroy_entity: unsafe extern "C" fn(usize, *mut c_void),
    pub play_sound: unsafe extern "C" fn(usize, Text, Text, *const Matrixf),
    pub play_particles: unsafe extern "C" fn(usize, Text, Text, *const Matrixf),
    pub own_map: unsafe extern "C" fn(*mut c_void) -> usize,
    pub arm_contacts: unsafe extern "C" fn(*mut c_void, f64) -> bool,
    pub set_hooks: unsafe extern "C" fn(CollideFn, *const Hooks),
    pub names: unsafe extern "C" fn(*mut c_void) -> *mut Names,
    pub update_gui_screen: unsafe extern "C" fn(*mut c_void),
    pub gui: unsafe extern "C" fn(*mut c_void, *mut Gui),
    pub roster: unsafe extern "C" fn(usize) -> *const Roster,
    pub entities_collide: unsafe extern "C" fn(*mut c_void, *mut c_void) -> bool,
    pub box_collides: unsafe extern "C" fn(*mut c_void, *const Vector3f, *const Vector3f) -> bool,
    pub screen_texture: unsafe extern "C" fn(Text) -> usize,
    pub screen_texture_set: unsafe extern "C" fn(usize, i32, i32, i32),
    pub screen_buffer: unsafe extern "C" fn(Text, usize) -> usize,
    pub screen_destroy: unsafe extern "C" fn(usize, usize),
    pub material: unsafe extern "C" fn(*mut c_void, bool) -> *mut c_void,
    pub material_named: unsafe extern "C" fn(*mut c_void, Text) -> bool,
    pub material_new: unsafe extern "C" fn(Text, *mut c_void) -> *mut c_void,
    pub material_state: unsafe extern "C" fn(*mut c_void) -> *mut MatState,
    pub material_set: unsafe extern "C" fn(*mut c_void, *mut c_void),
    pub free_vars: unsafe extern "C" fn(*mut c_void),
    pub(crate) screen_bounds: unsafe extern "C" fn(*mut c_void) -> *mut crate::math::bv::Bv,
    pub frame_buffer: unsafe extern "C" fn(*mut c_void) -> usize,
    pub bind: unsafe extern "C" fn(*mut c_void, usize, bool, *const f32),
    pub render_set: unsafe extern "C" fn(*mut c_void, *mut crate::gui::g1_set::Pub),
    pub mipmaps: unsafe extern "C" fn(*mut c_void),
    pub reset_projection: unsafe extern "C" fn(*mut c_void),
    pub(super) connections: unsafe extern "C" fn(*mut c_void, PushConnection, *mut c_void),
    pub create_area_body:
        unsafe extern "C" fn(*mut c_void, *mut c_void, *const Matrixf, *const Vector3f),
    pub object_alive: unsafe extern "C" fn(usize, Text, i32) -> bool,
    pub sound_creation_id: unsafe extern "C" fn(usize) -> i32,
    pub cast_entity: unsafe extern "C" fn(usize, Text) -> usize,
    pub cast_joint: unsafe extern "C" fn(usize, Text) -> usize,
    pub(super) shape: unsafe extern "C" fn(*mut c_void, *mut Shape),
    pub sub_shape: unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void,
    pub body_shape: unsafe extern "C" fn(usize) -> *mut c_void,
    pub body_bounds: unsafe extern "C" fn(usize, *mut Vector3f, *mut Vector3f),
    pub mesh_bounds: unsafe extern "C" fn(*mut c_void, *mut Vector3f, *mut Vector3f) -> bool,
    pub player_box: unsafe extern "C" fn(*mut Vector3f, *mut Vector3f) -> bool,
    pub(super) cast_ray:
        unsafe extern "C" fn(usize, *const Vector3f, *const Vector3f, PushHit, *mut c_void) -> bool,
    pub character_owner: unsafe extern "C" fn(usize) -> *mut c_void,
    pub mesh_new: unsafe extern "C" fn(Text) -> *mut c_void,
    pub mesh_add_grid: unsafe extern "C" fn(
        *mut c_void,
        Text,
        Text,
        f32,
        *const GridVert,
        usize,
        *const i32,
        usize,
    ),
    pub mesh_entity: unsafe extern "C" fn(*mut c_void, Text, *mut c_void) -> *mut c_void,
    pub fog_new: unsafe extern "C" fn(*mut c_void, Text, *const Fog) -> *mut c_void,
    pub place_liquid: unsafe extern "C" fn(
        *mut c_void,
        *mut c_void,
        *const Matrixf,
        *const Matrixf,
        *const Vector3f,
        bool,
        bool,
    ),
    pub(super) impact: unsafe extern "C" fn(usize, Text, f32, PushImpact, *mut c_void),
    pub player_motion: unsafe extern "C" fn(f32, *mut Vector3f) -> usize,
    pub(super) bodies_in_box: unsafe extern "C" fn(
        usize,
        *const Vector3f,
        *const Vector3f,
        PushBody,
        *mut c_void,
    ) -> bool,
    pub underwater: unsafe extern "C" fn(bool),
    pub player_camera: unsafe extern "C" fn(*mut Vector3f, *mut Vector3f) -> bool,
    pub player_dead: unsafe extern "C" fn() -> bool,
    pub camera_sees: unsafe extern "C" fn(*const Vector3f, *const Vector3f) -> bool,
    pub line_of_sight: unsafe extern "C" fn(*const Vector3f, *const Vector3f, *mut c_void) -> bool,
    pub agent_body: unsafe extern "C" fn(*mut c_void) -> usize,
}

pub(super) struct Ent<'a> {
    pub(super) c: &'a mut Core,
    pub(super) ctx: *mut c_void,
    pub(super) h: &'a Host,
}

impl Ent<'_> {
    pub(super) fn anim_index(&self, name: &[u8]) -> i32 {
        unsafe { (self.h.anim_index)(self.ctx, name.as_ptr(), name.len()) }
    }

    fn reset_anim(&mut self) {
        unsafe { (self.h.anim_reset)(self.ctx) };
        self.c.mlCurrentAnim = -1;
    }

    pub(super) fn stop_animation(&mut self, idx: i32, fade: f32) {
        unsafe {
            let n = (self.h.anim_count)(self.ctx);
            let active = (0..n).contains(&idx) && (self.h.anim_active)(self.ctx, idx);
            let plan = logic::stop_plan(idx, n, self.c.mlCurrentAnim, active, fade);
            if plan & STOP_CLEAR_CURRENT != 0 {
                self.reset_anim();
            }
            if plan & STOP_FADE != 0 {
                (self.h.anim_fade_out)(self.ctx, idx, fade);
            } else if plan & STOP_OFF != 0 {
                (self.h.anim_off)(self.ctx, idx);
            }
        }
    }

    pub(super) fn stop_animations(&mut self, fade: f32) {
        self.reset_anim();
        let n = unsafe { (self.h.anim_count)(self.ctx) };
        for i in 0..n {
            self.stop_animation(i, fade);
        }
    }

    fn matrix(&self) -> Matrixf {
        let mut m = Matrixf::default();
        unsafe { (self.h.get_matrix)(self.ctx, &mut m) };
        m
    }

    fn set_matrix_main(&self, m: &Matrixf) {
        unsafe { (self.h.set_matrix_main)(self.ctx, m) }
    }

    fn run_callback(&self, which: i32) {
        unsafe { (self.h.run_callback)(self.ctx, which) }
    }

    fn update_rotate(&mut self, dt: f32) {
        let m = self.matrix();
        let Some(out) = self.c.mRotate.step(dt, &m) else {
            return;
        };
        self.set_matrix_main(&out.matrix);
        if out.done {
            self.run_callback(CALLBACK_ROTATE);
        }
    }

    fn update_move(&mut self, dt: f32) {
        if self.c.mRotate.mode != 0 {
            self.update_rotate(dt);
        }
        if !self.c.mMove.moving {
            return;
        }
        let mut m = self.matrix();
        let pos = Vector3f {
            x: m.m[0][3],
            y: m.m[1][3],
            z: m.m[2][3],
        };
        let Some((to, done)) = self.c.mMove.step(dt, pos) else {
            return;
        };
        (m.m[0][3], m.m[1][3], m.m[2][3]) = (to.x, to.y, to.z);
        self.set_matrix_main(&m);
        if done {
            self.run_callback(CALLBACK_MOVE);
        }
    }

    fn show_liquid(&self, x: f32) {
        if !unsafe { (self.h.mesh)(self.ctx) }.is_null() {
            unsafe { (self.h.mesh_liquid)(self.ctx, x) }
        }
    }

    pub(super) fn set_liquid(&mut self, x: f32) {
        self.c.mfLiquidAmount = x;
        self.c.mfLiquidTarget = x;
        self.c.mfLiquidSpeed = 0.0;
        self.show_liquid(x);
    }

    pub(super) fn fade_liquid(&mut self, target: f32, time: f32) {
        let c = &mut *self.c;
        if effects::liquid_fade(
            target,
            time,
            c.mfLiquidAmount,
            &mut c.mfLiquidTarget,
            &mut c.mfLiquidSpeed,
        ) {
            self.set_liquid(target);
        }
    }

    pub(super) fn update_liquid(&mut self, dt: f32) {
        let c = &mut *self.c;
        let (target, speed) = (c.mfLiquidTarget, c.mfLiquidSpeed);
        match effects::liquid_update(dt, &mut c.mfLiquidAmount, target, speed) {
            LIQUID_SNAP => self.set_liquid(target),
            LIQUID_MOVED => self.show_liquid(self.c.mfLiquidAmount),
            _ => {}
        }
    }

    pub(super) fn fade_effect_color(&mut self, col: Color, time: f32) {
        let c = &mut *self.c;
        if effects::color_fade_begin(time, &mut c.mfEffectColorTime, &mut c.mfEffectColorT) {
            self.set_effect_base_color(col);
            return;
        }
        c.mEffectColorFrom = c.mEffectBaseColor;
        c.mEffectColorTo = col;
    }

    pub(super) fn update_effect_color(&mut self, dt: f32) {
        let has_mesh = !unsafe { (self.h.mesh)(self.ctx) }.is_null();
        let c = &mut *self.c;
        let flags = effects::update_fades(
            &mut c.mfMeshFadeAlpha,
            c.mfMeshFadeSpeed,
            has_mesh,
            &mut c.mfEffectsAlpha,
            &mut c.mfEffectsFadeSpeed,
            c.mfEffectsOffAlpha,
            dt,
        );
        if flags & effects::UPDATE_MESH != 0 {
            unsafe { (self.h.mesh_coverage)(self.ctx, self.c.mfMeshFadeAlpha) };
        }
        if flags & effects::UPDATE_EFFECTS != 0 {
            unsafe { (self.h.apply_effects_alpha)(self.ctx) };
        }
        let c = &mut *self.c;
        if let Some(col) = effects::color_fade_step(
            c.mEffectColorFrom,
            c.mEffectColorTo,
            &mut c.mfEffectColorTime,
            &mut c.mfEffectColorT,
            dt,
        ) {
            self.set_effect_base_color(col);
        }
    }

    pub(super) fn set_effect_base_color(&mut self, col: Color) {
        unsafe { (self.h.capture_effect_defaults)(self.ctx) };
        self.c.mEffectBaseColor = col;
        unsafe { (self.h.apply_effects_alpha)(self.ctx) };
    }
}

/// # Safety
/// `c` is the entity's core, `h` the host table, `ctx` the entity.
unsafe fn ent<'a>(c: *mut Core, ctx: *mut c_void, h: *const Host) -> Ent<'a> {
    // SAFETY: caller contract.
    unsafe {
        Ent {
            c: &mut *c,
            ctx,
            h: &*h,
        }
    }
}

/// # Safety
/// See `ent`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_update_move(
    c: *mut Core,
    ctx: *mut c_void,
    h: *const Host,
    dt: f32,
) {
    // SAFETY: caller contract.
    unsafe { ent(c, ctx, h) }.update_move(dt);
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::math::IDENTITY;
    use crate::somaent::fake::{
        agent_body, arm_contacts, bodies, bodies_in_box, body_bounds, body_shape, box_collides,
        break_callback, break_joints, call_entity, call_map, camera_sees, cast_object, cast_ray,
        character_owner, connections, create_area_body, create_entity, destroy_entity,
        entities_collide, fog_new, gui, impact, line_of_sight, map_or_current, mesh_add_grid,
        mesh_bounds, mesh_entity, mesh_new, names, object_alive, own_map, place_liquid,
        play_particles, play_sound, player_box, player_camera, player_dead, player_motion, roster,
        set_hooks, shape, sound_creation_id, sub_shape, underwater, update_gui_screen, vars,
    };
    use crate::somaent::fake::{
        bind, free_vars, material, material_named, material_new, material_set, material_state,
        render_set, screen_bounds, screen_buffer, screen_destroy, screen_texture,
        screen_texture_set,
    };
    use std::cell::RefCell;

    thread_local! {
        static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    pub fn log(s: String) {
        LOG.with(|l| l.borrow_mut().push(s));
    }

    unsafe extern "C" fn get_matrix(_: *mut c_void, m: *mut Matrixf) {
        unsafe { *m = IDENTITY };
    }
    unsafe extern "C" fn set_matrix_main(_: *mut c_void, m: *const Matrixf) {
        let m = unsafe { *m };
        log(format!("set {} {} {}", m.m[0][3], m.m[1][3], m.m[2][3]));
    }
    unsafe extern "C" fn run_callback(_: *mut c_void, w: i32) {
        log(format!("cb {w}"));
    }
    pub const MESH: *mut c_void = 16 as *mut c_void;

    unsafe extern "C" fn mesh(_: *mut c_void) -> *mut c_void {
        MESH
    }
    unsafe extern "C" fn mesh_f(_: *mut c_void, a: f32) {
        log(format!("mesh {a}"));
    }
    unsafe extern "C" fn nop(_: *mut c_void) {
        log("fx".into());
    }

    unsafe extern "C" fn anim_count(_: *mut c_void) -> i32 {
        3
    }
    unsafe extern "C" fn anim_index(_: *mut c_void, _: *const u8, n: usize) -> i32 {
        n as i32 - 1
    }
    unsafe extern "C" fn anim_active(_: *mut c_void, i: i32) -> bool {
        i != 2
    }
    unsafe extern "C" fn anim_fade_out(_: *mut c_void, i: i32, f: f32) {
        log(format!("fade {i} {f}"));
    }
    unsafe extern "C" fn anim_off(_: *mut c_void, i: i32) {
        log(format!("off {i}"));
    }
    unsafe extern "C" fn anim_reset(_: *mut c_void) {
        log("reset".into());
    }
    unsafe extern "C" fn for_matching(
        _: *const u8,
        _: usize,
        f: unsafe extern "C" fn(*mut c_void, *mut c_void),
        u: *mut c_void,
    ) {
        for ent in 1..3 {
            unsafe { f(ent as *mut c_void, u) };
        }
    }

    pub const HOST: Host = Host {
        get_matrix,
        set_matrix_main,
        run_callback,
        mesh,
        mesh_coverage: mesh_f,
        mesh_liquid: mesh_f,
        capture_effect_defaults: nop,
        apply_effects_alpha: nop,
        anim_count,
        anim_index,
        anim_active,
        anim_fade_out,
        anim_off,
        anim_reset,
        for_matching,
        call_entity,
        call_map,
        map_or_current,
        vars,
        bodies,
        break_joints,
        break_callback,
        create_entity,
        destroy_entity,
        play_sound,
        play_particles,
        own_map,
        arm_contacts,
        set_hooks,
        names,
        update_gui_screen,
        gui,
        roster,
        entities_collide,
        box_collides,
        screen_texture,
        screen_texture_set,
        screen_buffer,
        screen_destroy,
        material,
        material_named,
        material_new,
        material_state,
        material_set,
        free_vars,
        screen_bounds,
        frame_buffer: break_callback,
        bind,
        render_set,
        mipmaps: nop,
        reset_projection: nop,
        connections,
        create_area_body,
        object_alive,
        sound_creation_id,
        cast_entity: cast_object,
        cast_joint: cast_object,
        shape,
        sub_shape,
        body_shape,
        body_bounds,
        mesh_bounds,
        player_box,
        cast_ray,
        character_owner,
        mesh_new,
        mesh_add_grid,
        mesh_entity,
        fog_new,
        place_liquid,
        impact,
        player_motion,
        bodies_in_box,
        underwater,
        player_camera,
        player_dead,
        camera_sees,
        line_of_sight,
        agent_body,
    };

    pub fn take() -> Vec<String> {
        LOG.with(|l| std::mem::take(&mut *l.borrow_mut()))
    }

    #[test]
    fn move_reaches_goal_and_runs_the_callback_once() {
        let mut c = Core::default();
        let p = &raw mut c;
        c.mMove.start(
            Vector3f {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            1000.0,
            1000.0,
            0.0,
            true,
        );
        for _ in 0..8 {
            unsafe { ohpl_se_update_move(p, std::ptr::null_mut(), &HOST, 0.1) };
        }
        let l = take();
        assert_eq!(l.iter().filter(|s| s.starts_with("cb 0")).count(), 1);
        assert!(!c.mMove.moving);
    }

    #[test]
    fn liquid_fade_snaps_without_time_and_steps_with_it() {
        let mut c = Core::default();
        let mut e = unsafe { ent(&raw mut c, std::ptr::null_mut(), &HOST) };
        e.fade_liquid(0.5, 0.0);
        assert_eq!(e.c.mfLiquidAmount, 0.5);
        assert_eq!(take(), ["mesh 0.5"]);
        e.fade_liquid(1.0, 1.0);
        assert_eq!((e.c.mfLiquidTarget, e.c.mfLiquidSpeed), (1.0, 0.5));
        e.update_liquid(0.5);
        assert_eq!(e.c.mfLiquidAmount, 0.75);
        assert_eq!(take(), ["mesh 0.75"]);
        e.update_liquid(1.0);
        assert_eq!((e.c.mfLiquidAmount, e.c.mfLiquidSpeed), (1.0, 0.0));
        e.update_liquid(1.0);
        assert_eq!(take(), ["mesh 1"]);
    }

    #[test]
    fn effect_color_fade_ends_on_the_target() {
        let mut c = Core::default();
        let mut e = unsafe { ent(&raw mut c, std::ptr::null_mut(), &HOST) };
        let to = Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        };
        e.fade_effect_color(to, 1.0);
        e.update_effect_color(2.0);
        assert_eq!(e.c.mEffectBaseColor, to);
        assert!(take().iter().filter(|s| *s == "fx").count() >= 2);
    }

    #[test]
    fn stop_animation_clears_only_the_current_and_fades_active_states() {
        let mut c = Core {
            mlCurrentAnim: 1,
            ..Default::default()
        };
        let mut e = unsafe { ent(&raw mut c, std::ptr::null_mut(), &HOST) };
        e.stop_animation(0, 0.5);
        e.stop_animation(2, 0.0);
        e.stop_animation(3, 0.0);
        assert_eq!(e.c.mlCurrentAnim, 1);
        assert_eq!(take(), ["fade 0 0.5"]);
        e.stop_animation(1, 0.0);
        assert_eq!(e.c.mlCurrentAnim, -1);
        assert_eq!(take(), ["reset", "off 1"]);
    }

    #[test]
    fn stop_animations_resets_then_stops_every_state() {
        let mut c = Core {
            mlCurrentAnim: 2,
            ..Default::default()
        };
        let mut e = unsafe { ent(&raw mut c, std::ptr::null_mut(), &HOST) };
        e.stop_animations(0.0);
        assert_eq!(e.c.mlCurrentAnim, -1);
        assert_eq!(take(), ["reset", "off 0", "off 1"]);
    }
}
