use super::driver::{Arg, Contact, Gui, Text};
use super::logic::{self, GuiGate};
use super::names::Names;
use super::natives::{core_at, ent_at, host, script_engine};
use super::procanim;
use crate::engine_api::body::Body;
use crate::engine_api::char::Char;
use crate::engine_api::ent::Ent;
use crate::math::{add3, fma, len3, mul3, normalized, sub3, translation, v3};
use crate::resources::vars::{Vars, vars};
use crate::somalux::s5c_game::ohpl_s5c_game_interact_distance;
use crate::somalux::s5d_player::ohpl_s5d_body;
use crate::somalux::s9_map::map_time;
use crate::somascript::s2_as::Prop;
use crate::somaui::ffi_s8d as imgui;
use crate::types::{Matrixf, Vector3f};
use std::ffi::c_void;
use std::sync::{Mutex, PoisonError};

const ON_GUI_FUNC: usize = 13;

type Queue<T> = Mutex<Vec<(usize, T)>>;

struct Collision {
    ent: usize,
    body: usize,
    other: usize,
    contact: Contact,
}

static BREAKS: Queue<usize> = Mutex::new(Vec::new());
static COLLISIONS: Queue<Collision> = Mutex::new(Vec::new());

fn queue<T>(q: &Queue<T>, map: usize, item: T) {
    q.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push((map, item));
}

fn take_queued<T>(q: &Queue<T>, map: usize) -> Vec<T> {
    q.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .extract_if(.., |(m, _)| *m == map)
        .map(|(_, item)| item)
        .collect()
}

fn vars_of<'a>(ent: *mut c_void, instance: bool) -> &'a Vars {
    unsafe { vars((host().vars)(ent, instance)) }
}

fn names_of<'a>(ent: *mut c_void) -> &'a mut Names {
    unsafe { &mut *(host().names)(ent) }
}

pub(super) fn script_call(ent: *mut c_void, decl: &str, args: &[Arg], ret: *mut bool) {
    let decl = Text::new(decl.as_bytes());
    unsafe { (host().call_entity)(ent, decl, args.as_ptr(), args.len(), ret) };
}

pub(super) fn max_interact_distance(ent: *mut c_void) -> f32 {
    let c = core_at(ent);
    logic::max_interact_distance(
        c.mfMaxInteractDistance,
        ohpl_s5c_game_interact_distance(c.meType),
    )
}

pub(crate) fn update_fades(ent: *mut c_void, dt: f32) {
    let mut e = ent_at(ent);
    e.update_effect_color(dt);
    e.update_liquid(dt);
}

pub(crate) fn update_gui(ent: *mut c_void, dt: f32) {
    let c = core_at(ent);
    logic::gui_fade_step(
        &mut c.mfGuiFade,
        &mut c.mfGuiFadeSpeed,
        &mut c.mbGuiActive,
        dt,
    );
    let mut g = Gui {
        imgui: std::ptr::null_mut(),
        sub_mesh: std::ptr::null_mut(),
        sub_mesh_rendered: false,
    };
    unsafe {
        (host().update_gui_screen)(ent);
        (host().gui)(ent, &mut g);
    }
    let func = names_of(ent).str_at(ON_GUI_FUNC);
    let c = core_at(ent);
    if g.imgui.is_null() || !c.mbGuiActive || func.is_empty() || !c.mbActive {
        return;
    }
    let gate = GuiGate {
        focused: imgui::ohpl_s8d_script_input_focus() == g.imgui,
        fps: c.mfGuiFPS,
        update_out_of_view: c.mbGuiUpdateWhenOutOfView,
        has_sub_mesh: !g.sub_mesh.is_null(),
        sub_mesh_rendered: g.sub_mesh_rendered,
    };
    let Some(step) = logic::gui_gate(&gate, &mut c.mfGuiTimeAcc, &mut c.mbGuiDirty, dt) else {
        return;
    };
    c.mlGuiCalls += 1;
    let previous = imgui::ohpl_s8d_current();
    imgui::ohpl_s8d_set_current(g.imgui);
    imgui::ohpl_s8d_begin(g.imgui, step);
    call_on_gui(ent, func, step);
    imgui::ohpl_s8d_end(g.imgui);
    imgui::ohpl_s8d_set_current(previous);
}

fn call_on_gui(ent: *mut c_void, func: &[u8], step: f32) {
    let map = unsafe { (host().map_or_current)(ent) };
    if map == 0 {
        return;
    }
    let name = names_of(ent).name().to_vec();
    let args = [Arg::string(&name), Arg::float(step)];
    map_call(map, func, b"(const tString&in, float)", &args);
}

