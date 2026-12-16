use super::popup as pl;
use super::set::{Msg, W};
use super::widget::v2;
use crate::math::v3;
use crate::string;
use crate::types::{Color, Vector2f, Vector3f};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Attention,
    Focused,
    DefaultFocus,
}

pub struct FbRow {
    pub icon: i32,
    pub name: Vec<u32>,
    pub size: Vec<u32>,
    pub date: Vec<u32>,
}

pub trait Host {
    fn virtual_size(&self) -> [f32; 2];
    fn popup_z(&self) -> f32;
    fn inc_popup_z(&self);
    fn add_popup_count(&self, delta: i32);
    fn slot(&self, s: Slot) -> W;
    fn set_slot(&self, s: Slot, w: W);
    fn push_slot(&self, s: Slot);
    fn pop_slot(&self, s: Slot);
    fn destroy_widget(&self, w: W, immediate: bool);
    fn create_window(&self, close: bool, pos: Vector3f, size: Vector2f) -> W;
    fn create_button(&self, pos: Vector3f, size: Vector2f, text: &[u32], parent: W) -> W;
    fn create_label(&self, pos: Vector3f, size: Vector2f, text: &[u32], parent: W) -> W;
    fn create_slider(&self, pos: Vector3f, size: Vector2f, parent: W, max: i32) -> W;
    fn create_textbox(
        &self,
        pos: Vector3f,
        size: Vector2f,
        parent: W,
        text: &[u32],
        numeric: i32,
        step: f32,
    ) -> W;
    fn create_frame(&self, pos: Vector3f, size: Vector2f, parent: W, bg: bool) -> W;
    fn create_combo(&self, pos: Vector3f, size: Vector2f, parent: W) -> W;
    fn create_list(&self, pos: Vector3f, size: Vector2f, parent: W) -> W;
    fn message_box(&self, label: &[u32], text: &[u32], b1: &[u32], b2: &[u32], tag: i32);
    fn destroy_popup(&self);
    fn add_resource_dir(&self, path: &[u32]);
    fn run_callback(&self, cb: [usize; 2], w: W, mode: i32, val: i32) -> bool;
    fn call_destroy_callback(&self, cb: [usize; 2]);
    fn add_callback(&self, w: W, msg: i32, tag: i32);
    fn set_text(&self, w: W, text: &[u32]);
    fn text(&self, w: W) -> Vec<u32>;
    fn set_position(&self, w: W, pos: Vector3f);
    fn set_size(&self, w: W, size: Vector2f);
    fn set_global_position(&self, w: W, pos: Vector3f);
    fn global_position(&self, w: W) -> [f32; 3];
    fn size(&self, w: W) -> [f32; 2];
    fn set_enabled(&self, w: W, on: bool);
    fn set_visible(&self, w: W, on: bool);
    fn set_focus_nav(&self, w: W, dir: i32, to: W);
    fn set_global_ui_listener(&self, w: W, on: bool);
    fn window_set_close_disables(&self, w: W, on: bool);
    fn window_set_escape_closes(&self, w: W, on: bool);
    fn window_escape_closes(&self, w: W) -> bool;
    fn window_set_static(&self, w: W, on: bool);
    fn window_set_draw_label(&self, w: W, on: bool);
    fn window_font_size(&self, w: W) -> [f32; 2];
    fn inside_bounds(&self, w: W);
    fn button_up_image(&self, w: W);
    fn slider_value(&self, w: W) -> i32;
    fn slider_set(&self, w: W, value: i32, notify: bool);
    fn tb_numeric(&self, w: W) -> f32;
    fn tb_set_numeric(&self, w: W, v: f32);
    fn tb_set_lower(&self, w: W, on: bool, v: f32);
    fn tb_set_upper(&self, w: W, on: bool, v: f32);
    fn tb_set_decimals(&self, w: W, n: i32);
    fn tb_set_force_enter(&self, w: W, on: bool);
    fn tb_set_enter_on_lost_focus(&self, w: W, on: bool);
    fn tb_select_all(&self, w: W);
    fn tb_user_data(&self, w: W) -> W;
    fn tb_key_skip(&self, w: W, key: i32, unicode: i32) -> bool;
    fn tb_key(&self, w: W, key: i32) -> bool;
    fn tb_kb_open(&self, w: W);
    fn tb_kb_close(&self, w: W);
    fn frame_set_color(&self, w: W, rgb: [f32; 3]);
    fn frame_set_draw_bg(&self, w: W, on: bool);
    fn frame_set_bg_z(&self, w: W, z: f32);
    fn combo_set_can_edit(&self, w: W, on: bool);
    fn combo_len(&self, w: W) -> i32;
    fn combo_selected(&self, w: W) -> i32;
    fn combo_item(&self, w: W, i: i32) -> Vec<u32>;
    fn combo_add(&self, w: W, text: &[u32]);
    fn combo_clear(&self, w: W);
    fn combo_select(&self, w: W, i: i32);
    fn list_add_column(&self, w: W, i: usize, align: i32, name: &[u32]);
    fn list_set_column_width(&self, w: W, i: usize, width: f32);
    fn list_selected(&self, w: W) -> i32;
    fn list_prop1(&self, w: W, i: i32) -> Option<Vec<u32>>;
    fn list_clear(&self, w: W);
    fn list_add_root(&self, w: W, name: &[u32]);
    fn list_add_row(&self, w: W, icon: i32, name: &[u32], size: &[u32], date: &[u32]);
    fn text_length(&self, text: &[u32]) -> f32;
    fn font_size(&self) -> [f32; 2];
    fn color_read(&self, src: usize) -> [f32; 4];
    fn color_write(&self, dest: usize, c: [f32; 4]);
    fn fb_load_gfx(&self);
    fn fb_nav_up(&self);
    fn fb_nav_to(&self, path: &[u32]) -> bool;
    fn fb_full_path(&self) -> Vec<u32>;
    fn fb_path_len(&self) -> usize;
    fn fb_path_pop(&self, n: usize);
    fn fb_path_clear(&self);
    fn fb_path_entry(&self, i: i32) -> Vec<u32>;
    fn fb_dirs(&self) -> (bool, bool);
    fn fb_cat_count(&self) -> usize;
    fn fb_cat_name(&self, i: usize) -> Vec<u32>;
    fn fb_cat_filter_count(&self, i: usize) -> usize;
    fn fb_cat_filter(&self, i: usize, j: usize) -> Vec<u32>;
    fn fb_init(&self);
    fn fb_root_count(&self) -> usize;
    fn fb_root(&self, i: usize) -> Vec<u32>;
    fn fb_list(&self, filter: i32) -> usize;
    fn fb_row(&self, i: usize) -> FbRow;
    fn file_exists(&self, path: &[u32]) -> bool;
    fn folder_exists(&self, path: &[u32]) -> bool;
    fn save_dest(&self, path: &[u32]);
    fn load_dest(&self, path: &[u32]);
}

