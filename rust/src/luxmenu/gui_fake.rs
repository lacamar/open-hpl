use super::fake;
use super::host::Args;

pub mod ops {
    pub const WINDOW: i32 = 1;
    pub const BUTTON: i32 = 2;
    pub const LABEL: i32 = 3;
    pub const CHECKBOX: i32 = 4;
    pub const COMBO: i32 = 5;
    pub const SLIDER: i32 = 6;
    pub const TABFRAME: i32 = 7;
    pub const IMAGE: i32 = 8;
    pub const GROUP: i32 = 9;
    pub const DUMMY: i32 = 10;
    pub const FRAME: i32 = 11;
    pub const SIZE: i32 = 20;
    pub const LOCAL_POS: i32 = 21;
    pub const SET_SIZE: i32 = 22;
    pub const SET_POS: i32 = 23;
    pub const SET_TEXT: i32 = 24;
    pub const GET_TEXT: i32 = 25;
    pub const SET_VISIBLE: i32 = 26;
    pub const SET_ENABLED: i32 = 27;
    pub const IS_VISIBLE: i32 = 28;
    pub const SET_USER_DATA: i32 = 29;
    pub const GET_USER_DATA: i32 = 30;
    pub const SET_USER_VALUE: i32 = 31;
    pub const GET_USER_VALUE: i32 = 32;
    pub const SET_NAV: i32 = 33;
    pub const SET_GLOBAL_UI: i32 = 34;
    pub const SET_STATIC: i32 = 35;
    pub const FONT_COLOR: i32 = 36;
    pub const SET_FONT_COLOR: i32 = 37;
    pub const FONT_SIZE: i32 = 38;
    pub const SET_FONT_SIZE: i32 = 39;
    pub const TEXT_LENGTH: i32 = 40;
    pub const SET_WORD_WRAP: i32 = 41;
    pub const SET_CLIP: i32 = 42;
    pub const SET_SCROLL_SPEED: i32 = 43;
    pub const SET_DRAW_BG: i32 = 44;
    pub const SET_BG_COLOR: i32 = 45;
    pub const SET_ALIGN: i32 = 46;
    pub const SET_AUTOSIZE: i32 = 47;
    pub const SET_SCROLL_OFFSET: i32 = 48;
    pub const PARENT: i32 = 49;
    pub const GLOBAL_POS: i32 = 50;
    pub const SET_CHECKED: i32 = 52;
    pub const IS_CHECKED: i32 = 53;
    pub const COMBO_ADD: i32 = 54;
    pub const COMBO_CLEAR: i32 = 55;
    pub const COMBO_SELECT: i32 = 56;
    pub const COMBO_SELECTED: i32 = 57;
    pub const COMBO_NUM: i32 = 58;
    pub const SLIDER_MAX: i32 = 59;
    pub const SLIDER_BAR: i32 = 60;
    pub const SLIDER_SET: i32 = 61;
    pub const SLIDER_GET: i32 = 62;
    pub const SLIDER_GET_MAX: i32 = 63;
    pub const TAB_ADD: i32 = 64;
    pub const TAB_NUM: i32 = 65;
    pub const TAB_GET: i32 = 66;
    pub const TAB_TOP: i32 = 67;
    pub const TAB_LABEL: i32 = 68;
    pub const TAB_FRAME: i32 = 69;
    pub const FRAME_OF: i32 = 70;
    pub const FRAME_SCROLL_TO: i32 = 71;
    pub const FRAME_SCROLL: i32 = 72;
    pub const FRAME_DRAW_BG: i32 = 73;
    pub const MOUSE_OVER: i32 = 74;
    pub const POPUP_ACTIVE: i32 = 80;
    pub const SET_DEFAULT_NAV: i32 = 81;
    pub const SET_FOCUSED: i32 = 82;
    pub const PUSH_ATTENTION: i32 = 83;
    pub const POP_ATTENTION: i32 = 84;
    pub const PUSH_FOCUSED: i32 = 85;
    pub const POP_FOCUSED: i32 = 86;
    pub const PUSH_DEFAULT_NAV: i32 = 87;
    pub const SET_ATTENTION: i32 = 88;
    pub const SET_MOUSE_MOVE: i32 = 89;
    pub const SET_DRAW_MOUSE: i32 = 90;
}