fn map_call(map: usize, func: &[u8], params: &[u8], args: &[Arg]) {
    let decl = [b"void ", func, params].concat();
    unsafe { (host().call_map)(map, Text::new(&decl), args.as_ptr(), args.len()) };
}

pub(super) fn play_proc_animation(
    ent: *mut c_void,
    name: &[u8],
    length: f32,
    looping: bool,
    amount_fade: f32,
    speed_fade: f32,
) {
    for a in names_of(ent).procs.iter_mut().filter(|a| a.name == name) {
        a.state.play(length, looping, amount_fade, speed_fade);
        core_at(ent).mbProcDirty = true;
    }
}

pub(crate) fn update_proc_animations(ent: *mut c_void, dt: f32) {
    if !core_at(ent).mbProcDirty {
        return;
    }
    let (dirty, matrices) = procanim::update(&mut names_of(ent).procs, dt);
    core_at(ent).mbProcDirty = dirty;
    for (sub, m) in matrices {
        unsafe { Ent::from_entity(sub) }.set_matrix(&m);
    }
}

pub(super) fn can_interact(ent: *mut c_void, kind: i32, body: *mut c_void) -> bool {
    let mut ret = false;
    script_call(
        ent,
        "bool CanInteract(int alType, iPhysicsBody@ apBody)",
        &[Arg::int(kind), Arg::address(body)],
        &mut ret,
    );
    ret
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_can_interact(
    ent: *mut c_void,
    kind: i32,
    body: *mut c_void,
) -> bool {
    can_interact(ent, kind, body)
}

pub(super) fn collides_with_player(ent: *mut c_void) -> bool {
    let h = host();
    let map = unsafe { (h.map_or_current)(ent) };
    if map == 0 || !core_at(ent).mbActive {
        return false;
    }
    let player = unsafe { &*(h.roster)(map) }.by_name(b"Player");
    player != 0 && unsafe { (h.entities_collide)(ent, player as *mut c_void) }
}

pub(super) fn collides_with_entity(ent: *mut c_void, other: *mut c_void) -> bool {
    if other.is_null() || !core_at(ent).mbActive {
        return false;
    }
    let h = host();
    if names_of(other).name() == b"Player" {
        return collides_with_player(ent);
    }
    unsafe { (h.entities_collide)(ent, other) }
}

pub(super) fn collides_with_character(ent: *mut c_void, body: *mut c_void) -> bool {
    let Some(b) = (unsafe { Char::from_body(body as usize) }) else {
        return false;
    };
    if !core_at(ent).mbActive {
        return false;
    }
    if body == ohpl_s5d_body() {
        return collides_with_player(ent);
    }
    let half = mul3(b.size(), 0.5);
    let (min, max) = (sub3(b.position(), half), add3(b.position(), half));
    unsafe { (host().box_collides)(ent, &min, &max) }
}

pub(crate) fn set_health(ent: *mut c_void, health: f32) {
    core_at(ent).mfHealth = health;
    script_call(ent, "void OnHealthChange()", &[], std::ptr::null_mut());
    let disabled = vars_of(ent, true).get_bool(b"DisableBreakable", false);
    if logic::health_breaks(core_at(ent).mfHealth, disabled) {
        break_entity(ent);
    }
}

pub(super) fn give_damage(
    ent: *mut c_void,
    amount: f32,
    strength: i32,
    kind: &[u8],
    source: &[u8],
) {
    let toughness = vars_of(ent, false).get_int(b"Toughness", 0);
    let amount = logic::damage_amount(amount, strength, toughness);
    set_health(ent, core_at(ent).mfHealth - amount);
    script_call(
        ent,
        "void GiveDamage(float, int, const tString&in, const tString&in)",
        &[
            Arg::float(amount),
            Arg::int(strength),
            Arg::string(kind),
            Arg::string(source),
        ],
        std::ptr::null_mut(),
    );
}

pub(super) fn break_entity(ent: *mut c_void) {
    let map = unsafe { (host().map_or_current)(ent) };
    let c = core_at(ent);
    if c.mbBroken || map == 0 {
        return;
    }
    c.mbBroken = true;
    queue(&BREAKS, map, ent as usize);
}

pub(super) fn add_body_callback(ent: *mut c_void) {
    let h = host();
    let start = match unsafe { (h.own_map)(ent) } {
        0 => 0.0,
        map => map_time(map),
    };
    if !unsafe { (h.arm_contacts)(ent, start) } {
        return;
    }
    let callback = unsafe { (h.break_callback)(ent) };
    for b in bodies(ent) {
        b.add_callback(callback);
    }
}

pub(super) fn make_breakable(ent: *mut c_void) {
    core_at(ent).mbBreakable = true;
    add_body_callback(ent);
}

pub(super) fn set_script_collision(ent: *mut c_void, on: bool) {
    core_at(ent).mbScriptCollision = on;
    if on {
        add_body_callback(ent);
    }
}

pub(crate) unsafe extern "C" fn collide_from_contact(
    ent: *mut c_void,
    body: *mut c_void,
    other: *mut c_void,
    contact: *const Contact,
    armed_at: f64,
) {
    let map = unsafe { (host().map_or_current)(ent) };
    let contact = unsafe { *contact };
    if map != 0 && core_at(ent).mbScriptCollision {
        let hit = Collision {
            ent: ent as usize,
            body: body as usize,
            other: other as usize,
            contact,
        };
        queue(&COLLISIONS, map, hit);
    }
    let c = core_at(ent);
    let gate = logic::break_gate(
        c.mbBreakable,
        c.mbBroken,
        c.mbActive,
        contact.normal_speed,
        map != 0,
        map_time(map),
        armed_at,
    );
    if !gate {
        return;
    }
    let (body, other) = unsafe {
        (
            Body::from_entity(body as usize),
            Body::from_entity(other as usize),
        )
    };
    let exceeds = logic::break_energy_exceeds(
        contact.normal_speed,
        body.mass(),
        other.mass(),
        len3(body.velocity_at(contact.position)),
        len3(other.velocity_at(contact.position)),
        vars_of(ent, false).get_float(b"BreakMinEnergy", 1000.0),
    );
    if exceeds {
        break_entity(ent);
    }
}

unsafe fn write_contact(contact: &Contact, props: &[Prop], out: *mut c_void) {
    for p in props {
        let (n, v) = (contact.normal, contact.position);
        let field: &[f32] = match p.name.as_slice() {
            b"mfMaxContactNormalSpeed" => &[contact.normal_speed],
            b"mfMaxContactTangentSpeed" => &[contact.tangent_speed],
            b"mvContactNormal" => &[n.x, n.y, n.z],
            b"mvContactPosition" => &[v.x, v.y, v.z],
            _ => continue,
        };
        let at = out.wrapping_byte_offset(p.offset as isize).cast::<f32>();
        unsafe { std::ptr::copy_nonoverlapping(field.as_ptr(), at, field.len()) };
    }
}

fn on_physics_collision(hit: &Collision) {
    let ent = hit.ent as *mut c_void;
    let c = core_at(ent);
    if !c.mbScriptCollision || !c.mbActive {
        return;
    }
    let engine = script_engine();
    let Some(ty) = engine.type_by_name(b"cPhysicsContactData") else {
        return;
    };
    let data = engine.create_object(ty);
    if data.is_null() {
        return;
    }
    unsafe { write_contact(&hit.contact, &ty.props(), data) };
    script_call(
        ent,
        "void OnPhysicsCollision(iPhysicsBody @apBody, iPhysicsBody @apCollideBody, cPhysicsContactData&in apContactData)",
        &[
            Arg::address(hit.body as *mut c_void),
            Arg::address(hit.other as *mut c_void),
            Arg::address(data),
        ],
        std::ptr::null_mut(),
    );
    engine.release_object(data, ty);
}

pub(crate) fn flush_pending(map: usize) {
    for hit in take_queued(&COLLISIONS, map) {
        on_physics_collision(&hit);
    }
    for ent in take_queued(&BREAKS, map) {
        do_break(ent as *mut c_void);
    }
}

fn bodies(ent: *mut c_void) -> Vec<Body> {
    let mut n = 0;
    unsafe {
        let p = (host().bodies)(ent, &mut n);
        crate::string_ffi::units(p, n)
            .iter()
            .map(|&b| Body::from_entity(b))
            .collect()
    }
}

fn text<'a>(v: &'a Vars, name: &[u8]) -> &'a [u8] {
    v.get(name).unwrap_or_default()
}

