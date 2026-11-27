//! State of the generic C++ prop shell (`cLuxPropRs`): button, photocell, emotion stone, oil barrel,
//! lever, wheel and multi slider. C++ keeps the engine side (effects, sounds, messages, joints, the
//! player state) behind the op sink and the host tables; everything else lives in [`PropRs`].
#![allow(clippy::missing_safety_doc)]

use super::a5_ffi::{OilHostC, PhotoHostC};
use super::a5_small::{self as s, A5Button, A5Door, A5Oil, A5Photocell};
use super::base::BaseState;
use super::ffi::{Host, Sink, VarsRef};
use super::ffi_c::ItemHostRef;
use super::lever::{self, LeverParams, LeverState};
use super::moveobject::{self, MoveObjState, MoveParams};
use super::multislider::{self, MultiParams, MultiState};
use super::object::MoveData;
use super::opc as op_c;
use super::ops::{Pod, rd, sl, with_ops};
use super::propsc::{self, ItemState};
use super::vars::Vars;
use super::wheel::{self, WheelParams, WheelState};
use crate::luxsave::a8_props as sv;
use crate::types::{Color, Matrixf, Vector3f};
use std::cell::RefCell;

const BUTTON: i32 = 0;
const PHOTOCELL: i32 = 1;
const EMOTION: i32 = 2;
const OIL: i32 = 3;
const LEVER: i32 = 4;
const WHEEL: i32 = 5;
const MULTI: i32 = 6;
const DOOR: i32 = 7;
const ITEM: i32 = 8;
const CHEST: i32 = 9;
const MOVE: i32 = 10;

type Map = &'static [(i32, usize)];

const EMOTION_MAP: Map = &[
    (op_c::SLOT_EMOTION_DESC_CAT, 0),
    (op_c::SLOT_EMOTION_DESC_ENTRY, 1),
    (op_c::SLOT_EMOTION_TEXT_CAT, 2),
    (op_c::SLOT_EMOTION_TEXT_ENTRY, 3),
    (op_c::SLOT_EMOTION_SOUND, 4),
];
const OIL_MAP: Map = &[(s::a5op::SLOT_OIL_FILL, 5), (s::a5op::SLOT_OIL_EMPTY, 6)];
const LEVER_MAP: Map = &[
    (lever::SLOT_MIN_LIMIT_SOUND, 0),
    (lever::SLOT_MAX_LIMIT_SOUND, 1),
    (lever::SLOT_STUCK_SOUND, 2),
];
const WHEEL_MAP: Map = &[
    (wheel::SLOT_MIN_LIMIT_SOUND, 0),
    (wheel::SLOT_MAX_LIMIT_SOUND, 1),
    (wheel::SLOT_STUCK_SOUND, 2),
];
const MULTI_MAP: Map = &[
    (multislider::SLOT_CHANGE_STATE_SOUND, 0),
    (multislider::SLOT_STUCK_SOUND, 1),
];
const MULTI_CALLBACK: Map = &[(multislider::SLOT_CHANGE_STATE_CALLBACK, 2)];

const DOOR_MAP: Map = &[
    (s::a5op::SLOT_DOOR_ENTER, 0),
    (s::a5op::SLOT_DOOR_EXIT, 1),
    (s::a5op::SLOT_DOOR_TEXT_ENTRY, 2),
    (s::a5op::SLOT_DOOR_MAP_FILE, 3),
    (s::a5op::SLOT_DOOR_START_POS, 4),
    (s::a5op::SLOT_DOOR_LOCKED_SOUND, 5),
    (s::a5op::SLOT_DOOR_LOCKED_CAT, 6),
    (s::a5op::SLOT_DOOR_LOCKED_ENTRY, 7),
];
const ITEM_MAP: Map = &[
    (op_c::SLOT_ITEM_IMAGE, 0),
    (op_c::SLOT_ITEM_PICK_SOUND, 1),
    (op_c::SLOT_ITEM_SUB_TYPE, 2),
    (op_c::SLOT_ITEM_VAL, 3),
    (op_c::SLOT_ITEM_EXTRA_VAL, 4),
];

const MOVE_MAP: Map = &[(moveobject::SLOT_ANGULAR_OFFSET_AREA, 8)];
const MOVE_SAVE: &[u8] = b"cLuxProp_MoveObject_SaveData";

const NO_STUCK: i32 = i32::MIN;

#[derive(Default)]
struct Strs([Vec<u8>; 9]);

struct ChestProp {
    locked: bool,
    coins_needed: i32,
    data: MoveData,
}

struct ItemProp {
    st: ItemState,
    raw_type: i32,
    kind: i32,
    amount: f32,
    spawn_container: i32,
}

enum Kind {
    Button(A5Button),
    Photocell(A5Photocell),
    Emotion,
    Oil(A5Oil),
    Lever(LeverParams, LeverState),
    Wheel(WheelParams, WheelState),
    Multi(MultiParams, MultiState, Vec<f32>),
    Door(A5Door),
    Item(ItemProp),
    Chest(ChestProp),
    Move(MoveParams, MoveObjState),
}

