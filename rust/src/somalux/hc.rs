use crate::engine::h22_hc::{Request, Response};
use crate::somaent::ent_core::Core;
use crate::somaent::names::Names;
use crate::somaui::{ffi_s8d, s8d, s8d_hud};
use crate::string::{float_to_string, int_to_string, token_to_float};
use std::cmp::Ordering;
use std::ffi::c_void;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::sync::atomic::{AtomicPtr, Ordering as AtomicOrdering};
use std::sync::{Mutex, MutexGuard, PoisonError};

type Sink = unsafe extern "C" fn(*mut c_void, *const u8, usize);
type HitCb =
    unsafe extern "C" fn(*mut c_void, f32, *const u8, usize, *const u8, usize, f32, i32, i32);
type BodyCb = unsafe extern "C" fn(*mut c_void, *const u8, usize, i32, i32, *const f32, *const f32);
type PhysCb = unsafe extern "C" fn(*mut c_void, *const u8, usize, i32, f32);
type StubCb = unsafe extern "C" fn(*mut c_void, i32, *const u8, usize);
type ProfCb = unsafe extern "C" fn(*mut c_void, f64, i32, *const u8, usize);
type KeySink = unsafe extern "C" fn(*mut c_void, *const u8, *const u8, usize);
type DataName = unsafe extern "C" fn(*mut c_void, *mut usize) -> *const u8;

#[repr(C)]
pub struct OhplSoSound {
    pub handler: *mut crate::sound::own::Handler,
    pub music_stream: *mut c_void,
    pub music_volume: f32,
    pub now: i32,
    pub has_world: bool,
}

#[repr(C)]
pub struct OhplSoPlayer {
    pub active: bool,
    pub has_body: bool,
    pub on_ground: bool,
    pub health: f32,
    pub feet: [f32; 3],
    pub yaw: f32,
    pub max_fwd: f32,
    pub state: *const u8,
    pub state_len: usize,
    pub move_state: *const u8,
    pub move_len: usize,
}

#[repr(C)]
pub struct OhplSoTexQuery {
    pub target: i32,
    pub light: *const u8,
    pub light_len: usize,
    pub has_light: bool,
    pub screen: *const u8,
    pub screen_len: usize,
    pub has_screen: bool,
    pub camera: *const u8,
    pub camera_len: usize,
    pub has_camera: bool,
}

#[repr(C)]
pub struct OhplSoTex {
    pub width: i32,
    pub height: i32,
    pub pixels: *const f32,
}

#[repr(C)]
pub struct OhplSoEnt {
    pub ent: usize,
    pub core: *const Core,
    pub names: *const Names,
    pub imgui: *mut s8d::ImGui,
    pub pos: [f32; 3],
    pub has_screen: bool,
    pub bv_min: [f32; 3],
    pub bv_max: [f32; 3],
    pub color_mul: [f32; 4],
}

#[repr(C)]
pub struct OhplSoHc {
    pub ctx: *mut c_void,
    pub camera: unsafe extern "C" fn(*mut c_void, *mut f32) -> bool,
    pub camera_set: unsafe extern "C" fn(*mut c_void, *const f32, *const f32, *const f32),
    pub fps: unsafe extern "C" fn(*mut c_void) -> f32,
    pub player: unsafe extern "C" fn(*mut c_void, *mut OhplSoPlayer) -> bool,
    pub texture: unsafe extern "C" fn(*mut c_void, *const OhplSoTexQuery, *mut OhplSoTex) -> i32,
    pub json:
        unsafe extern "C" fn(*mut c_void, i32, *const u8, usize, i32, Sink, *mut c_void) -> i32,
    pub set_light: unsafe extern "C" fn(*mut c_void, *const u8, usize, bool, i32) -> i32,
    pub render_setting: unsafe extern "C" fn(*mut c_void, i32, bool, f32) -> i32,
    pub raycast: unsafe extern "C" fn(
        *mut c_void,
        *const f32,
        *const f32,
        bool,
        bool,
        HitCb,
        BodyCb,
        *mut c_void,
    ) -> bool,
    pub bodies: unsafe extern "C" fn(*mut c_void, PhysCb, *mut c_void) -> bool,
    pub stubs: unsafe extern "C" fn(*mut c_void, StubCb, *mut c_void),
    pub profile: unsafe extern "C" fn(*mut c_void, bool, ProfCb, *mut c_void) -> bool,
    pub exec: unsafe extern "C" fn(
        *mut c_void,
        *const u8,
        usize,
        *const u8,
        usize,
        Sink,
        *mut c_void,
        Sink,
        *mut c_void,
    ) -> i32,
    pub nav:
        unsafe extern "C" fn(*mut c_void, bool, *const f32, *const f32, i32, Sink, *mut c_void),
    pub load_map: unsafe extern "C" fn(
        *mut c_void,
        *const u8,
        usize,
        *const f32,
        *const u8,
        usize,
        Sink,
        *mut c_void,
    ) -> bool,
    pub load_report: unsafe extern "C" fn(*mut c_void, Sink, *mut c_void),
    pub sound: unsafe extern "C" fn(*mut c_void, *mut OhplSoSound, KeySink, *mut c_void),
    pub sound_data_name: DataName,
    pub entity: unsafe extern "C" fn(
        *mut c_void,
        *const u8,
        usize,
        *mut OhplSoEnt,
        KeySink,
        *mut c_void,
    ) -> bool,
}

pub struct Camera {
    pub pos: [f32; 3],
    pub pitch: f32,
    pub yaw: f32,
    pub fov: f32,
}

pub struct Player {
    pub active: bool,
    pub state: Vec<u8>,
    pub move_state: Vec<u8>,
    pub health: f32,
    pub body: Option<Body>,
}

pub struct Body {
    pub feet: [f32; 3],
    pub yaw: f32,
    pub on_ground: bool,
    pub max_fwd: f32,
}

#[derive(Default)]
pub struct TexQuery<'a> {
    pub target: i32,
    pub light: Option<&'a [u8]>,
    pub screen: Option<&'a [u8]>,
    pub camera: Option<&'a [u8]>,
}

pub struct Tex<'a> {
    pub width: i32,
    pub height: i32,
    pub pixels: &'a [f32],
}

pub struct Hit {
    pub dist: f32,
    pub name: Vec<u8>,
    pub owner: Vec<u8>,
    pub mass: f32,
    pub collide: i32,
    pub character: i32,
}