fn break_impulse(centre: Vector3f, from: Vector3f, impulse: f32, vel: Vector3f) -> Vector3f {
    let d = normalized(sub3(centre, from));
    v3(
        fma(d.x, impulse, vel.x),
        fma(d.y, impulse, vel.y),
        fma(d.z, impulse, vel.z),
    )
}

fn replace_with_broken(map: usize, ent: *mut c_void, file: &[u8], vel: Vector3f, m: &Matrixf) {
    let impulse = vars_of(ent, false).get_float(b"BreakImpulse", 3.0);
    let name = [names_of(ent).name(), b"_broken"].concat();
    let scale = core_at(ent).mvScale;
    let new = unsafe { (host().create_entity)(map, Text::new(&name), Text::new(file), m, &scale) };
    if new.is_null() {
        return;
    }
    for b in bodies(new) {
        let centre = b.centre_of_mass_local();
        b.add_impulse(break_impulse(centre, translation(m), impulse, vel));
    }
}

fn break_bodies(map: usize, ent: *mut c_void, first: Body, all: &[Body]) {
    let v = vars_of(ent, false);
    let align = text(v, b"BreakEntityAlignBody");
    let aligned = [names_of(ent).name(), b"_", align].concat();
    let base = all
        .iter()
        .rfind(|b| !align.is_empty() && b.name() == aligned)
        .copied()
        .unwrap_or(first);
    let centre = base.local_matrix();
    let file = text(v, b"BreakEntity");
    if v.get_bool(b"BreakDestroyJoints", false) {
        unsafe { (host().break_joints)(ent) };
    } else if !file.is_empty() {
        replace_with_broken(map, ent, file, base.linear_velocity(), &centre);
    }
    let sound = text(v, b"BreakSound");
    if !sound.is_empty() {
        let name = [names_of(ent).name(), b"_BreakSound"].concat();
        unsafe { (host().play_sound)(map, Text::new(&name), Text::new(sound), &centre) };
    }
    let particles = text(v, b"BreakParticleSystem");
    if !particles.is_empty() {
        let name = [names_of(ent).name(), b"_BreakPS"].concat();
        unsafe { (host().play_particles)(map, Text::new(&name), Text::new(particles), &centre) };
    }
}

