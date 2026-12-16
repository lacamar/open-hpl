use super::event::Str;
use crate::gui::g1_gfx::{self, Element};
use crate::gui::g1_set::{self, Clip, Set};
use crate::gui::{direct as d, g1_gui, gw, gw_kinds};
use crate::luxmap::mhost::slice_of;
use crate::types::{Color, Vector2f, Vector3f};
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicUsize, Ordering};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WStr {
    pub p: *const u32,
    pub n: usize,
}

impl WStr {
    pub const NONE: WStr = WStr {
        p: std::ptr::null(),
        n: 0,
    };

    pub fn of(s: &[u32]) -> WStr {
        WStr {
            p: s.as_ptr(),
            n: s.len(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct A {
    pub p: [usize; 4],
    pub i: [i32; 4],
    pub f: [f32; 12],
    pub d: f64,
    pub s: [Str; 2],
    pub w: [WStr; 2],
    pub r: usize,
    pub rs: Str,
    pub rw: WStr,
}

impl A {
    pub fn new() -> A {
        A {
            p: [0; 4],
            i: [0; 4],
            f: [0.0; 12],
            d: 0.0,
            s: [Str::NONE; 2],
            w: [WStr::NONE; 2],
            r: 0,
            rs: Str::NONE,
            rw: WStr::NONE,
        }
    }

    pub fn ret_bytes(&self) -> Vec<u8> {
        slice_of(self.rs.p, self.rs.n).to_vec()
    }

    pub fn ret_wide(&self) -> Vec<u32> {
        slice_of(self.rw.p, self.rw.n).to_vec()
    }
}

impl Default for A {
    fn default() -> A {
        A::new()
    }
}

pub type OpFn = unsafe extern "C" fn(i32, *mut A);

static HOST: AtomicUsize = AtomicUsize::new(0);

pub fn set_host(f: Option<OpFn>) {
    HOST.store(f.map_or(0, |f| f as usize), Ordering::Release);
}

thread_local! {
    static FLAVOR: Cell<i32> = const { Cell::new(0) };
}

pub const JOURNAL_BASE: i32 = 100;

pub struct JournalScope(i32);

pub fn journal_scope() -> JournalScope {
    JournalScope(FLAVOR.replace(JOURNAL_BASE))
}

impl Drop for JournalScope {
    fn drop(&mut self) {
        FLAVOR.set(self.0);
    }
}

thread_local! {
    static SETS: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
    static TEXT: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

const MAT_ADDITIVE: i32 = 3;
const MAT_MODULATIVE: i32 = 4;
const MSG_GET_UI_NAV_FOCUS: i32 = 22;

fn direct() -> Option<usize> {
    if cfg!(test) || HOST.load(Ordering::Acquire) == 0 {
        return None;
    }
    let (inv, jrn) = SETS.with(Cell::get);
    Some(if FLAVOR.get() >= JOURNAL_BASE {
        jrn
    } else {
        inv
    })
    .filter(|&s| s != 0)
}

fn mat(code: i32) -> i32 {
    match code {
        0 => d::MAT_ALPHA,
        1 => MAT_ADDITIVE,
        2 => 0,
        3 => MAT_MODULATIVE,
        _ => d::MAT_LAST,
    }
}

fn col(c: [f32; 4]) -> Color {
    Color {
        r: c[0],
        g: c[1],
        b: c[2],
        a: c[3],
    }
}

pub fn call(op: i32, a: &mut A) {
    let op = op + FLAVOR.get();
    let h = HOST.load(Ordering::Acquire);
    if h == 0 {
        return;
    }
    let f = unsafe { std::mem::transmute::<usize, OpFn>(h) };
    unsafe { f(op, a) };
}

macro_rules! consts {
    ($m:ident, { $($n:ident = $v:expr),* $(,)? }) => {
        pub mod $m {
            $(pub const $n: i32 = $v;)*
            pub const TABLE: &[(&str, i32)] = &[$((stringify!($n), $v)),*];
        }
    };
}

consts!(op, {
    CFG = 1,
    TRANSLATE = 2,
    PARSE_STRING = 3,
    STRING_DURATION = 4,
    GUI_INIT = 5,
    SET_OP = 6,
    SET_QUERY = 7,
    GFX_NEW = 8,
    GFX_OP = 9,
    DRAW_GFX = 10,
    DRAW_FONT = 11,
    FONT_LOAD = 12,
    FONT_WRAP = 13,
    FONT_ROW = 14,
    WIDGET_NEW = 15,
    WIDGET_CB = 16,
    WIDGET_GET = 17,
    WIDGET_SET = 18,
    LL = 19,
    SCRIPT = 20,
    GAME = 21,
    ITEM_EVENT = 22,
    LOG = 24,
    WIDGET_NEW2 = 25,
    WIDGET_X = 26,
    JGAME = 27,
});

consts!(cfg, {
    FLOAT = 0,
    STRING = 1,
    V3 = 2,
    V2 = 3,
    COLOR = 4,
    INT = 5,
    BOOL = 6,
});

consts!(set, {
    ACTIVE = 0,
    DRAW_MOUSE = 1,
    MOUSE_MOVEMENT = 2,
    DRAW_FOCUS = 3,
    RESET_MOUSE_OVER = 4,
    GUI_FOCUS = 5,
    FOCUSED_WIDGET = 6,
    DEFAULT_NAV = 7,
    VIEWPORT = 8,
    GAMEPAD_PRESENT = 9,
    MOUSE_POS = 10,
    MOUSE_Z = 11,
    GET_FOCUSED = 12,
    POINTER_GFX = 13,
    CLIP_CURRENT = 14,
    CLIP_SET = 15,
    CLIP_CHILD = 16,
});

consts!(gfx, {
    IMAGE = 0,
    RECT = 1,
    TEXTURE = 2,
    FILE = 3,
    DESTROY = 0,
    SIZES = 1,
    COLOR = 2,
    ACTIVE_SIZE = 3,
});

consts!(wd, {
    IMAGE = 0,
    DUMMY = 1,
    GET_SIZE = 0,
    GET_GLOBAL = 1,
    GET_USER_VALUE = 2,
    GET_COLOR_MUL = 3,
    GET_IMAGE = 4,
    SET_POSITION = 0,
    SET_SIZE = 1,
    SET_IMAGE = 2,
    SET_USER_VALUE = 3,
    SET_COLOR_MUL = 4,
    SET_GLOBAL_UI = 5,
    SET_NAV = 6,
    NAV_FOCUS = 7,
});

consts!(ll, {
    SCREEN_SIZE_INT = 0,
    TEXTURE_NEW = 1,
    TEXTURE_DESTROY = 2,
    FB_NEW = 3,
    FB_DESTROY = 4,
    BG_SCREEN = 5,
    BLEND = 6,
    DEPTH_TEST = 7,
    DEPTH_WRITE = 8,
    ORTHO = 9,
    IDENTITY = 10,
    COPY_SCREEN = 11,
    PROGRAM = 12,
    SET_FB = 13,
    SET_TEXTURE = 14,
    DRAW_QUAD = 15,
    FLUSH = 16,
    PROGRAM_NEW = 17,
});

consts!(game, {
    SANITY = 0,
    HEALTH = 1,
    LAMP_OIL = 2,
    TINDERBOXES = 3,
    COINS = 4,
    STATE_USE_ITEM = 5,
    LANTERN_ACTIVE = 6,
    TRIGGERED = 7,
    GAME_TIME = 8,
    SET_CONTAINER = 9,
    INPUT_STATE = 10,
    HINT_UPDATE = 12,
    HINT_DRAW = 13,
    FLASH_UPDATE = 14,
    FLASH_DRAW = 15,
    LEAVE_USE_ITEM = 16,
    RESUME_SOUNDS = 17,
    FADE_LOOPS = 18,
    STOP_TERROR = 19,
    VOICES = 20,
    TINDER_GET = 21,
    TINDER_SET = 22,
    ACHIEVEMENT = 23,
    SET_MESSAGE = 24,
    MAP_FOLDER = 25,
});

consts!(ev, {
    PROG_LOG = 1,
    SET_COINS = 2,
    HINT = 3,
    SET_CONTAINER_JOURNAL = 4,
    RUN_MAP_SCRIPT = 7,
    LANTERN_TOGGLE = 10,
    SET_HEALTH = 11,
    ADD_SANITY = 12,
    SET_LAMP_OIL = 13,
    SOUND = 14,
    USE_ITEM_STATE_RESET = 15,
    USE_ITEM_ENTER = 16,
    ADD_TINDERBOX = 17,
    COMPLETION = 18,
});

consts!(wn, {
    LABEL = 0,
    IMAGE = 1,
    DUMMY = 2,
    FRAME = 3,
});

consts!(wx, {
    SET_VISIBLE = 0,
    SET_ENABLED = 1,
    SETUP_LABEL = 2,
    IS_VISIBLE = 3,
    HOVER_OR_FOCUS = 4,
    GET_TEXT = 5,
    GET_FONT_SIZE = 6,
    GET_FONT = 7,
    GET_ALIGN = 8,
    DESTROY = 9,
    FONT_LENGTH = 10,
});

consts!(jg, {
    PROG_LOW = 3,
    HINT_RECENT = 4,
    MAIN_BOOL_GET = 5,
    MAIN_BOOL_SAVE = 6,
    ACH_ARCHIVIST = 7,
    GAME_NAME = 8,
    DPAD_DOWN_OK = 9,
});

pub const TABLES: &[(&str, &[(&str, i32)])] = &[
    ("Op", op::TABLE),
    ("Cfg", cfg::TABLE),
    ("Set", set::TABLE),
    ("Gfx", gfx::TABLE),
    ("Wd", wd::TABLE),
    ("Ll", ll::TABLE),
    ("Game", game::TABLE),
    ("Ev", ev::TABLE),
    ("Wn", wn::TABLE),
    ("Wx", wx::TABLE),
    ("Jg", jg::TABLE),
];

fn s(a: &mut A, idx: usize, v: &[u8]) {
    if let Some(slot) = a.s.get_mut(idx) {
        *slot = Str::of(v);
    }
}

pub fn cfg_float(key: &[u8], def: f32) -> f32 {
    let mut a = A::new();
    a.i[0] = cfg::FLOAT;
    s(&mut a, 0, key);
    a.f[0] = def;
    call(op::CFG, &mut a);
    a.f[0]
}

pub fn cfg_int(key: &[u8], def: i32) -> i32 {
    let mut a = A::new();
    a.i[0] = cfg::INT;
    s(&mut a, 0, key);
    a.i[1] = def;
    call(op::CFG, &mut a);
    a.i[1]
}

pub fn cfg_bool(key: &[u8], def: bool) -> bool {
    let mut a = A::new();
    a.i[0] = cfg::BOOL;
    s(&mut a, 0, key);
    a.i[1] = i32::from(def);
    call(op::CFG, &mut a);
    a.i[1] != 0
}

pub fn cfg_string(key: &[u8], def: &[u8]) -> Vec<u8> {
    let mut a = A::new();
    a.i[0] = cfg::STRING;
    s(&mut a, 0, key);
    s(&mut a, 1, def);
    call(op::CFG, &mut a);
    a.ret_bytes()
}

pub fn cfg_v3(key: &[u8], def: [f32; 3]) -> [f32; 3] {
    let mut a = A::new();
    a.i[0] = cfg::V3;
    s(&mut a, 0, key);
    a.f[..3].copy_from_slice(&def);
    call(op::CFG, &mut a);
    [a.f[0], a.f[1], a.f[2]]
}

pub fn cfg_v2(key: &[u8], def: [f32; 2]) -> [f32; 2] {
    let mut a = A::new();
    a.i[0] = cfg::V2;
    s(&mut a, 0, key);
    a.f[..2].copy_from_slice(&def);
    call(op::CFG, &mut a);
    [a.f[0], a.f[1]]
}

pub fn cfg_color(key: &[u8], def: [f32; 4]) -> [f32; 4] {
    let mut a = A::new();
    a.i[0] = cfg::COLOR;
    s(&mut a, 0, key);
    a.f[..4].copy_from_slice(&def);
    call(op::CFG, &mut a);
    [a.f[0], a.f[1], a.f[2], a.f[3]]
}

pub fn translate(cat: &[u8], key: &[u8]) -> Vec<u32> {
    let mut a = A::new();
    s(&mut a, 0, cat);
    s(&mut a, 1, key);
    call(op::TRANSLATE, &mut a);
    a.ret_wide()
}

pub fn parse_string(text: &[u32]) -> Vec<u32> {
    let mut a = A::new();
    a.w[0] = WStr::of(text);
    call(op::PARSE_STRING, &mut a);
    a.ret_wide()
}

pub fn string_duration(text: &[u32]) -> f32 {
    let mut a = A::new();
    a.w[0] = WStr::of(text);
    call(op::STRING_DURATION, &mut a);
    a.f[0]
}

pub fn gfx_image(name: &[u8], material: i32) -> usize {
    if direct().is_some() {
        return d::gfx_image(name, mat(material));
    }
    let mut a = A::new();
    a.i[0] = gfx::IMAGE;
    a.i[1] = material;
    s(&mut a, 0, name);
    call(op::GFX_NEW, &mut a);
    a.r
}

pub fn gfx_file(name: &[u8]) -> usize {
    if direct().is_some() {
        return d::gfx_texture_file(name, d::MAT_ALPHA, d::TEXTURE_RECT);
    }
    let mut a = A::new();
    a.i[0] = gfx::FILE;
    s(&mut a, 0, name);
    call(op::GFX_NEW, &mut a);
    a.r
}

pub fn gfx_rect(color: [f32; 4], material: i32) -> usize {
    if direct().is_some() {
        return d::gfx_rect(col(color), mat(material), true);
    }
    let mut a = A::new();
    a.i[0] = gfx::RECT;
    a.i[1] = material;
    a.f[..4].copy_from_slice(&color);
    call(op::GFX_NEW, &mut a);
    a.r
}

pub fn gfx_texture(tex: usize, material: i32) -> usize {
    if direct().is_some() {
        return g1_gui::create_gfx_texture(
            g1_gui::current(),
            tex,
            false,
            mat(material),
            d::WHITE,
            true,
            [0.0, 0.0],
            [1.0, 1.0],
        ) as usize;
    }
    let mut a = A::new();
    a.i[0] = gfx::TEXTURE;
    a.i[1] = material;
    a.p[0] = tex;
    call(op::GFX_NEW, &mut a);
    a.r
}

pub fn gfx_destroy(g: usize) {
    if direct().is_some() {
        if g != 0 {
            d::gfx_destroy(g);
        }
        return;
    }
    let mut a = A::new();
    a.i[0] = gfx::DESTROY;
    a.p[0] = g;
    call(op::GFX_OP, &mut a);
}

pub fn gfx_sizes(g: usize) -> ([f32; 2], [f32; 2]) {
    if direct().is_some() {
        return (d::gfx_active_size(g), d::gfx_image_size(g));
    }
    let mut a = A::new();
    a.i[0] = gfx::SIZES;
    a.p[0] = g;
    call(op::GFX_OP, &mut a);
    ([a.f[0], a.f[1]], [a.f[2], a.f[3]])
}

pub fn gfx_set_color(g: usize, c: [f32; 4]) {
    if direct().is_some() {
        unsafe { g1_gfx::ohpl_g1_gfx_set_color(g as *mut Element, &col(c)) };
        return;
    }
    let mut a = A::new();
    a.i[0] = gfx::COLOR;
    a.p[0] = g;
    a.f[..4].copy_from_slice(&c);
    call(op::GFX_OP, &mut a);
}

pub fn gfx_set_active_size(g: usize, sz: [f32; 2]) {
    if direct().is_some() {
        let v = Vector2f { x: sz[0], y: sz[1] };
        unsafe { g1_gfx::ohpl_g1_gfx_set_active_size(g as *mut Element, &v) };
        return;
    }
    let mut a = A::new();
    a.i[0] = gfx::ACTIVE_SIZE;
    a.p[0] = g;
    a.f[..2].copy_from_slice(&sz);
    call(op::GFX_OP, &mut a);
}

pub fn draw_gfx(g: usize, pos: [f32; 3], size: [f32; 2], color: [f32; 4], material: i32) {
    if let Some(set) = direct() {
        d::draw_gfx(set, g, pos, size, col(color), mat(material), 0.0);
        return;
    }
    let mut a = A::new();
    a.p[0] = g;
    a.f[..3].copy_from_slice(&pos);
    a.f[3..5].copy_from_slice(&size);
    a.f[5..9].copy_from_slice(&color);
    a.i[0] = material;
    call(op::DRAW_GFX, &mut a);
}

pub fn draw_font(
    font: usize,
    text: &[u32],
    pos: [f32; 3],
    size: [f32; 2],
    color: [f32; 4],
    align: i32,
) {
    if let Some(set) = direct() {
        gw::draw_font(
            set as *mut Set,
            font,
            text,
            Vector2f {
                x: size[0],
                y: size[1],
            },
            Vector3f {
                x: pos[0],
                y: pos[1],
                z: pos[2],
            },
            col(color),
            align,
        );
        return;
    }
    let mut a = A::new();
    a.p[0] = font;
    a.w[0] = WStr::of(text);
    a.f[..3].copy_from_slice(&pos);
    a.f[3..5].copy_from_slice(&size);
    a.f[5..9].copy_from_slice(&color);
    a.i[0] = align;
    call(op::DRAW_FONT, &mut a);
}

pub fn font_rows(font: usize, width: f32, line: f32, size: f32, text: &[u32]) -> Vec<Vec<u32>> {
    if direct().is_some() {
        let size = Vector2f { x: size, y: size };
        return gw::font_rows(font, width, line, size, text);
    }
    let mut w = A::new();
    w.p[0] = font;
    w.f[0] = width;
    w.f[1] = line;
    w.f[2] = size;
    w.w[0] = WStr::of(text);
    call(op::FONT_WRAP, &mut w);
    let n = usize::try_from(w.i[0]).unwrap_or(0);
    (0..n)
        .map(|r| {
            let mut a = A::new();
            a.i[0] = r as i32;
            call(op::FONT_ROW, &mut a);
            a.ret_wide()
        })
        .collect()
}

pub fn set_flag(kind: i32, v: i32) {
    if let Some(set) = direct() {
        let s = set as *mut Set;
        let on = v != 0;
        match kind {
            set::ACTIVE => g1_set::set_active(s, on),
            set::DRAW_MOUSE => g1_set::set_draw_mouse(s, on),
            set::MOUSE_MOVEMENT => g1_set::set_mouse_movement(s, on),
            set::DRAW_FOCUS => g1_set::set_draw_focus(s, on),
            set::RESET_MOUSE_OVER => unsafe { g1_set::ohpl_g1_set_reset_mouse_over(s) },
            set::GUI_FOCUS => d::gui_focus(if on { set } else { 0 }),
            _ => return set_flag_host(kind, v),
        }
        return;
    }
    set_flag_host(kind, v);
}

fn set_flag_host(kind: i32, v: i32) {
    let mut a = A::new();
    a.i[0] = kind;
    a.i[1] = v;
    call(op::SET_OP, &mut a);
}

pub fn set_widget(kind: i32, w: usize) {
    if let Some(set) = direct() {
        let s = set as *mut Set;
        match kind {
            set::FOCUSED_WIDGET => g1_set::set_focused(s, w),
            set::DEFAULT_NAV => g1_set::set_default_nav(s, w),
            set::CLIP_SET => g1_set::set_current_clip(s, w as *mut Clip),
            _ => return set_widget_host(kind, w),
        }
        return;
    }
    set_widget_host(kind, w);
}

fn set_widget_host(kind: i32, w: usize) {
    let mut a = A::new();
    a.i[0] = kind;
    a.p[0] = w;
    call(op::SET_OP, &mut a);
}

pub fn set_query(kind: i32) -> A {
    let mut a = A::new();
    if let Some(set) = direct() {
        let s = set as *mut Set;
        match kind {
            set::MOUSE_POS => a.f[..2].copy_from_slice(&g1_set::mouse_pos(s)),
            set::MOUSE_Z => a.f[0] = g1_set::mouse_z(s),
            set::GET_FOCUSED => a.r = g1_set::focused_widget(s),
            set::POINTER_GFX => a.r = unsafe { g1_set::ohpl_g1_set_pointer(s) } as usize,
            set::CLIP_CURRENT => a.r = g1_set::current_clip(s) as usize,
            _ => {
                a.i[0] = kind;
                call(op::SET_OP, &mut a);
            }
        }
        return a;
    }
    a.i[0] = kind;
    call(op::SET_OP, &mut a);
    a
}

pub fn clip_child(parent: usize, pos: [f32; 3], size: [f32; 2]) -> usize {
    if direct().is_some() {
        let pos = Vector3f {
            x: pos[0],
            y: pos[1],
            z: pos[2],
        };
        let size = Vector2f {
            x: size[0],
            y: size[1],
        };
        return unsafe { g1_set::ohpl_g1_clip_create_child(parent as *mut Clip, &pos, &size) }
            as usize;
    }
    let mut a = A::new();
    a.i[0] = set::CLIP_CHILD;
    a.p[0] = parent;
    a.f[..3].copy_from_slice(&pos);
    a.f[3..5].copy_from_slice(&size);
    call(op::SET_OP, &mut a);
    a.r
}

pub fn widget_new_image(file: &[u8], pos: [f32; 3], parent: usize) -> usize {
    if let Some(set) = direct() {
        return d::widget_image(set, file, pos, [-1.0, -1.0], d::MAT_ALPHA, false, parent);
    }
    let mut a = A::new();
    a.i[0] = wd::IMAGE;
    s(&mut a, 0, file);
    a.f[..3].copy_from_slice(&pos);
    a.p[0] = parent;
    call(op::WIDGET_NEW, &mut a);
    a.r
}

pub fn widget_new_dummy(pos: [f32; 3]) -> usize {
    if let Some(set) = direct() {
        return d::widget_dummy(set, pos, 0);
    }
    let mut a = A::new();
    a.i[0] = wd::DUMMY;
    a.f[..3].copy_from_slice(&pos);
    call(op::WIDGET_NEW, &mut a);
    a.r
}

pub fn widget_callback(w: usize, msg: i32, token: usize) {
    let mut a = A::new();
    a.p[0] = w;
    a.p[1] = token;
    a.i[0] = msg;
    call(op::WIDGET_CB, &mut a);
}

pub fn game(sub: i32) -> A {
    let mut a = A::new();
    a.i[0] = sub;
    call(op::GAME, &mut a);
    a
}

pub fn game_i(sub: i32, v: i32) -> A {
    let mut a = A::new();
    a.i[0] = sub;
    a.i[1] = v;
    call(op::GAME, &mut a);
    a
}

pub fn game_f(sub: i32, v: f32) -> A {
    let mut a = A::new();
    a.i[0] = sub;
    a.f[0] = v;
    call(op::GAME, &mut a);
    a
}

pub fn game_s(sub: i32, v: &[u8]) -> A {
    let mut a = A::new();
    a.i[0] = sub;
    s(&mut a, 0, v);
    call(op::GAME, &mut a);
    a
}

pub fn game_w(sub: i32, v: &[u32]) -> A {
    let mut a = A::new();
    a.i[0] = sub;
    a.w[0] = WStr::of(v);
    call(op::GAME, &mut a);
    a
}

pub fn ll(sub: i32, a: &mut A) {
    a.i[0] = sub;
    call(op::LL, a);
}

pub fn log(kind: i32, text: &[u8]) {
    let mut a = A::new();
    a.i[0] = kind;
    s(&mut a, 0, text);
    call(op::LOG, &mut a);
}

pub fn widget_get(w: usize, what: i32) -> A {
    let mut a = A::new();
    if direct().is_some() {
        match what {
            wd::GET_SIZE => a.f[..2].copy_from_slice(&d::widget_get_size(w)),
            wd::GET_GLOBAL => {
                let v = gw::global_position(w);
                a.f[..3].copy_from_slice(&[v.x, v.y, v.z]);
            }
            wd::GET_USER_VALUE => a.r = gw::read(w, |g| g.user_value) as isize as usize,
            wd::GET_COLOR_MUL => {
                let c = gw::read(w, |g| g.p.color_mul);
                a.f[..4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
            }
            wd::GET_IMAGE => a.r = gw_kinds::ohpl_gw_image(w) as usize,
            _ => {
                a.p[0] = w;
                a.i[0] = what;
                call(op::WIDGET_GET, &mut a);
            }
        }
        return a;
    }
    a.p[0] = w;
    a.i[0] = what;
    call(op::WIDGET_GET, &mut a);
    a
}

pub fn widget_set(w: usize, what: i32, f: &[f32], i1: i32, p1: usize) {
    if direct().is_some() {
        let at = |i: usize| f.get(i).copied().unwrap_or(0.0);
        match what {
            wd::SET_POSITION => d::widget_pos(w, [at(0), at(1), at(2)]),
            wd::SET_SIZE => d::widget_size(w, [at(0), at(1)]),
            wd::SET_IMAGE => gw_kinds::ohpl_gw_image_set(w, p1 as *mut Element),
            wd::SET_USER_VALUE => gw::with(w, |g| g.user_value = i1).unwrap_or_default(),
            wd::SET_COLOR_MUL => gw::ohpl_gw_set_color_mul(w, &col([at(0), at(1), at(2), at(3)])),
            wd::SET_GLOBAL_UI => gw::ohpl_gw_set_global_ui_listener(w, i1 != 0),
            wd::SET_NAV => {
                let dir = match i1 {
                    0 => 1,
                    1 => 2,
                    2 => 4,
                    _ => 8,
                };
                gw::ohpl_gw_set_focus_navigation(w, dir, p1);
            }
            wd::NAV_FOCUS => {
                gw::process_message(
                    w,
                    MSG_GET_UI_NAV_FOCUS,
                    &crate::gui::set::Msg::zero(),
                    false,
                    false,
                );
            }
            _ => {}
        }
        return;
    }
    let mut a = A::new();
    a.p[0] = w;
    a.p[1] = p1;
    a.i[0] = what;
    a.i[1] = i1;
    if let Some(d) = a.f.get_mut(..f.len()) {
        d.copy_from_slice(f);
    }
    call(op::WIDGET_SET, &mut a);
}

fn wnew(
    kind: i32,
    pos: [f32; 3],
    size: [f32; 2],
    parent: usize,
    file: &[u8],
    text: &[u32],
) -> usize {
    let mut a = A::new();
    a.i[0] = kind;
    a.f[..3].copy_from_slice(&pos);
    a.f[3..5].copy_from_slice(&size);
    a.p[0] = parent;
    s(&mut a, 0, file);
    a.w[0] = WStr::of(text);
    call(op::WIDGET_NEW2, &mut a);
    a.r
}

pub fn widget_label(pos: [f32; 3], size: [f32; 2], text: &[u32], parent: usize) -> usize {
    if let Some(set) = direct() {
        return d::widget_label(set, pos, size, text, parent);
    }
    wnew(wn::LABEL, pos, size, parent, b"", text)
}

pub fn widget_image(file: &[u8], pos: [f32; 3], size: [f32; 2], parent: usize) -> usize {
    if let Some(set) = direct() {
        return d::widget_image(set, file, pos, size, d::MAT_ALPHA, false, parent);
    }
    wnew(wn::IMAGE, pos, size, parent, file, &[])
}

pub fn widget_dummy(pos: [f32; 3], parent: usize) -> usize {
    if let Some(set) = direct() {
        return d::widget_dummy(set, pos, parent);
    }
    wnew(wn::DUMMY, pos, [0.0; 2], parent, b"", &[])
}

pub fn widget_frame(pos: [f32; 3], size: [f32; 2], parent: usize) -> usize {
    if let Some(set) = direct() {
        return d::widget_frame(set, pos, size, parent);
    }
    wnew(wn::FRAME, pos, size, parent, b"", &[])
}

pub fn wx(sub: i32, w: usize) -> A {
    let mut a = A::new();
    if direct().is_some() {
        match sub {
            wx::IS_VISIBLE => a.r = usize::from(gw::is_visible(w)),
            wx::HOVER_OR_FOCUS => {
                a.r = usize::from(gw::read(w, |g| g.base.mouse_over) || gw::has_focus(w));
            }
            wx::GET_TEXT => TEXT.with(|t| {
                let mut t = t.borrow_mut();
                *t = gw::text(w);
                a.rw = WStr::of(&t);
            }),
            wx::GET_FONT_SIZE => {
                let v = gw::read(w, |g| [g.p.font_size.x, g.p.font_size.y]);
                a.f[..2].copy_from_slice(&v);
            }
            wx::GET_FONT => a.r = d::widget_default_font(w),
            wx::GET_ALIGN => a.r = gw_kinds::ohpl_gw_label_align(w) as isize as usize,
            _ => {
                a.i[0] = sub;
                a.p[0] = w;
                call(op::WIDGET_X, &mut a);
            }
        }
        return a;
    }
    a.i[0] = sub;
    a.p[0] = w;
    call(op::WIDGET_X, &mut a);
    a
}

pub fn widget_visible(w: usize, on: bool) {
    if direct().is_some() {
        gw::set_visible(w, on);
        return;
    }
    let mut a = A::new();
    a.i[0] = wx::SET_VISIBLE;
    a.i[1] = i32::from(on);
    a.p[0] = w;
    call(op::WIDGET_X, &mut a);
}

pub fn widget_enabled(w: usize, on: bool) {
    if direct().is_some() {
        gw::set_enabled(w, on);
        return;
    }
    let mut a = A::new();
    a.i[0] = wx::SET_ENABLED;
    a.i[1] = i32::from(on);
    a.p[0] = w;
    call(op::WIDGET_X, &mut a);
}

pub fn widget_setup_label(label: usize, font: usize, align: i32, size: [f32; 2]) {
    if direct().is_some() {
        d::widget_font_color(label, col([1.0; 4]));
        d::widget_font_size(label, size);
        d::label_align(label, align);
        d::widget_font_type(label, font);
        return;
    }
    let mut a = A::new();
    a.i[0] = wx::SETUP_LABEL;
    a.p[0] = label;
    a.p[1] = font;
    a.i[1] = align;
    a.f[..4].copy_from_slice(&[1.0; 4]);
    a.f[4..6].copy_from_slice(&size);
    call(op::WIDGET_X, &mut a);
}

pub fn widget_destroy(w: usize) {
    if let Some(set) = direct() {
        d::widget_destroy(set, w);
        return;
    }
    let mut a = A::new();
    a.i[0] = wx::DESTROY;
    a.p[0] = w;
    call(op::WIDGET_X, &mut a);
}

pub fn font_length(font: usize, size: [f32; 2], text: &[u32]) -> f32 {
    if direct().is_some() {
        return gw::font_length(
            font,
            Vector2f {
                x: size[0],
                y: size[1],
            },
            text,
        );
    }
    let mut a = A::new();
    a.i[0] = wx::FONT_LENGTH;
    a.p[0] = font;
    a.f[..2].copy_from_slice(&size);
    a.w[0] = WStr::of(text);
    call(op::WIDGET_X, &mut a);
    a.f[0]
}

pub fn gui_init(a: &mut A) {
    call(op::GUI_INIT, a);
    SETS.with(|s| {
        let (inv, jrn) = s.get();
        s.set(if FLAVOR.get() >= JOURNAL_BASE {
            (inv, a.r)
        } else {
            (a.r, jrn)
        });
    });
}

pub fn jgame(sub: i32) -> A {
    let mut a = A::new();
    a.i[0] = sub;
    call(op::JGAME, &mut a);
    a
}

pub fn render_background(screen_tex: usize, bg_tex: usize, size: [f32; 2]) {
    let step = |sub: i32, f: &dyn Fn(&mut A)| {
        let mut a = A::new();
        f(&mut a);
        ll(sub, &mut a);
        a.r
    };
    let fb = step(ll::FB_NEW, &|a| a.p[0] = bg_tex);
    step(ll::BG_SCREEN, &|a| a.i[1] = 0);
    step(ll::BLEND, &|a| a.i[1] = 0);
    step(ll::DEPTH_TEST, &|a| a.i[1] = 0);
    step(ll::DEPTH_WRITE, &|a| a.i[1] = 0);
    step(ll::ORTHO, &|a| a.f[..2].copy_from_slice(&size));
    step(ll::IDENTITY, &|_| {});
    step(ll::COPY_SCREEN, &|a| a.p[0] = screen_tex);
    step(ll::PROGRAM, &|a| a.i[1] = 1);
    step(ll::SET_FB, &|a| a.p[0] = fb);
    step(ll::SET_TEXTURE, &|a| a.p[0] = screen_tex);
    step(ll::DRAW_QUAD, &|a| a.f[..2].copy_from_slice(&size));
    step(ll::PROGRAM, &|a| a.i[1] = 0);
    step(ll::SET_FB, &|a| a.p[0] = 0);
    step(ll::SET_TEXTURE, &|a| a.p[0] = 0);
    step(ll::BG_SCREEN, &|a| a.i[1] = 1);
    step(ll::COPY_SCREEN, &|a| a.p[0] = screen_tex);
    step(ll::SET_TEXTURE, &|a| a.p[0] = 0);
    step(ll::SET_FB, &|a| a.p[0] = 0);
    step(ll::DEPTH_TEST, &|a| a.i[1] = 1);
    step(ll::FLUSH, &|_| {});
    step(ll::FB_DESTROY, &|a| a.p[0] = fb);
}

pub fn texture_new(name: &[u8], clamp: bool, w: i32, h: i32) -> usize {
    let mut t = A::new();
    t.s[0] = Str::of(name);
    t.i[1] = i32::from(clamp);
    t.i[2] = w;
    t.i[3] = h;
    ll(ll::TEXTURE_NEW, &mut t);
    t.r
}

pub fn texture_destroy(tex: usize) {
    let mut a = A::new();
    a.p[0] = tex;
    ll(ll::TEXTURE_DESTROY, &mut a);
}