pub const MSG_BUTTON_PRESSED: i32 = 11;
pub const MSG_UI_BUTTON_PRESS: i32 = 19;
pub const MSG_UI_BUTTON_RELEASE: i32 = 20;
pub const MSG_SLIDER_MOVE: i32 = 24;
pub const MSG_SELECTION_CHANGE: i32 = 26;
pub const MSG_SELECTION_DOUBLE_CLICK: i32 = 27;
pub const MSG_TEXTBOX_ENTER: i32 = 28;
pub const MSG_WINDOW_CLOSE: i32 = 31;

pub const ARROW_UP: i32 = 1;
pub const ARROW_RIGHT: i32 = 2;
pub const ARROW_DOWN: i32 = 4;
pub const ARROW_LEFT: i32 = 8;

pub const KEY_BACKSPACE: i32 = 0;
pub const KEY_RETURN: i32 = 3;
pub const KEY_SPACE: i32 = 6;
pub const KEY_0: i32 = 21;
pub const KEY_A: i32 = 44;
pub const KEY_NONE: i32 = 133;

pub const TAG_WINDOW_CLOSE: i32 = 1;
pub const TAG_BUTTON: i32 = 10;
pub const TAG_PAD: i32 = 11;
pub const TAG_SLIDER: i32 = 12;
pub const TAG_INPUT: i32 = 13;
pub const TAG_MSGBOX_RETURN: i32 = 14;
pub const TAG_DIR: i32 = 15;
pub const TAG_DBL: i32 = 16;
pub const TAG_SELECT: i32 = 17;
pub const TAG_FILTER: i32 = 18;
pub const TAG_KEY: i32 = 19;
pub const TAG_ENTER: i32 = 20;
pub const TAG_CANCEL: i32 = 21;
pub const TAG_UI_PRESS: i32 = 22;
pub const TAG_UI_RELEASE: i32 = 23;

pub const NO_TAG: i32 = -1;

pub struct Base {
    st: Cell<pl::PopUpState>,
    win: W,
    dcb: Cell<[usize; 2]>,
}

struct MsgBox {
    btn: [W; 2],
    label: W,
    cb: [usize; 2],
}

struct ColorPicker {
    btn: [W; 3],
    slider: [W; 4],
    input: [W; 4],
    cur: W,
    prev: W,
    color: Cell<[f32; 4]>,
    old: [f32; 4],
    dest: usize,
    cb: [usize; 2],
}

#[derive(Default)]
struct Fp {
    kind: i32,
    start_filename: Vec<u32>,
    btn: [Cell<W>; 3],
    dir: Cell<W>,
    name: Cell<W>,
    filter: Cell<W>,
    list: Cell<W>,
    cb: [usize; 2],
}

struct KeyEntry {
    w: W,
    key: Option<(i32, [i32; 2])>,
}

struct Keyboard {
    target: W,
    backup: Vec<u32>,
    shift: Cell<bool>,
    keys: Vec<KeyEntry>,
}