pub struct BodyRow {
    pub name: Vec<u8>,
    pub active: i32,
    pub collide: i32,
    pub min: [f32; 3],
    pub max: [f32; 3],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BodyKind {
    Character,
    Static,
    Asleep,
    Awake,
}

pub struct Exec {
    pub ok: bool,
    pub error: Vec<u8>,
    pub output: Vec<u8>,
}

pub type ChannelReads = [f32; 18];

pub struct SoundRow {
    pub name: Vec<u8>,
    pub data: Vec<u8>,
    pub entry_type: u32,
    pub volume_mul: f32,
    pub channel: ChannelReads,
}

#[derive(Default)]
pub struct Sound {
    pub rows: Vec<SoundRow>,
    pub recent: Vec<u8>,
    pub listener: [f32; 3],
    pub entities: Option<Vec<Vec<u8>>>,
    pub now: i32,
    pub soundscape: Vec<u8>,
    pub events: Vec<u8>,
    pub music: Vec<u8>,
    pub music_volume: f32,
    pub music_stream: Option<ChannelReads>,
}

#[derive(Clone)]
pub struct Screen {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub color_mul: [f32; 4],
    pub material: Vec<u8>,
}

#[derive(Clone)]
pub struct EntGui {
    pub im: *mut s8d::ImGui,
    pub size: [f32; 3],
    pub mtx: [f32; 16],
}

#[derive(Clone)]
pub struct LuxEnt {
    pub core: Core,
    pub name: Vec<u8>,
    pub class: Vec<u8>,
    pub script: Vec<u8>,
    pub file: Vec<u8>,
    pub interact_callback: Vec<u8>,
    pub gui_func: Vec<u8>,
    pub collide: Vec<Vec<u8>>,
    pub pos: [f32; 3],
    pub agent: Vec<u8>,
    pub gui: Option<EntGui>,
    pub screen: Option<Screen>,
}

pub trait Host {
    fn entity(&self, name: &[u8]) -> Option<LuxEnt>;
    fn ui(&self) -> &dyn s8d::Host;
    fn sound(&self) -> Sound;
    fn camera(&self) -> Option<Camera>;
    fn camera_set(&self, pos: Option<[f32; 3]>, pitch: Option<f32>, yaw: Option<f32>);
    fn fps(&self) -> f32;
    fn player(&self) -> Option<Player>;
    fn texture(&self, q: &TexQuery) -> Result<Tex<'_>, i32>;
    fn json(&self, kind: i32, name: &[u8], n: i32) -> Result<Vec<u8>, i32>;
    fn set_light(&self, name: &[u8], visible: bool, shadows: Option<bool>) -> i32;
    fn render_setting(&self, id: i32, on: bool, value: f32) -> i32;
    fn raycast(
        &self,
        from: [f32; 3],
        to: [f32; 3],
        prefilter: bool,
        bodies: bool,
    ) -> Option<(Vec<Hit>, Vec<BodyRow>)>;
    fn bodies(&self) -> Option<Vec<(Vec<u8>, BodyKind, f32)>>;
    fn stubs(&self) -> Vec<(i32, Vec<u8>)>;
    fn profile(&self, on: bool) -> Option<Vec<(f64, i32, Vec<u8>)>>;
    fn exec(&self, code: &[u8], module: &[u8]) -> Option<Exec>;
    fn nav(&self, grid: bool, from: [f32; 3], to: [f32; 3], max: i32) -> Vec<u8>;
    fn load_map(&self, map: &[u8], pos: [f32; 3], pos_name: &[u8]) -> Result<(), Vec<u8>>;
    fn load_report(&self) -> Vec<u8>;
}

pub const JSON_WORLD: i32 = 0;
pub const JSON_RENDER: i32 = 1;
pub const JSON_ENTITY: i32 = 2;
pub const JSON_LIGHTS: i32 = 3;

unsafe extern "C" fn collect(ctx: *mut c_void, p: *const u8, n: usize) {
    unsafe { (*ctx.cast::<Vec<u8>>()).extend_from_slice(crate::ffi::slice(p, n)) }
}

unsafe extern "C" fn hit_row(
    ctx: *mut c_void,
    dist: f32,
    name: *const u8,
    nl: usize,
    owner: *const u8,
    ol: usize,
    mass: f32,
    collide: i32,
    character: i32,
) {
    unsafe {
        (*ctx.cast::<(Vec<Hit>, Vec<BodyRow>)>()).0.push(Hit {
            dist,
            name: crate::ffi::slice(name, nl).to_vec(),
            owner: crate::ffi::slice(owner, ol).to_vec(),
            mass,
            collide,
            character,
        });
    }
}

unsafe extern "C" fn body_row(
    ctx: *mut c_void,
    name: *const u8,
    nl: usize,
    active: i32,
    collide: i32,
    min: *const f32,
    max: *const f32,
) {
    unsafe {
        (*ctx.cast::<(Vec<Hit>, Vec<BodyRow>)>()).1.push(BodyRow {
            name: crate::ffi::slice(name, nl).to_vec(),
            active,
            collide,
            min: min.cast::<[f32; 3]>().read_unaligned(),
            max: max.cast::<[f32; 3]>().read_unaligned(),
        });
    }
}

unsafe extern "C" fn phys_row(ctx: *mut c_void, name: *const u8, nl: usize, kind: i32, speed: f32) {
    let kind = match kind {
        0 => BodyKind::Character,
        1 => BodyKind::Static,
        2 => BodyKind::Asleep,
        _ => BodyKind::Awake,
    };
    unsafe {
        (*ctx.cast::<Vec<(Vec<u8>, BodyKind, f32)>>()).push((
            crate::ffi::slice(name, nl).to_vec(),
            kind,
            speed,
        ));
    }
}

unsafe extern "C" fn stub_row(ctx: *mut c_void, count: i32, name: *const u8, nl: usize) {
    unsafe {
        (*ctx.cast::<Vec<(i32, Vec<u8>)>>()).push((count, crate::ffi::slice(name, nl).to_vec()))
    }
}

unsafe extern "C" fn prof_row(ctx: *mut c_void, secs: f64, calls: i32, name: *const u8, nl: usize) {
    unsafe {
        (*ctx.cast::<Vec<(f64, i32, Vec<u8>)>>()).push((
            secs,
            calls,
            crate::ffi::slice(name, nl).to_vec(),
        ))
    }
}

unsafe extern "C" fn sound_key(ctx: *mut c_void, key: *const u8, p: *const u8, n: usize) {
    let s = unsafe { &mut *ctx.cast::<Sound>() };
    let v = unsafe { crate::ffi::slice(p, n) }.to_vec();
    match unsafe { std::ffi::CStr::from_ptr(key.cast()) }.to_bytes() {
        b"entity" => s.entities.get_or_insert_with(Vec::new).push(v),
        b"soundscape" => s.soundscape = v,
        b"events" => s.events = v,
        _ => s.music = v,
    }
}

#[derive(Default)]
struct EntText {
    script: Vec<u8>,
    collide: Vec<Vec<u8>>,
    material: Vec<u8>,
}

unsafe extern "C" fn ent_key(ctx: *mut c_void, key: *const u8, p: *const u8, n: usize) {
    let t = unsafe { &mut *ctx.cast::<EntText>() };
    let v = unsafe { crate::ffi::slice(p, n) }.to_vec();
    match unsafe { std::ffi::CStr::from_ptr(key.cast()) }.to_bytes() {
        b"script" => t.script = v,
        b"collide" => t.collide.push(v),
        _ => t.material = v,
    }
}

struct CHost<'a>(&'a OhplSoHc);

impl CHost<'_> {
    fn text(&self, f: impl FnOnce(&OhplSoHc, Sink, *mut c_void)) -> Vec<u8> {
        let mut out = Vec::new();
        f(self.0, collect, std::ptr::from_mut(&mut out).cast());
        out
    }
}

