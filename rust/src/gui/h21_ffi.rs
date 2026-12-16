#![allow(clippy::missing_safety_doc, clippy::too_many_arguments)]

use super::g1_set::{self, Set};
use super::g1_skin::Skin;
use super::g2_popup::{
    G2Popup, ohpl_g2_popup_binding, ohpl_g2_popup_dispatch, ohpl_g2_popup_msgbox,
    ohpl_g2_popup_self_destruct,
};
use super::gw::{self, read};
use super::gw_h20::{self, P};
use super::gw_items as gi;
use super::gw_kinds as gk;
use super::h20_ffi as f;
use super::h21_fb::{self as fb, FileBrowser, ohpl_g2fb_assign};
use super::h21_log::{Ids, hex, units};
use super::h21_popup::{self as pop, FbRow, Host, Popup, Slot};
use super::set::{Msg, W};
use crate::types::{Color, Vector2f, Vector3f};
use std::cell::RefCell;
use std::ffi::{CStr, c_char, c_void};

const SKIN_FILE_PICKER_UP: i32 = 107;
const MSG_KEY_PRESS: i32 = 14;
const ALIGN_RIGHT: i32 = 1;

pub(super) struct PopupHost(pub(super) *mut G2Popup);

pub(super) struct Recorder {
    text: String,
    pub(super) ids: Ids,
}

thread_local! {
    static REC: RefCell<Option<Recorder>> = const { RefCell::new(None) };
}

pub(super) fn record(f: impl FnOnce(&mut Recorder) -> String) {
    REC.with(|r| {
        if let Some(rec) = r
            .try_borrow_mut()
            .ok()
            .as_deref_mut()
            .and_then(Option::as_mut)
        {
            let line = f(rec);
            rec.text.push_str(&line);
            rec.text.push('\n');
        }
    });
}

fn recording() -> bool {
    REC.with(|r| r.try_borrow().is_ok_and(|r| r.is_some()))
}

pub(super) extern "C" fn dispatch(obj: *mut c_void, w: W, d: *const Msg) -> bool {
    unsafe { ohpl_g2_popup_dispatch(obj, w, d) }
}

fn text_box(w: W) -> *mut super::h20_text::TextBox {
    match gw_h20::ptr(w) {
        Some(P::Text(t)) => t,
        _ => std::ptr::null_mut(),
    }
}

fn combo(w: W) -> *mut super::h20_combo::Combo {
    match gw_h20::ptr(w) {
        Some(P::Combo(t)) => t,
        _ => std::ptr::null_mut(),
    }
}

fn list(w: W) -> *mut super::h20_list::ListBase {
    match gw_h20::ptr(w) {
        Some(P::List(t)) => t,
        _ => std::ptr::null_mut(),
    }
}

fn create(
    set: *mut Set,
    kind: i32,
    pos: Vector3f,
    size: Vector2f,
    parent: W,
    a: i32,
    extra: i32,
    txt: &[u32],
) -> W {
    unsafe {
        gk::ohpl_gw_create(
            set.cast(),
            kind,
            &pos,
            &size,
            txt.as_ptr(),
            txt.len(),
            parent,
            std::ptr::null(),
            0,
            a,
            0,
            extra,
            std::ptr::null_mut(),
        )
    }
}

fn create_c(
    set: *mut Set,
    kind: i32,
    pos: Vector3f,
    size: Vector2f,
    parent: W,
    a: i32,
    b: i32,
    add: f32,
    txt: &[u32],
) -> W {
    unsafe {
        gw_h20::ohpl_gw_create_c(
            set.cast(),
            kind,
            &pos,
            &size,
            txt.as_ptr(),
            txt.len(),
            parent,
            std::ptr::null(),
            0,
            a,
            b,
            add,
        )
    }
}

fn key_msg(key: i32, unicode: i32) -> Msg {
    let mut m = Msg::zero();
    let mut k = [0u8; 12];
    for (dst, v) in k.as_chunks_mut::<4>().0.iter_mut().zip([key, unicode, 0]) {
        dst.copy_from_slice(&v.to_ne_bytes());
    }
    m.set_key_press(&k);
    m
}

fn item_text(it: *mut gi::Item) -> Vec<u32> {
    let mut n = 0usize;
    let p = gi::ohpl_gwi_text(it, &mut n);
    if p.is_null() {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(p, n) }.to_vec()
    }
}