enum Kind {
    Msg(MsgBox),
    Color(ColorPicker),
    Fp(Fp),
    Kb(Keyboard),
}

pub struct Popup {
    base: Base,
    kind: Kind,
}

fn color_of(c: [f32; 4]) -> Color {
    Color {
        r: c[0],
        g: c[1],
        b: c[2],
        a: c[3],
    }
}

fn rgb(c: [f32; 4]) -> [f32; 3] {
    [c[0], c[1], c[2]]
}

fn at<T: Copy + Default>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or_default()
}

fn ws(s: &str) -> Vec<u32> {
    s.chars().map(u32::from).collect()
}

fn cat(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut v = a.to_vec();
    v.extend_from_slice(b);
    v
}

fn set_default_focus(h: &dyn Host, w: W) {
    h.set_slot(Slot::DefaultFocus, w);
    h.set_slot(Slot::Focused, w);
}

fn notice(h: &dyn Host, label: &str, text: &str, b1: &str, b2: &str, tag: i32) {
    h.message_box(&ws(label), &ws(text), &ws(b1), &ws(b2), tag);
}

impl Base {
    fn new(h: &dyn Host, close: bool, size: Vector2f) -> Base {
        h.add_popup_count(1);
        let vs = h.virtual_size();
        let z = h.popup_z();
        let pos = pl::popup_pos(v2(vs[0], vs[1]), size, z);
        h.inc_popup_z();
        let win = h.create_window(close, pos, size);
        h.window_set_close_disables(win, false);
        h.add_callback(win, MSG_WINDOW_CLOSE, TAG_WINDOW_CLOSE);
        let att = h.slot(Slot::Attention);
        let foc = h.slot(Slot::Focused);
        let def = h.slot(Slot::DefaultFocus);
        h.push_slot(Slot::Attention);
        h.push_slot(Slot::Focused);
        h.push_slot(Slot::DefaultFocus);
        h.set_slot(Slot::Attention, win);
        h.window_set_escape_closes(win, true);
        Base {
            st: Cell::new(pl::PopUpState::new(att, foc, def)),
            win,
            dcb: Cell::new([0, 0]),
        }
    }

    fn self_destruct(&self, h: &dyn Host) {
        h.destroy_popup();
    }

    fn run_callback(
        &self,
        h: &dyn Host,
        cb: [usize; 2],
        w: W,
        mode: i32,
        val: i32,
        checks: bool,
    ) -> bool {
        if cb[0] == 0 || cb[1] == 0 {
            return false;
        }
        let snap = || {
            [
                h.slot(Slot::Attention),
                h.slot(Slot::Focused),
                h.slot(Slot::DefaultFocus),
            ]
        };
        let pre = if checks { snap() } else { [0; 3] };
        let ret = h.run_callback(cb, w, mode, val);
        if checks {
            let post = snap();
            let mut st = self.st.get();
            st.after_callback(pre, post);
            self.st.set(st);
        }
        ret
    }

    fn teardown(&self, h: &dyn Host) {
        h.add_popup_count(-1);
        h.pop_slot(Slot::Attention);
        h.pop_slot(Slot::Focused);
        h.pop_slot(Slot::DefaultFocus);
        let st = self.st.get();
        if st.att_changed {
            h.set_slot(Slot::Attention, st.new_attention);
        }
        if st.focus_changed {
            h.set_slot(Slot::Focused, st.new_focus);
        }
        if st.default_focus_changed {
            h.set_slot(Slot::DefaultFocus, st.new_default_focus);
        }
        let [obj, f] = self.dcb.get();
        if obj != 0 && f != 0 {
            h.call_destroy_callback([obj, f]);
        }
        if self.win != 0 {
            h.destroy_widget(self.win, true);
        }
    }
}

impl Popup {
    pub fn window(&self) -> W {
        self.base.win
    }

    pub fn set_destroy_callback(&self, obj: usize, f: usize) {
        self.base.dcb.set([obj, f]);
    }

    pub fn set_kill_on_escape(&self, h: &dyn Host, x: bool) {
        h.window_set_escape_closes(self.base.win, x);
    }

    pub fn kill_on_escape(&self, h: &dyn Host) -> bool {
        h.window_escape_closes(self.base.win)
    }

    pub fn set_next_focus(&self, w: W) {
        let mut st = self.base.st.get();
        st.set_next_focus(w);
        self.base.st.set(st);
    }

    pub fn event(&self, h: &dyn Host, tag: i32, w: W, d: &Msg) -> bool {
        if tag == TAG_WINDOW_CLOSE {
            self.base.self_destruct(h);
            return true;
        }
        match &self.kind {
            Kind::Msg(m) => m.event(&self.base, h, tag, w, d),
            Kind::Color(c) => c.event(&self.base, h, tag, w),
            Kind::Fp(f) => f.event(&self.base, h, tag, w, d),
            Kind::Kb(k) => k.event(&self.base, h, tag, w, d),
        }
    }