impl Host for CHost<'_> {
    fn entity(&self, name: &[u8]) -> Option<LuxEnt> {
        const CLASS: usize = 1;
        const FILE: usize = 3;
        const INTERACT_CALLBACK: usize = 6;
        const ON_GUI_FUNC: usize = 13;
        let mut e: OhplSoEnt = unsafe { std::mem::zeroed() };
        let mut text = EntText::default();
        let found = unsafe {
            (self.0.entity)(
                self.0.ctx,
                name.as_ptr(),
                name.len(),
                &raw mut e,
                ent_key,
                (&raw mut text).cast(),
            )
        };
        if !found {
            return None;
        }
        let (core, names) = unsafe { (*e.core, &*e.names) };
        let gui = unsafe { e.imgui.as_ref() }.map(|im| {
            let (size, mtx) = crate::gui::g1_set::placement_3d(im.set as *mut _);
            EntGui {
                im: e.imgui,
                size,
                mtx,
            }
        });
        Some(LuxEnt {
            core,
            name: names.name().to_vec(),
            class: names.str_at(CLASS).to_vec(),
            script: text.script,
            file: names.str_at(FILE).to_vec(),
            interact_callback: names.str_at(INTERACT_CALLBACK).to_vec(),
            gui_func: names.str_at(ON_GUI_FUNC).to_vec(),
            collide: text.collide,
            pos: e.pos,
            agent: crate::somaagent::s4b::debug(e.ent),
            gui,
            screen: e.has_screen.then_some(Screen {
                min: e.bv_min,
                max: e.bv_max,
                color_mul: e.color_mul,
                material: text.material,
            }),
        })
    }

    fn ui(&self) -> &dyn s8d::Host {
        ffi_s8d::host()
    }

    fn sound(&self) -> Sound {
        let mut s = Sound::default();
        let mut st: OhplSoSound = unsafe { std::mem::zeroed() };
        unsafe { (self.0.sound)(self.0.ctx, &raw mut st, sound_key, (&raw mut s).cast()) };
        if st.has_world {
            s.entities.get_or_insert_with(Vec::new);
        }
        s.now = st.now;
        s.music_volume = st.music_volume;
        s.music_stream = unsafe { crate::sound::channel_snapshot(st.music_stream) }.map(|c| c.0);
        let Some(h) = (unsafe { st.handler.as_ref() }) else {
            return s;
        };
        s.listener = h.listener().0;
        s.recent = h.recent().iter().flat_map(|l| cat(&[l, b"\n"])).collect();
        s.rows = h
            .records()
            .map(|r| {
                let (channel, data) = unsafe { crate::sound::channel_snapshot(r.channel) }
                    .unwrap_or(([0.0; 18], std::ptr::null_mut()));
                let data = if data.is_null() {
                    Vec::new()
                } else {
                    let mut n = 0;
                    let p = unsafe { (self.0.sound_data_name)(data, &raw mut n) };
                    unsafe { crate::ffi::slice(p, n) }.to_vec()
                };
                SoundRow {
                    name: r.name.clone(),
                    data,
                    entry_type: r.state.entry_type,
                    volume_mul: r.state.volume_mul,
                    channel,
                }
            })
            .collect();
        s
    }

    fn camera(&self) -> Option<Camera> {
        let mut v = [0.0f32; 6];
        unsafe { (self.0.camera)(self.0.ctx, v.as_mut_ptr()) }.then_some(Camera {
            pos: [v[0], v[1], v[2]],
            pitch: v[3],
            yaw: v[4],
            fov: v[5],
        })
    }

    fn camera_set(&self, pos: Option<[f32; 3]>, pitch: Option<f32>, yaw: Option<f32>) {
        let p = |o: &Option<f32>| o.as_ref().map_or(std::ptr::null(), std::ptr::from_ref);
        let pos_ptr = pos.as_ref().map_or(std::ptr::null(), |a| a.as_ptr());
        unsafe { (self.0.camera_set)(self.0.ctx, pos_ptr, p(&pitch), p(&yaw)) }
    }

    fn fps(&self) -> f32 {
        unsafe { (self.0.fps)(self.0.ctx) }
    }

    fn player(&self) -> Option<Player> {
        let mut p = OhplSoPlayer {
            active: false,
            has_body: false,
            on_ground: false,
            health: 0.0,
            feet: [0.0; 3],
            yaw: 0.0,
            max_fwd: 0.0,
            state: std::ptr::null(),
            state_len: 0,
            move_state: std::ptr::null(),
            move_len: 0,
        };
        unsafe {
            (self.0.player)(self.0.ctx, &raw mut p).then(|| Player {
                active: p.active,
                state: crate::ffi::slice(p.state, p.state_len).to_vec(),
                move_state: crate::ffi::slice(p.move_state, p.move_len).to_vec(),
                health: p.health,
                body: p.has_body.then_some(Body {
                    feet: p.feet,
                    yaw: p.yaw,
                    on_ground: p.on_ground,
                    max_fwd: p.max_fwd,
                }),
            })
        }
    }

    fn texture(&self, q: &TexQuery) -> Result<Tex<'_>, i32> {
        let s = |o: Option<&[u8]>| {
            o.map_or((std::ptr::null(), 0, false), |v| {
                (v.as_ptr(), v.len(), true)
            })
        };
        let (light, light_len, has_light) = s(q.light);
        let (screen, screen_len, has_screen) = s(q.screen);
        let (camera, camera_len, has_camera) = s(q.camera);
        let query = OhplSoTexQuery {
            target: q.target,
            light,
            light_len,
            has_light,
            screen,
            screen_len,
            has_screen,
            camera,
            camera_len,
            has_camera,
        };
        let mut t = OhplSoTex {
            width: 0,
            height: 0,
            pixels: std::ptr::null(),
        };
        let code = unsafe { (self.0.texture)(self.0.ctx, &raw const query, &raw mut t) };
        if code != 0 {
            return Err(code);
        }
        let n = (t.width.max(0) as usize) * (t.height.max(0) as usize) * 4;
        Ok(Tex {
            width: t.width,
            height: t.height,
            pixels: unsafe { crate::ffi::slice(t.pixels, n) },
        })
    }

    fn json(&self, kind: i32, name: &[u8], n: i32) -> Result<Vec<u8>, i32> {
        let mut out = Vec::new();
        let code = unsafe {
            (self.0.json)(
                self.0.ctx,
                kind,
                name.as_ptr(),
                name.len(),
                n,
                collect,
                std::ptr::from_mut(&mut out).cast(),
            )
        };
        if code == 0 { Ok(out) } else { Err(code) }
    }

    fn set_light(&self, name: &[u8], visible: bool, shadows: Option<bool>) -> i32 {
        unsafe {
            (self.0.set_light)(
                self.0.ctx,
                name.as_ptr(),
                name.len(),
                visible,
                shadows.map_or(-1, i32::from),
            )
        }
    }

    fn render_setting(&self, id: i32, on: bool, value: f32) -> i32 {
        unsafe { (self.0.render_setting)(self.0.ctx, id, on, value) }
    }

    fn raycast(
        &self,
        from: [f32; 3],
        to: [f32; 3],
        prefilter: bool,
        bodies: bool,
    ) -> Option<(Vec<Hit>, Vec<BodyRow>)> {
        let mut rows = (Vec::new(), Vec::new());
        unsafe {
            (self.0.raycast)(
                self.0.ctx,
                from.as_ptr(),
                to.as_ptr(),
                prefilter,
                bodies,
                hit_row,
                body_row,
                std::ptr::from_mut(&mut rows).cast(),
            )
        }
        .then_some(rows)
    }

    fn bodies(&self) -> Option<Vec<(Vec<u8>, BodyKind, f32)>> {
        let mut rows = Vec::new();
        unsafe { (self.0.bodies)(self.0.ctx, phys_row, std::ptr::from_mut(&mut rows).cast()) }
            .then_some(rows)
    }

    fn stubs(&self) -> Vec<(i32, Vec<u8>)> {
        let mut rows = Vec::new();
        unsafe { (self.0.stubs)(self.0.ctx, stub_row, std::ptr::from_mut(&mut rows).cast()) };
        rows
    }

    fn profile(&self, on: bool) -> Option<Vec<(f64, i32, Vec<u8>)>> {
        let mut rows = Vec::new();
        unsafe {
            (self.0.profile)(
                self.0.ctx,
                on,
                prof_row,
                std::ptr::from_mut(&mut rows).cast(),
            )
        }
        .then_some(rows)
    }

    fn exec(&self, code: &[u8], module: &[u8]) -> Option<Exec> {
        let (mut error, mut output) = (Vec::new(), Vec::new());
        let r = unsafe {
            (self.0.exec)(
                self.0.ctx,
                code.as_ptr(),
                code.len(),
                module.as_ptr(),
                module.len(),
                collect,
                std::ptr::from_mut(&mut error).cast(),
                collect,
                std::ptr::from_mut(&mut output).cast(),
            )
        };
        (r >= 0).then_some(Exec {
            ok: r > 0,
            error,
            output,
        })
    }

    fn nav(&self, grid: bool, from: [f32; 3], to: [f32; 3], max: i32) -> Vec<u8> {
        self.text(|h, sink, ctx| unsafe {
            (h.nav)(h.ctx, grid, from.as_ptr(), to.as_ptr(), max, sink, ctx)
        })
    }

    fn load_map(&self, map: &[u8], pos: [f32; 3], pos_name: &[u8]) -> Result<(), Vec<u8>> {
        let mut err = Vec::new();
        let ok = unsafe {
            (self.0.load_map)(
                self.0.ctx,
                map.as_ptr(),
                map.len(),
                pos.as_ptr(),
                pos_name.as_ptr(),
                pos_name.len(),
                collect,
                std::ptr::from_mut(&mut err).cast(),
            )
        };
        if ok { Ok(()) } else { Err(err) }
    }

    fn load_report(&self) -> Vec<u8> {
        self.text(|h, sink, ctx| unsafe { (h.load_report)(h.ctx, sink, ctx) })
    }
}