pub mod codes {
    pub const SKIN_NEW: i32 = 200;
    pub const SET_NEW: i32 = 201;
    pub const SET_ACTIVE: i32 = 204;
    pub const GFX_RECT: i32 = 212;
    pub const GFX_IMAGE: i32 = 213;
    pub const GFX_SIZE: i32 = 214;
    pub const GFX_TEX: i32 = 215;
    pub const GFX_DESTROY: i32 = 216;
    pub const DRAW_GFX: i32 = 217;
    pub const SET_VSIZE: i32 = 218;
    pub const WIDGET_DESTROY: i32 = 219;
    pub const SET_DESTROY_ALL: i32 = 220;
    pub const WIDGET_HAS_FOCUS: i32 = 222;
    pub const WIDGET_ENABLED: i32 = 223;
    pub const WIDGET_NAV: i32 = 224;
    pub const WIDGET_FONT_TYPE: i32 = 225;
    pub const WIDGET_FONT_LEN: i32 = 226;
    pub const SET_DRAW_FOCUS: i32 = 228;
    pub const SET_GET_DRAW_FOCUS: i32 = 229;
    pub const SET_GET_FOCUSED: i32 = 230;
    pub const LABEL_NAMED: i32 = 254;
    pub const WIDGET_SET_GLOBAL_POS: i32 = 256;
    pub const GUI_FOCUS: i32 = 257;
    pub const WIDGET_CENTER: i32 = 258;
}

use codes as code;
use ops as o;

fn wide(s: &str) -> Vec<u32> {
    s.chars().map(u32::from).collect()
}

fn at(w: usize) -> Args {
    let mut a = Args::new();
    a.p[0] = w;
    a
}

fn text_arg(a: &mut Args, slot: usize, t: &[u32]) {
    a.s[slot] = t.as_ptr();
    a.n[slot] = t.len();
}

fn flag_op(code: i32, w: usize, v: bool) {
    let mut a = at(w);
    a.i[0] = i32::from(v);
    fake::call(code, &mut a);
}

fn run(code: i32, w: usize) -> usize {
    fake::call(code, &mut at(w))
}

fn run_a(code: i32, mut a: Args) -> (usize, Args) {
    let r = fake::call(code, &mut a);
    (r, a)
}

fn out_text(a: &Args) -> Vec<u32> {
    let (p, n) = (a.s[0], a.n[0]);
    if p.is_null() || n == 0 {
        return Vec::new();
    }
    unsafe { std::slice::from_raw_parts(p, n) }.to_vec()
}

fn create(
    code: i32,
    set: usize,
    parent: usize,
    pos: [f32; 3],
    size: (f32, f32),
    t: &[u32],
    i1: i32,
) -> usize {
    let mut a = at(set);
    a.p[1] = parent;
    a.f[..3].copy_from_slice(&pos);
    a.f[3] = size.0;
    a.f[4] = size.1;
    a.i[1] = i1;
    text_arg(&mut a, 0, t);
    fake::call(code, &mut a)
}

pub fn window(set: usize, pos: [f32; 3], size: (f32, f32), title: &[u32]) -> usize {
    create(o::WINDOW, set, 0, pos, size, title, 0)
}

pub fn button(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32), text: &[u32]) -> usize {
    create(o::BUTTON, set, parent, pos, size, text, 0)
}

pub fn label(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32), text: &[u32]) -> usize {
    create(o::LABEL, set, parent, pos, size, text, 0)
}