    pub fn destroy(&self, h: &dyn Host) {
        match &self.kind {
            Kind::Msg(m) => {
                for b in m.btn {
                    if b != 0 {
                        h.destroy_widget(b, false);
                    }
                }
                if m.label != 0 {
                    h.destroy_widget(m.label, false);
                }
            }
            Kind::Color(c) => {
                for i in 0..4 {
                    let ids = [c.btn.get(i), c.slider.get(i), c.input.get(i)];
                    for w in ids.into_iter().flatten().filter(|w| **w != 0) {
                        h.destroy_widget(*w, false);
                    }
                }
                for w in [c.cur, c.prev] {
                    if w != 0 {
                        h.destroy_widget(w, false);
                    }
                }
            }
            Kind::Fp(f) => {
                let ids = f
                    .btn
                    .iter()
                    .chain([&f.dir, &f.name, &f.list, &f.filter])
                    .map(Cell::get);
                for w in ids {
                    if w != 0 {
                        h.destroy_widget(w, false);
                    }
                }
            }
            Kind::Kb(k) => h.tb_kb_close(k.target),
        }
        self.base.teardown(h);
    }
}

pub fn msgbox_new(
    h: &dyn Host,
    label: &[u32],
    text: &[u32],
    b1: &[u32],
    b2: &[u32],
    cb: [usize; 2],
) -> Popup {
    let base = Base::new(h, false, v2(0.0, 0.0));
    let font = h.font_size();
    let label_len = h.text_length(label);
    let text_len = h.text_length(text);
    let vs = h.virtual_size();
    let two = !b2.is_empty();
    let l = pl::msgbox_layout(label_len, text_len, font[1], v2(vs[0], vs[1]), two);
    h.set_text(base.win, label);
    h.set_position(base.win, l.window_pos);
    h.set_size(base.win, l.window_size);
    let mut btn = [0; 2];
    let first = h.create_button(l.button0_pos, v2(80.0, 30.0), b1, base.win);
    btn[0] = first;
    let wire = |b: W| {
        h.add_callback(b, MSG_BUTTON_PRESSED, TAG_BUTTON);
        h.add_callback(b, MSG_UI_BUTTON_PRESS, TAG_PAD);
        h.set_global_ui_listener(b, true);
    };
    wire(first);
    if two {
        let second = h.create_button(l.button1_pos, v2(80.0, 30.0), b2, base.win);
        btn[1] = second;
        wire(second);
        h.set_focus_nav(first, ARROW_RIGHT, second);
        h.set_focus_nav(second, ARROW_LEFT, first);
    }
    set_default_focus(h, first);
    let label_w = h.create_label(l.label_pos, l.label_size, text, base.win);
    set_default_focus(h, first);
    Popup {
        base,
        kind: Kind::Msg(MsgBox {
            btn,
            label: label_w,
            cb,
        }),
    }
}

impl MsgBox {
    fn event(&self, b: &Base, h: &dyn Host, tag: i32, w: W, d: &Msg) -> bool {
        match tag {
            TAG_BUTTON => self.press(b, h, w),
            TAG_PAD => match pl::msgbox_gamepad(d.val(), self.btn[1] != 0) {
                None => false,
                Some(second) => self.press(b, h, if second { self.btn[1] } else { w }),
            },
            _ => false,
        }
    }

    fn press(&self, b: &Base, h: &dyn Host, w: W) -> bool {
        let which = i32::from(w != self.btn[0]);
        b.run_callback(h, self.cb, w, 1, which, true);
        b.self_destruct(h);
        true
    }
}