static HOST: AtomicPtr<OhplSoHc> = AtomicPtr::new(std::ptr::null_mut());

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_so_hc_install(host: *mut OhplSoHc) {
    HOST.store(host, AtomicOrdering::SeqCst);
}

#[derive(Default)]
struct Tick {
    code: Vec<u8>,
    module: Vec<u8>,
    output: Vec<u8>,
    steps: i32,
    step: i32,
}

static TICK: Mutex<Tick> = Mutex::new(Tick {
    code: Vec::new(),
    module: Vec::new(),
    output: Vec::new(),
    steps: 0,
    step: 0,
});

fn tick_state() -> MutexGuard<'static, Tick> {
    TICK.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn script_tick(h: &dyn Host) {
    let mut t = tick_state();
    if t.step >= t.steps {
        return;
    }
    let mut code = format!("int n = {};\n", t.step).into_bytes();
    t.step += 1;
    code.extend_from_slice(&t.code);
    let Some(r) = h.exec(&code, &t.module) else {
        return;
    };
    if !r.ok {
        t.output.extend_from_slice(&r.error);
        t.output.push(b'\n');
        t.steps = 0;
    }
    t.output.extend_from_slice(&r.output);
}

pub(super) fn installed() -> Option<impl Host> {
    unsafe { HOST.load(AtomicOrdering::SeqCst).as_ref() }.map(CHost)
}

pub fn handle(cmd: &[u8], req: &Request, resp: &mut Response) -> bool {
    let Some(h) = installed() else {
        return false;
    };
    handle_with(&h, cmd, req, resp)
}

pub fn handle_with(h: &dyn Host, cmd: &[u8], req: &Request, resp: &mut Response) -> bool {
    match cmd {
        b"camera_state" => camera_state(h, resp),
        b"set_camera" => set_camera(h, req, resp),
        b"player_state" => player_state(h, resp),
        b"start_map" => start_map(h, req, resp),
        b"load_report" => load_report(h, resp),
        b"world_stats" => json_cmd(h, JSON_WORLD, b"world", &[], 0, resp),
        b"render_stats" => render_stats(h, req, resp),
        b"entity_info" => json_cmd(
            h,
            JSON_ENTITY,
            b"entity",
            &req.get_string(b"name", b""),
            0,
            resp,
        ),
        b"lights" => json_cmd(h, JSON_LIGHTS, b"lights", &[], req.get_int(b"n", 8), resp),
        b"set_light" => set_light(h, req, resp),
        b"set_render_setting" => set_render_setting(h, req, resp),
        b"read_gbuffer_stats" => read_gbuffer_stats(h, req, resp),
        b"pick" => pick(h, req, resp),
        b"dump_target" => dump_target(h, req, resp),
        b"physics_stats" => physics_stats(h, req, resp),
        b"raycast" => raycast(h, req, resp),
        b"nav_path" => nav_path(h, req, resp),
        b"stub_report" => stub_report(h, req, resp),
        b"script_profile" => script_profile(h, req, resp),
        b"script_exec" => script_exec(h, req, resp),
        b"script_tick" => script_tick_cmd(req, resp),
        b"sound_stats" => sound_stats(&h.sound(), resp),
        b"lux_entity" => lux_entity(h, req, resp),
        b"imgui_stats" => imgui_stats(h.ui(), resp),
        b"imgui_ops" => imgui_ops(h, req, resp),
        b"imgui_cursor" => imgui_cursor(h, req, resp),
        _ => return false,
    }
    true
}

fn float_str(x: f32) -> Vec<u8> {
    float_to_string(x, 20, false)
}

fn int_str(x: i32) -> Vec<u8> {
    int_to_string(x, 0)
}

fn vec3_str(v: [f32; 3]) -> Vec<u8> {
    format!("{} : {} : {}", fmt6(v[0]), fmt6(v[1]), fmt6(v[2])).into_bytes()
}

fn fmt6(x: f32) -> String {
    String::from_utf8_lossy(&float_to_string(x, 6, false)).into_owned()
}