pub struct PropRs {
    kind: Kind,
    strs: Strs,
}

/// Loader variables, with the string slots kept here instead of in C++ members.
struct Capture<'a> {
    inner: &'a VarsRef,
    got: RefCell<&'a mut Strs>,
    map: Map,
}

impl<'a> Capture<'a> {
    fn new(inner: &'a VarsRef, got: &'a mut Strs, map: Map) -> Self {
        Self {
            inner,
            got: RefCell::new(got),
            map,
        }
    }
}

impl Vars for Capture<'_> {
    fn string(&self, name: &str, def: &[u8]) -> Vec<u8> {
        self.inner.string(name, def)
    }

    fn boolean(&self, name: &str, def: bool) -> bool {
        self.inner.boolean(name, def)
    }

    fn float(&self, name: &str, def: f32) -> f32 {
        self.inner.float(name, def)
    }

    fn int(&self, name: &str, def: i32) -> i32 {
        self.inner.int(name, def)
    }

    fn vec3(&self, name: &str, def: Vector3f) -> Vector3f {
        self.inner.vec3(name, def)
    }

    fn color(&self, name: &str, def: Color) -> Color {
        self.inner.color(name, def)
    }

    fn put(&self, slot: i32, v: &[u8]) {
        if let Some(&(_, i)) = self.map.iter().find(|m| m.0 == slot)
            && let Some(d) = self.got.borrow_mut().0.get_mut(i)
        {
            *d = v.to_vec();
        }
    }
}

fn rw<'a>(p: *mut PropRs) -> &'a mut PropRs {
    // SAFETY: caller contract: `p` comes from `ohpl_prs_new`; no borrow lives across a sink call.
    unsafe { &mut *p }
}

fn host<'a>(h: *const Host) -> &'a Host {
    // SAFETY: caller contract: the table lives for the call.
    unsafe { &*h }
}

fn snk<'a>(s: *const Sink) -> &'a Sink {
    // SAFETY: caller contract: the sink lives for the call.
    unsafe { &*s }
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_prs_new(kind: i32) -> *mut PropRs {
    let kind = match kind {
        BUTTON => Kind::Button(A5Button::new()),
        PHOTOCELL => Kind::Photocell(A5Photocell::default()),
        EMOTION => Kind::Emotion,
        OIL => Kind::Oil(A5Oil::default()),
        LEVER => Kind::Lever(LeverParams::default(), LeverState::default()),
        WHEEL => Kind::Wheel(WheelParams::default(), WheelState::default()),
        MULTI => Kind::Multi(MultiParams::default(), MultiState::new(), Vec::new()),
        DOOR => Kind::Door(A5Door::default()),
        MOVE => Kind::Move(MoveParams::default(), MoveObjState::default()),
        CHEST => Kind::Chest(ChestProp {
            locked: false,
            coins_needed: 0,
            data: MoveData::default(),
        }),
        ITEM => Kind::Item(ItemProp {
            st: ItemState::default(),
            raw_type: 0,
            kind: 0,
            amount: 1.0,
            spawn_container: -1,
        }),
        _ => return std::ptr::null_mut(),
    };
    Box::into_raw(Box::new(PropRs {
        kind,
        strs: Strs::default(),
    }))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_free(p: *mut PropRs) {
    if !p.is_null() {
        // SAFETY: caller contract: `p` came from `ohpl_prs_new` and is not used again.
        drop(unsafe { Box::from_raw(p) });
    }
}

/// `LoadVariables` (entity file).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_load_vars(p: *mut PropRs, v: *const VarsRef) {
    let PropRs { kind, strs } = rw(p);
    // SAFETY: caller contract.
    let inner = unsafe { &*v };
    match kind {
        Kind::Oil(_) => s::oil_load(&Capture::new(inner, strs, OIL_MAP)),
        Kind::Lever(pa, _) => lever::load(&Capture::new(inner, strs, LEVER_MAP), pa),
        Kind::Wheel(pa, _) => wheel::load(&Capture::new(inner, strs, WHEEL_MAP), pa),
        Kind::Multi(pa, ..) => multislider::load(&Capture::new(inner, strs, MULTI_MAP), pa),
        Kind::Door(_) => s::door_load(&Capture::new(inner, strs, DOOR_MAP)),
        Kind::Chest(c) => c.data = propsc::chest_load(inner),
        Kind::Move(pa, _) => moveobject::load(inner, pa),
        Kind::Item(it) => {
            let a = propsc::item_load(&Capture::new(inner, strs, ITEM_MAP), it.kind);
            if a.set {
                it.amount = a.amount;
            }
        }
        _ => {}
    }
}

/// Writes the interaction data (max speed, slow down, speed factor, throw impulse) of a lever,
/// wheel or multi slider; true when a multi slider has fewer than two states.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_move_data(p: *mut PropRs, out: *mut f32) -> bool {
    let (d, few): (MoveData, bool) = match &rw(p).kind {
        Kind::Lever(pa, _) => (pa.data, false),
        Kind::Wheel(pa, _) => (pa.data, false),
        Kind::Multi(pa, ..) => (pa.data, pa.few_states),
        Kind::Chest(c) => (c.data, false),
        _ => return false,
    };
    // SAFETY: caller contract: `out` holds four floats.
    unsafe {
        out.write(d.max_speed);
        out.add(1).write(d.slow_down_factor);
        out.add(2).write(d.speed_factor);
        out.add(3).write(d.throw_impulse);
    }
    few
}

