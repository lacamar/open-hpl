use crate::gui::direct as d;
use crate::gui::g1_set::Set;
use crate::gui::gw;
use crate::types::{Color, Vector2f, Vector3f};

fn color(c: [f32; 4]) -> Color {
    Color {
        r: c[0],
        g: c[1],
        b: c[2],
        a: c[3],
    }
}

fn v2(v: [f32; 2]) -> Vector2f {
    Vector2f { x: v[0], y: v[1] }
}

fn v3(v: [f32; 3]) -> Vector3f {
    Vector3f {
        x: v[0],
        y: v[1],
        z: v[2],
    }
}

fn nul_cut(t: &[u32]) -> &[u32] {
    t.split(|&c| c == 0).next().unwrap_or_default()
}

pub trait Gui {
    fn create_set(&self, name: &[u8], skin: usize) -> usize;
    fn create_skin(&self, file: &[u8]) -> usize;
    fn set_virtual_size(&self, set: usize, size: [f32; 2], offset: [f32; 2]);
    fn set_active(&self, set: usize, on: bool);
    fn set_draw_mouse(&self, set: usize, on: bool);
    fn set_skin(&self, set: usize, skin: usize);
    fn gui_focus(&self, set: usize);
    fn gfx_rect(&self, c: [f32; 4], add_to_list: bool) -> usize;
    fn gfx_tex_file(&self, file: &[u8]) -> usize;
    fn gfx_from_tex(&self, tex: usize) -> usize;
    fn gfx_destroy(&self, gfx: usize);
    fn gfx_size(&self, gfx: usize) -> [f32; 2];
    fn draw_gfx(&self, set: usize, gfx: usize, pos: [f32; 3], size: [f32; 2], c: [f32; 4]);
    fn draw_gfx_pos(&self, set: usize, gfx: usize, pos: [f32; 3]);
    #[allow(clippy::too_many_arguments)]
    fn draw_font(
        &self,
        set: usize,
        text: &[u32],
        font: usize,
        pos: [f32; 3],
        size: [f32; 2],
        c: [f32; 4],
        align: i64,
    );
    fn font_wrap(
        &self,
        font: usize,
        len: f32,
        line_h: f32,
        size: [f32; 2],
        text: &[u32],
    ) -> Vec<Vec<u32>>;
    fn font_len(&self, font: usize, size: [f32; 2], text: &[u32]) -> f32;
    fn widget_label(
        &self,
        set: usize,
        pos: [f32; 3],
        size: [f32; 2],
        text: &[u32],
        parent: usize,
    ) -> usize;
    fn widget_button(
        &self,
        set: usize,
        pos: [f32; 3],
        size: [f32; 2],
        text: &[u32],
        parent: usize,
    ) -> usize;
    fn widget_dummy(&self, set: usize, pos: [f32; 3], parent: usize) -> usize;
    #[allow(clippy::too_many_arguments)]
    fn widget_image(
        &self,
        set: usize,
        file: &[u8],
        pos: [f32; 3],
        size: [f32; 2],
        material: i64,
        animate: bool,
        parent: usize,
    ) -> usize;
    fn widget_slider(
        &self,
        set: usize,
        pos: [f32; 3],
        size: [f32; 2],
        max: i64,
        parent: usize,
    ) -> usize;
    fn widget_destroy(&self, set: usize, w: usize);
    fn widget_pos(&self, w: usize, pos: [f32; 3]);
    fn widget_size(&self, w: usize, size: [f32; 2]);
    fn widget_get_size(&self, w: usize) -> [f32; 2];
    fn widget_get_local_pos(&self, w: usize) -> [f32; 3];
    fn widget_visible(&self, w: usize, on: bool);
    fn widget_enabled(&self, w: usize, on: bool);
    fn widget_is_visible(&self, w: usize) -> bool;
    fn widget_text(&self, w: usize, text: &[u32]);
    fn widget_font_color(&self, w: usize, c: [f32; 4]);
    fn widget_font_size(&self, w: usize, s: [f32; 2]);
    fn widget_align(&self, w: usize, align: i64);
    fn widget_wrap(&self, w: usize, on: bool);
    fn widget_font_type(&self, w: usize, font: usize);
    fn widget_autosize(&self, w: usize, on: bool);
    fn widget_default_font(&self, w: usize) -> usize;
    fn widget_global_ui_listener(&self, w: usize, on: bool);
    fn slider_max(&self, w: usize, v: i64);
    fn slider_bar(&self, w: usize, v: i64);
    fn slider_set(&self, w: usize, v: i64, callback: bool);
    fn slider_get(&self, w: usize) -> i64;
    fn slider_get_max(&self, w: usize) -> i64;
    fn set_default_focus_nav(&self, set: usize, w: usize);
    fn set_focused(&self, set: usize, w: usize);
}

pub struct Direct;

impl Gui for Direct {
    fn create_set(&self, name: &[u8], skin: usize) -> usize {
        d::create_set(name, skin)
    }

    fn create_skin(&self, file: &[u8]) -> usize {
        d::create_skin(file)
    }

    fn set_virtual_size(&self, set: usize, size: [f32; 2], offset: [f32; 2]) {
        d::set_virtual_size(set, size, -1000.0, 1000.0, offset, true);
    }

    fn set_active(&self, set: usize, on: bool) {
        d::set_active(set, on);
    }

    fn set_draw_mouse(&self, set: usize, on: bool) {
        d::set_draw_mouse(set, on);
    }

    fn set_skin(&self, set: usize, skin: usize) {
        d::set_skin(set, skin);
    }

    fn gui_focus(&self, set: usize) {
        d::gui_focus(set);
    }

    fn gfx_rect(&self, c: [f32; 4], add_to_list: bool) -> usize {
        d::gfx_rect(color(c), d::MAT_ALPHA, add_to_list)
    }