fn cat(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

fn req_vec3(req: &Request, keys: [&[u8]; 3], def: [f32; 3]) -> [f32; 3] {
    let ([kx, ky, kz], [dx, dy, dz]) = (keys, def);
    [
        req.get_float(kx, dx),
        req.get_float(ky, dy),
        req.get_float(kz, dz),
    ]
}

fn vec2_str(v: [f32; 2]) -> Vec<u8> {
    format!("{} : {}", fmt6(v[0]), fmt6(v[1])).into_bytes()
}

fn mtx_str(m: &[f32; 16]) -> Vec<u8> {
    let (rows, _) = m.as_chunks::<4>();
    let row = |r: &[f32; 4]| format!("[{}]", r.map(fmt6).join(" : "));
    rows.iter()
        .map(row)
        .collect::<Vec<_>>()
        .join(" ")
        .into_bytes()
}

fn lux_entity(h: &dyn Host, req: &Request, resp: &mut Response) {
    let Some(e) = h.entity(&req.get_string(b"name", b"")) else {
        resp.set_error(b"no such entity");
        return;
    };
    let c = &e.core;
    resp.set_str(b"name", &e.name);
    resp.set_int(b"type", c.meType);
    resp.set_str(b"class", &e.class);
    resp.set_str(b"script", &e.script);
    resp.set_str(b"file", &e.file);
    resp.set_float(b"health", c.mfHealth);
    resp.set_bool(b"active", c.mbActive);
    resp.set_bool(b"interaction_disabled", c.mbInteractionDisabled);
    resp.set_str(b"interact_callback", &e.interact_callback);
    let collide: Vec<u8> = e.collide.iter().flat_map(|s| cat(&[s, b" "])).collect();
    resp.set_str(b"collide_callbacks", &collide);
    resp.set_float(b"x", e.pos[0]);
    resp.set_float(b"y", e.pos[1]);
    resp.set_float(b"z", e.pos[2]);
    resp.set_str(b"agent", &e.agent);
    let size = [c.mvSize.x, c.mvSize.y, c.mvSize.z].map(float_str);
    resp.set_str(b"size", &size.join(&b' '));
    let Some(g) = &e.gui else {
        return;
    };
    let im = unsafe { &*g.im };
    resp.set_bool(b"gui_active", c.mbGuiActive);
    resp.set_str(b"gui_func", &e.gui_func);
    resp.set_bool(b"gui_screen", e.screen.is_some());
    resp.set_int(b"gui_calls", c.mlGuiCalls);
    resp.set_int(b"gui_draws", c.mlGuiDraws);
    resp.set_float(b"gui_cache_at", c.mfGuiCacheAtScreenSize);
    if let Some(s) = &e.screen {
        let bv = cat(&[&vec3_str(s.min), b" ", &vec3_str(s.max)]);
        resp.set_str(b"gui_bv", &bv);
    }
    resp.set_str(b"gui_ops", &im.debug_ops(h.ui(), 12));
    resp.set_str(b"gui_mtx", &mtx_str(&g.mtx));
    resp.set_str(b"gui_size", &vec3_str(g.size));
    resp.set_str(b"gui_virtual", &vec2_str(h.ui().set_info(im.set).0));
    if let Some(s) = &e.screen {
        resp.set_str(
            b"gui_color_mul",
            &crate::graphics::color::to_string(s.color_mul),
        );
        resp.set_str(b"gui_material", &s.material);
    }
}

fn imgui_stats(ui: &dyn s8d::Host, resp: &mut Response) {
    let hud = unsafe { &*s8d_hud::hud(ui) };
    let ([w, ht], ..) = ui.set_info(hud.set);
    resp.set_int(b"hud_ops", hud.drawn_count() as i32);
    resp.set_float(b"hud_virtual_w", w);
    resp.set_float(b"hud_virtual_h", ht);
    let focus = unsafe { s8d::input_focus(ui).as_ref() };
    resp.set_str(b"focus", focus.map_or(b"", |f| &f.name));
    if let Some(f) = focus {
        let ([w, ht], ..) = ui.set_info(f.set);
        resp.set_float(b"mouse_x", f.mouse_pos[0]);
        resp.set_float(b"mouse_y", f.mouse_pos[1]);
        resp.set_float(b"virtual_w", w);
        resp.set_float(b"virtual_h", ht);
    }
}

fn find_imgui<'a>(h: &dyn Host, req: &Request) -> Option<&'a mut s8d::ImGui> {
    let p = match req.get_string(b"name", b"").as_slice() {
        b"" => s8d::input_focus(h.ui()),
        b"hud" => s8d_hud::hud(h.ui()),
        name => h.entity(name)?.gui?.im,
    };
    unsafe { p.as_mut() }
}

fn imgui_ops(h: &dyn Host, req: &Request, resp: &mut Response) {
    match find_imgui(h, req) {
        Some(im) => {
            let max = req.get_int(b"n", 400) as usize;
            resp.set_str(b"ops", &im.debug_ops(h.ui(), max));
        }
        None => resp.set_error(b"no imgui"),
    }
}

fn imgui_cursor(h: &dyn Host, req: &Request, resp: &mut Response) {
    let Some(im) = find_imgui(h, req) else {
        resp.set_error(b"no imgui");
        return;
    };
    let [x, y] = [req.get_float(b"x", 0.0), req.get_float(b"y", 0.0)];
    let ([vw, vh], [ox, oy], is_3d) = h.ui().set_info(im.set);
    if is_3d {
        let rel = [x - im.cursor_3d[0], y - im.cursor_3d[1]];
        im.cursor_3d = [x, y];
        im.send_mouse_virtual([x, y], rel);
        return;
    }
    let ([sw, sh], _) = h.ui().screen_size();
    resp.set_int(b"screen_x", ((x + ox) * sw / vw) as i32);
    resp.set_int(b"screen_y", ((y + oy) * sh / vh) as i32);
}

fn camera_state(h: &dyn Host, resp: &mut Response) {
    let Some(c) = h.camera() else {
        resp.set_error(b"no camera yet");
        return;
    };
    resp.set_float(b"pos_x", c.pos[0]);
    resp.set_float(b"pos_y", c.pos[1]);
    resp.set_float(b"pos_z", c.pos[2]);
    resp.set_float(b"pitch", c.pitch);
    resp.set_float(b"yaw", c.yaw);
    resp.set_float(b"fps", h.fps());
    resp.set_float(b"fov_deg", crate::math::to_deg(c.fov));
}

fn set_camera(h: &dyn Host, req: &Request, resp: &mut Response) {
    let Some(c) = h.camera() else {
        resp.set_error(b"no camera yet");
        return;
    };
    let pos = (req.has_key(b"x") || req.has_key(b"y") || req.has_key(b"z"))
        .then(|| req_vec3(req, [b"x", b"y", b"z"], c.pos));
    let opt = |k: &[u8]| req.has_key(k).then(|| req.get_float(k, 0.0));
    h.camera_set(pos, opt(b"pitch"), opt(b"yaw"));
}

fn player_state(h: &dyn Host, resp: &mut Response) {
    let Some(p) = h.player() else {
        resp.set_error(b"no script player");
        return;
    };
    resp.set_bool(b"active", p.active);
    resp.set_str(b"state", &p.state);
    resp.set_str(b"move_state", &p.move_state);
    resp.set_float(b"health", p.health);
    if let Some(b) = p.body {
        resp.set_float(b"feet_x", b.feet[0]);
        resp.set_float(b"feet_y", b.feet[1]);
        resp.set_float(b"feet_z", b.feet[2]);
        resp.set_float(b"yaw", b.yaw);
        resp.set_bool(b"on_ground", b.on_ground);
        resp.set_float(b"max_fwd_speed", b.max_fwd);
    }
}

fn start_map(h: &dyn Host, req: &Request, resp: &mut Response) {
    let map = req.get_string(b"map", b"");
    if map.is_empty() {
        resp.set_error(b"missing 'map' field");
        return;
    }
    let pos = [
        req.get_float(b"x", 0.0),
        req.get_float(b"y", 1.7),
        req.get_float(b"z", 0.0),
    ];
    let default_pos: &[u8] = if req.has_key(b"x") { b"" } else { b"*" };
    let pos_name = req.get_string(b"pos", default_pos);
    match h.load_map(&map, pos, &pos_name) {
        Ok(()) => resp.set_raw(b"load_report", &h.load_report()),
        Err(e) => resp.set_error(&e),
    }
}

fn load_report(h: &dyn Host, resp: &mut Response) {
    let r = h.load_report();
    if r.is_empty() {
        resp.set_error(b"no hpm map loaded yet");
    } else {
        resp.set_raw(b"load_report", &r);
    }
}

fn json_cmd(h: &dyn Host, kind: i32, key: &[u8], name: &[u8], n: i32, resp: &mut Response) {
    match h.json(kind, name, n) {
        Ok(j) => resp.set_raw(key, &j),
        Err(2) => resp.set_error(b"no viewport yet"),
        Err(3) => resp.set_error(b"no mesh entity with that name"),
        Err(_) => resp.set_error(b"no world loaded"),
    }
}

fn render_stats(h: &dyn Host, req: &Request, resp: &mut Response) {
    let gpu = if req.has_key(b"gpu") {
        i32::from(req.get_int(b"gpu", 0) != 0)
    } else {
        -1
    };
    match h.json(JSON_RENDER, &[], gpu) {
        Ok(j) => {
            resp.set_raw(b"render", &j);
            resp.set_float(b"fps", h.fps());
        }
        Err(_) => resp.set_error(b"no viewport yet"),
    }
}

fn set_light(h: &dyn Host, req: &Request, resp: &mut Response) {
    let shadows = req
        .has_key(b"shadows")
        .then(|| req.get_bool(b"shadows", true));
    match h.set_light(
        &req.get_string(b"name", b""),
        req.get_bool(b"visible", true),
        shadows,
    ) {
        0 => {}
        1 => resp.set_error(b"no world loaded"),
        _ => resp.set_error(b"no light with that name"),
    }
}

fn set_render_setting(h: &dyn Host, req: &Request, resp: &mut Response) {
    const NAMES: [&[u8]; 21] = [
        b"occlusion_culling",
        b"delayed_occlusion",
        b"ssao",
        b"shadows",
        b"edge_smooth",
        b"fxaa",
        b"light_depth_cull",
        b"log",
        b"shadow_cull",
        b"sun_caster_cull",
        b"shadow_depth_clamp",
        b"shadow_bias",
        b"shadow_slope_bias",
        b"decals",
        b"illumination",
        b"skybox",
        b"translucent",
        b"image_trail",
        b"dof_pass",
        b"fog",
        b"dof",
    ];
    let name = req.get_string(b"name", b"");
    let id = NAMES.iter().position(|n| *n == name.as_slice());
    let value = req.get_bool(b"value", true);
    let def = if id == Some(12) { 2.0 } else { 4.0 };
    let code = h.render_setting(
        id.map_or(-1, |i| i as i32),
        value,
        req.get_float(b"value", def),
    );
    match code {
        0 => {}
        1 => resp.set_error(b"no viewport yet"),
        _ => resp.set_error(&cat(&[b"unknown setting '", &name, b"'"])),
    }
}

fn tex_error(code: i32, none: &[u8], no_target: &[u8], no_pixels: &[u8]) -> Vec<u8> {
    match code {
        1 => none.to_vec(),
        2 => no_target.to_vec(),
        _ => no_pixels.to_vec(),
    }
}

fn read_gbuffer_stats(h: &dyn Host, req: &Request, resp: &mut Response) {
    let q = TexQuery {
        target: req.get_int(b"target", 1),
        ..TexQuery::default()
    };
    let t = match h.texture(&q) {
        Ok(t) => t,
        Err(c) => {
            resp.set_error(&tex_error(
                c,
                b"no deferred renderer yet",
                b"no such G-buffer target",
                b"G-buffer target has no GPU data yet",
            ));
            return;
        }
    };
    let (w, ht) = (t.width, t.height);
    let n = (w.max(0) as usize) * (ht.max(0) as usize);
    let (texels, _) = t.pixels.as_chunks::<4>();
    let mut ch = [Chan::START; 4];
    for px in texels.iter().take(n) {
        for (c, v) in ch.iter_mut().zip(px) {
            c.add(*v);
        }
    }
    resp.set_int(b"width", w);
    resp.set_int(b"height", ht);
    for (c, name) in ch.iter().zip(["r", "g", "b", "a"]) {
        let finite = n as i64 - i64::from(c.nan);
        let mean = if finite > 0 {
            c.sum / finite as f32
        } else {
            0.0
        };
        let key = |s: &str| format!("{name}_{s}").into_bytes();
        resp.set_float(&key("min"), c.min);
        resp.set_float(&key("max"), c.max);
        resp.set_float(&key("mean"), mean);
        resp.set_int(&key("nan_count"), c.nan);
        resp.set_int(&key("zero_count"), c.zero);
    }
    let half = |v: i32| v.checked_div(2).unwrap_or(0);
    let (x, y) = (req.get_int(b"x", half(w)), req.get_int(b"y", half(ht)));
    if (0..w).contains(&x) && (0..ht).contains(&y) {
        let [r, g, b, a] = texel(&t, y as usize * w as usize + x as usize);
        resp.set_float(b"sample_r", r);
        resp.set_float(b"sample_g", g);
        resp.set_float(b"sample_b", b);
        resp.set_float(b"sample_a", a);
    }
}

#[derive(Clone, Copy)]
struct Chan {
    min: f32,
    max: f32,
    sum: f32,
    nan: i32,
    zero: i32,
}

impl Chan {
    const START: Chan = Chan {
        min: f32::MAX,
        max: -f32::MAX,
        sum: 0.0,
        nan: 0,
        zero: 0,
    };

    fn add(&mut self, v: f32) {
        if v.is_nan() {
            self.nan += 1;
            return;
        }
        if v == 0.0 {
            self.zero += 1;
        }
        if v < self.min {
            self.min = v;
        }
        if v > self.max {
            self.max = v;
        }
        self.sum += v;
    }
}

fn texel(t: &Tex, i: usize) -> [f32; 4] {
    t.pixels
        .as_chunks::<4>()
        .0
        .get(i)
        .copied()
        .unwrap_or_default()
}

fn pick(h: &dyn Host, req: &Request, resp: &mut Response) {
    let mut out = b"[".to_vec();
    for target in [0, 1, 2, 4] {
        let q = TexQuery {
            target,
            ..TexQuery::default()
        };
        let t = match h.texture(&q) {
            Ok(t) => t,
            Err(c) => {
                resp.set_error(&tex_error(
                    c,
                    b"no deferred renderer yet",
                    b"G-buffer target has no GPU data yet",
                    b"G-buffer target has no GPU data yet",
                ));
                return;
            }
        };
        let sx = req.get_string(b"x", b"0.5");
        let sy = req.get_string(b"y", b"0.5");
        let mut fx = token_to_float(&sx);
        let mut fy = token_to_float(&sy);
        if sx.contains(&b'.') {
            fx *= t.width as f32;
        }
        if sy.contains(&b'.') {
            fy *= t.height as f32;
        }
        let x = (fx as i32).clamp(0, t.width - 1);
        let y = (fy as i32).clamp(0, t.height - 1);
        let px = texel(
            &t,
            (t.height - 1 - y) as usize * t.width as usize + x as usize,
        );
        if target > 0 {
            out.push(b',');
        }
        out.push(b'[');
        for (c, v) in px.into_iter().enumerate() {
            if c > 0 {
                out.push(b',');
            }
            if v.is_nan() {
                out.extend_from_slice(b"null");
            } else {
                out.extend_from_slice(&float_to_string(v, 6, true));
            }
        }
        out.push(b']');
    }
    out.push(b']');
    resp.set_raw(b"gbuffer", &out);
}

fn dump_target(h: &dyn Host, req: &Request, resp: &mut Response) {
    let (light, screen, camera) = (
        req.get_string(b"light", b""),
        req.get_string(b"screen", b""),
        req.get_string(b"camera", b""),
    );
    let q = TexQuery {
        target: req.get_int(b"target", 4),
        light: req.has_key(b"light").then_some(light.as_slice()),
        screen: req.has_key(b"screen").then_some(screen.as_slice()),
        camera: req.has_key(b"camera").then_some(camera.as_slice()),
    };
    let Ok(t) = h.texture(&q) else {
        resp.set_error(b"no such target or no GPU data");
        return;
    };
    let path = req.get_string(b"path", b"");
    let file = if path.is_empty() {
        None
    } else {
        std::fs::File::create(std::ffi::OsStr::from_bytes(&path)).ok()
    };
    let Some(file) = file else {
        resp.set_error(b"cannot open path");
        return;
    };
    let mut f = std::io::BufWriter::new(file);
    let _ = write!(f, "PF\n{} {}\n-1.0\n", t.width, t.height);
    let ch = req.get_int(b"channel", -1);
    let n = (t.width.max(0) as usize) * (t.height.max(0) as usize);
    for px in t.pixels.as_chunks::<4>().0.iter().take(n) {
        let vals = if ch < 0 {
            [px.first(), px.get(1), px.get(2)]
        } else {
            [px.get(ch as usize); 3]
        };
        for v in vals {
            let _ = f.write_all(&v.copied().unwrap_or(0.0).to_ne_bytes());
        }
    }
    let _ = f.flush();
    resp.set_int(b"width", t.width);
    resp.set_int(b"height", t.height);
}

fn top_n(req: &Request, key: &[u8], def: i32) -> usize {
    req.get_int(key, def) as usize
}

fn physics_stats(h: &dyn Host, req: &Request, resp: &mut Response) {
    let Some(rows) = h.bodies() else {
        resp.set_error(b"no map");
        return;
    };
    let (mut stat, mut dynamic, mut awake, mut chars) = (0, 0, 0, 0);
    let mut speeds: Vec<(f32, Vec<u8>)> = Vec::new();
    let mut statics: std::collections::BTreeMap<Vec<u8>, i32> = std::collections::BTreeMap::new();
    for (name, kind, speed) in rows {
        match kind {
            BodyKind::Character => chars += 1,
            BodyKind::Static => {
                stat += 1;
                let mut name = name;
                name.truncate(
                    name.iter()
                        .rposition(|c| !b"0123456789_".contains(c))
                        .map_or(0, |i| i + 1),
                );
                *statics.entry(name).or_insert(0) += 1;
            }
            BodyKind::Asleep => dynamic += 1,
            BodyKind::Awake => {
                dynamic += 1;
                awake += 1;
                speeds.push((speed, name));
            }
        }
    }
    speeds.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(Ordering::Equal)
            .then_with(|| b.1.cmp(&a.1))
    });
    let mut out = Vec::new();
    for (s, name) in speeds.iter().take(top_n(req, b"n", 20)) {
        out.extend(cat(&[&float_str(*s), b" ", name, b"\n"]));
    }
    resp.set_int(b"static", stat);
    resp.set_int(b"dynamic", dynamic);
    resp.set_int(b"awake", awake);
    resp.set_int(b"character", chars);
    resp.set_str(b"awake_top", &out);
    let mut by_count: Vec<(i32, Vec<u8>)> = statics.into_iter().map(|(n, c)| (c, n)).collect();
    by_count.sort_by(|a, b| b.cmp(a));
    let mut out = Vec::new();
    for (c, name) in by_count.iter().take(top_n(req, b"n", 20)) {
        out.extend(cat(&[&int_str(*c), b" ", name, b"\n"]));
    }
    resp.set_str(b"static_top", &out);
}