pub fn checkbox(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32), text: &[u32]) -> usize {
    create(o::CHECKBOX, set, parent, pos, size, text, 0)
}

pub fn combo(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32)) -> usize {
    create(o::COMBO, set, parent, pos, size, &[], 0)
}

pub fn slider(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32)) -> usize {
    create(o::SLIDER, set, parent, pos, size, &[], 0)
}

pub fn tabframe(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32)) -> usize {
    create(o::TABFRAME, set, parent, pos, size, &[], 1)
}

pub fn group(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32), text: &[u32]) -> usize {
    create(o::GROUP, set, parent, pos, size, text, 0)
}

pub fn dummy(set: usize, parent: usize, pos: [f32; 3]) -> usize {
    create(o::DUMMY, set, parent, pos, (0.0, 0.0), &[], 0)
}

pub fn frame(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32)) -> usize {
    create(o::FRAME, set, parent, pos, size, &[], 0)
}

pub fn image(
    set: usize,
    parent: usize,
    pos: [f32; 3],
    size: (f32, f32),
    file: &str,
    name: &str,
) -> usize {
    let (f, n) = (wide(file), wide(name));
    let mut a = at(set);
    a.p[1] = parent;
    a.f[..3].copy_from_slice(&pos);
    a.f[3] = size.0;
    a.f[4] = size.1;
    text_arg(&mut a, 0, &f);
    text_arg(&mut a, 1, &n);
    fake::call(o::IMAGE, &mut a)
}

pub fn size(w: usize) -> [f32; 2] {
    let (_, a) = run_a(o::SIZE, at(w));
    [a.f[0], a.f[1]]
}

pub fn local_pos(w: usize) -> [f32; 3] {
    let (_, a) = run_a(o::LOCAL_POS, at(w));
    [a.f[0], a.f[1], a.f[2]]
}

pub fn global_pos(w: usize) -> [f32; 3] {
    let (_, a) = run_a(o::GLOBAL_POS, at(w));
    [a.f[0], a.f[1], a.f[2]]
}

pub fn set_size(w: usize, s: [f32; 2]) {
    let mut a = at(w);
    a.f[..2].copy_from_slice(&s);
    fake::call(o::SET_SIZE, &mut a);
}

pub fn set_pos(w: usize, p: [f32; 3]) {
    let mut a = at(w);
    a.f[..3].copy_from_slice(&p);
    fake::call(o::SET_POS, &mut a);
}

pub fn set_text(w: usize, t: &[u32]) {
    let mut a = at(w);
    text_arg(&mut a, 0, t);
    fake::call(o::SET_TEXT, &mut a);
}

pub fn text(w: usize) -> Vec<u32> {
    let (_, a) = run_a(o::GET_TEXT, at(w));
    out_text(&a)
}

pub fn set_visible(w: usize, v: bool) {
    flag_op(o::SET_VISIBLE, w, v);
}

pub fn set_enabled(w: usize, v: bool) {
    flag_op(o::SET_ENABLED, w, v);
}

pub fn is_visible(w: usize) -> bool {
    run(o::IS_VISIBLE, w) != 0
}

pub fn set_user_data(w: usize, v: usize) {
    let mut a = at(w);
    a.p[1] = v;
    fake::call(o::SET_USER_DATA, &mut a);
}

pub fn user_data(w: usize) -> usize {
    run(o::GET_USER_DATA, w)
}

pub fn set_user_value(w: usize, v: i32) {
    let mut a = at(w);
    a.i[0] = v;
    fake::call(o::SET_USER_VALUE, &mut a);
}

pub fn user_value(w: usize) -> i32 {
    run(o::GET_USER_VALUE, w) as i32
}

pub fn set_nav(w: usize, dir: i32, to: usize) {
    let mut a = at(w);
    a.i[0] = dir;
    a.p[1] = to;
    fake::call(o::SET_NAV, &mut a);
}

pub fn set_global_ui(w: usize, v: bool) {
    flag_op(o::SET_GLOBAL_UI, w, v);
}

