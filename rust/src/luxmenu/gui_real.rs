use crate::gui::g1_set::{self, Set};
use crate::gui::gw_h20::{self, P};
use crate::gui::gw_kinds::Kind;
use crate::gui::h20_tab::{Frame, Tab};
use crate::gui::{direct as d, gw, gw_items as gi, gw_kinds, h20_ffi};
use crate::types::{Color, Vector2f, Vector3f};

const MAT_DIFFUSE: i32 = 0;

fn color(c: [f32; 4]) -> Color {
    Color {
        r: c[0],
        g: c[1],
        b: c[2],
        a: c[3],
    }
}

fn nul_cut(t: &[u32]) -> &[u32] {
    t.split(|&c| c == 0).next().unwrap_or_default()
}

fn set_ptr(set: usize) -> *mut Set {
    set as *mut Set
}

pub fn window(set: usize, pos: [f32; 3], size: (f32, f32), title: &[u32]) -> usize {
    d::widget_window(set, false, pos, [size.0, size.1], title)
}

pub fn button(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32), text: &[u32]) -> usize {
    d::widget_button(set, pos, [size.0, size.1], text, parent)
}

pub fn label(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32), text: &[u32]) -> usize {
    d::widget_label(set, pos, [size.0, size.1], text, parent)
}

pub fn checkbox(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32), text: &[u32]) -> usize {
    d::widget_checkbox(set, pos, [size.0, size.1], text, parent)
}

pub fn combo(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32)) -> usize {
    d::widget_combo(set, pos, [size.0, size.1], parent)
}

pub fn slider(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32)) -> usize {
    d::widget_slider(set, 0, pos, [size.0, size.1], 0, parent)
}

pub fn tabframe(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32)) -> usize {
    d::widget_tab_frame(set, pos, [size.0, size.1], parent, false, true)
}

pub fn group(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32), text: &[u32]) -> usize {
    d::widget_group(set, pos, [size.0, size.1], text, parent)
}

pub fn dummy(set: usize, parent: usize, pos: [f32; 3]) -> usize {
    d::widget_dummy(set, pos, parent)
}

pub fn frame(set: usize, parent: usize, pos: [f32; 3], size: (f32, f32)) -> usize {
    d::widget_frame_scroll(set, pos, [size.0, size.1], parent, false, true)
}

pub fn image(
    set: usize,
    parent: usize,
    pos: [f32; 3],
    size: (f32, f32),
    file: &str,
    name: &str,
) -> usize {
    d::widget_image_named(
        set,
        file.as_bytes(),
        pos,
        [size.0, size.1],
        d::MAT_ALPHA,
        false,
        parent,
        name.as_bytes(),
    )
}

pub fn size(w: usize) -> [f32; 2] {
    d::widget_get_size(w)
}

pub fn local_pos(w: usize) -> [f32; 3] {
    d::widget_get_local_pos(w)
}

pub fn global_pos(w: usize) -> [f32; 3] {
    let v = gw::global_position(w);
    [v.x, v.y, v.z]
}

pub fn set_size(w: usize, s: [f32; 2]) {
    d::widget_size(w, s);
}

pub fn set_pos(w: usize, p: [f32; 3]) {
    d::widget_pos(w, p);
}

pub fn set_text(w: usize, t: &[u32]) {
    d::widget_text(w, t);
}

pub fn text(w: usize) -> Vec<u32> {
    gw::text(w)
}

pub fn set_visible(w: usize, v: bool) {
    gw::set_visible(w, v);
}

pub fn set_enabled(w: usize, v: bool) {
    gw::set_enabled(w, v);
}

pub fn is_visible(w: usize) -> bool {
    gw::is_visible(w)
}

pub fn set_user_data(w: usize, v: usize) {
    gw::ohpl_gw_set_user_data(w, v as *mut _);
}

pub fn user_data(w: usize) -> usize {
    gw::read(w, |g| g.user_data as usize)
}

pub fn set_user_value(w: usize, v: i32) {
    gw::ohpl_gw_set_user_value(w, v);
}

pub fn user_value(w: usize) -> i32 {
    gw::read(w, |g| g.user_value)
}

pub fn set_nav(w: usize, dir: i32, to: usize) {
    gw::ohpl_gw_set_focus_navigation(w, 1 << (dir & 3), to);
}

pub fn set_global_ui(w: usize, v: bool) {
    gw::ohpl_gw_set_global_ui_listener(w, v);
}

pub fn set_static(w: usize, v: bool) {
    gw_kinds::ohpl_gw_window_set_static(w, v);
}

pub fn font_color(w: usize) -> [f32; 4] {
    let c = gw::read(w, |g| g.p.font_color);
    [c.r, c.g, c.b, c.a]
}

pub fn set_font_color(w: usize, c: [f32; 4]) {
    d::widget_font_color(w, color(c));
}

pub fn font_size(w: usize) -> [f32; 2] {
    gw::read(w, |g| [g.p.font_size.x, g.p.font_size.y])
}