fn raycast(h: &dyn Host, req: &Request, resp: &mut Response) {
    let from = req_vec3(req, [b"x", b"y", b"z"], [0.0; 3]);
    let to = [
        req.get_float(b"x2", from[0]),
        req.get_float(b"y2", from[1] - 10.0),
        req.get_float(b"z2", from[2]),
    ];
    let bodies = req.get_int(b"bodies", 0) != 0;
    let Some((mut hits, rows)) = h.raycast(from, to, req.get_int(b"prefilter", 1) != 0, bodies)
    else {
        resp.set_error(b"no map");
        return;
    };
    hits.sort_by(|a, b| a.dist.partial_cmp(&b.dist).unwrap_or(Ordering::Equal));
    let mut out = Vec::new();
    for x in &hits {
        out.extend(cat(&[
            &float_str(x.dist),
            b" ",
            &x.name,
            b" entity=",
            &x.owner,
            b" mass=",
            &float_str(x.mass),
            b" collide=",
            &int_str(x.collide),
            b" char=",
            &int_str(x.character),
            b"\n",
        ]));
    }
    resp.set_str(b"hits", &out);
    if !bodies {
        return;
    }
    let mut out = Vec::new();
    for r in &rows {
        out.extend(cat(&[
            &r.name,
            b" active=",
            &int_str(r.active),
            b" collide=",
            &int_str(r.collide),
            b" bv=",
            &vec3_str(r.min),
            b"..",
            &vec3_str(r.max),
            b"\n",
        ]));
    }
    resp.set_str(b"bodies", &out);
}