fn prop_text(pr: *mut gi::Prop) -> Vec<u32> {
    let mut n = 0usize;
    let p = gi::ohpl_gwi_prop_text(pr, &mut n);
    if p.is_null() {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(p, n) }.to_vec()
    }
}

fn fb_ref<'a>(p: usize) -> Option<&'a FileBrowser> {
    unsafe { (p as *const FileBrowser).as_ref() }
}

fn fb_mut<'a>(p: usize) -> Option<&'a mut FileBrowser> {
    unsafe { (p as *mut FileBrowser).as_mut() }
}

fn cat<'a>(p: usize, i: usize) -> Option<&'a fb::Category> {
    fb_ref(p).and_then(|b| b.cats.get(i))
}

fn owned(v: Option<&Vec<u32>>) -> Vec<u32> {
    v.cloned().unwrap_or_default()
}

fn index(i: i32) -> Option<usize> {
    usize::try_from(i).ok()
}

impl PopupHost {
    fn set(&self) -> *mut Set {
        unsafe { (*self.0).set as *mut Set }
    }

    fn skin(&self) -> *mut Skin {
        unsafe { (*self.0).skin as *mut Skin }
    }

    fn fb(&self) -> usize {
        unsafe { (*self.0).fb }
    }

    fn skin_gfx(&self, idx: i32) -> usize {
        unsafe { super::g1_skin::ohpl_g1_skin_gfx(self.skin(), idx) as usize }
    }

    fn default_font(&self) -> (usize, Vector2f) {
        unsafe { super::g1_skin::ohpl_g1_skin_font(self.skin(), 0).as_ref() }
            .map_or((0, Vector2f::default()), |f| (f.font, f.size))
    }
}

impl Host for PopupHost {
    fn virtual_size(&self) -> [f32; 2] {
        g1_set::set_info(self.set()).0
    }

    fn popup_z(&self) -> f32 {
        unsafe { g1_set::ohpl_g1_set_popup_z(self.set()) }
    }

    fn inc_popup_z(&self) {
        unsafe { g1_set::ohpl_g1_set_inc_popup_z(self.set(), 0) }
    }

    fn add_popup_count(&self, delta: i32) {
        unsafe { g1_set::ohpl_g1_set_add_popup_count(self.set(), delta) }
    }

    fn slot(&self, s: Slot) -> W {
        match s {
            Slot::Attention => g1_set::attention_widget(self.set()),
            Slot::Focused => g1_set::focused_widget(self.set()),
            Slot::DefaultFocus => g1_set::default_nav_widget(self.set()),
        }
    }

    fn set_slot(&self, s: Slot, w: W) {
        let set = self.set();
        unsafe {
            match s {
                Slot::Attention => g1_set::ohpl_g1_set_set_attention(set, w, true, false),
                Slot::Focused => g1_set::ohpl_g1_set_set_focused(set, w, false),
                Slot::DefaultFocus => g1_set::ohpl_g1_set_set_default_nav(set, w, false),
            }
        }
    }

    fn push_slot(&self, s: Slot) {
        let set = self.set();
        unsafe {
            match s {
                Slot::Attention => g1_set::ohpl_g1_set_push_attention(set),
                Slot::Focused => g1_set::ohpl_g1_set_push_focused(set),
                Slot::DefaultFocus => g1_set::ohpl_g1_set_push_default_nav(set),
            }
        }
    }

    fn pop_slot(&self, s: Slot) {
        let set = self.set();
        unsafe {
            match s {
                Slot::Attention => g1_set::ohpl_g1_set_pop_attention(set, true),
                Slot::Focused => g1_set::ohpl_g1_set_pop_focused(set),
                Slot::DefaultFocus => g1_set::ohpl_g1_set_pop_default_nav(set),
            }
        }
    }

    fn destroy_widget(&self, w: W, immediate: bool) {
        unsafe { g1_set::ohpl_g1_set_destroy_widget(self.set(), w, immediate) }
    }

    fn create_window(&self, close: bool, pos: Vector3f, size: Vector2f) -> W {
        create(
            self.set(),
            gk::KIND_WINDOW,
            pos,
            size,
            0,
            i32::from(close),
            0,
            &[],
        )
    }

    fn create_button(&self, pos: Vector3f, size: Vector2f, text: &[u32], parent: W) -> W {
        create(self.set(), gk::KIND_BUTTON, pos, size, parent, 0, 0, text)
    }