fn do_break(ent: *mut c_void) {
    let map = unsafe { (host().map_or_current)(ent) };
    if map == 0 {
        return;
    }
    let all = bodies(ent);
    let callback = unsafe { (host().break_callback)(ent) };
    for b in &all {
        b.remove_callback(callback);
    }
    if let Some(&first) = all.first() {
        break_bodies(map, ent, first, &all);
    }
    let func = text(vars_of(ent, true), b"OnBreakCallbackFunc");
    if !func.is_empty() {
        let name = names_of(ent).name().to_vec();
        map_call(map, func, b"(const tString &in)", &[Arg::string(&name)]);
    }
    unsafe { (host().destroy_entity)(map, ent) };
}

pub(crate) fn forget_map(map: usize) {
    take_queued(&COLLISIONS, map);
    take_queued(&BREAKS, map);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine_api::body::nt;
    use crate::engine_api::tests::fake_body;
    use crate::math::IDENTITY;
    use crate::physics::character::CharState;
    use crate::somaent::driver::tests::take;
    use crate::somaent::ent_core::Core;
    use crate::somaent::fake::{FakeEnt, spawn_next};
    use crate::somaent::names::ohpl_se_names_set;
    use crate::somaent::procanim::{TrackDef, ohpl_se_proc_add};
    use crate::somalux::roster::Roster;
    use crate::somalux::s5d_player;
    use crate::somalux::s9_map::advance_time;
    use crate::somaui::s8d::ImGui;
    use crate::somaui::s8d_tests::detached_im;

    const SCREEN: &str = "gui screen";

    fn screen_on_map(map: usize) -> (FakeEnt, &'static mut ImGui) {
        let im = detached_im();
        let mut e = FakeEnt::on_map(map);
        e.names.set_name(b"terminal");
        let func = b"OnGui";
        unsafe { ohpl_se_names_set(&mut *e.names, ON_GUI_FUNC, func.as_ptr(), func.len()) };
        e.imgui = std::ptr::from_mut(im) as usize;
        (e, im)
    }

    #[test]
    fn gui_runs_the_map_function_inside_its_own_imgui_frame() {
        let (mut e, im) = screen_on_map(106);
        let outer = detached_im();
        imgui::ohpl_s8d_set_current(outer);
        update_gui(e.ptr(), 0.5);
        let want = "map 106 void OnGui(const tString&in, float) 'terminal' 0.5 in Some(0.5)";
        assert_eq!(take(), [SCREEN, want]);
        assert_eq!(e.core.mlGuiCalls, 1);
        assert!(!im.first_run);
        assert!(std::ptr::eq(imgui::ohpl_s8d_current(), outer));
    }

    #[test]
    fn gui_fade_and_screen_run_without_an_imgui() {
        let (mut e, _) = screen_on_map(107);
        e.imgui = 0;
        e.core.mfGuiFadeSpeed = -1.0;
        update_gui(e.ptr(), 0.25);
        assert_eq!((e.core.mfGuiFade, e.core.mlGuiCalls), (0.75, 0));
        assert_eq!(take(), [SCREEN]);
    }

    #[test]
    fn gui_function_is_skipped_when_inactive_unnamed_or_faded_out() {
        let skips: [fn(&mut FakeEnt); 4] = [
            |e| e.core.mbActive = false,
            |e| e.core.mbGuiActive = false,
            |e| e.core.mfGuiFadeSpeed = -4.0,
            |e| *e.names = Names::default(),
        ];
        for skip in skips {
            let (mut e, _) = screen_on_map(108);
            skip(&mut e);
            update_gui(e.ptr(), 0.5);
            assert_eq!(e.core.mlGuiCalls, 0);
            assert_eq!(take(), [SCREEN]);
        }
    }

    #[test]
    fn gui_waits_for_its_rate_and_for_a_rendered_sub_mesh() {
        let (mut e, _) = screen_on_map(109);
        e.core.mbGuiDirty = false;
        e.core.mfGuiFPS = 2.0;
        update_gui(e.ptr(), 0.25);
        assert_eq!(e.core.mlGuiCalls, 0);
        update_gui(e.ptr(), 0.25);
        assert_eq!(e.core.mlGuiCalls, 1);
        e.sub_mesh = 24;
        update_gui(e.ptr(), 0.5);
        assert_eq!(e.core.mlGuiCalls, 1);
        e.sub_mesh_rendered = true;
        update_gui(e.ptr(), 0.5);
        assert_eq!(e.core.mlGuiCalls, 2);
        take();
    }

    #[test]
    fn gui_without_a_map_still_runs_an_empty_frame() {
        let (mut e, im) = screen_on_map(0);
        update_gui(e.ptr(), 0.5);
        assert_eq!((e.core.mlGuiCalls, im.first_run), (1, false));
        assert_eq!(take(), [SCREEN]);
    }

    fn slide(sub: usize, max: f32, easing: &[u8]) -> TrackDef {
        let mut base = IDENTITY;
        base.m[0][3] = 1.0;
        TrackDef {
            sub,
            base,
            rotate: false,
            reverse: false,
            axes: v3(1.0, 0.0, 0.0),
            min: 0.0,
            max,
            cycles: 1,
            easing: Text::new(easing),
        }
    }

    fn add_anim(e: &mut FakeEnt, name: &[u8], tracks: &[TrackDef]) {
        let names = &raw mut *e.names;
        unsafe { ohpl_se_proc_add(names, Text::new(name), tracks.as_ptr(), tracks.len()) };
    }

    fn x_of(sub: usize) -> f32 {
        unsafe { Ent::from_entity(sub) }.local_position().x
    }

    #[test]
    fn proc_animation_moves_its_sub_meshes_until_it_ends() {
        let mut e = FakeEnt::new();
        let (lid, idle) = (fake_body("lid"), fake_body("idle"));
        add_anim(&mut e, b"open", &[slide(lid, 4.0, b"")]);
        add_anim(
            &mut e,
            b"other",
            &[slide(lid, 8.0, b""), slide(idle, 8.0, b"")],
        );
        play_proc_animation(e.ptr(), b"missing", 1.0, false, 0.0, 0.0);
        update_proc_animations(e.ptr(), 0.5);
        assert_eq!((x_of(lid), x_of(idle)), (0.0, 0.0));
        play_proc_animation(e.ptr(), b"open", 1.0, false, 0.0, 0.0);
        update_proc_animations(e.ptr(), 0.5);
        assert_eq!((x_of(lid), x_of(idle)), (3.0, 1.0));
        assert!(e.core.mbProcDirty);
        update_proc_animations(e.ptr(), 0.5);
        assert_eq!(x_of(lid), 5.0);
        assert!(!e.core.mbProcDirty);
    }

    #[test]
    fn active_proc_animations_stack_on_a_shared_sub_mesh() {
        let mut e = FakeEnt::new();
        let lid = fake_body("lid");
        add_anim(&mut e, b"a", &[slide(lid, 4.0, b"")]);
        add_anim(&mut e, b"a", &[slide(lid, 2.0, b"sineinout")]);
        play_proc_animation(e.ptr(), b"a", 1.0, false, 0.0, 0.0);
        update_proc_animations(e.ptr(), 0.25);
        assert!((x_of(lid) - 2.292_893).abs() < 1e-5);
    }

    #[test]
    fn can_interact_returns_the_script_answer() {
        let mut e = FakeEnt::new();
        let body = 9 as *mut c_void;
        assert!(!can_interact(e.ptr(), 3, body));
        e.can_interact = true;
        assert!(can_interact(e.ptr(), 3, body));
        let want = "call bool CanInteract(int alType, iPhysicsBody@ apBody) 3 @9";
        assert_eq!(take(), [want; 2]);
    }

    #[test]
    fn script_call_passes_every_argument_kind_without_a_return_slot() {
        let mut e = FakeEnt::new();
        let args = [Arg::float(0.5), Arg::string(b"door")];
        script_call(e.ptr(), "void F(float, S)", &args, std::ptr::null_mut());
        assert_eq!(take(), ["call void F(float, S) 0.5 'door'"]);
    }

    #[test]
    fn own_interact_distance_wins_over_the_default() {
        let mut e = FakeEnt::new();
        e.core.mfMaxInteractDistance = 1.25;
        assert_eq!(max_interact_distance(e.ptr()), 1.25);
        e.core.mfMaxInteractDistance = 0.0;
        assert_eq!(max_interact_distance(e.ptr()), 2.0);
    }

    #[test]
    fn health_at_zero_breaks_once_and_only_on_its_own_map() {
        let (mut e, mut other) = (FakeEnt::on_map(101), FakeEnt::on_map(102));
        set_health(e.ptr(), 0.0);
        set_health(e.ptr(), -1.0);
        set_health(other.ptr(), 5.0);
        assert!(e.core.mbBroken && !other.core.mbBroken);
        assert_eq!(take(), ["call void OnHealthChange()"; 3]);
        flush_pending(102);
        assert!(take().is_empty());
        flush_pending(101);
        flush_pending(101);
        assert_eq!(take(), ["destroy 101 "]);
    }

    #[test]
    fn disabled_breakable_survives_zero_health() {
        let mut e = FakeEnt::on_map(103);
        e.instance.set(b"DisableBreakable", b"true");
        set_health(e.ptr(), 0.0);
        assert!(!e.core.mbBroken);
    }

    #[test]
    fn damage_is_scaled_by_toughness_and_reported_to_the_script() {
        let mut e = FakeEnt::on_map(104);
        e.core.mfHealth = 100.0;
        e.vars.set(b"Toughness", b"2");
        give_damage(e.ptr(), 10.0, 1, b"Slash", b"Knife");
        assert_eq!(e.core.mfHealth, 95.0);
        let want = "call void GiveDamage(float, int, const tString&in, const tString&in) 5 1 'Slash' 'Knife'";
        assert_eq!(take(), ["call void OnHealthChange()", want]);
    }

    #[test]
    fn entity_without_a_map_does_not_break() {
        let mut e = FakeEnt::new();
        break_entity(e.ptr());
        assert!(!e.core.mbBroken);
    }

    #[test]
    fn a_freed_map_drops_its_breaks() {
        let mut e = FakeEnt::on_map(105);
        break_entity(e.ptr());
        assert!(e.core.mbBroken);
        crate::somalux::s9_map::ohpl_s9_map_free(105);
        flush_pending(105);
        assert!(take().is_empty());
    }

    fn breakable(name: &str, map: usize, vars: &[(&str, &str)]) -> FakeEnt {
        let mut e = FakeEnt::on_map(map);
        e.names.set_name(name.as_bytes());
        for (k, v) in vars {
            e.vars.set(k.as_bytes(), v.as_bytes());
        }
        nt::take();
        e
    }

    fn body_at(name: &str, x: f32, y: f32) -> usize {
        let b = fake_body(name);
        unsafe { Body::from_entity(b) }.set_position(v3(x, y, 0.0));
        b
    }

    #[test]
    fn break_spawns_the_broken_entity_at_the_aligned_body() {
        let vars = [
            ("BreakEntityAlignBody", "b"),
            ("BreakEntity", "vase_broken.ent"),
            ("BreakImpulse", "2"),
            ("BreakSound", "smash"),
            ("BreakParticleSystem", "dust"),
        ];
        let mut e = breakable("vase", 110, &vars);
        e.core.mvScale = v3(1.5, 1.5, 1.5);
        e.bodies = vec![fake_body("vase_a"), body_at("vase_b", 0.0, 7.0)];
        e.instance.set(b"OnBreakCallbackFunc", b"OnVase");
        let mut pieces = FakeEnt::on_map(110);
        pieces.bodies = vec![body_at("piece", 3.0, 7.0)];
        spawn_next(&mut pieces);
        break_entity(e.ptr());
        flush_pending(110);
        let want = [
            "create 110 vase_broken vase_broken.ent at 7 scale 1.5",
            "sound 110 vase_BreakSound smash at 7",
            "particles 110 vase_BreakPS dust at 7",
            "map 110 void OnVase(const tString &in) 'vase' in None",
            "destroy 110 vase",
        ];
        assert_eq!(take(), want);
        let removed = "remove callback 77";
        assert_eq!(nt::take(), [removed, removed, "impulse 2 0 0"]);
    }

    #[test]
    fn break_without_a_matching_align_body_uses_the_first_body() {
        let vars = [("BreakEntityAlignBody", "x"), ("BreakSound", "smash")];
        let mut e = breakable("vase", 111, &vars);
        e.bodies = vec![body_at("vase_a", 0.0, 4.0), body_at("vase_b", 0.0, 7.0)];
        break_entity(e.ptr());
        flush_pending(111);
        let sound = "sound 111 vase_BreakSound smash at 4";
        assert_eq!(take(), [sound, "destroy 111 vase"]);
    }

    #[test]
    fn joint_break_replaces_the_broken_entity() {
        let vars = [("BreakDestroyJoints", "true"), ("BreakEntity", "x.ent")];
        let mut e = breakable("chain", 112, &vars);
        e.bodies = vec![fake_body("chain_a")];
        break_entity(e.ptr());
        flush_pending(112);
        assert_eq!(take(), ["break joints", "destroy 112 chain"]);
    }

    #[test]
    fn broken_pieces_fly_outwards_on_top_of_the_velocity() {
        let got = break_impulse(
            v3(1.0, 5.0, 0.0),
            v3(1.0, 1.0, 0.0),
            3.0,
            v3(0.5, 1.0, -2.0),
        );
        assert_eq!(got, v3(0.5, 4.0, -2.0));
    }

    #[test]
    fn bodies_get_the_callback_once_with_the_time_of_the_own_map() {
        advance_time(113, 2.5);
        let mut e = breakable("vase", 113, &[]);
        e.own_map = 113;
        e.bodies = vec![fake_body("a"), fake_body("b")];
        make_breakable(e.ptr());
        assert!(e.core.mbBreakable);
        advance_time(113, 1.0);
        make_breakable(e.ptr());
        assert_eq!(e.armed_at, Some(2.5));
        assert_eq!(nt::take(), ["add callback 77"; 2]);

        let mut loading = breakable("vase", 113, &[]);
        make_breakable(loading.ptr());
        assert_eq!(loading.armed_at, Some(0.0));
        take();
    }

    const CONTACT: Contact = Contact {
        normal_speed: 1.0,
        tangent_speed: 2.0,
        normal: v3(3.0, 4.0, 5.0),
        position: v3(6.0, 7.0, 8.0),
        force: v3(9.0, 9.0, 9.0),
    };

    fn hit(e: &mut FakeEnt, body: usize) {
        let (body, other) = (body as *mut c_void, 3 as *mut c_void);
        unsafe { collide_from_contact(e.ptr(), body, other, &CONTACT, 0.0) };
    }

    fn moving_body(mass: f32, speed: f32) -> usize {
        let b = fake_body("b");
        let motion = nt::Motion {
            mass,
            velocity: v3(speed, 0.0, 0.0),
            ..Default::default()
        };
        nt::set_motion(unsafe { Body::from_entity(b) }.state(), motion);
        b
    }

    fn breaks(map: usize, min_energy: &str, armed_at: f64, mine: f32, theirs: f32) -> bool {
        let mut e = breakable("vase", map, &[("BreakMinEnergy", min_energy)]);
        e.core.mbActive = true;
        e.core.mbBreakable = true;
        let body = moving_body(10.0, mine) as *mut c_void;
        let other = moving_body(2.0, theirs) as *mut c_void;
        let contact = Contact {
            normal_speed: 2.0,
            ..CONTACT
        };
        unsafe { collide_from_contact(e.ptr(), body, other, &contact, armed_at) };
        crate::somalux::s9_map::ohpl_s9_map_free(map);
        e.core.mbBroken
    }

    #[test]
    fn contact_breaks_above_the_minimum_energy_of_the_faster_body() {
        let hit = |map, min, mine, theirs| {
            advance_time(map, 1.0);
            breaks(map, min, 0.0, mine, theirs)
        };
        assert!(hit(120, "19", 0.0, 0.0));
        assert!(!hit(121, "21", 0.0, 0.0));
        assert!(!hit(122, "5", 0.0, 1.0));
        assert!(hit(123, "19", 1.0, 0.0));
    }

    #[test]
    fn contact_breaks_only_half_a_second_after_arming() {
        advance_time(124, 1.0);
        assert!(!breaks(124, "1", 0.5, 0.0, 0.0));
        advance_time(125, 1.25);
        assert!(breaks(125, "1", 0.5, 0.0, 0.0));
    }

    fn script_collider(map: usize) -> FakeEnt {
        let mut e = FakeEnt::on_map(map);
        e.core.mbActive = true;
        e.core.mbScriptCollision = true;
        e
    }

    fn calls_to_bodies(log: &[String]) -> Vec<&str> {
        let bodies = |l: &String| l.starts_with("call void OnPhysicsCollision(");
        log.iter()
            .filter(|l| bodies(l))
            .filter_map(|l| l.split(" @").nth(3))
            .collect()
    }

    #[test]
    fn collision_passes_the_contact_by_script_property_name() {
        let mut e = script_collider(114);
        hit(&mut e, 2);
        assert!(take().is_empty());
        flush_pending(114);
        flush_pending(114);
        let log = take();
        assert_eq!(log.len(), 2);
        let decl = "call void OnPhysicsCollision(iPhysicsBody @apBody, iPhysicsBody @apCollideBody, cPhysicsContactData&in apContactData) @2 @3 @";
        assert!(log[0].starts_with(decl));
        let want = "release 5 [1.0, 6.0, 7.0, 8.0, 3.0, 4.0, 5.0, 2.0, -1.0, -1.0, -1.0]";
        assert_eq!(log[1], want);
    }

    #[test]
    fn collisions_run_in_order_before_the_breaks_of_the_same_map() {
        let (mut e, mut other) = (script_collider(115), script_collider(116));
        break_entity(e.ptr());
        hit(&mut e, 2);
        hit(&mut other, 4);
        hit(&mut e, 7);
        flush_pending(115);
        let log = take();
        assert_eq!(calls_to_bodies(&log), ["2", "7"]);
        assert_eq!(log.last().map(String::as_str), Some("destroy 115 "));
        flush_pending(116);
        assert_eq!(calls_to_bodies(&take()), ["4"]);
    }

    #[test]
    fn collisions_need_the_script_flag_a_map_and_an_active_entity() {
        let mut unmapped = script_collider(0);
        hit(&mut unmapped, 2);
        flush_pending(0);
        let mut silent = script_collider(117);
        silent.core.mbScriptCollision = false;
        hit(&mut silent, 2);
        silent.core.mbScriptCollision = true;
        flush_pending(117);
        assert!(take().is_empty());
        let changes: [fn(&mut Core); 2] = [|c| c.mbActive = false, |c| c.mbScriptCollision = false];
        for change in changes {
            let mut e = script_collider(117);
            hit(&mut e, 2);
            change(&mut e.core);
            flush_pending(117);
            assert!(take().is_empty());
        }
    }

    #[test]
    fn a_freed_map_drops_its_collisions() {
        let mut e = script_collider(118);
        hit(&mut e, 2);
        crate::somalux::s9_map::ohpl_s9_map_free(118);
        flush_pending(118);
        assert!(take().is_empty());
    }

    #[test]
    fn player_collision_needs_an_active_entity_and_a_player_on_the_map() {
        let (mut e, mut player) = (FakeEnt::named("door"), FakeEnt::named("Player"));
        let mut map = Roster::default();
        assert!(!collides_with_player(e.ptr()));
        e.map = &raw const map as usize;
        assert!(!collides_with_player(e.ptr()));
        player.join(&mut map);
        e.map = &raw const map as usize;
        assert!(take().is_empty());
        assert!(collides_with_player(e.ptr()));
        e.collides = false;
        assert!(!collides_with_player(e.ptr()));
        assert_eq!(take(), ["collide Player"; 2]);
        e.core.mbActive = false;
        assert!(!collides_with_player(e.ptr()));
        assert!(take().is_empty());
    }

    #[test]
    fn entity_collision_resolves_the_player_through_the_map() {
        let (mut e, mut other) = (FakeEnt::named("door"), FakeEnt::named("crate"));
        let mut player = FakeEnt::named("Player");
        assert!(collides_with_entity(e.ptr(), other.ptr()));
        assert_eq!(take(), ["collide crate"]);
        assert!(!collides_with_entity(e.ptr(), std::ptr::null_mut()));
        assert!(!collides_with_entity(e.ptr(), player.ptr()));
        e.core.mbActive = false;
        assert!(!collides_with_entity(e.ptr(), other.ptr()));
        assert!(take().is_empty());
    }

    #[test]
    fn character_collision_tests_the_body_box_or_the_player() {
        let mut state: Box<CharState> = Box::new(unsafe { std::mem::zeroed() });
        state.position = v3(1.0, 2.0, 3.0);
        state.size = v3(1.0, 2.0, 4.0);
        let mut body = [0, &raw const *state as usize];
        let body: *mut c_void = body.as_mut_ptr().cast();
        let mut e = FakeEnt::named("door");
        assert!(collides_with_character(e.ptr(), body));
        assert_eq!(take(), ["box 0.5 1 1 1.5 3 5"]);
        assert!(!collides_with_character(e.ptr(), std::ptr::null_mut()));

        s5d_player::new(1);
        s5d_player::set_body(body as usize);
        let (mut map, mut player) = (Roster::default(), FakeEnt::named("Player"));
        player.join(&mut map);
        e.map = &raw const map as usize;
        assert!(collides_with_character(e.ptr(), body));
        assert_eq!(take(), ["collide Player"]);
        s5d_player::free();

        e.core.mbActive = false;
        assert!(!collides_with_character(e.ptr(), body));
        assert!(take().is_empty());
    }
}