fn nav_path(h: &dyn Host, req: &Request, resp: &mut Response) {
    let from = req_vec3(req, [b"x", b"y", b"z"], [0.0; 3]);
    let to = req_vec3(req, [b"x2", b"y2", b"z2"], [0.0; 3]);
    let grid = req.get_string(b"grid", b"") == b"1";
    let mut path = if grid {
        Vec::new()
    } else {
        h.nav(false, from, to, 0)
    };
    if path.is_empty() {
        path = h.nav(true, from, to, req.get_int(b"max", 200_000));
    }
    resp.set_str(b"path", &path);
}

fn stub_report(h: &dyn Host, req: &Request, resp: &mut Response) {
    let mut rows = h.stubs();
    rows.sort_by(|a, b| b.cmp(a));
    let n = req.get_int(b"n", 60);
    let mut out = Vec::new();
    for (i, (c, name)) in rows.iter().enumerate() {
        if i as i64 >= i64::from(n) {
            break;
        }
        out.extend(cat(&[&int_str(*c), b" ", name, b"\n"]));
    }
    resp.set_int(b"count", rows.len() as i32);
    resp.set_str(b"stubs", &out);
}

fn script_profile(h: &dyn Host, req: &Request, resp: &mut Response) {
    let Some(mut rows) = h.profile(req.get_int(b"on", 0) != 0) else {
        resp.set_error(b"no script runtime");
        return;
    };
    rows.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(Ordering::Equal)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| b.2.cmp(&a.2))
    });
    let n = req.get_int(b"n", 30);
    let mut out = Vec::new();
    for (i, (secs, calls, name)) in rows.iter().enumerate() {
        if i as i64 >= i64::from(n) {
            break;
        }
        out.extend(cat(&[
            &float_to_string((secs * 1000.0) as f32, 1, false),
            b"ms ",
            &int_str(*calls),
            b" ",
            name,
            b"\n",
        ]));
    }
    resp.set_str(b"profile", &out);
}