pub fn set_static(w: usize, v: bool) {
    flag_op(o::SET_STATIC, w, v);
}

pub fn font_color(w: usize) -> [f32; 4] {
    let (_, a) = run_a(o::FONT_COLOR, at(w));
    [a.f[0], a.f[1], a.f[2], a.f[3]]
}

pub fn set_font_color(w: usize, c: [f32; 4]) {
    let mut a = at(w);
    a.f[..4].copy_from_slice(&c);
    fake::call(o::SET_FONT_COLOR, &mut a);
}

pub fn font_size(w: usize) -> [f32; 2] {
    let (_, a) = run_a(o::FONT_SIZE, at(w));
    [a.f[0], a.f[1]]
}

pub fn set_font_size(w: usize, s: [f32; 2]) {
    let mut a = at(w);
    a.f[..2].copy_from_slice(&s);
    fake::call(o::SET_FONT_SIZE, &mut a);
}

pub fn text_length(w: usize) -> f32 {
    run_a(o::TEXT_LENGTH, at(w)).1.f[0]
}

pub fn set_word_wrap(w: usize, v: bool) {
    flag_op(o::SET_WORD_WRAP, w, v);
}

pub fn set_clip(w: usize, v: bool) {
    flag_op(o::SET_CLIP, w, v);
}

pub fn set_scroll_speed(w: usize, v: f32) {
    let mut a = at(w);
    a.f[0] = v;
    fake::call(o::SET_SCROLL_SPEED, &mut a);
}

pub fn set_draw_bg(w: usize, v: bool) {
    flag_op(o::SET_DRAW_BG, w, v);
}

pub fn set_bg_color(w: usize, c: [f32; 4]) {
    let mut a = at(w);
    a.f[..4].copy_from_slice(&c);
    fake::call(o::SET_BG_COLOR, &mut a);
}

pub fn set_center_align(w: usize) {
    flag_op(o::SET_ALIGN, w, true);
}

pub fn set_autosize(w: usize, v: bool) {
    flag_op(o::SET_AUTOSIZE, w, v);
}

pub fn set_scroll_offset(w: usize, v: f32) {
    let mut a = at(w);
    a.f[0] = v;
    fake::call(o::SET_SCROLL_OFFSET, &mut a);
}

pub fn parent(w: usize) -> usize {
    run(o::PARENT, w)
}

pub fn set_checked(w: usize, v: bool, callback: bool) {
    let mut a = at(w);
    a.i[0] = i32::from(v);
    a.i[1] = i32::from(callback);
    fake::call(o::SET_CHECKED, &mut a);
}

pub fn checked(w: usize) -> bool {
    run(o::IS_CHECKED, w) != 0
}

pub fn combo_add(w: usize, t: &[u32]) {
    let mut a = at(w);
    text_arg(&mut a, 0, t);
    fake::call(o::COMBO_ADD, &mut a);
}

pub fn combo_clear(w: usize) {
    run(o::COMBO_CLEAR, w);
}

pub fn combo_select(w: usize, item: i32, move_list: bool, callback: bool) {
    let mut a = at(w);
    a.i[0] = item;
    a.i[1] = i32::from(move_list);
    a.i[2] = i32::from(callback);
    fake::call(o::COMBO_SELECT, &mut a);
}

pub fn combo_selected(w: usize) -> i32 {
    run(o::COMBO_SELECTED, w) as i32
}

pub fn combo_num(w: usize) -> i32 {
    run(o::COMBO_NUM, w) as i32
}

fn int_op(code: i32, w: usize, v: i32) {
    let mut a = at(w);
    a.i[0] = v;
    fake::call(code, &mut a);
}

pub fn slider_set_max(w: usize, v: i32) {
    int_op(o::SLIDER_MAX, w, v);
}

pub fn slider_set_bar(w: usize, v: i32) {
    int_op(o::SLIDER_BAR, w, v);
}