pub fn color_new(h: &dyn Host, dest: usize, cb: [usize; 2]) -> Popup {
    let base = Base::new(h, true, v2(350.0, 250.0));
    let color = if dest == 0 {
        [1.0; 4]
    } else {
        h.color_read(dest)
    };
    h.set_text(base.win, &ws("Color Picker"));
    h.window_set_static(base.win, false);
    let mut btn = [0; 3];
    for b in &mut btn {
        *b = h.create_button(v3(0.0, 0.0, 0.0), v2(30.0, 30.0), &[], base.win);
        h.add_callback(*b, MSG_BUTTON_PRESSED, TAG_BUTTON);
    }
    let l = pl::color_layout();
    let [b0, b1, b2] = btn;
    h.set_enabled(b0, false);
    h.set_visible(b0, false);
    h.set_position(b0, l.button_pos[0]);
    h.set_size(b0, l.button_size[0]);
    for (k, (w, text)) in [(b1, "Ok"), (b2, "Cancel")].into_iter().enumerate() {
        h.set_text(w, &ws(text));
        h.set_position(w, at(&l.button_pos, k + 1));
        h.set_size(w, at(&l.button_size, k + 1));
    }
    let mut slider = [0; 4];
    let mut input = [0; 4];
    for (i, name) in ["R", "G", "B", "A"].into_iter().enumerate() {
        let c = color.get(i).copied().unwrap_or(0.0);
        h.create_label(at(&l.label_pos, i), v2(0.0, 0.0), &ws(name), base.win);
        let s = h.create_slider(at(&l.slider_pos, i), v2(100.0, 25.0), base.win, 1000);
        h.slider_set(s, pl::color_slider_value(c), true);
        h.add_callback(s, MSG_SLIDER_MOVE, TAG_SLIDER);
        let t = h.create_textbox(at(&l.input_pos, i), v2(80.0, 25.0), base.win, &[], 1, 0.1);
        h.tb_set_lower(t, true, 0.0);
        h.tb_set_upper(t, true, 1.0);
        h.tb_set_decimals(t, 3);
        h.tb_set_numeric(t, c);
        h.add_callback(t, MSG_TEXTBOX_ENTER, TAG_INPUT);
        if let (Some(ds), Some(di)) = (slider.get_mut(i), input.get_mut(i)) {
            *ds = s;
            *di = t;
        }
    }
    let frame = |pos: Vector3f| {
        let f = h.create_frame(pos, v2(50.0, 50.0), base.win, true);
        h.frame_set_color(f, rgb(color));
        h.frame_set_draw_bg(f, true);
        h.frame_set_bg_z(f, 0.0);
        f
    };
    let cur = frame(l.current_frame_pos);
    let prev = frame(l.previous_frame_pos);
    Popup {
        base,
        kind: Kind::Color(ColorPicker {
            btn,
            slider,
            input,
            cur,
            prev,
            color: Cell::new(color),
            old: color,
            dest,
            cb,
        }),
    }
}

impl ColorPicker {
    fn event(&self, b: &Base, h: &dyn Host, tag: i32, w: W) -> bool {
        match tag {
            TAG_BUTTON => {
                if w == self.btn[1] {
                    self.close(b, h);
                }
                if w == self.btn[2] {
                    b.self_destruct(h);
                }
            }
            TAG_SLIDER => {
                let Some(i) = Self::component(&self.slider, w) else {
                    return true;
                };
                let v = h.slider_value(at(&self.slider, i));
                self.set(i, pl::color_from_slider(v));
                self.update_inputs(h);
                h.frame_set_color(self.cur, rgb(self.color.get()));
            }
            TAG_INPUT => {
                let Some(i) = Self::component(&self.input, w) else {
                    return true;
                };
                let v = h.tb_numeric(at(&self.input, i));
                self.set(i, v);
                self.update_sliders(h);
                h.frame_set_color(self.cur, rgb(self.color.get()));
            }
            _ => return false,
        }
        true
    }

    fn component(ids: &[W; 4], w: W) -> Option<usize> {
        pl::color_component(&ids.map(|x| x == w))
    }

    fn set(&self, i: usize, v: f32) {
        let mut c = self.color.get();
        if let Some(d) = c.get_mut(i) {
            *d = v;
        }
        self.color.set(c);
    }

    fn update_sliders(&self, h: &dyn Host) {
        for (i, &s) in self.slider.iter().enumerate() {
            let c = self.color.get().get(i).copied().unwrap_or(0.0);
            h.slider_set(s, pl::color_slider_value(c), false);
        }
    }

    fn update_inputs(&self, h: &dyn Host) {
        for (i, &t) in self.input.iter().enumerate() {
            let c = self.color.get().get(i).copied().unwrap_or(0.0);
            h.tb_set_numeric(t, c);
        }
    }

    fn close(&self, b: &Base, h: &dyn Host) {
        let c = self.color.get();
        if pl::color_changed(color_of(c), color_of(self.old)) {
            if self.dest != 0 {
                h.color_write(self.dest, c);
            }
            b.run_callback(h, self.cb, 0, 0, 0, true);
        }
        b.self_destruct(h);
    }
}

pub fn fp_new(
    h: &dyn Host,
    kind: i32,
    start_path: &[u32],
    start_filename: &[u32],
    cb: [usize; 2],
) -> Popup {
    Popup {
        base: Base::new(h, false, v2(600.0, 500.0)),
        kind: Kind::Fp(Fp {
            kind,
            start_filename: pl::fp_start_filename(start_filename, start_path),
            cb,
            ..Fp::default()
        }),
    }
}

impl Popup {
    pub fn fp_init(&self, h: &dyn Host) {
        if let Kind::Fp(f) = &self.kind {
            f.init(&self.base, h);
        }
    }

    pub fn fp_set_save_dest(&self, h: &dyn Host, name: &[u32]) {
        if let Kind::Fp(f) = &self.kind {
            h.set_text(f.name.get(), string::file_name(name));
        }
    }

    pub fn fp_on_add_filter(&self, h: &dyn Host) {
        if let Kind::Fp(f) = &self.kind {
            f.on_add_filter(h);
        }
    }

    pub fn fp_on_navigate(&self, h: &dyn Host) {
        if let Kind::Fp(f) = &self.kind {
            f.on_navigate(h);
        }
    }
}