    fn create_label(&self, pos: Vector3f, size: Vector2f, text: &[u32], parent: W) -> W {
        create(self.set(), gk::KIND_LABEL, pos, size, parent, 0, 0, text)
    }

    fn create_slider(&self, pos: Vector3f, size: Vector2f, parent: W, max: i32) -> W {
        create(self.set(), gk::KIND_SLIDER, pos, size, parent, 0, max, &[])
    }

    fn create_textbox(
        &self,
        pos: Vector3f,
        size: Vector2f,
        parent: W,
        text: &[u32],
        numeric: i32,
        step: f32,
    ) -> W {
        create_c(
            self.set(),
            gw_h20::KIND_TEXTBOX,
            pos,
            size,
            parent,
            numeric,
            1,
            step,
            text,
        )
    }

    fn create_frame(&self, pos: Vector3f, size: Vector2f, parent: W, bg: bool) -> W {
        create(
            self.set(),
            gk::KIND_FRAME,
            pos,
            size,
            parent,
            0,
            i32::from(bg),
            &[],
        )
    }

    fn create_combo(&self, pos: Vector3f, size: Vector2f, parent: W) -> W {
        create_c(
            self.set(),
            gw_h20::KIND_COMBO,
            pos,
            size,
            parent,
            0,
            0,
            0.0,
            &[],
        )
    }

    fn create_list(&self, pos: Vector3f, size: Vector2f, parent: W) -> W {
        create_c(
            self.set(),
            gw_h20::KIND_MPLIST,
            pos,
            size,
            parent,
            0,
            0,
            0.0,
            &[],
        )
    }

    fn message_box(&self, label: &[u32], text: &[u32], b1: &[u32], b2: &[u32], tag: i32) {
        let set = self.set();
        let (obj, cb) = if tag >= 0 {
            (
                unsafe { ohpl_g2_popup_binding(self.0, tag) },
                dispatch as extern "C" fn(*mut c_void, W, *const Msg) -> bool as usize,
            )
        } else {
            (std::ptr::null_mut(), 0)
        };
        let skin = unsafe { g1_set::ohpl_g1_set_skin(set) } as usize;
        unsafe {
            ohpl_g2_popup_msgbox(
                set as usize,
                skin,
                label.as_ptr(),
                label.len(),
                text.as_ptr(),
                text.len(),
                b1.as_ptr(),
                b1.len(),
                b2.as_ptr(),
                b2.len(),
                obj as usize,
                cb,
            );
        }
    }

    fn destroy_popup(&self) {
        unsafe { ohpl_g2_popup_self_destruct(self.0) }
    }

    fn add_resource_dir(&self, path: &[u32]) {
        let res = unsafe { g1_set::ohpl_g1_set_resources(self.set()) };
        unsafe { fb::add_resource_dir(res, path.as_ptr(), path.len()) };
    }

    fn run_callback(&self, cb: [usize; 2], w: W, mode: i32, val: i32) -> bool {
        if cb[1] == 0 {
            return false;
        }
        let f: extern "C" fn(*mut c_void, W, *const Msg) -> bool =
            unsafe { std::mem::transmute(cb[1]) };
        let m = if mode == 0 {
            Msg::zero()
        } else {
            Msg::with_val(val)
        };
        f(cb[0] as *mut c_void, w, &m)
    }

    fn call_destroy_callback(&self, cb: [usize; 2]) {
        if cb[1] == 0 {
            return;
        }
        let f: extern "C" fn(*mut c_void, W, *const Msg) -> bool =
            unsafe { std::mem::transmute(cb[1]) };
        f(cb[0] as *mut c_void, 0, &Msg::zero());
    }

    fn add_callback(&self, w: W, msg: i32, tag: i32) {
        let obj = unsafe { ohpl_g2_popup_binding(self.0, tag) };
        gw::add_callback(w, msg, obj, dispatch);
    }

    fn set_text(&self, w: W, text: &[u32]) {
        gw::set_text(w, text);
    }

    fn text(&self, w: W) -> Vec<u32> {
        gw::text(w)
    }

    fn set_position(&self, w: W, pos: Vector3f) {
        gw::set_position(w, pos);
    }

    fn set_size(&self, w: W, size: Vector2f) {
        gw::set_size(w, size);
    }

    fn set_global_position(&self, w: W, pos: Vector3f) {
        gw::set_global_position(w, pos);
    }