    fn gfx_tex_file(&self, file: &[u8]) -> usize {
        d::gfx_texture_file(file, d::MAT_ALPHA, d::TEXTURE_RECT)
    }

    fn gfx_from_tex(&self, tex: usize) -> usize {
        d::gfx_from_texture(tex, true, d::MAT_ALPHA)
    }

    fn gfx_destroy(&self, gfx: usize) {
        d::gfx_destroy(gfx);
    }

    fn gfx_size(&self, gfx: usize) -> [f32; 2] {
        d::gfx_image_size(gfx)
    }

    fn draw_gfx(&self, set: usize, gfx: usize, pos: [f32; 3], size: [f32; 2], c: [f32; 4]) {
        d::draw_gfx(set, gfx, pos, size, color(c), d::MAT_LAST, 0.0);
    }

    fn draw_gfx_pos(&self, set: usize, gfx: usize, pos: [f32; 3]) {
        d::draw_gfx(set, gfx, pos, [-1.0, -1.0], d::WHITE, d::MAT_LAST, 0.0);
    }

    fn draw_font(
        &self,
        set: usize,
        text: &[u32],
        font: usize,
        pos: [f32; 3],
        size: [f32; 2],
        c: [f32; 4],
        align: i64,
    ) {
        gw::draw_font(
            set as *mut Set,
            font,
            text,
            v2(size),
            v3(pos),
            color(c),
            align as i32,
        );
    }

    fn font_wrap(
        &self,
        font: usize,
        len: f32,
        line_h: f32,
        size: [f32; 2],
        text: &[u32],
    ) -> Vec<Vec<u32>> {
        gw::font_rows(font, len, line_h, v2(size), text)
    }

    fn font_len(&self, font: usize, size: [f32; 2], text: &[u32]) -> f32 {
        gw::font_length(font, v2(size), nul_cut(text))
    }

    fn widget_label(
        &self,
        set: usize,
        pos: [f32; 3],
        size: [f32; 2],
        text: &[u32],
        parent: usize,
    ) -> usize {
        d::widget_label(set, pos, size, text, parent)
    }

    fn widget_button(
        &self,
        set: usize,
        pos: [f32; 3],
        size: [f32; 2],
        text: &[u32],
        parent: usize,
    ) -> usize {
        d::widget_button(set, pos, size, text, parent)
    }

    fn widget_dummy(&self, set: usize, pos: [f32; 3], parent: usize) -> usize {
        d::widget_dummy(set, pos, parent)
    }

    fn widget_image(
        &self,
        set: usize,
        file: &[u8],
        pos: [f32; 3],
        size: [f32; 2],
        material: i64,
        animate: bool,
        parent: usize,
    ) -> usize {
        d::widget_image(set, file, pos, size, material as i32, animate, parent)
    }

    fn widget_slider(
        &self,
        set: usize,
        pos: [f32; 3],
        size: [f32; 2],
        max: i64,
        parent: usize,
    ) -> usize {
        d::widget_slider(set, 0, pos, size, max as i32, parent)
    }

    fn widget_destroy(&self, set: usize, w: usize) {
        d::widget_destroy(set, w);
    }

    fn widget_pos(&self, w: usize, pos: [f32; 3]) {
        d::widget_pos(w, pos);
    }

    fn widget_size(&self, w: usize, size: [f32; 2]) {
        d::widget_size(w, size);
    }

    fn widget_get_size(&self, w: usize) -> [f32; 2] {
        d::widget_get_size(w)
    }

    fn widget_get_local_pos(&self, w: usize) -> [f32; 3] {
        d::widget_get_local_pos(w)
    }

    fn widget_visible(&self, w: usize, on: bool) {
        gw::set_visible(w, on);
    }

    fn widget_enabled(&self, w: usize, on: bool) {
        gw::set_enabled(w, on);
    }

    fn widget_is_visible(&self, w: usize) -> bool {
        gw::is_visible(w)
    }

    fn widget_text(&self, w: usize, text: &[u32]) {
        d::widget_text(w, text);
    }

    fn widget_font_color(&self, w: usize, c: [f32; 4]) {
        d::widget_font_color(w, color(c));
    }

    fn widget_font_size(&self, w: usize, s: [f32; 2]) {
        d::widget_font_size(w, s);
    }

    fn widget_align(&self, w: usize, align: i64) {
        d::label_align(w, align as i32);
    }

    fn widget_wrap(&self, w: usize, on: bool) {
        d::label_wrap(w, on);
    }

    fn widget_font_type(&self, w: usize, font: usize) {
        d::widget_font_type(w, font);
    }

    fn widget_autosize(&self, w: usize, on: bool) {
        d::label_autosize(w, on);
    }

    fn widget_default_font(&self, w: usize) -> usize {
        d::widget_default_font(w)
    }

    fn widget_global_ui_listener(&self, w: usize, on: bool) {
        gw::ohpl_gw_set_global_ui_listener(w, on);
    }

    fn slider_max(&self, w: usize, v: i64) {
        d::slider_max(w, v as i32);
    }

    fn slider_bar(&self, w: usize, v: i64) {
        d::slider_bar(w, v as i32);
    }

    fn slider_set(&self, w: usize, v: i64, callback: bool) {
        d::slider_set(w, v as i32, callback);
    }

    fn slider_get(&self, w: usize) -> i64 {
        i64::from(d::slider_get(w))
    }

    fn slider_get_max(&self, w: usize) -> i64 {
        i64::from(d::slider_get_max(w))
    }

    fn set_default_focus_nav(&self, set: usize, w: usize) {
        d::set_default_nav(set, w);
    }

    fn set_focused(&self, set: usize, w: usize) {
        d::set_focused(set, w);
    }
}
