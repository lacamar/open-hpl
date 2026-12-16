use crate::gui::direct;
use crate::gui::g1_gfx::{self, Element};
use crate::gui::g1_gui;
use crate::gui::g1_set::{self, Clip, Set};
use crate::math::{Vector2f, Vector3f};
use crate::types::Color;

const TEXTURE_2D: i32 = 1;
const MSG_MOUSE_DOWN: i32 = 1;
const MSG_MOUSE_UP: i32 = 2;
const MOUSE_LEFT: i32 = 1;

pub trait Gui {
    fn set_new(&self, name: &[u8]) -> usize;
    fn set_draw_mouse(&self, set: usize, on: bool);
    fn set_active(&self, set: usize, on: bool);
    fn gui_focus(&self, set: usize);
    fn gui_focused_is(&self, set: usize) -> bool;
    fn gfx_rect(&self, c: [f32; 4], mat: i32) -> usize;
    fn gfx_tex(&self, file: &[u8], mat: i32) -> usize;
    fn gfx_size(&self, gfx: usize) -> [f32; 2];
    fn gfx_destroy(&self, gfx: usize);
    fn draw_gfx(&self, set: usize, gfx: usize, pos: [f32; 3], size: [f32; 2], c: [f32; 4]);
    fn clip_new(&self) -> usize;
    fn clip_rect(&self, clip: usize, r: [f32; 4]);
    fn clip_get(&self, set: usize) -> usize;
    fn clip_set(&self, set: usize, clip: usize);
    fn clip_delete(&self, clip: usize);
    fn slider_set(&self, slider: usize, v: i32);
    fn slider_get(&self, slider: usize) -> [i32; 2];
    fn default_focus_nav(&self, set: usize, w: usize);
    fn focused_widget(&self, set: usize, w: usize);
    fn mouse_pos(&self, v: [i32; 4]);
    fn click(&self, down: bool);
}

pub struct Direct;

impl Gui for Direct {
    fn set_new(&self, name: &[u8]) -> usize {
        let skin = direct::create_skin(b"gui_default.skin");
        direct::create_set(name, skin)
    }

    fn set_draw_mouse(&self, set: usize, on: bool) {
        g1_set::set_draw_mouse(set as *mut Set, on);
    }

    fn set_active(&self, set: usize, on: bool) {
        g1_set::set_active(set as *mut Set, on);
    }

    fn gui_focus(&self, set: usize) {
        g1_gui::focus_set(g1_gui::current(), set);
    }

    fn gui_focused_is(&self, set: usize) -> bool {
        g1_gui::focused_set(g1_gui::current()) == set
    }

    fn gfx_rect(&self, c: [f32; 4], mat: i32) -> usize {
        let c = Color {
            r: c[0],
            g: c[1],
            b: c[2],
            a: c[3],
        };
        direct::gfx_rect(c, mat, true)
    }

    fn gfx_tex(&self, file: &[u8], mat: i32) -> usize {
        direct::gfx_texture_file(file, mat, TEXTURE_2D)
    }

    fn gfx_size(&self, gfx: usize) -> [f32; 2] {
        let mut v = Vector2f::default();
        unsafe { g1_gfx::ohpl_g1_gfx_image_size(gfx as *mut Element, &mut v) };
        [v.x, v.y]
    }

    fn gfx_destroy(&self, gfx: usize) {
        g1_gui::destroy_gfx(g1_gui::current(), gfx as *mut Element);
    }

    fn draw_gfx(&self, set: usize, gfx: usize, pos: [f32; 3], size: [f32; 2], c: [f32; 4]) {
        g1_set::draw_gfx_default(
            set as *mut Set,
            gfx as *mut Element,
            Vector3f {
                x: pos[0],
                y: pos[1],
                z: pos[2],
            },
            Vector2f {
                x: size[0],
                y: size[1],
            },
            Color {
                r: c[0],
                g: c[1],
                b: c[2],
                a: c[3],
            },
        );
    }

    fn clip_new(&self) -> usize {
        g1_set::ohpl_g1_clip_new() as usize
    }

    fn clip_rect(&self, clip: usize, r: [f32; 4]) {
        unsafe { g1_set::ohpl_g1_clip_set_rect(clip as *mut Clip, r[0], r[1], r[2], r[3]) };
    }

    fn clip_get(&self, set: usize) -> usize {
        g1_set::current_clip(set as *mut Set) as usize
    }

    fn clip_set(&self, set: usize, clip: usize) {
        g1_set::set_current_clip(set as *mut Set, clip as *mut Clip);
    }

    fn clip_delete(&self, clip: usize) {
        unsafe { g1_set::ohpl_g1_clip_free(clip as *mut Clip) };
    }

    fn slider_set(&self, slider: usize, v: i32) {
        direct::slider_set(slider, v, false);
    }

    fn slider_get(&self, slider: usize) -> [i32; 2] {
        [direct::slider_get(slider), direct::slider_get_max(slider)]
    }

    fn default_focus_nav(&self, set: usize, w: usize) {
        g1_set::set_default_nav(set as *mut Set, w);
    }

    fn focused_widget(&self, set: usize, w: usize) {
        g1_set::set_focused(set as *mut Set, w);
    }

    fn mouse_pos(&self, v: [i32; 4]) {
        unsafe { g1_gui::ohpl_g1_gui_send_mouse_pos(g1_gui::current(), v[0], v[1], v[2], v[3]) };
    }

    fn click(&self, down: bool) {
        let msg = if down { MSG_MOUSE_DOWN } else { MSG_MOUSE_UP };
        direct::send_mouse_button(msg, MOUSE_LEFT);
    }
}