    fn global_position(&self, w: W) -> [f32; 3] {
        let g = gw::global_position(w);
        [g.x, g.y, g.z]
    }

    fn size(&self, w: W) -> [f32; 2] {
        let s = gw::size(w);
        [s.x, s.y]
    }

    fn set_enabled(&self, w: W, on: bool) {
        gw::set_enabled(w, on);
    }

    fn set_visible(&self, w: W, on: bool) {
        gw::set_visible(w, on);
    }

    fn set_focus_nav(&self, w: W, dir: i32, to: W) {
        gw::ohpl_gw_set_focus_navigation(w, dir, to)
    }

    fn set_global_ui_listener(&self, w: W, on: bool) {
        gw::ohpl_gw_set_global_ui_listener(w, on)
    }

    fn window_set_close_disables(&self, w: W, on: bool) {
        gk::ohpl_gw_window_set_close_disables(w, on)
    }

    fn window_set_escape_closes(&self, w: W, on: bool) {
        gk::ohpl_gw_window_set_escape_closes(w, on)
    }

    fn window_escape_closes(&self, w: W) -> bool {
        gk::ohpl_gw_window_escape_closes(w)
    }

    fn window_set_static(&self, w: W, on: bool) {
        gk::ohpl_gw_window_set_static(w, on)
    }

    fn window_set_draw_label(&self, w: W, on: bool) {
        gk::ohpl_gw_window_set_draw_label(w, on)
    }

    fn window_font_size(&self, w: W) -> [f32; 2] {
        let s = read(w, |g| g.p.font_size);
        [s.x, s.y]
    }

    fn inside_bounds(&self, w: W) {
        super::direct::position_inside_bounds(self.set(), w)
    }

    fn button_up_image(&self, w: W) {
        if let Some(b) = fb_ref(self.fb()).filter(|b| b.up_gfx != 0) {
            gk::ohpl_gw_button_set_image(w, b.up_gfx as *mut _, false)
        }
    }

    fn slider_value(&self, w: W) -> i32 {
        gk::ohpl_gw_slider_value(w)
    }

    fn slider_set(&self, w: W, value: i32, notify: bool) {
        gk::ohpl_gw_slider_set_value(w, value, notify)
    }

    fn tb_numeric(&self, w: W) -> f32 {
        unsafe { f::ohpl_h20_tb_numeric_value(text_box(w)) }
    }

    fn tb_set_numeric(&self, w: W, v: f32) {
        unsafe { f::ohpl_h20_tb_set_numeric_value(text_box(w), v) }
    }

    fn tb_set_lower(&self, w: W, on: bool, v: f32) {
        if let Some(t) = unsafe { text_box(w).as_mut() } {
            t.st.has_lower = on;
            t.st.lower = v;
        }
    }

    fn tb_set_upper(&self, w: W, on: bool, v: f32) {
        if let Some(t) = unsafe { text_box(w).as_mut() } {
            t.st.has_upper = on;
            t.st.upper = v;
        }
    }

    fn tb_set_decimals(&self, w: W, n: i32) {
        if let Some(t) = unsafe { text_box(w).as_mut() } {
            t.st.decimals = n;
        }
    }

    fn tb_set_force_enter(&self, w: W, on: bool) {
        if let Some(t) = unsafe { text_box(w).as_mut() } {
            t.st.force_enter = on;
        }
    }

    fn tb_set_enter_on_lost_focus(&self, w: W, on: bool) {
        if let Some(t) = unsafe { text_box(w).as_mut() } {
            t.st.enter_on_lost_focus = on;
        }
    }

    fn tb_select_all(&self, w: W) {
        unsafe { f::ohpl_h20_tb_set_selected_text(text_box(w), 0, -1) }
    }

    fn tb_user_data(&self, w: W) -> W {
        gw::ohpl_gw_user_data(w) as usize
    }

    fn tb_key_skip(&self, w: W, key: i32, unicode: i32) -> bool {
        gw::process_message(w, MSG_KEY_PRESS, &key_msg(key, unicode), true, true)
    }

    fn tb_key(&self, w: W, key: i32) -> bool {
        gw::process_message(w, MSG_KEY_PRESS, &key_msg(key, 0), false, false)
    }

    fn tb_kb_open(&self, w: W) {
        gw_h20::ohpl_gw_tb_kb_open(w)
    }

    fn tb_kb_close(&self, w: W) {
        gw_h20::ohpl_gw_tb_kb_close(w)
    }