pub fn slider_set(w: usize, v: i32, callback: bool) {
    let mut a = at(w);
    a.i[0] = v;
    a.i[1] = i32::from(callback);
    fake::call(o::SLIDER_SET, &mut a);
}

pub fn slider_value(w: usize) -> i32 {
    run(o::SLIDER_GET, w) as i32
}

pub fn slider_max(w: usize) -> i32 {
    run(o::SLIDER_GET_MAX, w) as i32
}

pub fn tab_add(w: usize, t: &[u32]) -> usize {
    let mut a = at(w);
    text_arg(&mut a, 0, t);
    fake::call(o::TAB_ADD, &mut a)
}

pub fn tab_num(w: usize) -> i32 {
    run(o::TAB_NUM, w) as i32
}

pub fn tab_get(w: usize, i: i32) -> usize {
    let mut a = at(w);
    a.i[0] = i;
    fake::call(o::TAB_GET, &mut a)
}

pub fn tab_top(w: usize) -> usize {
    run(o::TAB_TOP, w)
}

pub fn tab_label(w: usize) -> usize {
    run(o::TAB_LABEL, w)
}

pub fn tab_frame(w: usize) -> usize {
    run(o::TAB_FRAME, w)
}

pub fn frame_of(w: usize) -> usize {
    run(o::FRAME_OF, w)
}

pub fn frame_scroll_to(w: usize, x: f32, y: f32) {
    let mut a = at(w);
    a.f[0] = x;
    a.f[1] = y;
    fake::call(o::FRAME_SCROLL_TO, &mut a);
}

pub fn frame_scroll(w: usize) -> [f32; 3] {
    let (_, a) = run_a(o::FRAME_SCROLL, at(w));
    [a.f[0], a.f[1], a.f[2]]
}

pub fn frame_draw_bg(w: usize, v: bool) {
    flag_op(o::FRAME_DRAW_BG, w, v);
}

pub fn mouse_over(w: usize) -> bool {
    run(o::MOUSE_OVER, w) != 0
}

pub fn popup_active(set: usize) -> bool {
    run(o::POPUP_ACTIVE, set) != 0
}

fn with(code: i32, set: usize, to: usize) {
    let mut a = at(set);
    a.p[1] = to;
    fake::call(code, &mut a);
}

pub fn set_default_nav(set: usize, to: usize) {
    with(o::SET_DEFAULT_NAV, set, to);
}

pub fn set_focused(set: usize, to: usize) {
    with(o::SET_FOCUSED, set, to);
}

pub fn set_attention(set: usize, to: usize) {
    with(o::SET_ATTENTION, set, to);
}

pub fn push_attention(set: usize) {
    with(o::PUSH_ATTENTION, set, 0);
}

pub fn pop_attention(set: usize) {
    with(o::POP_ATTENTION, set, 0);
}

pub fn push_focused(set: usize) {
    with(o::PUSH_FOCUSED, set, 0);
}

pub fn pop_focused(set: usize) {
    with(o::POP_FOCUSED, set, 0);
}

pub fn push_default_nav(set: usize) {
    with(o::PUSH_DEFAULT_NAV, set, 0);
}

pub fn set_mouse_move(set: usize, v: bool) {
    flag_op(o::SET_MOUSE_MOVE, set, v);
}

pub fn set_draw_mouse(set: usize, v: bool) {
    flag_op(o::SET_DRAW_MOUSE, set, v);
}

pub fn skin_new(file: &str) -> usize {
    let f = wide(file);
    let mut a = Args::new();
    text_arg(&mut a, 0, &f);
    fake::call(code::SKIN_NEW, &mut a)
}

pub fn set_new(skin: usize, name: &str) -> usize {
    let n = wide(name);
    let mut a = at(skin);
    text_arg(&mut a, 0, &n);
    fake::call(code::SET_NEW, &mut a)
}