impl Fp {
    fn init(&self, b: &Base, h: &dyn Host) {
        let caption = pl::fp_caption(self.kind);
        let font = h.window_font_size(b.win);
        let l = pl::fp_layout(font[1]);
        h.fb_load_gfx();
        h.set_text(b.win, &caption);
        let dir = h.create_combo(l.dir_pos, l.dir_size, b.win);
        self.dir.set(dir);
        h.combo_set_can_edit(dir, false);
        h.add_callback(dir, MSG_SELECTION_CHANGE, TAG_DIR);
        for slot in &self.btn {
            let w = h.create_button(v3(0.0, 0.0, 0.0), v2(0.0, 0.0), &[], b.win);
            slot.set(w);
            h.add_callback(w, MSG_BUTTON_PRESSED, TAG_BUTTON);
        }
        let [b0, b1, b2] = [self.btn[0].get(), self.btn[1].get(), self.btn[2].get()];
        h.button_up_image(b0);
        h.set_position(b0, l.button_pos[0]);
        h.set_size(b0, l.button_size[0]);
        let cancel = ws("Cancel");
        for (k, (w, text)) in [(b1, &caption), (b2, &cancel)].into_iter().enumerate() {
            h.set_text(w, text);
            h.set_position(w, at(&l.button_pos, k + 1));
            h.set_size(w, at(&l.button_size, k + 1));
        }
        let name = h.create_textbox(l.name_pos, l.name_size, b.win, &self.start_filename, 0, 1.0);
        self.name.set(name);
        h.tb_set_force_enter(name, true);
        h.tb_set_enter_on_lost_focus(name, false);
        h.add_callback(name, MSG_TEXTBOX_ENTER, TAG_BUTTON);
        h.set_slot(Slot::Focused, name);
        h.tb_select_all(name);
        let filter = h.create_combo(l.filter_pos, l.filter_size, b.win);
        self.filter.set(filter);
        h.add_callback(filter, MSG_SELECTION_CHANGE, TAG_FILTER);
        let list = h.create_list(l.list_pos, l.list_size, b.win);
        self.list.set(list);
        for (i, (name, align)) in [("", 0), ("Name", 0), ("Size", 1), ("Date modified", 0)]
            .into_iter()
            .enumerate()
        {
            h.list_add_column(list, i, align, &ws(name));
            let width = l.column_width.get(i).copied().unwrap_or(0);
            h.list_set_column_width(list, i, width as f32);
        }
        h.add_callback(list, MSG_SELECTION_CHANGE, TAG_SELECT);
        h.add_callback(list, MSG_SELECTION_DOUBLE_CLICK, TAG_DBL);
        h.fb_init();
    }

    fn event(&self, b: &Base, h: &dyn Host, tag: i32, w: W, d: &Msg) -> bool {
        match tag {
            TAG_BUTTON => self.button(b, h, w),
            TAG_MSGBOX_RETURN => {
                if pl::fp_overwrite_confirmed(self.kind, d.val()) {
                    self.build(h, true);
                    self.close(b, h, true);
                }
                true
            }
            TAG_DIR => self.dir_changed(h, w),
            TAG_DBL => self.double_click(b, h),
            TAG_SELECT => self.selected(h),
            TAG_FILTER => {
                self.populate(h);
                true
            }
            _ => false,
        }
    }

    fn button(&self, b: &Base, h: &dyn Host, w: W) -> bool {
        let name = self.name.get();
        if w == self.btn[0].get() {
            h.fb_nav_up();
        } else if w == self.btn[1].get() || w == name {
            let empty = h.text(name).is_empty();
            if pl::fp_accept(self.kind, empty, false) == pl::FP_ERROR_EMPTY {
                notice(h, "Error", "File name must not be empty", "OK", "", NO_TAG);
            } else {
                self.accept(b, h);
            }
        } else if w == self.btn[2].get() {
            self.close(b, h, false);
        }
        true
    }

    fn accept(&self, b: &Base, h: &dyn Host) {
        let name = self.name.get();
        let mut full = cat(&h.fb_full_path(), &h.text(name));
        let mut exists = h.file_exists(&full);
        if self.kind == pl::PICKER_SAVE {
            let has_filter = h.fb_cat_count() > 0 && h.fb_cat_filter_count(0) > 0;
            let filter0 = has_filter.then(|| h.fb_cat_filter(0, 0));
            if let Some(ext) = pl::fp_save_extension(&full, filter0.as_deref()) {
                h.set_text(name, &cat(&h.text(name), &ext));
                full.extend_from_slice(&ext);
                exists = exists || h.file_exists(&full);
            }
        }
        match pl::fp_accept(self.kind, false, exists) {
            pl::FP_SAVE_CONFIRM => notice(
                h,
                "Warning",
                "File already exists. Overwrite?",
                "Yes",
                "No",
                TAG_MSGBOX_RETURN,
            ),
            pl::FP_SAVE_DONE => {
                self.build(h, true);
                self.close(b, h, true);
            }
            pl::FP_LOAD_MISSING => notice(
                h,
                "Error",
                "File does not exist. Please choose a valid file.",
                "OK",
                "",
                NO_TAG,
            ),
            pl::FP_LOAD_DONE => {
                self.build(h, false);
                self.close(b, h, true);
            }
            _ => {}
        }
    }