    fn frame_set_color(&self, w: W, rgb: [f32; 3]) {
        let c = Color {
            r: rgb[0],
            g: rgb[1],
            b: rgb[2],
            a: 1.0,
        };
        gk::ohpl_gw_frame_set_bg_color(w, &c)
    }

    fn frame_set_draw_bg(&self, w: W, on: bool) {
        gk::ohpl_gw_frame_set_draw_bg(w, on)
    }

    fn frame_set_bg_z(&self, w: W, z: f32) {
        gk::ohpl_gw_frame_set_bg_z(w, z)
    }

    fn combo_set_can_edit(&self, w: W, on: bool) {
        unsafe { f::ohpl_h20_cb_set_can_edit(combo(w), on) }
    }

    fn combo_len(&self, w: W) -> i32 {
        gi::num(w) as i32
    }

    fn combo_selected(&self, w: W) -> i32 {
        unsafe { combo(w).as_ref() }.map_or(0, |x| x.combo.selected)
    }

    fn combo_item(&self, w: W, i: i32) -> Vec<u32> {
        item_text(gi::get(w, i))
    }

    fn combo_add(&self, w: W, text: &[u32]) {
        gi::add(w, text);
    }

    fn combo_clear(&self, w: W) {
        gi::clear(w);
    }

    fn combo_select(&self, w: W, i: i32) {
        unsafe { f::ohpl_h20_cb_set_selected_item(combo(w), i, false, true) }
    }

    fn list_add_column(&self, w: W, i: usize, align: i32, name: &[u32]) {
        let align = if align == 1 { ALIGN_RIGHT } else { 0 };
        unsafe { f::ohpl_h20_lb_add_column(list(w), name.as_ptr(), name.len(), i as i32, align) }
    }

    fn list_set_column_width(&self, w: W, i: usize, width: f32) {
        unsafe { f::ohpl_h20_lb_set_column_width(list(w), i as i32, width) }
    }

    fn list_selected(&self, w: W) -> i32 {
        unsafe { f::ohpl_h20_lb_selected_item(list(w)) }
    }

    fn list_prop1(&self, w: W, i: i32) -> Option<Vec<u32>> {
        let it = gi::get(w, i);
        if it.is_null() {
            return None;
        }
        let pr = gi::ohpl_gwi_prop(it, 1);
        (!pr.is_null()).then(|| prop_text(pr))
    }

    fn list_clear(&self, w: W) {
        gi::clear(w);
    }

    fn list_add_root(&self, w: W, name: &[u32]) {
        let it = gi::add(w, &[]);
        gi::ohpl_gwi_add_prop_gfx(it, 0);
        gi::ohpl_gwi_add_prop_text(it, name.as_ptr(), name.len());
        gi::ohpl_gwi_add_prop_text(it, std::ptr::null(), 0);
        gi::ohpl_gwi_add_prop_text(it, std::ptr::null(), 0);
    }

    fn list_add_row(&self, w: W, icon: i32, name: &[u32], size: &[u32], date: &[u32]) {
        let icons = fb_ref(self.fb()).map(|b| b.icons);
        let it = gi::add(w, &[]);
        let g = icons
            .and_then(|i| index(icon).and_then(|k| i.get(k).copied()))
            .unwrap_or(0);
        gi::ohpl_gwi_add_prop_gfx(it, g);
        for s in [name, size, date] {
            gi::ohpl_gwi_add_prop_text(it, s.as_ptr(), s.len());
        }
    }

    fn text_length(&self, text: &[u32]) -> f32 {
        let (font, size) = self.default_font();
        gw::font_length(font, size, text)
    }

    fn font_size(&self) -> [f32; 2] {
        let (_, s) = self.default_font();
        [s.x, s.y]
    }

    fn color_read(&self, src: usize) -> [f32; 4] {
        let q = src as *const f32;
        std::array::from_fn(|i| unsafe { *q.add(i) })
    }

    fn color_write(&self, dest: usize, c: [f32; 4]) {
        let q = dest as *mut f32;
        for (i, v) in c.iter().enumerate() {
            unsafe { *q.add(i) = *v };
        }
    }

    fn fb_load_gfx(&self) {
        if let Some(b) = fb_mut(self.fb()) {
            b.up_gfx = self.skin_gfx(SKIN_FILE_PICKER_UP);
            for (i, slot) in b.icons.iter_mut().enumerate() {
                *slot = self.skin_gfx(SKIN_FILE_PICKER_UP + 1 + i as i32);
            }
        }
    }