pub fn set_active(set: usize, on: bool) {
    flag_op(code::SET_ACTIVE, set, on);
}

pub fn gfx_rect(c: [f32; 4]) -> usize {
    let mut a = Args::new();
    a.f[..4].copy_from_slice(&c);
    fake::call(code::GFX_RECT, &mut a)
}

pub fn gfx_image(file: &str) -> usize {
    let f = wide(file);
    let mut a = Args::new();
    text_arg(&mut a, 0, &f);
    fake::call(code::GFX_IMAGE, &mut a)
}

pub fn gfx_size(gfx: usize) -> [f32; 2] {
    let (_, a) = run_a(code::GFX_SIZE, at(gfx));
    [a.f[0], a.f[1]]
}

pub fn gfx_tex(tex: usize, alpha_material: bool) -> usize {
    let mut a = at(tex);
    a.i[0] = i32::from(alpha_material);
    fake::call(code::GFX_TEX, &mut a)
}

pub fn gfx_destroy(gfx: usize) {
    run(code::GFX_DESTROY, gfx);
}

pub fn draw_gfx(set: usize, gfx: usize, pos: [f32; 3], size: [f32; 2], alpha: Option<f32>) {
    let mut a = at(set);
    a.p[1] = gfx;
    a.f[..3].copy_from_slice(&pos);
    a.f[3..5].copy_from_slice(&size);
    a.f[5] = alpha.unwrap_or(0.0);
    a.i[0] = i32::from(alpha.is_some());
    fake::call(code::DRAW_GFX, &mut a);
}

pub fn set_vsize(set: usize) -> [f32; 2] {
    let (_, a) = run_a(code::SET_VSIZE, at(set));
    [a.f[0], a.f[1]]
}

pub fn widget_destroy(set: usize, w: usize) {
    with(code::WIDGET_DESTROY, set, w);
}

pub fn set_destroy_all(set: usize) {
    run(code::SET_DESTROY_ALL, set);
}

pub fn has_focus(w: usize) -> bool {
    run(code::WIDGET_HAS_FOCUS, w) != 0
}

pub fn is_enabled(w: usize) -> bool {
    run(code::WIDGET_ENABLED, w) != 0
}

pub fn nav_get(w: usize, dir: i32) -> usize {
    let mut a = at(w);
    a.i[0] = dir;
    fake::call(code::WIDGET_NAV, &mut a)
}

pub fn set_font_type(w: usize, font: usize) {
    with(code::WIDGET_FONT_TYPE, w, font);
}

pub fn font_len(w: usize, size: [f32; 2], text: &[u32]) -> f32 {
    let mut a = at(w);
    a.f[..2].copy_from_slice(&size);
    text_arg(&mut a, 0, text);
    run_a(code::WIDGET_FONT_LEN, a).1.f[0]
}

pub fn label_named(set: usize, pos: [f32; 3], text: &[u32], name: &[u32]) -> usize {
    let mut a = at(set);
    a.f[..3].copy_from_slice(&pos);
    text_arg(&mut a, 0, text);
    text_arg(&mut a, 1, name);
    fake::call(code::LABEL_NAMED, &mut a)
}

pub fn set_global_pos(w: usize, p: [f32; 3]) {
    let mut a = at(w);
    a.f[..3].copy_from_slice(&p);
    fake::call(code::WIDGET_SET_GLOBAL_POS, &mut a);
}

pub fn set_draw_focus(set: usize, on: bool) {
    flag_op(code::SET_DRAW_FOCUS, set, on);
}

pub fn draw_focus(set: usize) -> bool {
    run(code::SET_GET_DRAW_FOCUS, set) != 0
}

pub fn focused(set: usize) -> usize {
    run(code::SET_GET_FOCUSED, set)
}

pub fn gui_focus(w: usize) {
    run(code::GUI_FOCUS, w);
}

pub fn center(w: usize) {
    run(code::WIDGET_CENTER, w);
}
