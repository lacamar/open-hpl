use super::effects::{self, LIQUID_MOVED, LIQUID_SNAP};
use super::ent_core::Core;
use super::logic::{self, STOP_CLEAR_CURRENT, STOP_FADE, STOP_OFF};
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
pub struct Host {
    pub get_matrix: unsafe extern "C" fn(*mut c_void, *mut Matrixf),
    pub set_matrix_main: unsafe extern "C" fn(*mut c_void, *const Matrixf),
    pub run_callback: unsafe extern "C" fn(*mut c_void, i32),
    pub has_mesh: unsafe extern "C" fn(*mut c_void) -> bool,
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

    fn set_liquid(&mut self, x: f32) {
        self.c.mfLiquidAmount = x;
        self.c.mfLiquidTarget = x;
        self.c.mfLiquidSpeed = 0.0;
        unsafe {
            if (self.h.has_mesh)(self.ctx) {
                (self.h.mesh_liquid)(self.ctx, x)
            }
        }
    }

    fn set_effect_base_color(&mut self, col: Color) {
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

/// # Safety
/// See `ent`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_set_liquid(
    c: *mut Core,
    ctx: *mut c_void,
    h: *const Host,
    x: f32,
) {
    // SAFETY: caller contract.
    unsafe { ent(c, ctx, h) }.set_liquid(x);
}

/// # Safety
/// See `ent`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_fade_liquid(
    c: *mut Core,
    ctx: *mut c_void,
    h: *const Host,
    target: f32,
    time: f32,
) {
    // SAFETY: caller contract.
    let mut e = unsafe { ent(c, ctx, h) };
    let (amount, mut tgt, mut speed) = (e.c.mfLiquidAmount, e.c.mfLiquidTarget, e.c.mfLiquidSpeed);
    let snap = effects::liquid_fade(target, time, amount, &mut tgt, &mut speed);
    (e.c.mfLiquidTarget, e.c.mfLiquidSpeed) = (tgt, speed);
    if snap {
        e.set_liquid(target);
    }
}

/// # Safety
/// See `ent`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_update_liquid(
    c: *mut Core,
    ctx: *mut c_void,
    h: *const Host,
    dt: f32,
) {
    // SAFETY: caller contract.
    let mut e = unsafe { ent(c, ctx, h) };
    let mut amount = e.c.mfLiquidAmount;
    let r = effects::liquid_update(dt, &mut amount, e.c.mfLiquidTarget, e.c.mfLiquidSpeed);
    e.c.mfLiquidAmount = amount;
    if r == LIQUID_SNAP {
        let t = e.c.mfLiquidTarget;
        e.set_liquid(t);
    } else if r == LIQUID_MOVED {
        // SAFETY: plain value calls.
        unsafe {
            if (e.h.has_mesh)(e.ctx) {
                (e.h.mesh_liquid)(e.ctx, amount)
            }
        }
    }
}

/// # Safety
/// See `ent`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_set_effect_color(
    c: *mut Core,
    ctx: *mut c_void,
    h: *const Host,
    col: *const Color,
) {
    // SAFETY: caller contract.
    unsafe { ent(c, ctx, h).set_effect_base_color(*col) }
}

/// # Safety
/// See `ent`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_fade_effect_color(
    c: *mut Core,
    ctx: *mut c_void,
    h: *const Host,
    col: *const Color,
    time: f32,
) {
    // SAFETY: caller contract.
    let mut e = unsafe { ent(c, ctx, h) };
    let col = unsafe { *col };
    let (mut t0, mut t) = (e.c.mfEffectColorTime, e.c.mfEffectColorT);
    let now = effects::color_fade_begin(time, &mut t0, &mut t);
    (e.c.mfEffectColorTime, e.c.mfEffectColorT) = (t0, t);
    if now {
        e.set_effect_base_color(col);
        return;
    }
    e.c.mEffectColorFrom = e.c.mEffectBaseColor;
    e.c.mEffectColorTo = col;
}

/// # Safety
/// See `ent`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_update_effect_color(
    c: *mut Core,
    ctx: *mut c_void,
    h: *const Host,
    dt: f32,
) {
    // SAFETY: caller contract.
    let mut e = unsafe { ent(c, ctx, h) };
    let has_mesh = unsafe { (e.h.has_mesh)(ctx) };
    let k = &mut *e.c;
    let flags = effects::update_fades(
        &mut k.mfMeshFadeAlpha,
        k.mfMeshFadeSpeed,
        has_mesh,
        &mut k.mfEffectsAlpha,
        &mut k.mfEffectsFadeSpeed,
        k.mfEffectsOffAlpha,
        dt,
    );
    if flags & effects::UPDATE_MESH != 0 {
        // SAFETY: plain value call.
        unsafe { (e.h.mesh_coverage)(ctx, e.c.mfMeshFadeAlpha) };
    }
    if flags & effects::UPDATE_EFFECTS != 0 {
        // SAFETY: plain call.
        unsafe { (e.h.apply_effects_alpha)(ctx) };
    }
    let k = &mut *e.c;
    if let Some(col) = effects::color_fade_step(
        k.mEffectColorFrom,
        k.mEffectColorTo,
        &mut k.mfEffectColorTime,
        &mut k.mfEffectColorT,
        dt,
    ) {
        e.set_effect_base_color(col);
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::math::IDENTITY;
    use crate::somaent::fake::call_entity;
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
    unsafe extern "C" fn has_mesh(_: *mut c_void) -> bool {
        true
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
        unsafe { f(std::ptr::null_mut(), u) };
    }

    pub const HOST: Host = Host {
        get_matrix,
        set_matrix_main,
        run_callback,
        has_mesh,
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
        let p = &raw mut c;
        unsafe { ohpl_se_fade_liquid(p, std::ptr::null_mut(), &HOST, 0.5, 0.0) };
        assert_eq!(
            (c.mfLiquidAmount, take()),
            (0.5, vec!["mesh 0.5".to_string()])
        );
        unsafe { ohpl_se_fade_liquid(p, std::ptr::null_mut(), &HOST, 1.0, 1.0) };
        assert_eq!((c.mfLiquidTarget, c.mfLiquidSpeed), (1.0, 0.5));
        unsafe { ohpl_se_update_liquid(p, std::ptr::null_mut(), &HOST, 0.5) };
        assert_eq!(c.mfLiquidAmount, 0.75);
        assert_eq!(take(), vec!["mesh 0.75".to_string()]);
    }

    #[test]
    fn effect_color_fade_ends_on_the_target() {
        let mut c = Core::default();
        let p = &raw mut c;
        let to = Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        };
        unsafe { ohpl_se_fade_effect_color(p, std::ptr::null_mut(), &HOST, &to, 1.0) };
        unsafe { ohpl_se_update_effect_color(p, std::ptr::null_mut(), &HOST, 2.0) };
        assert_eq!(c.mEffectBaseColor, to);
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