    fn fb_nav_up(&self) {
        unsafe { fb::navigate_up(self.fb() as *mut FileBrowser) };
    }

    fn fb_nav_to(&self, path: &[u32]) -> bool {
        unsafe { fb::navigate_to(self.fb() as *mut FileBrowser, path) }
    }

    fn fb_full_path(&self) -> Vec<u32> {
        fb_ref(self.fb()).map(|b| b.full_path()).unwrap_or_default()
    }

    fn fb_path_len(&self) -> usize {
        fb_ref(self.fb()).map_or(0, |b| b.path.len())
    }

    fn fb_path_pop(&self, n: usize) {
        if let Some(b) = fb_mut(self.fb()) {
            for _ in 0..n {
                if b.path.pop().is_none() {
                    break;
                }
            }
        }
    }

    fn fb_path_clear(&self) {
        if let Some(b) = fb_mut(self.fb()) {
            b.path.clear();
        }
    }

    fn fb_path_entry(&self, i: i32) -> Vec<u32> {
        owned(fb_ref(self.fb()).and_then(|b| index(i).and_then(|i| b.path.get(i))))
    }

    fn fb_dirs(&self) -> (bool, bool) {
        (!fb::dir(1).is_empty(), !fb::dir(0).is_empty())
    }

    fn fb_cat_count(&self) -> usize {
        fb_ref(self.fb()).map_or(0, |b| b.cats.len())
    }

    fn fb_cat_name(&self, i: usize) -> Vec<u32> {
        owned(cat(self.fb(), i).map(|k| &k.name))
    }

    fn fb_cat_filter_count(&self, i: usize) -> usize {
        cat(self.fb(), i).map_or(0, |k| k.filters.len())
    }

    fn fb_cat_filter(&self, i: usize, j: usize) -> Vec<u32> {
        owned(cat(self.fb(), i).and_then(|k| k.filters.get(j)))
    }

    fn fb_init(&self) {
        unsafe { fb::init(self.fb() as *mut FileBrowser) }
    }

    fn fb_root_count(&self) -> usize {
        fb_ref(self.fb()).map_or(0, |b| b.roots.len())
    }

    fn fb_root(&self, i: usize) -> Vec<u32> {
        owned(fb_ref(self.fb()).and_then(|b| b.roots.get(i)))
    }

    fn fb_list(&self, filter: i32) -> usize {
        fb_mut(self.fb()).map_or(0, |b| b.list_current(filter))
    }

    fn fb_row(&self, i: usize) -> FbRow {
        match fb_ref(self.fb()) {
            Some(b) => {
                let (icon, name, size, date) = b.row(i);
                FbRow {
                    icon,
                    name,
                    size,
                    date,
                }
            }
            None => FbRow {
                icon: 0,
                name: Vec::new(),
                size: Vec::new(),
                date: Vec::new(),
            },
        }
    }

    fn file_exists(&self, path: &[u32]) -> bool {
        fb::exists(false, path)
    }

    fn folder_exists(&self, path: &[u32]) -> bool {
        fb::exists(true, path)
    }

    fn save_dest(&self, path: &[u32]) {
        if let Some(b) = fb_ref(self.fb()).filter(|b| b.save_dest != 0) {
            unsafe { ohpl_g2fb_assign(b.save_dest as *mut c_void, 0, path.as_ptr(), path.len()) }
        }
    }

    fn load_dest(&self, path: &[u32]) {
        if let Some(b) = fb_ref(self.fb()).filter(|b| b.load_dest != 0) {
            unsafe { ohpl_g2fb_assign(b.load_dest as *mut c_void, 1, path.as_ptr(), path.len()) }
        }
    }
}

#[cfg(not(test))]
fn host(vt: &PopupHost) -> &dyn Host {
    vt
}

#[cfg(test)]
thread_local! {
    pub(super) static TEST_HOST: std::cell::Cell<Option<*const dyn Host>> =
        const { std::cell::Cell::new(None) };
}

#[cfg(test)]
fn host(vt: &PopupHost) -> &dyn Host {
    TEST_HOST
        .with(std::cell::Cell::get)
        .map_or(vt, |h| unsafe { &*h })
}