    fn build(&self, h: &dyn Host, save: bool) {
        let p = cat(&h.fb_full_path(), &h.text(self.name.get()));
        if save {
            h.save_dest(&p);
        } else {
            h.load_dest(&p);
        }
    }

    fn close(&self, b: &Base, h: &dyn Host, picked: bool) {
        if picked {
            h.add_resource_dir(&h.fb_full_path());
        }
        b.run_callback(h, self.cb, 0, 1, i32::from(picked), true);
        b.self_destruct(h);
    }

    fn dir_changed(&self, h: &dyn Host, w: W) -> bool {
        let items = h.combo_len(w);
        let sel = h.combo_selected(w);
        let item = || h.combo_item(w, sel);
        let s = pl::fp_dir_select(sel, items, h.fb_path_len());
        match s.action {
            1 => {
                h.fb_path_clear();
                h.fb_nav_to(&item());
            }
            2 => {
                let dir = item();
                h.fb_path_pop(s.pops);
                h.fb_nav_to(&dir);
            }
            _ => {}
        }
        true
    }

    fn selected_name(&self, h: &dyn Host, sel: i32) -> Option<Vec<u32>> {
        h.list_prop1(self.list.get(), sel)
    }

    fn double_click(&self, b: &Base, h: &dyn Host) -> bool {
        let sel = h.list_selected(self.list.get());
        let Some(path) = self.selected_name(h, sel) else {
            return true;
        };
        if !h.fb_nav_to(&path) {
            self.button(b, h, self.btn[1].get());
        }
        true
    }

    fn selected(&self, h: &dyn Host) -> bool {
        if h.combo_selected(self.dir.get()) == 0 {
            return true;
        }
        let sel = h.list_selected(self.list.get());
        let path = if sel == -1 {
            Vec::new()
        } else {
            self.selected_name(h, sel).unwrap_or_default()
        };
        if !path.is_empty() {
            let full = cat(&h.fb_full_path(), &path);
            if !h.folder_exists(&full) {
                h.set_text(self.name.get(), &path);
            }
        }
        true
    }

    fn on_add_filter(&self, h: &dyn Host) {
        let filter = self.filter.get();
        h.combo_clear(filter);
        for i in 0..h.fb_cat_count() {
            let name = h.fb_cat_name(i);
            let n = h.fb_cat_filter_count(i);
            let filters: Vec<Vec<u32>> = (0..n).map(|j| h.fb_cat_filter(i, j)).collect();
            let refs: Vec<&[u32]> = filters.iter().map(Vec::as_slice).collect();
            let text = pl::fp_filter_text(&name, &refs);
            h.combo_add(filter, &text);
        }
        h.combo_select(filter, 0);
    }

    fn on_navigate(&self, h: &dyn Host) {
        let dir = self.dir.get();
        h.combo_clear(dir);
        let (root, personal) = h.fb_dirs();
        let entries = pl::fp_dir_entries(root, personal, h.fb_path_len());
        for e in entries {
            let text = match e {
                pl::DIR_ROOT => ws("<System Root>"),
                pl::DIR_PERSONAL => ws("<Personal Folder>"),
                pl::DIR_GAME => ws("<Game Folder>"),
                i => h.fb_path_entry(i),
            };
            h.combo_add(dir, &text);
        }
        h.set_text(dir, &h.fb_full_path());
        self.populate(h);
    }

    fn populate(&self, h: &dyn Host) {
        let sel = h.combo_selected(self.filter.get());
        if sel < 0 {
            return;
        }
        let list = self.list.get();
        h.list_clear(list);
        if h.fb_full_path().is_empty() {
            for i in 0..h.fb_root_count() {
                h.list_add_root(list, &h.fb_root(i));
            }
            return;
        }
        for i in 0..h.fb_list(sel) {
            let r = h.fb_row(i);
            h.list_add_row(list, r.icon, &r.name, &r.size, &r.date);
        }
    }
}

