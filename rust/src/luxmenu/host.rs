//! Host ops of the C++ GUI and engine objects the menu windows drive; one dispatch function whose
//! codes and argument layout are mirrored in `amnesia/src/game/RustMenuHost.cpp`.

use super::gui;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const NSTR: usize = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Args {
    pub p: [usize; 6],
    pub f: [f32; 6],
    pub i: [i32; 4],
    pub s: [*const u32; NSTR],
    pub n: [usize; NSTR],
}

impl Args {
    pub const fn new() -> Args {
        Args {
            p: [0; 6],
            f: [0.0; 6],
            i: [0; 4],
            s: [std::ptr::null(); NSTR],
            n: [0; NSTR],
        }
    }
}

impl Default for Args {
    fn default() -> Self {
        Args::new()
    }
}

pub type HostFn = unsafe extern "C" fn(code: i32, a: *mut Args) -> usize;

static HOST: AtomicUsize = AtomicUsize::new(0);

pub fn set_host(f: HostFn) {
    HOST.store(f as usize, Ordering::Release);
}

pub fn call(code: i32, a: &mut Args) -> usize {
    #[cfg(not(test))]
    if code == op::SET_WINDOW_ACTIVE {
        super::mainmenu::set_window(a.i[0] as usize);
        return 0;
    }
    #[cfg(test)]
    {
        super::fake::call(code, a)
    }
    #[cfg(not(test))]
    {
        let raw = HOST.load(Ordering::Acquire);
        if raw == 0 {
            return 0;
        }
        let f: HostFn = unsafe { std::mem::transmute::<usize, HostFn>(raw) };
        unsafe { f(code, a) }
    }
}

pub mod op {

    pub const ADD_CALLBACK: i32 = 51;

    pub const MSGBOX: i32 = 91;

    pub const SET_WINDOW_ACTIVE: i32 = 100;
    pub const TRANSLATE: i32 = 101;
    pub const OPT_READ: i32 = 102;
    pub const OPT_APPLY: i32 = 103;
    pub const SAVE_CONFIG: i32 = 104;
    pub const NEEDS_RESTART: i32 = 105;
    pub const RESTART_WARNING: i32 = 106;
    pub const SET_GAMMA: i32 = 107;
    pub const SET_MOUSE_SENS: i32 = 108;
    pub const SET_PAD_SENS: i32 = 109;
    pub const SET_VOLUME: i32 = 110;
    pub const PLAY_SANITY: i32 = 111;
    pub const GAMEPAD_PRESENT: i32 = 112;
    pub const SHOW_COMMENTARY_CFG: i32 = 114;
    pub const LANG_FILES: i32 = 115;
    pub const LIST_STR: i32 = 116;
    pub const VIDEO_MODES: i32 = 117;
    pub const VIDEO_MODE: i32 = 118;
    pub const DISPLAY_NAME: i32 = 119;
    pub const SND_DEVICES: i32 = 120;
    pub const SND_DEVICE: i32 = 121;

    pub const ACTIONS: i32 = 140;
    pub const ACTION: i32 = 141;
    pub const DEFAULT_INPUTS: i32 = 142;
    pub const DEFAULT_INPUT: i32 = 143;
    pub const INITIAL_INPUTS: i32 = 144;
    pub const ACTION_CLEAR: i32 = 145;
    pub const ACTION_ADD: i32 = 146;
    pub const ACTION_NAME: i32 = 147;
    pub const GUI_MOUSE: i32 = 148;
    pub const AXIS_RANGE: i32 = 149;
    #[cfg(test)]
    pub use super::super::gui_fake::ops::*;
}

pub mod msg {
    pub const ON_UPDATE: i32 = 0;
    pub const BUTTON_PRESSED: i32 = 1;
    pub const UI_BUTTON: i32 = 2;
    pub const SELECTION: i32 = 3;
    pub const CHECK: i32 = 4;
    pub const SLIDER_MOVE: i32 = 5;
    pub const MOUSE_MOVE: i32 = 6;
    pub const GET_NAV_FOCUS: i32 = 7;
    pub const LOSE_NAV_FOCUS: i32 = 8;
    pub const MOUSE_ENTER: i32 = 9;
    pub const MOUSE_LEAVE: i32 = 10;
    pub const MOUSE_DOWN: i32 = 11;
    pub const TEXT_CHANGE: i32 = 12;
    pub const KEY_PRESS: i32 = 13;
    pub const UI_ARROW: i32 = 14;
    pub const GAMEPAD: i32 = 15;
    pub const ON_DRAW: i32 = 16;
}