fn entry<R>(
    head: impl FnOnce(&mut Ids) -> String,
    tail: impl FnOnce(&R, &mut Ids) -> String,
    f: impl FnOnce() -> R,
) -> R {
    if recording() {
        record(|r| format!("ev {}", head(&mut r.ids)));
    }
    let out = f();
    if recording() {
        record(|r| format!("= {}", tail(&out, &mut r.ids)));
    }
    out
}

fn ptr_id(p: *const Popup) -> impl FnOnce(&mut Ids) -> usize {
    move |ids| ids.id(p as usize)
}

#[cfg(test)]
thread_local! {
    pub(super) static TEST_SLOT: std::cell::Cell<Option<*mut Popup>> =
        const { std::cell::Cell::new(None) };
}

#[cfg(not(test))]
fn boxed(p: Popup) -> *mut Popup {
    Box::into_raw(Box::new(p))
}

#[cfg(test)]
fn boxed(p: Popup) -> *mut Popup {
    match TEST_SLOT.with(std::cell::Cell::take) {
        Some(slot) => {
            unsafe { slot.write(p) };
            slot
        }
        None => Box::into_raw(Box::new(p)),
    }
}

pub(super) unsafe fn msgbox_new(
    vt: &PopupHost,
    label: *const u32,
    label_n: usize,
    text: *const u32,
    text_n: usize,
    b1: *const u32,
    b1_n: usize,
    b2: *const u32,
    b2_n: usize,
    cb_obj: usize,
    cb_fn: usize,
) -> *mut Popup {
    let (l, t, a, b) = unsafe {
        (
            units(label, label_n),
            units(text, text_n),
            units(b1, b1_n),
            units(b2, b2_n),
        )
    };
    entry(
        |ids| {
            format!(
                "msgbox_new l={} t={} b1={} b2={} cb={},{}",
                hex(l),
                hex(t),
                hex(a),
                hex(b),
                ids.id(cb_obj),
                ids.id(cb_fn)
            )
        },
        |p: &*mut Popup, ids| format!("p={}", ptr_id(*p)(ids)),
        || boxed(pop::msgbox_new(host(vt), l, t, a, b, [cb_obj, cb_fn])),
    )
}

pub(super) fn color_new(vt: &PopupHost, dest: usize, cb_obj: usize, cb_fn: usize) -> *mut Popup {
    entry(
        |ids| {
            format!(
                "color_new dest={} cb={},{}",
                ids.id(dest),
                ids.id(cb_obj),
                ids.id(cb_fn)
            )
        },
        |p: &*mut Popup, ids| format!("p={}", ptr_id(*p)(ids)),
        || boxed(pop::color_new(host(vt), dest, [cb_obj, cb_fn])),
    )
}

pub(super) unsafe fn fp_new(
    vt: &PopupHost,
    kind: i32,
    path: *const u32,
    path_n: usize,
    name: *const u32,
    name_n: usize,
    cb_obj: usize,
    cb_fn: usize,
) -> *mut Popup {
    let (pa, na) = unsafe { (units(path, path_n), units(name, name_n)) };
    entry(
        |ids| {
            format!(
                "fp_new kind={kind} path={} name={} cb={},{}",
                hex(pa),
                hex(na),
                ids.id(cb_obj),
                ids.id(cb_fn)
            )
        },
        |p: &*mut Popup, ids| format!("p={}", ptr_id(*p)(ids)),
        || boxed(pop::fp_new(host(vt), kind, pa, na, [cb_obj, cb_fn])),
    )
}

pub(super) fn kb_new(vt: &PopupHost, target: W) -> *mut Popup {
    entry(
        |ids| format!("kb_new target={}", ids.id(target)),
        |p: &*mut Popup, ids| format!("p={}", ptr_id(*p)(ids)),
        || boxed(pop::kb_new(host(vt), target)),
    )
}

pub(super) unsafe fn event(vt: &PopupHost, p: *const Popup, tag: i32, w: W, d: *const Msg) -> bool {
    let (Some(po), Some(d)) = (unsafe { p.as_ref() }, unsafe { d.as_ref() }) else {
        return false;
    };
    entry(
        |ids| {
            format!(
                "event p={} tag={tag} w={} val={}",
                ids.id(p as usize),
                ids.id(w),
                d.val()
            )
        },
        |r: &bool, _| format!("ret={}", u8::from(*r)),
        || po.event(host(vt), tag, w, d),
    )
}

