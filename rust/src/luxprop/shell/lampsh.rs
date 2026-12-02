use super::{Capture, Kind, LAMP_MAP, PropRs, rw, snk};
use crate::engine_api::light::Light;
use crate::luxprop::base::{BaseState, EffectsIn, LightData};
use crate::luxprop::ffi::{Sink, VarsRef};
use crate::luxprop::lamp::{self, LampLink};
use crate::luxprop::object::GrabData;
use crate::luxprop::ops::{Op, op, rd, with_ops};
use crate::types::Color;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_lamp_hw(
    p: *mut PropRs,
    lights: *const usize,
    n: i32,
    on_color: *const Color,
    base: *const BaseState,
) {
    let me = rw(p);
    me.hw.lights = crate::luxprop::ops::sl(lights, n)
        .iter()
        .map(|&l| unsafe { Light::from_entity(l) })
        .collect();
    me.hw.on_color = if on_color.is_null() {
        Color::default()
    } else {
        *rd(on_color)
    };
    me.hw.base = base as usize;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_grab(p: *mut PropRs, out: *mut GrabData) {
    if let Kind::Lamp(pa, _) = &rw(p).kind {
        unsafe { out.write(pa.grab) };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_lamp_load_instance(
    p: *mut PropRs,
    v: *const VarsRef,
    base: *mut BaseState,
    env: *const EffectsIn,
    lights: *const LightData,
    n_lights: i32,
    sink: *const Sink,
) {
    let PropRs { kind, strs, .. } = rw(p);
    if let Kind::Lamp(_, st) = kind {
        let vars = Capture::new(unsafe { &*v }, strs, LAMP_MAP);
        let st = crate::luxprop::ops::Pod::new(st);
        with_ops(snk(sink), |ops| {
            lamp::load_instance(
                &vars,
                st.m(),
                crate::luxprop::ops::rw(base),
                rd(env),
                crate::luxprop::ops::sl(lights, n_lights),
                ops,
            );
        });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_lamp_set_lit(
    p: *mut PropRs,
    base: *mut BaseState,
    env: *const EffectsIn,
    lights: *const LightData,
    n_lights: i32,
    lit: bool,
    use_effects: bool,
    sink: *const Sink,
) {
    if let Kind::Lamp(_, st) = &mut rw(p).kind {
        let st = crate::luxprop::ops::Pod::new(st);
        with_ops(snk(sink), |ops| {
            lamp::set_lit(
                st.m(),
                crate::luxprop::ops::rw(base),
                rd(env),
                crate::luxprop::ops::sl(lights, n_lights),
                lit,
                use_effects,
                ops,
            );
        });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_lamp_conn_state(
    p: *mut PropRs,
    base: *mut BaseState,
    env: *const EffectsIn,
    lights: *const LightData,
    n_lights: i32,
    state: i32,
    sink: *const Sink,
) {
    if let Kind::Lamp(_, st) = &mut rw(p).kind {
        let st = crate::luxprop::ops::Pod::new(st);
        with_ops(snk(sink), |ops| {
            lamp::on_connection_state(
                st.m(),
                crate::luxprop::ops::rw(base),
                rd(env),
                crate::luxprop::ops::sl(lights, n_lights),
                state,
                ops,
            );
        });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_lamp_can_interact(p: *mut PropRs, has_callback: bool) -> bool {
    match &rw(p).kind {
        Kind::Lamp(pa, st) => lamp::can_interact(st, pa, has_callback),
        _ => false,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_lamp_can_ignite(p: *mut PropRs) -> bool {
    match &rw(p).kind {
        Kind::Lamp(pa, st) => lamp::can_ignite_by_player(st, pa),
        _ => false,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_lamp_crosshair(
    p: *mut PropRs,
    custom_is_default: bool,
    has_callback: bool,
) -> i32 {
    match &rw(p).kind {
        Kind::Lamp(pa, st) => lamp::focus_crosshair(st, pa, custom_is_default, has_callback),
        _ => 0,
    }
}

pub const LIT: i32 = 0;
pub const CONN_SETUP: i32 = 1;
pub const CONN_USE_ON_COLOR: i32 = 2;
pub const CONN_USE_SPEC: i32 = 3;
pub const CAN_BE_LIT: i32 = 4;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_lamp_get(p: *mut PropRs, which: i32) -> i32 {
    let Kind::Lamp(pa, st) = &rw(p).kind else {
        return 0;
    };
    match which {
        LIT => i32::from(st.lit),
        CONN_SETUP => i32::from(st.light_connection_setup),
        CONN_USE_ON_COLOR => i32::from(st.connection_light_use_on_color),
        CONN_USE_SPEC => i32::from(st.connection_light_use_spec),
        CAN_BE_LIT => i32::from(pa.can_be_lit_by_player),
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_lamp_amount(p: *mut PropRs) -> f32 {
    match &rw(p).kind {
        Kind::Lamp(_, st) => st.connection_light_amount,
        _ => 0.0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_lamp_set(p: *mut PropRs, which: i32, v: bool) {
    let Kind::Lamp(pa, st) = &mut rw(p).kind else {
        return;
    };
    match which {
        CONN_SETUP => st.light_connection_setup = v,
        CAN_BE_LIT => pa.can_be_lit_by_player = v,
        _ => {}
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_lamp_set_conn(p: *mut PropRs, conn: *mut LampConn) {
    rw(p).hw.conn = conn as usize;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_lamp_fade(
    p: *mut PropRs,
    rgba: *const f32,
    radius: f32,
    time: f32,
    sink: *const Sink,
) {
    let me = rw(p);
    if !matches!(me.kind, Kind::Lamp(..)) {
        return;
    }
    let want = {
        let a = crate::luxprop::ops::sl(rgba, 4);
        [0, 1, 2, 3].map(|i| a.get(i).copied().unwrap_or(0.0))
    };
    let lights = me.hw.lights.clone();
    with_ops(snk(sink), |ops| {
        for (i, light) in lights.iter().enumerate() {
            let (color, r) = lamp::fade_target(light.diffuse(), light.radius(), want, radius);
            light.set_flicker_active(false);
            ops.push(Op::new(op::LAMP_LIGHT_VISIBLE).i(i32::try_from(i).unwrap_or(0)));
            light.fade_to(color, r, time);
        }
    });
}

struct ConnLamp {
    prs: *mut PropRs,
    amount: f32,
    use_on_color: bool,
    use_spec: bool,
}

pub struct LampConn {
    light: Light,
    lamps: Vec<ConnLamp>,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_lampconn_new(light: usize) -> *mut LampConn {
    Box::into_raw(Box::new(LampConn {
        light: unsafe { Light::from_entity(light) },
        lamps: Vec::new(),
    }))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_lampconn_free(c: *mut LampConn) {
    if c.is_null() {
        return;
    }
    let conn = unsafe { Box::from_raw(c) };
    for l in &conn.lamps {
        rw(l.prs).hw.conn = 0;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_lampconn_add(
    c: *mut LampConn,
    prs: *mut PropRs,
    amount: f32,
    use_on_color: bool,
    use_spec: bool,
) {
    unsafe { &mut *c }.lamps.push(ConnLamp {
        prs,
        amount,
        use_on_color,
        use_spec,
    });
}

pub(super) fn conn_remove(conn: usize, prs: *mut PropRs) {
    if conn != 0 {
        unsafe { &mut *(conn as *mut LampConn) }
            .lamps
            .retain(|l| l.prs != prs);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_lampconn_update(c: *mut LampConn) {
    let conn = unsafe { &*c };
    let links: Vec<LampLink> = conn
        .lamps
        .iter()
        .map(|l| {
            let hw = &rw(l.prs).hw;
            let first = hw.lights.first();
            LampLink {
                has_lights: first.is_some(),
                color: first.map_or_else(Color::default, |f| {
                    if l.use_on_color {
                        hw.on_color
                    } else {
                        f.diffuse()
                    }
                }),
                use_spec: l.use_spec,
                amount: l.amount,
                effects_alpha: effects_alpha(hw.base),
            }
        })
        .collect();
    conn.light.set_diffuse(lamp::light_connection_color(
        conn.light.default_diffuse(),
        &links,
    ));
}

fn effects_alpha(base: usize) -> f32 {
    if base == 0 {
        return 0.0;
    }
    unsafe { (*(base as *const BaseState)).effects_alpha }
}