pub fn set_font_size(w: usize, s: [f32; 2]) {
    d::widget_font_size(w, s);
}

pub fn text_length(w: usize) -> f32 {
    let (font, size, text) = gw::read(w, |g| (g.font_type, g.p.font_size, g.text.clone()));
    gw::font_length(font, size, nul_cut(&text))
}

pub fn set_word_wrap(w: usize, v: bool) {
    d::label_wrap(w, v);
}

pub fn set_clip(w: usize, v: bool) {
    gw::ohpl_gw_set_clip_active(w, v);
}

pub fn set_scroll_speed(w: usize, v: f32) {
    gw_kinds::ohpl_gw_label_set_scroll_speed(w, v);
}

pub fn set_draw_bg(w: usize, v: bool) {
    gw_kinds::ohpl_gw_label_set_draw_bg(w, v);
}

pub fn set_bg_color(w: usize, c: [f32; 4]) {
    gw_kinds::ohpl_gw_label_set_bg_color(w, &color(c));
}

pub fn set_center_align(w: usize) {
    d::label_align(w, 2);
}

pub fn set_autosize(w: usize, v: bool) {
    d::label_autosize(w, v);
}

pub fn set_scroll_offset(w: usize, v: f32) {
    gw_kinds::ohpl_gw_label_set_scroll_offset(w, v);
}

pub fn parent(w: usize) -> usize {
    gw::read(w, |g| g.base.parent)
}

pub fn set_checked(w: usize, v: bool, callback: bool) {
    gw_kinds::ohpl_gw_check_set_checked(w, v, callback);
}

pub fn checked(w: usize) -> bool {
    gw_kinds::ohpl_gw_check_checked(w)
}

pub fn combo_add(w: usize, t: &[u32]) {
    gi::add(w, t);
}

pub fn combo_clear(w: usize) {
    gi::clear(w);
}

pub fn combo_select(w: usize, item: i32, move_list: bool, callback: bool) {
    if let Some(P::Combo(c)) = gw_h20::ptr(w) {
        unsafe { h20_ffi::ohpl_h20_cb_set_selected_item(c, item, move_list, callback) };
    }
}

pub fn combo_selected(w: usize) -> i32 {
    gw::read(w, |g| match &g.kind {
        Kind::Combo(c) => c.combo.selected,
        _ => 0,
    })
}

pub fn combo_num(w: usize) -> i32 {
    gi::num(w) as i32
}

pub fn slider_set_max(w: usize, v: i32) {
    d::slider_max(w, v);
}

pub fn slider_set_bar(w: usize, v: i32) {
    d::slider_bar(w, v);
}

pub fn slider_set(w: usize, v: i32, callback: bool) {
    d::slider_set(w, v, callback);
}

pub fn slider_value(w: usize) -> i32 {
    d::slider_get(w)
}

pub fn slider_max(w: usize) -> i32 {
    d::slider_get_max(w)
}

fn tab_frame_with(w: usize, run: impl FnOnce(*mut Frame) -> usize) -> usize {
    match gw_h20::ptr(w) {
        Some(P::TabFrame(f)) => run(f),
        _ => 0,
    }
}

fn tab_with(w: usize, run: impl FnOnce(&Tab) -> usize) -> usize {
    match gw_h20::ptr(w) {
        Some(P::Tab(t)) => run(unsafe { &*t }),
        _ => 0,
    }
}

pub fn tab_add(w: usize, t: &[u32]) -> usize {
    tab_frame_with(w, |f| unsafe {
        h20_ffi::ohpl_h20_tf_add_tab(f, t.as_ptr(), t.len())
    })
}

pub fn tab_num(w: usize) -> i32 {
    tab_frame_with(w, |f| unsafe { h20_ffi::ohpl_h20_tf_tab_num(f) as usize }) as i32
}

pub fn tab_get(w: usize, i: i32) -> usize {
    tab_frame_with(w, |f| unsafe { h20_ffi::ohpl_h20_tf_tab(f, i) })
}

pub fn tab_top(w: usize) -> usize {
    tab_frame_with(w, |f| unsafe { (*f).top_tab })
}

pub fn tab_label(w: usize) -> usize {
    tab_with(w, |t| t.label)
}

pub fn tab_frame(w: usize) -> usize {
    tab_with(w, |t| t.frame_w)
}

pub fn frame_of(w: usize) -> usize {
    if gw::read(w, |g| matches!(g.kind, Kind::Frame(_))) {
        w
    } else {
        0
    }
}

pub fn frame_scroll_to(w: usize, x: f32, y: f32) {
    gw_kinds::frame_scroll_to(w, x, y);
}

pub fn frame_scroll(w: usize) -> [f32; 3] {
    let v = gw::read(w, |g| g.base.scroll);
    [v.x, v.y, v.z]
}

pub fn frame_draw_bg(w: usize, v: bool) {
    gw_kinds::ohpl_gw_frame_set_draw_bg(w, v);
}

pub fn mouse_over(w: usize) -> bool {
    gw::read(w, |g| g.base.mouse_over)
}