pub(super) unsafe fn destroy(vt: &PopupHost, p: *mut Popup) {
    if p.is_null() {
        return;
    }
    entry(
        |ids| format!("destroy p={}", ids.id(p as usize)),
        |(): &(), _| String::from("ok"),
        || {
            let po = unsafe { Box::from_raw(p) };
            po.destroy(host(vt));
            #[cfg(test)]
            unsafe {
                Box::into_raw(po).drop_in_place();
            }
        },
    );
}

pub(super) unsafe fn set_destroy_callback(p: *const Popup, obj: usize, f: usize) {
    if let Some(po) = unsafe { p.as_ref() } {
        entry(
            |ids| {
                format!(
                    "set_destroy_callback p={} cb={},{}",
                    ids.id(p as usize),
                    ids.id(obj),
                    ids.id(f)
                )
            },
            |(): &(), _| String::from("ok"),
            || po.set_destroy_callback(obj, f),
        );
    }
}

pub(super) unsafe fn set_next_focus(p: *const Popup, w: W) {
    if let Some(po) = unsafe { p.as_ref() } {
        entry(
            |ids| format!("set_next_focus p={} w={}", ids.id(p as usize), ids.id(w)),
            |(): &(), _| String::from("ok"),
            || po.set_next_focus(w),
        );
    }
}

pub(super) unsafe fn set_kill_on_escape(vt: &PopupHost, p: *const Popup, x: bool) {
    if let Some(po) = unsafe { p.as_ref() } {
        entry(
            |ids| {
                format!(
                    "set_kill_on_escape p={} x={}",
                    ids.id(p as usize),
                    u8::from(x)
                )
            },
            |(): &(), _| String::from("ok"),
            || po.set_kill_on_escape(host(vt), x),
        );
    }
}

pub(super) unsafe fn kill_on_escape(vt: &PopupHost, p: *const Popup) -> bool {
    match unsafe { p.as_ref() } {
        Some(po) => entry(
            |ids| format!("kill_on_escape p={}", ids.id(p as usize)),
            |r: &bool, _| format!("ret={}", u8::from(*r)),
            || po.kill_on_escape(host(vt)),
        ),
        None => false,
    }
}

pub(super) unsafe fn fp_init(vt: &PopupHost, p: *const Popup) {
    if let Some(po) = unsafe { p.as_ref() } {
        entry(
            |ids| format!("fp_init p={}", ids.id(p as usize)),
            |(): &(), _| String::from("ok"),
            || po.fp_init(host(vt)),
        );
    }
}

pub(super) unsafe fn fp_set_save_dest(
    vt: &PopupHost,
    p: *const Popup,
    name: *const u32,
    name_n: usize,
) {
    if let (Some(po), n) = (unsafe { p.as_ref() }, unsafe { units(name, name_n) }) {
        entry(
            |ids| format!("fp_set_save_dest p={} name={}", ids.id(p as usize), hex(n)),
            |(): &(), _| String::from("ok"),
            || po.fp_set_save_dest(host(vt), n),
        );
    }
}

pub(super) unsafe fn fp_on_add_filter(vt: &PopupHost, p: *const Popup) {
    if let Some(po) = unsafe { p.as_ref() } {
        entry(
            |ids| format!("fp_on_add_filter p={}", ids.id(p as usize)),
            |(): &(), _| String::from("ok"),
            || po.fp_on_add_filter(host(vt)),
        );
    }
}

pub(super) unsafe fn fp_on_navigate(vt: &PopupHost, p: *const Popup) {
    if let Some(po) = unsafe { p.as_ref() } {
        entry(
            |ids| format!("fp_on_navigate p={}", ids.id(p as usize)),
            |(): &(), _| String::from("ok"),
            || po.fp_on_navigate(host(vt)),
        );
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_h21_log_start() {
    REC.with(|r| {
        if let Ok(mut r) = r.try_borrow_mut() {
            *r = Some(Recorder {
                text: String::new(),
                ids: Ids::default(),
            });
        }
    });
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h21_log_write(path: *const c_char) -> bool {
    if path.is_null() {
        return false;
    }
    let Ok(path) = unsafe { CStr::from_ptr(path) }.to_str() else {
        return false;
    };
    let text = REC.with(|r| {
        r.try_borrow_mut()
            .ok()
            .and_then(|mut r| r.take())
            .map(|r| r.text)
    });
    text.is_some_and(|t| std::fs::write(path, t).is_ok())
}