pub fn kb_new(h: &dyn Host, target: W) -> Popup {
    let base = Base::new(h, true, v2(0.0, 0.0));
    let backup = h.text(target);
    h.tb_kb_open(target);
    let user = h.tb_user_data(target);
    let mut st = base.st.get();
    st.set_next_focus(user);
    base.st.set(st);

    h.set_text(base.win, &[]);
    h.window_set_static(base.win, true);
    h.window_set_draw_label(base.win, false);
    h.set_global_ui_listener(base.win, true);
    h.add_callback(base.win, MSG_UI_BUTTON_PRESS, TAG_UI_PRESS);
    h.add_callback(base.win, MSG_UI_BUTTON_RELEASE, TAG_UI_RELEASE);

    let mut keys = Vec::new();
    for k in pl::kb_keys() {
        let (key, text) = match k.kind {
            pl::KEY_DIGIT => (KEY_0 + k.offset, vec![k.lower as u32]),
            pl::KEY_LETTER => (KEY_A + k.offset, vec![k.lower as u32]),
            pl::KEY_ENTER => (KEY_RETURN, ws("Enter")),
            pl::KEY_CANCEL => (KEY_NONE, ws("Cancel")),
            _ => (KEY_SPACE, ws("Space")),
        };
        let w = h.create_button(v3(0.0, 0.0, 0.0), k.size, &text, base.win);
        let (tag, data) = match key {
            KEY_RETURN => (TAG_ENTER, None),
            KEY_NONE => (TAG_CANCEL, None),
            _ => (TAG_KEY, Some((key, [k.lower, k.upper]))),
        };
        h.add_callback(w, MSG_BUTTON_PRESSED, tag);
        keys.push(KeyEntry { w, key: data });
    }

    let sizes: Vec<Vector2f> = keys
        .iter()
        .map(|e| {
            let s = h.size(e.w);
            v2(s[0], s[1])
        })
        .collect();
    let mut pos = vec![Vector3f::default(); keys.len()];
    let mut row = vec![0i32; keys.len()];
    let lay = pl::kb_layout(&sizes, &mut pos, &mut row);
    for (e, p) in keys.iter().zip(&pos) {
        h.set_position(e.w, *p);
    }
    h.set_size(base.win, lay.window_size);
    let g = h.global_position(target);
    let ts = h.size(target);
    let wp = pl::kb_window_pos(v3(g[0], g[1], g[2]), v2(ts[0], ts[1]), lay.window_size.x);
    h.set_global_position(base.win, wp);
    h.inside_bounds(base.win);

    let mut row_len = vec![0usize; lay.rows];
    for r in &row {
        if let Some(n) = usize::try_from(*r).ok().and_then(|r| row_len.get_mut(r)) {
            *n += 1;
        }
    }
    let mut nav = vec![
        pl::KbNav {
            up: 0,
            right: 0,
            down: 0,
            left: 0
        };
        keys.len()
    ];
    pl::kb_nav(&row_len, &mut nav);
    let at = |i: i32| {
        usize::try_from(i)
            .ok()
            .and_then(|i| keys.get(i))
            .map_or(0, |e| e.w)
    };
    for (e, n) in keys.iter().zip(&nav) {
        h.set_focus_nav(e.w, ARROW_UP, at(n.up));
        h.set_focus_nav(e.w, ARROW_RIGHT, at(n.right));
        h.set_focus_nav(e.w, ARROW_DOWN, at(n.down));
        h.set_focus_nav(e.w, ARROW_LEFT, at(n.left));
    }
    if let Some(first) = keys.first() {
        set_default_focus(h, first.w);
    }
    Popup {
        base,
        kind: Kind::Kb(Keyboard {
            target,
            backup,
            shift: Cell::new(false),
            keys,
        }),
    }
}

impl Keyboard {
    fn event(&self, b: &Base, h: &dyn Host, tag: i32, w: W, d: &Msg) -> bool {
        match tag {
            TAG_KEY => {
                let Some((key, uni)) = self.keys.iter().find(|e| e.w == w).and_then(|e| e.key)
                else {
                    return false;
                };
                let c = uni.get(usize::from(self.shift.get())).copied().unwrap_or(0);
                h.tb_key_skip(self.target, key, c)
            }
            TAG_ENTER => {
                b.self_destruct(h);
                true
            }
            TAG_CANCEL => self.cancel(b, h),
            TAG_UI_PRESS => match pl::kb_ui_press(d.val()) {
                pl::KB_CANCEL => self.cancel(b, h),
                pl::KB_DELETE => h.tb_key(self.target, KEY_BACKSPACE),
                pl::KB_CLEAR => {
                    h.set_text(self.target, &[]);
                    true
                }
                pl::KB_SHIFT_ON => {
                    self.set_shift(h, true);
                    true
                }
                _ => false,
            },
            TAG_UI_RELEASE if pl::kb_ui_release(d.val()) => {
                self.set_shift(h, false);
                true
            }
            _ => false,
        }
    }

    fn cancel(&self, b: &Base, h: &dyn Host) -> bool {
        h.set_text(self.target, &self.backup);
        b.self_destruct(h);
        true
    }

    fn set_shift(&self, h: &dyn Host, x: bool) {
        if self.shift.get() == x {
            return;
        }
        self.shift.set(x);
        for e in &self.keys {
            if let Some((_, uni)) = e.key {
                let c = uni.get(usize::from(x)).copied().unwrap_or(0);
                h.set_text(e.w, &[c as u32]);
            }
        }
    }
}