fn script_exec(h: &dyn Host, req: &Request, resp: &mut Response) {
    match h.exec(
        &req.get_string(b"code", b""),
        &req.get_string(b"module", b""),
    ) {
        None => resp.set_error(b"no script runtime"),
        Some(r) => {
            resp.set_str(b"output", &r.output);
            if !r.ok {
                resp.set_error(&r.error);
            }
        }
    }
}

fn script_tick_cmd(req: &Request, resp: &mut Response) {
    let mut t = tick_state();
    if req.has_key(b"code") {
        t.code = req.get_string(b"code", b"");
        t.module = req.get_string(b"module", b"");
        t.steps = req.get_int(b"steps", 60);
        t.step = 0;
        t.output.clear();
    }
    resp.set_str(b"step", &int_str(t.step));
    resp.set_str(b"output", &t.output);
    t.output.clear();
}

const CH_VOLUME: usize = 0;
const CH_PLAYING: usize = 1;
const CH_ELAPSED: usize = 3;
const CH_TOTAL: usize = 4;
const CH_PAUSED: usize = 6;
const CH_LOOPING: usize = 7;
const CH_IS_3D: usize = 8;
const CH_RELATIVE: usize = 9;
const CH_POS: usize = 10;
const CH_REL_POS: usize = 13;
const CH_MIN_DIST: usize = 16;
const CH_MAX_DIST: usize = 17;

fn flag_str(v: f32) -> Vec<u8> {
    if v != 0.0 { b"1" } else { b"0" }.to_vec()
}

fn listener_dist(c: &ChannelReads, l: [f32; 3]) -> f32 {
    let rel = c[CH_RELATIVE] != 0.0;
    let at = |i| {
        c.get(i + if rel { CH_REL_POS } else { CH_POS })
            .copied()
            .unwrap_or(0.0)
    };
    let d = l
        .iter()
        .enumerate()
        .map(|(i, b)| if rel { b + at(i) } else { at(i) } - b);
    if c[CH_IS_3D] == 0.0 {
        0.0
    } else {
        d.map(|x| x * x).sum::<f32>().sqrt()
    }
}

fn when(on: bool, s: &'static [u8]) -> &'static [u8] {
    if on { s } else { b"" }
}

fn counted(keys: impl Iterator<Item = Vec<u8>>) -> Vec<u8> {
    let mut counts = std::collections::BTreeMap::<Vec<u8>, i32>::new();
    for k in keys {
        *counts.entry(k).or_default() += 1;
    }
    let mut out = Vec::new();
    for (k, n) in counts {
        out.extend(cat(&[&int_str(n), b" ", &k, b"\n"]));
    }
    out
}

fn sound_stats(s: &Sound, resp: &mut Response) {
    let looped = |r: &SoundRow| cat(&[&r.name, when(r.channel[CH_LOOPING] != 0.0, b" (loop)")]);
    let mut detail = Vec::new();
    for r in &s.rows {
        let c = &r.channel;
        let fields = [
            r.name.clone(),
            r.data.clone(),
            r.entry_type.to_string().into_bytes(),
            float_str(c[CH_VOLUME]),
            float_str(r.volume_mul),
            flag_str(c[CH_LOOPING]),
            flag_str(c[CH_IS_3D]),
            float_str(listener_dist(c, s.listener)),
            float_str(c[CH_MIN_DIST]),
            float_str(c[CH_MAX_DIST]),
            float_str(c[CH_ELAPSED]),
            float_str(c[CH_TOTAL]),
            flag_str(c[CH_PAUSED]),
        ];
        detail.extend(fields.join(&b'|'));
        detail.push(b'\n');
    }
    resp.set_int(b"count", s.rows.len() as i32);
    resp.set_str(b"entries", &counted(s.rows.iter().map(looped)));
    resp.set_str(b"detail", &detail);
    resp.set_str(b"recent", &s.recent);
    if let Some(e) = &s.entities {
        resp.set_str(b"entities", &counted(e.iter().cloned()));
    }
    resp.set_int(b"now", s.now);
    resp.set_str(b"listener", &vec3_str(s.listener));
    resp.set_str(b"soundscape", &s.soundscape);
    resp.set_str(b"events", &s.events);
    resp.set_str(b"music", &s.music);
    resp.set_float(b"music_volume", s.music_volume);
    if let Some(c) = &s.music_stream {
        let mut v = float_str(c[CH_VOLUME]);
        v.push(b' ');
        v.extend(float_str(c[CH_ELAPSED]));
        v.push(b'/');
        v.extend(float_str(c[CH_TOTAL]));
        v.extend(when(c[CH_PLAYING] == 0.0, b" stopped"));
        v.extend(when(c[CH_PAUSED] != 0.0, b" paused"));
        resp.set_str(b"music_stream", &v);
    }
}

pub(crate) fn contact_text(
    body: &[u8],
    other: &[u8],
    active: bool,
    points: &[(f32, [f32; 3], [f32; 3])],
) -> Vec<u8> {
    let mut out = cat(&[body, b" x ", other, when(!active, b" (inactive)"), b"\n"]);
    for &(d, n, p) in points {
        out.extend(cat(&[b"  depth ", &float_str(d), b" n ", &vec3_str(n)]));
        out.extend(cat(&[b" at ", &vec3_str(p), b"\n"]));
    }
    out
}

#[unsafe(no_mangle)]
unsafe extern "C" fn ohpl_so_body_contacts(
    world: usize,
    bodies: *const usize,
    n: usize,
    character: bool,
    at: *const [f32; 3],
    ctx: *mut c_void,
    sink: Sink,
) {
    use crate::engine_api::body::Body as Pb;
    let book = unsafe { crate::physics::cxx_world::book(world) };
    let mut out = Vec::new();
    for &b in unsafe { crate::ffi::slice(bodies, n) } {
        let body = unsafe { Pb::from_entity(b) };
        let mut m = body.local_matrix();
        if let Some(&[x, y, z]) = unsafe { at.as_ref() } {
            (m.m[0][3], m.m[1][3], m.m[2][3]) = (x, y, z);
        }
        let collides = |o| {
            let s = unsafe { Pb::from_entity(o) }.state();
            if character {
                s.collide_character
            } else {
                s.collide
            }
        };
        for (o, points) in
            crate::physics::wreg::shape_contacts(book, b, body.state().shape, &m, collides)
        {
            let o = unsafe { Pb::from_entity(o) };
            out.extend(contact_text(&body.name(), &o.name(), o.active(), &points));
        }
    }
    unsafe { sink(ctx, out.as_ptr(), out.len()) };
}