pub const UP: i32 = 0;
pub const RIGHT: i32 = 1;
pub const DOWN: i32 = 2;
pub const LEFT: i32 = 3;

pub const UI_PRIMARY: i32 = 1;
pub const UI_SECONDARY: i32 = 2;
pub const UI_PREV_PAGE: i32 = 4;
pub const UI_NEXT_PAGE: i32 = 8;
pub const KEY_ESCAPE: i32 = 5;
pub const PAD_B: i32 = 1;
pub const MOUSE_LEFT: i32 = 1;

pub type S = Vec<u32>;

pub fn w(s: &str) -> S {
    s.chars().map(u32::from).collect()
}

pub fn narrow(s: &[u32]) -> String {
    s.iter().filter_map(|&c| char::from_u32(c)).collect()
}

fn read_str(a: &Args, slot: usize) -> S {
    let (Some(&p), Some(&n)) = (a.s.get(slot), a.n.get(slot)) else {
        return S::new();
    };
    if p.is_null() || n == 0 {
        return S::new();
    }
    unsafe { std::slice::from_raw_parts(p, n) }.to_vec()
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Wd(pub usize);

pub fn tr(cat: &str, name: &str) -> S {
    let (c, n) = (w(cat), w(name));
    let mut a = Args::new();
    a.s[0] = c.as_ptr();
    a.n[0] = c.len();
    a.s[1] = n.as_ptr();
    a.n[1] = n.len();
    call(op::TRANSLATE, &mut a);
    read_str(&a, 0)
}

pub fn simple(code: i32, i0: i32) -> usize {
    let mut a = Args::new();
    a.i[0] = i0;
    call(code, &mut a)
}

pub fn simple_f(code: i32, f0: f32) {
    let mut a = Args::new();
    a.f[0] = f0;
    call(code, &mut a);
}

pub fn string_op(code: i32, i0: i32) -> S {
    let mut a = Args::new();
    a.i[0] = i0;
    call(code, &mut a);
    read_str(&a, 0)
}

impl Wd {
    pub fn is_null(self) -> bool {
        self.0 == 0
    }

    pub fn size(self) -> (f32, f32) {
        let s = gui::size(self.0);
        (s[0], s[1])
    }

    pub fn local_pos(self) -> [f32; 3] {
        gui::local_pos(self.0)
    }

    pub fn global_pos(self) -> [f32; 3] {
        gui::global_pos(self.0)
    }

    pub fn set_size(self, x: f32, y: f32) {
        gui::set_size(self.0, [x, y]);
    }

    pub fn set_pos(self, p: [f32; 3]) {
        gui::set_pos(self.0, p);
    }

    pub fn set_text(self, t: &[u32]) {
        gui::set_text(self.0, t);
    }

    pub fn text(self) -> S {
        gui::text(self.0)
    }

    pub fn set_visible(self, v: bool) {
        gui::set_visible(self.0, v);
    }

    pub fn set_enabled(self, v: bool) {
        gui::set_enabled(self.0, v);
    }

    pub fn is_visible(self) -> bool {
        gui::is_visible(self.0)
    }

    pub fn set_user_data(self, v: usize) {
        gui::set_user_data(self.0, v);
    }

    pub fn user_data(self) -> usize {
        gui::user_data(self.0)
    }

    pub fn set_user_value(self, v: i32) {
        gui::set_user_value(self.0, v);
    }

    pub fn user_value(self) -> i32 {
        gui::user_value(self.0)
    }

    pub fn set_nav(self, dir: i32, to: Wd) {
        gui::set_nav(self.0, dir, to.0);
    }

    pub fn set_global_ui(self, v: bool) {
        gui::set_global_ui(self.0, v);
    }

    pub fn set_static(self, v: bool) {
        gui::set_static(self.0, v);
    }

    pub fn font_color(self) -> [f32; 4] {
        gui::font_color(self.0)
    }

    pub fn set_font_color(self, c: [f32; 4]) {
        gui::set_font_color(self.0, c);
    }

    pub fn font_size(self) -> (f32, f32) {
        let s = gui::font_size(self.0);
        (s[0], s[1])
    }

    pub fn set_font_size(self, x: f32, y: f32) {
        gui::set_font_size(self.0, [x, y]);
    }

    pub fn text_length(self) -> f32 {
        gui::text_length(self.0)
    }

    pub fn set_word_wrap(self, v: bool) {
        gui::set_word_wrap(self.0, v);
    }

    pub fn set_clip(self, v: bool) {
        gui::set_clip(self.0, v);
    }

    pub fn set_scroll_speed(self, v: f32) {
        gui::set_scroll_speed(self.0, v);
    }

    pub fn set_draw_bg(self, v: bool) {
        gui::set_draw_bg(self.0, v);
    }

    pub fn set_bg_color(self, c: [f32; 4]) {
        gui::set_bg_color(self.0, c);
    }

    pub fn set_center_align(self) {
        gui::set_center_align(self.0);
    }

    pub fn set_autosize(self, v: bool) {
        gui::set_autosize(self.0, v);
    }

    pub fn set_scroll_offset(self, v: f32) {
        gui::set_scroll_offset(self.0, v);
    }

    pub fn parent(self) -> Wd {
        Wd(gui::parent(self.0))
    }

    pub fn on(self, message: i32, token: usize) {
        let mut a = Args::new();
        a.p[0] = self.0;
        a.i[0] = message;
        a.p[1] = token;
        call(op::ADD_CALLBACK, &mut a);
    }

    pub fn set_checked(self, v: bool, callback: bool) {
        gui::set_checked(self.0, v, callback);
    }

    pub fn checked(self) -> bool {
        gui::checked(self.0)
    }

    pub fn combo_add(self, t: &[u32]) {
        gui::combo_add(self.0, t);
    }

    pub fn combo_clear(self) {
        gui::combo_clear(self.0);
    }

    pub fn combo_select(self, item: i32, move_list: bool, callback: bool) {
        gui::combo_select(self.0, item, move_list, callback);
    }

    pub fn combo_selected(self) -> i32 {
        gui::combo_selected(self.0)
    }

    pub fn combo_num(self) -> i32 {
        gui::combo_num(self.0)
    }

    pub fn slider_set_max(self, v: i32) {
        gui::slider_set_max(self.0, v);
    }

    pub fn slider_set_bar(self, v: i32) {
        gui::slider_set_bar(self.0, v);
    }

    pub fn slider_set(self, v: i32, callback: bool) {
        gui::slider_set(self.0, v, callback);
    }

    pub fn slider_value(self) -> i32 {
        gui::slider_value(self.0)
    }

    pub fn slider_max(self) -> i32 {
        gui::slider_max(self.0)
    }

    pub fn tab_add(self, t: &[u32]) -> Wd {
        Wd(gui::tab_add(self.0, t))
    }

    pub fn tab_num(self) -> i32 {
        gui::tab_num(self.0)
    }

    pub fn tab_get(self, i: i32) -> Wd {
        Wd(gui::tab_get(self.0, i))
    }

    pub fn tab_top(self) -> Wd {
        Wd(gui::tab_top(self.0))
    }

    pub fn tab_label(self) -> Wd {
        Wd(gui::tab_label(self.0))
    }

    pub fn tab_frame(self) -> Wd {
        Wd(gui::tab_frame(self.0))
    }

    pub fn frame_of(self) -> Wd {
        Wd(gui::frame_of(self.0))
    }

    pub fn frame_scroll_to(self, x: f32, y: f32) {
        gui::frame_scroll_to(self.0, x, y);
    }

    pub fn frame_scroll(self) -> [f32; 3] {
        gui::frame_scroll(self.0)
    }

    pub fn mouse_over(self) -> bool {
        gui::mouse_over(self.0)
    }

    pub fn frame_draw_bg(self, v: bool) {
        gui::frame_draw_bg(self.0, v);
    }
}

#[derive(Clone, Copy)]
pub struct Set(pub usize);

impl Set {
    pub fn window(self, pos: [f32; 3], size: (f32, f32), title: &[u32]) -> Wd {
        Wd(gui::window(self.0, pos, size, title))
    }

    pub fn button(self, pos: [f32; 3], size: (f32, f32), text: &[u32], parent: Wd) -> Wd {
        Wd(gui::button(self.0, parent.0, pos, size, text))
    }

    pub fn label(self, pos: [f32; 3], size: (f32, f32), text: &[u32], parent: Wd) -> Wd {
        Wd(gui::label(self.0, parent.0, pos, size, text))
    }

    pub fn checkbox(self, pos: [f32; 3], size: (f32, f32), text: &[u32], parent: Wd) -> Wd {
        Wd(gui::checkbox(self.0, parent.0, pos, size, text))
    }

    pub fn combo(self, pos: [f32; 3], size: (f32, f32), parent: Wd) -> Wd {
        Wd(gui::combo(self.0, parent.0, pos, size))
    }

    pub fn slider(self, pos: [f32; 3], size: (f32, f32), parent: Wd) -> Wd {
        Wd(gui::slider(self.0, parent.0, pos, size))
    }

    pub fn tabframe(self, pos: [f32; 3], size: (f32, f32), parent: Wd) -> Wd {
        Wd(gui::tabframe(self.0, parent.0, pos, size))
    }

    pub fn group(self, pos: [f32; 3], size: (f32, f32), text: &[u32], parent: Wd) -> Wd {
        Wd(gui::group(self.0, parent.0, pos, size, text))
    }

    pub fn dummy(self, pos: [f32; 3], parent: Wd) -> Wd {
        Wd(gui::dummy(self.0, parent.0, pos))
    }

    pub fn frame(self, pos: [f32; 3], size: (f32, f32), parent: Wd) -> Wd {
        Wd(gui::frame(self.0, parent.0, pos, size))
    }

    pub fn image(self, file: &str, pos: [f32; 3], size: (f32, f32), parent: Wd, name: &str) -> Wd {
        Wd(gui::image(self.0, parent.0, pos, size, file, name))
    }

    pub fn popup_active(self) -> bool {
        gui::popup_active(self.0)
    }

    pub fn set_default_nav(self, to: Wd) {
        gui::set_default_nav(self.0, to.0);
    }

    pub fn set_focused(self, to: Wd) {
        gui::set_focused(self.0, to.0);
    }

    pub fn set_attention(self, to: Wd) {
        gui::set_attention(self.0, to.0);
    }

    pub fn push_attention(self) {
        gui::push_attention(self.0);
    }

    pub fn pop_attention(self) {
        gui::pop_attention(self.0);
    }

    pub fn push_focused(self) {
        gui::push_focused(self.0);
    }

    pub fn pop_focused(self) {
        gui::pop_focused(self.0);
    }

    pub fn push_default_nav(self) {
        gui::push_default_nav(self.0);
    }

    pub fn set_mouse_move(self, v: bool) {
        gui::set_mouse_move(self.0, v);
    }

    pub fn set_draw_mouse(self, v: bool) {
        gui::set_draw_mouse(self.0, v);
    }

    pub fn msgbox(self, strs: [&[u32]; 4], token: usize) -> usize {
        let mut a = Args::new();
        a.p[0] = self.0;
        a.p[1] = token;
        for (k, s) in strs.iter().enumerate() {
            if let (Some(p), Some(n)) = (a.s.get_mut(k), a.n.get_mut(k)) {
                *p = s.as_ptr();
                *n = s.len();
            }
        }
        call(op::MSGBOX, &mut a)
    }

    pub fn restart_warning(self, token: usize) -> bool {
        let mut a = Args::new();
        a.p[0] = self.0;
        a.p[1] = token;
        call(op::RESTART_WARNING, &mut a) != 0
    }
}

pub fn host_list_str(list: i32, i: i32) -> S {
    let mut a = Args::new();
    a.i[0] = list;
    a.i[1] = i;
    call(op::LIST_STR, &mut a);
    read_str(&a, 0)
}