/// `LoadInstanceVariables` (map entry).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_load_instance(
    p: *mut PropRs,
    v: *const VarsRef,
    h: *const Host,
    sink: *const Sink,
) {
    // SAFETY: caller contract.
    let inner = unsafe { &*v };
    let sink = snk(sink);
    let PropRs { kind, strs } = rw(p);
    match kind {
        Kind::Button(b) => {
            let pod = Pod::new(b);
            with_ops(sink, |ops| s::button_load_instance(inner, pod, ops));
        }
        Kind::Photocell(c) => s::photocell_load_instance(inner, c),
        Kind::Emotion => propsc::emotion_load_instance(&Capture::new(inner, strs, EMOTION_MAP)),
        Kind::Oil(_) => {}
        Kind::Door(d) => s::door_load_instance(&Capture::new(inner, strs, DOOR_MAP), d),
        Kind::Chest(c) => c.coins_needed = propsc::chest_load_instance(inner),
        Kind::Move(..) => moveobject::load_instance(&Capture::new(inner, strs, MOVE_MAP)),
        Kind::Item(it) => {
            let a = propsc::item_load_instance(&Capture::new(inner, strs, ITEM_MAP), it.kind);
            if a.set {
                it.amount = a.amount;
            }
        }
        Kind::Lever(pa, st) => {
            let (pa, st) = (Pod::new(pa), Pod::new(st));
            with_ops(sink, |ops| lever::load_instance(inner, st, pa, ops));
        }
        Kind::Wheel(pa, st) => {
            let (pa, st) = (Pod::new(pa), Pod::new(st));
            with_ops(sink, |ops| {
                wheel::load_instance(inner, st, pa, &mut host(h), ops);
            });
        }
        Kind::Multi(_, st, states) => {
            let st = Pod::new(st);
            let states = states.clone();
            let mut tmp = Strs::default();
            with_ops(sink, |ops| {
                let cap = Capture::new(inner, &mut tmp, MULTI_CALLBACK);
                multislider::load_instance(&cap, st, &states, ops);
            });
            if let (Some(d), Some(cb)) = (strs.0.get_mut(2), tmp.0.into_iter().nth(2)) {
                *d = cb;
            }
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_can_interact(
    p: *mut PropRs,
    mass: f32,
    destroy_me: bool,
) -> bool {
    match &rw(p).kind {
        Kind::Door(_) => true,
        Kind::Chest(c) => c.locked,
        Kind::Move(..) => false,
        Kind::Item(_) => propsc::item_can_interact(destroy_me),
        Kind::Button(b) => s::button_can_interact(b),
        Kind::Photocell(_) => false,
        Kind::Emotion | Kind::Oil(_) => true,
        Kind::Lever(pa, _) => lever::can_interact(pa, mass),
        Kind::Wheel(pa, _) => wheel::can_interact(pa, mass),
        Kind::Multi(pa, ..) => multislider::can_interact(pa, mass),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_crosshair(p: *mut PropRs) -> i32 {
    match &rw(p).kind {
        Kind::Item(_) => 3,
        Kind::Door(_) => 4,
        Kind::Chest(c) => propsc::chest_crosshair(c.locked),
        Kind::Photocell(_) => 0,
        Kind::Emotion | Kind::Oil(_) => 1,
        _ => 2,
    }
}

/// 0 can interact with static bodies, 1 lever auto move to angle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_flag(p: *mut PropRs, which: i32) -> bool {
    match (&rw(p).kind, which) {
        (Kind::Lever(pa, _), 0) => pa.can_interact_static,
        (Kind::Wheel(pa, _), 0) => pa.can_interact_static,
        (Kind::Multi(pa, ..), 0) => pa.can_interact_static,
        (Kind::Lever(pa, _), 1) => pa.auto_move_to_angle,
        _ => false,
    }
}

/// `OnInteract` of the button, photocell, emotion stone and oil barrel; `oil` is only read for
/// the oil barrel.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_interact(
    p: *mut PropRs,
    oil: *const OilHostC,
    sink: *const Sink,
) -> bool {
    let sink = snk(sink);
    match &mut rw(p).kind {
        Kind::Button(b) => {
            let pod = Pod::new(b);
            with_ops(sink, |ops| s::button_interact(pod, ops));
            true
        }
        Kind::Door(d) => {
            let d = Pod::new(d);
            with_ops(sink, |ops| s::door_interact(d, ops));
            true
        }
        Kind::Oil(o) if !oil.is_null() => {
            // SAFETY: the table lives for the call.
            let mut host = unsafe { &*oil };
            let o = Pod::new(o);
            with_ops(sink, |ops| s::oil_interact(o.m(), &mut host, ops))
        }
        _ => true,
    }
}

/// `OnInteract` of the lever, wheel and multi slider before the player state change; true when
/// the hint is due.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_joint_interact(
    p: *mut PropRs,
    show_hints: bool,
    h: *const Host,
    sink: *const Sink,
) -> bool {
    let sink = snk(sink);
    match &mut rw(p).kind {
        Kind::Lever(pa, st) => {
            let (pa, st) = (Pod::new(pa), Pod::new(st));
            with_ops(sink, |ops| lever::on_interact(st, pa.r(), show_hints, ops))
        }
        Kind::Wheel(pa, st) => {
            let (pa, st) = (Pod::new(pa), Pod::new(st));
            with_ops(sink, |ops| {
                let disables = st.r().interaction_disables_stuck;
                wheel::on_interact(st, pa.r(), show_hints, disables, &mut host(h), ops)
            })
        }
        Kind::Multi(_, st, states) => {
            let st = Pod::new(st);
            let states = states.clone();
            with_ops(sink, |ops| multislider::on_interact(st, &states, ops));
            false
        }
        _ => false,
    }
}

/// Focus text: emotion stone 1 when it has a description, oil barrel its tier 0 to 4.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_focus(p: *mut PropRs, oil: *const OilHostC) -> i32 {
    let me = rw(p);
    match &mut me.kind {
        Kind::Emotion => {
            let [cat, entry, ..] = &me.strs.0;
            i32::from(propsc::emotion_has_text(cat.is_empty(), entry.is_empty()))
        }
        Kind::Oil(o) if !oil.is_null() => {
            // SAFETY: the table lives for the call.
            s::oil_focus_tier(o, &mut unsafe { &*oil })
        }
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_update(
    p: *mut PropRs,
    dt: f32,
    photo: *const PhotoHostC,
    sink: *const Sink,
) {
    match &mut rw(p).kind {
        Kind::Photocell(c) if !photo.is_null() => {
            let c = Pod::new(c);
            let mut hst = rd(photo);
            with_ops(snk(sink), |ops| s::photocell_update(c, dt, &mut hst, ops));
        }
        Kind::Door(d) => s::door_update(d, dt),
        _ => {}
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_item_set_type(p: *mut PropRs, raw: i32, kind: i32) {
    if let Kind::Item(it) = &mut rw(p).kind {
        it.raw_type = raw;
        it.kind = kind;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_item_get(p: *mut PropRs, what: i32) -> f32 {
    match &rw(p).kind {
        Kind::Item(it) => match what {
            0 => it.raw_type as f32,
            1 => it.amount,
            _ => it.spawn_container as f32,
        },
        _ => 0.0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_item_set_spawn(p: *mut PropRs, id: i32) {
    if let Kind::Item(it) = &mut rw(p).kind {
        it.spawn_container = id;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_item_remove_ptr(p: *mut PropRs) -> *mut bool {
    match &mut rw(p).kind {
        Kind::Item(it) => &raw mut it.st.remove_prop,
        _ => std::ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_item_interact(
    p: *mut PropRs,
    host: *const ItemHostRef,
    sink: *const Sink,
) {
    if let Kind::Item(it) = &mut rw(p).kind {
        let st = Pod::new(&mut it.st);
        let mut host = rd(host);
        with_ops(snk(sink), |ops| propsc::item_interact(st, &mut host, ops));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_item_update(
    p: *mut PropRs,
    dt: f32,
    camera: *const Vector3f,
    body: *const Vector3f,
    host: *const ItemHostRef,
    sink: *const Sink,
) {
    if let Kind::Item(it) = &mut rw(p).kind {
        let st = Pod::new(&mut it.st);
        let (mut host, cam, body) = (rd(host), *rd(camera), *rd(body));
        with_ops(snk(sink), |ops| {
            propsc::item_update(st, dt, cam, body, &mut host, ops);
        });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_move_info(p: *mut PropRs, what: i32) -> i32 {
    match &rw(p).kind {
        Kind::Move(pa, _) => match what {
            0 => pa.move_type,
            1 => i32::from(pa.bad_type),
            _ => i32::from(pa.bad_axis),
        },
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_move_setup(
    p: *mut PropRs,
    body: *const Matrixf,
    local_min: *const Vector3f,
    local_max: *const Vector3f,
) {
    if let Kind::Move(pa, st) = &mut rw(p).kind {
        moveobject::setup(st, pa, rd(body), *rd(local_min), *rd(local_max));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_move_set_offset(p: *mut PropRs, pos: *const Vector3f) {
    if let Kind::Move(pa, st) = &mut rw(p).kind {
        moveobject::set_angular_offset(st, pa, *rd(pos));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_move_get_state(p: *mut PropRs, body: *const Matrixf) -> f32 {
    match &rw(p).kind {
        Kind::Move(pa, st) => moveobject::get_move_state(st, pa, rd(body)),
        _ => 0.0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_move_to_state(
    p: *mut PropRs,
    base: *mut BaseState,
    state: f32,
    acc: f32,
    max_speed: f32,
    slowdown: f32,
    reset: bool,
    sink: *const Sink,
) {
    if let Kind::Move(pa, st) = &mut rw(p).kind {
        let (pa, st) = (Pod::new(pa), Pod::new(st));
        with_ops(snk(sink), |ops| {
            moveobject::move_to_state(
                st.r(),
                pa.r(),
                super::ops::rw(base),
                state,
                acc,
                max_speed,
                slowdown,
                reset,
                ops,
            );
        });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_move_to_state_auto(
    p: *mut PropRs,
    base: *mut BaseState,
    body: *const Matrixf,
    state: f32,
    sink: *const Sink,
) {
    if let Kind::Move(pa, st) = &mut rw(p).kind {
        let (pa, st) = (Pod::new(pa), Pod::new(st));
        with_ops(snk(sink), |ops| {
            moveobject::move_to_state_auto(
                st.r(),
                pa.r(),
                super::ops::rw(base),
                rd(body),
                state,
                ops,
            );
        });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_move_update(
    p: *mut PropRs,
    base: *mut BaseState,
    body: *const Matrixf,
    sink: *const Sink,
) {
    if let Kind::Move(pa, st) = &mut rw(p).kind {
        let (pa, st) = (Pod::new(pa), Pod::new(st));
        with_ops(snk(sink), |ops| {
            moveobject::update_auto_move(st.m(), pa.r(), super::ops::rw(base), rd(body), ops);
        });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_move_conn(
    p: *mut PropRs,
    base: *mut BaseState,
    body: *const Matrixf,
    state: i32,
    sink: *const Sink,
) {
    if let Kind::Move(pa, st) = &mut rw(p).kind {
        let (pa, st) = (Pod::new(pa), Pod::new(st));
        with_ops(snk(sink), |ops| {
            moveobject::on_connection_state(
                st.r(),
                pa.r(),
                super::ops::rw(base),
                rd(body),
                state,
                ops,
            );
        });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_move_start(p: *mut PropRs) {
    if let Kind::Move(_, st) = &mut rw(p).kind {
        st.auto_move_reached_goal = false;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_move_matrix(p: *mut PropRs, open: bool, out: *mut Matrixf) {
    if let Kind::Move(_, st) = &rw(p).kind {
        *super::ops::rw(out) = if open { st.open } else { st.closed };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_door_locked(p: *mut PropRs) -> bool {
    match &rw(p).kind {
        Kind::Door(d) => d.locked,
        Kind::Chest(c) => c.locked,
        _ => false,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_chest_coins(p: *mut PropRs, set: bool, v: i32) -> i32 {
    match &mut rw(p).kind {
        Kind::Chest(c) => {
            if set {
                c.coins_needed = v;
            }
            c.coins_needed
        }
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_chest_interact(p: *mut PropRs, coins: i32) -> i32 {
    match &rw(p).kind {
        Kind::Chest(c) => propsc::chest_interact(c.locked, c.coins_needed, coins),
        _ => propsc::CHEST_NO_INTERACT,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_chest_press(p: *mut PropRs, yes: bool, sink: *const Sink) {
    if let Kind::Chest(c) = &rw(p).kind {
        let coins = c.coins_needed;
        with_ops(snk(sink), |ops| propsc::chest_press(yes, coins, ops));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_chest_set_locked(
    p: *mut PropRs,
    new: bool,
    max_angles: *const f32,
    n: i32,
    sink: *const Sink,
) {
    if let Kind::Chest(c) = &mut rw(p).kind {
        let locked = Pod::new(&mut c.locked);
        with_ops(snk(sink), |ops| {
            propsc::chest_set_locked(locked, new, sl(max_angles, n), ops);
        });
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_prs_chest_conn_locked(state: i32) -> bool {
    propsc::chest_conn_locked(state)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_door_set_locked(p: *mut PropRs, v: bool) {
    if let Kind::Door(d) = &mut rw(p).kind {
        d.locked = v;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_joint_update(
    p: *mut PropRs,
    dt: f32,
    interacted: bool,
    h: *const Host,
    sink: *const Sink,
) {
    let sink = snk(sink);
    match &mut rw(p).kind {
        Kind::Lever(pa, st) => {
            let (pa, st) = (Pod::new(pa), Pod::new(st));
            with_ops(sink, |ops| {
                lever::update(st, pa.r(), dt, interacted, &mut host(h), ops);
            });
        }
        Kind::Wheel(pa, st) => {
            let (pa, st) = (Pod::new(pa), Pod::new(st));
            with_ops(sink, |ops| {
                wheel::update(st, pa.r(), dt, interacted, &mut host(h), ops);
            });
        }
        Kind::Multi(pa, st, states) => {
            let (pa, st) = (Pod::new(pa), Pod::new(st));
            let states = states.clone();
            with_ops(sink, |ops| {
                multislider::update(st, pa.r(), &states, dt, interacted, &mut host(h), ops);
            });
        }
        _ => {}
    }
}

/// `OnSetupAfterLoad`: the joint limits (lever) or distances (multi slider) of the joint.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_setup(p: *mut PropRs, min: f32, max: f32, sink: *const Sink) {
    let sink = snk(sink);
    match &mut rw(p).kind {
        Kind::Lever(pa, st) => {
            let (pa, st) = (Pod::new(pa), Pod::new(st));
            with_ops(sink, |ops| lever::setup(st.m(), pa.r(), min, max, ops));
        }
        Kind::Wheel(pa, _) => {
            let pa = Pod::new(pa);
            with_ops(sink, |ops| wheel::setup(pa.r(), ops));
        }
        Kind::Multi(pa, st, states) => {
            st.default_min_dist = min;
            st.default_max_dist = max;
            *states = multislider::compute_states(min, max, pa.num_of_states);
        }
        _ => {}
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_conn(
    p: *mut PropRs,
    state: i32,
    h: *const Host,
    sink: *const Sink,
) {
    let sink = snk(sink);
    match &mut rw(p).kind {
        Kind::Button(b) => {
            let b = Pod::new(b);
            with_ops(sink, |ops| s::button_conn(b, state, ops));
        }
        Kind::Lever(pa, st) => {
            let (pa, st) = (Pod::new(pa), Pod::new(st));
            with_ops(sink, |ops| {
                lever::on_connection_state(st, pa.r(), state, ops)
            });
        }
        Kind::Wheel(pa, st) => {
            let (pa, st) = (Pod::new(pa), Pod::new(st));
            with_ops(sink, |ops| {
                wheel::on_connection_state(st, pa.r(), state, &mut host(h), ops);
            });
        }
        _ => {}
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_set_on(
    p: *mut PropRs,
    on: bool,
    effects: bool,
    sink: *const Sink,
) {
    if let Kind::Button(b) = &mut rw(p).kind {
        let b = Pod::new(b);
        with_ops(snk(sink), |ops| s::button_set_on(b, on, effects, ops));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_set_can(p: *mut PropRs, off: bool, v: bool) {
    if let Kind::Button(b) = &mut rw(p).kind {
        if off {
            b.can_off = v;
        } else {
            b.can_on = v;
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_set_stuck(
    p: *mut PropRs,
    state: i32,
    effects: bool,
    h: *const Host,
    sink: *const Sink,
) {
    let sink = snk(sink);
    match &mut rw(p).kind {
        Kind::Lever(pa, st) => {
            let (pa, st) = (Pod::new(pa), Pod::new(st));
            with_ops(sink, |ops| {
                lever::set_stuck_state(st, pa.r(), state, effects, ops)
            });
        }
        Kind::Wheel(pa, st) => {
            let (pa, st) = (Pod::new(pa), Pod::new(st));
            with_ops(sink, |ops| {
                wheel::set_stuck_state(st, pa.r(), state, effects, &mut host(h), ops);
            });
        }
        Kind::Multi(_, st, states) => {
            let st = Pod::new(st);
            let states = states.clone();
            with_ops(sink, |ops| {
                multislider::set_stuck_state(st, &states, state, effects, ops);
            });
        }
        _ => {}
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_stuck_state(p: *mut PropRs) -> i32 {
    match &rw(p).kind {
        Kind::Lever(_, st) => st.stuck_state,
        Kind::Wheel(_, st) => st.stuck_state,
        Kind::Multi(_, st, _) => st.stuck_state,
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_lever_state(p: *mut PropRs) -> i32 {
    match &rw(p).kind {
        Kind::Lever(_, st) => st.current_state,
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_set_disables(p: *mut PropRs, v: bool) {
    match &mut rw(p).kind {
        Kind::Lever(_, st) => st.interaction_disables_stuck = v,
        Kind::Wheel(_, st) => st.interaction_disables_stuck = v,
        Kind::Multi(_, st, _) => st.interaction_disables_stuck = v,
        _ => {}
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_set_angle(
    p: *mut PropRs,
    x: f32,
    auto_move: bool,
    sink: *const Sink,
) {
    if let Kind::Wheel(pa, st) = &mut rw(p).kind {
        let (pa, st) = (Pod::new(pa), Pod::new(st));
        with_ops(snk(sink), |ops| {
            wheel::set_angle(st.m(), pa.r(), x, auto_move, ops)
        });
    }
}

/// Wheel angle, minimum limit and maximum limit.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_wheel(p: *mut PropRs, out: *mut f32) {
    if let Kind::Wheel(pa, st) = &rw(p).kind {
        // SAFETY: caller contract: `out` holds three floats.
        unsafe {
            out.write(st.angle);
            out.add(1).write(pa.min_limit);
            out.add(2).write(pa.max_limit);
        }
    }
}

/// String slot `i`: emotion desc cat, desc entry, text cat, text entry, sound, oil fill, oil
/// empty; lever and wheel min sound, max sound, stuck sound; multi change sound, stuck sound,
/// change callback.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_str(p: *mut PropRs, i: i32, n: *mut usize) -> *const u8 {
    let v = usize::try_from(i)
        .ok()
        .and_then(|i| rw(p).strs.0.get(i))
        .map_or(&[][..], Vec::as_slice);
    // SAFETY: caller contract: `n` is writable.
    unsafe { *n = v.len() };
    v.as_ptr()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_set_str(p: *mut PropRs, i: i32, s: *const u8, n: usize) {
    let v = if n == 0 {
        &[][..]
    } else {
        // SAFETY: caller contract: `s` holds `n` bytes.
        unsafe { std::slice::from_raw_parts(s, n) }
    };
    if let Some(d) = usize::try_from(i)
        .ok()
        .and_then(|i| rw(p).strs.0.get_mut(i))
    {
        *d = v.to_vec();
    }
}

const LEVER_SAVE: &[u8] = b"cLuxProp_Lever_SaveData";
const WHEEL_SAVE: &[u8] = b"cLuxProp_Wheel_SaveData";
const MULTI_SAVE: &[u8] = b"cLuxProp_MultiSlider_SaveData";
const ITEM_SAVE: &[u8] = b"cLuxProp_Item_SaveData";

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_save(p: *mut PropRs, d: *mut u8) {
    // SAFETY: caller contract: `d` is the save data of the prop's kind.
    unsafe {
        match &rw(p).kind {
            Kind::Button(b) => sv::ohpl_a8_button_save(b, d),
            Kind::Photocell(c) => sv::ohpl_a8_photocell_save(c, d),
            Kind::Oil(o) => sv::ohpl_a8_oil_save(o, d),
            Kind::Emotion | Kind::Chest(_) => {}
            Kind::Move(_, st) => {
                sv::put(d, MOVE_SAVE, b"mvAngularOffsetPos", st.angular_offset_pos);
                sv::put(
                    d,
                    MOVE_SAVE,
                    b"mbUseAngularLocalOffset",
                    st.use_angular_local_offset,
                );
                sv::put(
                    d,
                    MOVE_SAVE,
                    b"mbAutoMoveReachedGoal",
                    st.auto_move_reached_goal,
                );
            }
            Kind::Door(s) => sv::ohpl_a8_door_save(s, d),
            Kind::Item(it) => {
                sv::put(d, ITEM_SAVE, b"mlSpawnContainerID", it.spawn_container);
                sv::put(d, ITEM_SAVE, b"mfAmount", it.amount);
            }
            Kind::Lever(pa, st) => {
                sv::put(d, LEVER_SAVE, b"mlCurrentState", st.current_state);
                sv::put(d, LEVER_SAVE, b"mlStuckState", st.stuck_state);
                sv::put(
                    d,
                    LEVER_SAVE,
                    b"mbInteractionDisablesStuck",
                    st.interaction_disables_stuck,
                );
                sv::put(
                    d,
                    LEVER_SAVE,
                    b"mfMiddleAngleAmount",
                    pa.middle_angle_amount,
                );
                sv::put(d, LEVER_SAVE, b"mbAutoMoveToAngle", pa.auto_move_to_angle);
                sv::put(d, LEVER_SAVE, b"mlAutoMoveGoal", pa.auto_move_goal);
            }
            Kind::Wheel(pa, st) => {
                sv::put(d, WHEEL_SAVE, b"mfAngle", st.angle);
                sv::put(d, WHEEL_SAVE, b"mfPrevAngle", st.prev_angle);
                sv::put(d, WHEEL_SAVE, b"mfLastToMin", st.last_to_min);
                sv::put(d, WHEEL_SAVE, b"mfLastToMax", st.last_to_max);
                sv::put(d, WHEEL_SAVE, b"mlCurrentState", st.current_state);
                sv::put(d, WHEEL_SAVE, b"mlStuckState", st.stuck_state);
                sv::put(d, WHEEL_SAVE, b"mfJointAngle", st.joint_angle);
                sv::put(d, WHEEL_SAVE, b"mfPrevJointAngle", st.prev_joint_angle);
                sv::put(d, WHEEL_SAVE, b"mbAutoMoving", st.auto_moving);
                sv::put(d, WHEEL_SAVE, b"mfAutoMoveGoal", st.auto_move_goal);
                sv::put(d, WHEEL_SAVE, b"mfMinLimit", pa.min_limit);
                sv::put(d, WHEEL_SAVE, b"mfMaxLimit", pa.max_limit);
                sv::put(d, WHEEL_SAVE, b"mbMinLimitStuck", pa.min_limit_stuck);
                sv::put(d, WHEEL_SAVE, b"mbMaxLimitStuck", pa.max_limit_stuck);
                sv::put(d, WHEEL_SAVE, b"mlSpinDir", pa.spin_dir);
                sv::put(
                    d,
                    WHEEL_SAVE,
                    b"mbInteractionDisablesStuck",
                    st.interaction_disables_stuck,
                );
            }
            Kind::Multi(_, st, _) => {
                sv::put(d, MULTI_SAVE, b"mlCurrentState", st.current_state);
                sv::put(d, MULTI_SAVE, b"mlStuckState", st.stuck_state);
                sv::put(
                    d,
                    MULTI_SAVE,
                    b"mbInteractionDisablesStuck",
                    st.interaction_disables_stuck,
                );
            }
        }
    }
}

/// `LoadFromSaveData` in two phases around the stuck state, which C++ sets through
/// `ohpl_prs_set_stuck` (it runs ops). Phase 0 returns the stored stuck state of the lever,
/// wheel and multi slider, else `i32::MIN`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_load(p: *mut PropRs, d: *mut u8, phase: i32) -> i32 {
    // SAFETY: caller contract: `d` is the save data of the prop's kind.
    unsafe {
        match (&mut rw(p).kind, phase) {
            (Kind::Button(b), 0) => sv::ohpl_a8_button_load(b, d),
            (Kind::Photocell(c), 0) => sv::ohpl_a8_photocell_load(c, d),
            (Kind::Oil(o), 0) => sv::ohpl_a8_oil_load(o, d),
            (Kind::Door(s), 0) => sv::ohpl_a8_door_load(s, d),
            (Kind::Move(pa, st), 0) => {
                let pos: Vector3f = sv::get(d, MOVE_SAVE, b"mvAngularOffsetPos");
                st.use_angular_local_offset = sv::get(d, MOVE_SAVE, b"mbUseAngularLocalOffset");
                st.auto_move_reached_goal = sv::get(d, MOVE_SAVE, b"mbAutoMoveReachedGoal");
                moveobject::set_angular_offset(st, pa, pos);
            }
            (Kind::Item(it), 0) => {
                it.spawn_container = sv::get(d, ITEM_SAVE, b"mlSpawnContainerID");
                it.amount = sv::get(d, ITEM_SAVE, b"mfAmount");
            }
            (Kind::Lever(_, st), 0) => {
                st.current_state = sv::get(d, LEVER_SAVE, b"mlCurrentState");
                return sv::get(d, LEVER_SAVE, b"mlStuckState");
            }
            (Kind::Lever(pa, st), _) => {
                st.interaction_disables_stuck =
                    sv::get(d, LEVER_SAVE, b"mbInteractionDisablesStuck");
                pa.middle_angle_amount = sv::get(d, LEVER_SAVE, b"mfMiddleAngleAmount");
                pa.auto_move_to_angle = sv::get(d, LEVER_SAVE, b"mbAutoMoveToAngle");
                pa.auto_move_goal = sv::get(d, LEVER_SAVE, b"mlAutoMoveGoal");
            }
            (Kind::Wheel(pa, st), 0) => {
                st.angle = sv::get(d, WHEEL_SAVE, b"mfAngle");
                st.prev_angle = sv::get(d, WHEEL_SAVE, b"mfPrevAngle");
                st.last_to_min = sv::get(d, WHEEL_SAVE, b"mfLastToMin");
                st.last_to_max = sv::get(d, WHEEL_SAVE, b"mfLastToMax");
                st.current_state = sv::get(d, WHEEL_SAVE, b"mlCurrentState");
                st.joint_angle = sv::get(d, WHEEL_SAVE, b"mfJointAngle");
                st.prev_joint_angle = sv::get(d, WHEEL_SAVE, b"mfPrevJointAngle");
                st.auto_moving = sv::get(d, WHEEL_SAVE, b"mbAutoMoving");
                st.auto_move_goal = sv::get(d, WHEEL_SAVE, b"mfAutoMoveGoal");
                pa.min_limit = sv::get(d, WHEEL_SAVE, b"mfMinLimit");
                pa.max_limit = sv::get(d, WHEEL_SAVE, b"mfMaxLimit");
                pa.min_limit_stuck = sv::get(d, WHEEL_SAVE, b"mbMinLimitStuck");
                pa.max_limit_stuck = sv::get(d, WHEEL_SAVE, b"mbMaxLimitStuck");
                pa.spin_dir = sv::get(d, WHEEL_SAVE, b"mlSpinDir");
                st.interaction_disables_stuck =
                    sv::get(d, WHEEL_SAVE, b"mbInteractionDisablesStuck");
                return sv::get(d, WHEEL_SAVE, b"mlStuckState");
            }
            (Kind::Multi(_, st, _), 0) => {
                st.current_state = sv::get(d, MULTI_SAVE, b"mlCurrentState");
                return sv::get(d, MULTI_SAVE, b"mlStuckState");
            }
            (Kind::Multi(_, st, _), _) => {
                st.interaction_disables_stuck =
                    sv::get(d, MULTI_SAVE, b"mbInteractionDisablesStuck");
            }
            _ => {}
        }
    }
    NO_STUCK
}