pub fn popup_active(set: usize) -> bool {
    unsafe { g1_set::ohpl_g1_set_popup_is_active(set_ptr(set)) }
}

pub fn set_default_nav(set: usize, to: usize) {
    g1_set::set_default_nav(set_ptr(set), to);
}

pub fn set_focused(set: usize, to: usize) {
    g1_set::set_focused(set_ptr(set), to);
}

pub fn set_attention(set: usize, to: usize) {
    unsafe { g1_set::ohpl_g1_set_set_attention(set_ptr(set), to, true, false) }
}

pub fn push_attention(set: usize) {
    unsafe { g1_set::ohpl_g1_set_push_attention(set_ptr(set)) }
}

pub fn pop_attention(set: usize) {
    unsafe { g1_set::ohpl_g1_set_pop_attention(set_ptr(set), true) }
}

pub fn push_focused(set: usize) {
    unsafe { g1_set::ohpl_g1_set_push_focused(set_ptr(set)) }
}

pub fn pop_focused(set: usize) {
    unsafe { g1_set::ohpl_g1_set_pop_focused(set_ptr(set)) }
}

pub fn push_default_nav(set: usize) {
    unsafe { g1_set::ohpl_g1_set_push_default_nav(set_ptr(set)) }
}

pub fn set_mouse_move(set: usize, v: bool) {
    g1_set::set_mouse_movement(set_ptr(set), v);
}

pub fn set_draw_mouse(set: usize, v: bool) {
    g1_set::set_draw_mouse(set_ptr(set), v);
}

pub fn skin_new(file: &str) -> usize {
    d::create_skin(file.as_bytes())
}

pub fn set_new(skin: usize, name: &str) -> usize {
    d::create_set(name.as_bytes(), skin)
}

pub fn set_active(set: usize, on: bool) {
    d::set_active(set, on);
}

pub fn gfx_rect(c: [f32; 4]) -> usize {
    d::gfx_rect(color(c), d::MAT_ALPHA, true)
}

pub fn gfx_image(file: &str) -> usize {
    d::gfx_image(file.as_bytes(), d::MAT_ALPHA)
}

pub fn gfx_size(gfx: usize) -> [f32; 2] {
    d::gfx_active_size(gfx)
}

pub fn gfx_tex(tex: usize, alpha_material: bool) -> usize {
    let mat = if alpha_material {
        d::MAT_ALPHA
    } else {
        MAT_DIFFUSE
    };
    d::gfx_from_texture(tex, false, mat)
}

pub fn gfx_destroy(gfx: usize) {
    d::gfx_destroy(gfx);
}

pub fn draw_gfx(set: usize, gfx: usize, pos: [f32; 3], size: [f32; 2], alpha: Option<f32>) {
    let col = alpha.map_or(d::WHITE, |a| Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a,
    });
    d::draw_gfx(set, gfx, pos, size, col, d::MAT_LAST, 0.0);
}

pub fn set_vsize(set: usize) -> [f32; 2] {
    let r = g1_set::virtual_rect(set_ptr(set));
    [r[0], r[1]]
}

pub fn widget_destroy(set: usize, w: usize) {
    d::widget_destroy(set, w);
}

pub fn set_destroy_all(set: usize) {
    unsafe { g1_set::ohpl_g1_set_destroy_all_widgets(set_ptr(set)) }
}

pub fn has_focus(w: usize) -> bool {
    gw::has_focus(w)
}

pub fn is_enabled(w: usize) -> bool {
    gw::is_enabled(w)
}

pub fn nav_get(w: usize, dir: i32) -> usize {
    gw::focus_navigation(w, 1 << (dir & 3))
}

pub fn set_font_type(w: usize, font: usize) {
    d::widget_font_type(w, font);
}

pub fn font_len(w: usize, size: [f32; 2], text: &[u32]) -> f32 {
    let size = Vector2f {
        x: size[0],
        y: size[1],
    };
    gw::font_length(d::widget_default_font(w), size, nul_cut(text))
}

pub fn label_named(set: usize, pos: [f32; 3], text: &[u32], name: &[u32]) -> usize {
    let name: Vec<u8> = name.iter().map(|&c| c as u8).collect();
    d::widget_label_named(set, pos, [0.0, 0.0], text, &name)
}

pub fn set_global_pos(w: usize, p: [f32; 3]) {
    gw::set_global_position(
        w,
        Vector3f {
            x: p[0],
            y: p[1],
            z: p[2],
        },
    );
}

pub fn set_draw_focus(set: usize, on: bool) {
    g1_set::set_draw_focus(set_ptr(set), on);
}

pub fn draw_focus(set: usize) -> bool {
    g1_set::draw_focus(set_ptr(set))
}

pub fn focused(set: usize) -> usize {
    g1_set::focused_widget(set_ptr(set))
}

pub fn gui_focus(w: usize) {
    d::gui_focus(w);
}

pub fn center(w: usize) {
    gw::center_in_set(w);
}
