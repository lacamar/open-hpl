//! Replays the real-engine dumps of the C++ splash and gamma screen (`tests/golden/S8/<game>.txt`,
//! from `scripts/s8-scenario.sh` on the pre-port code): the host answers what the engine answered
//! and the classes must log the very same calls.

use super::s8::{self, E, op};
use super::s8_gui::Gui;
use super::s8_trace::{Tracer, parse_line};
use crate::luxmenu2::host::{Arg, Host, Res};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::io::Write;
use std::sync::{Arc, Mutex};

struct Buf(Arc<Mutex<Vec<u8>>>);

impl Write for Buf {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if let Ok(mut v) = self.0.lock() {
            v.extend_from_slice(b);
        }
        Ok(b.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

struct Fake<'a> {
    tr: &'a Tracer,
    answers: RefCell<HashMap<i32, VecDeque<Res>>>,
    ticks: usize,
    h: Cell<u64>,
    splash_done: Cell<bool>,
    gamma_done: Cell<bool>,
}

impl Host for Fake<'_> {
    fn call(&self, o: i32, _args: &[Arg]) -> Res {
        match o {
            op::LOAD_MENU => {
                for _ in 0..self.ticks {
                    s8::splash_load_draw(&E::traced(self, self, self.tr), self.h.get(), true);
                }
                Res::default()
            }
            op::KEY_POLL => Res {
                u: [u64::from(u32::MAX), 0, 0, 0, 0, 0, 0, 0],
                s: Vec::new(),
            },
            op::BASE_SPLASH_DONE => {
                self.splash_done.set(true);
                Res::default()
            }
            op::BASE_GAMMA_DONE => {
                self.gamma_done.set(true);
                Res::default()
            }
            _ => self
                .answers
                .borrow_mut()
                .get_mut(&o)
                .and_then(VecDeque::pop_front)
                .unwrap_or_default(),
        }
    }
}

impl Fake<'_> {
    fn ans(&self, o: i32) -> Res {
        self.call(o, &[])
    }

    fn ap(&self, o: i32) -> usize {
        self.ans(o).p()
    }
}

impl Gui for Fake<'_> {
    fn set_new(&self, _name: &[u8]) -> usize {
        self.ap(op::SET_NEW)
    }

    fn set_draw_mouse(&self, _set: usize, _on: bool) {
        self.ans(op::SET_DRAW_MOUSE);
    }

    fn set_active(&self, _set: usize, _on: bool) {
        self.ans(op::SET_ACTIVE);
    }

    fn gui_focus(&self, _set: usize) {
        self.ans(op::GUI_FOCUS);
    }

    fn gui_focused_is(&self, _set: usize) -> bool {
        self.ans(op::GUI_FOCUSED_IS).b()
    }

    fn gfx_rect(&self, _c: [f32; 4], _mat: i32) -> usize {
        self.ap(op::GFX_RECT)
    }

    fn gfx_tex(&self, _file: &[u8], _mat: i32) -> usize {
        self.ap(op::GFX_TEX)
    }

    fn gfx_size(&self, _gfx: usize) -> [f32; 2] {
        let r = self.ans(op::GFX_SIZE);
        [r.f(0), r.f(1)]
    }

    fn gfx_destroy(&self, _gfx: usize) {
        self.ans(op::GFX_DESTROY);
    }

    fn draw_gfx(&self, _set: usize, _gfx: usize, _pos: [f32; 3], _size: [f32; 2], _c: [f32; 4]) {
        self.ans(op::DRAW_GFX);
    }

    fn clip_new(&self) -> usize {
        self.ap(op::CLIP_NEW)
    }

    fn clip_rect(&self, _clip: usize, _r: [f32; 4]) {
        self.ans(op::CLIP_RECT);
    }

    fn clip_get(&self, _set: usize) -> usize {
        self.ap(op::CLIP_GET)
    }

    fn clip_set(&self, _set: usize, _clip: usize) {
        self.ans(op::CLIP_SET);
    }

    fn clip_delete(&self, _clip: usize) {
        self.ans(op::CLIP_DELETE);
    }

    fn slider_set(&self, _slider: usize, _v: i32) {
        self.ans(op::SLIDER_SET);
    }

    fn slider_get(&self, _slider: usize) -> [i32; 2] {
        let r = self.ans(op::SLIDER_GET);
        [r.u[0] as i32, r.u[1] as i32]
    }

    fn default_focus_nav(&self, _set: usize, _w: usize) {
        self.ans(op::DEFAULT_FOCUS_NAV);
    }

    fn focused_widget(&self, _set: usize, _w: usize) {
        self.ans(op::FOCUSED_WIDGET);
    }

    fn mouse_pos(&self, _v: [i32; 4]) {
        self.ans(op::GUI_MOUSE_POS);
    }

    fn click(&self, _down: bool) {
        self.ans(op::CLICK);
    }
}

fn replay(golden: &str) {
    let mut answers: HashMap<i32, VecDeque<Res>> = HashMap::new();
    for l in golden.lines() {
        if let Some((o, r)) = parse_line(l) {
            answers.entry(o).or_default().push_back(r);
        }
    }
    let out = Arc::new(Mutex::new(Vec::new()));
    let tr = Tracer::new(Box::new(Buf(out.clone())), Some(30));
    let fake = Fake {
        tr: &tr,
        answers: RefCell::new(answers),
        ticks: golden.lines().filter(|l| *l == "load_tick").count(),
        h: Cell::new(0),
        splash_done: Cell::new(false),
        gamma_done: Cell::new(false),
    };
    let e = E::traced(&fake, &fake, &tr);
    let sp = s8::splash_new(&e, &|h| fake.h.set(h));
    for _ in 0..100_000 {
        if fake.splash_done.get() {
            break;
        }
        s8::splash_update(&e, sp, 0.0);
        s8::splash_draw(&e, sp);
    }
    let g = s8::gamma_new(&e, &|_| {});
    for _ in 0..100_000 {
        if fake.gamma_done.get() {
            break;
        }
        s8::gamma_update(&e, g);
        s8::gamma_draw(&e, g);
    }
    s8::gamma_delete(g);
    let got = out
        .lock()
        .map(|v| String::from_utf8_lossy(&v).into_owned())
        .unwrap_or_default();
    for (i, (a, b)) in got.lines().zip(golden.lines()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(got.lines().count(), golden.lines().count());
}

#[test]
fn golden_soma() {
    replay(include_str!("../../tests/golden/S8/soma.txt"));
}

#[test]
fn golden_rebirth() {
    replay(include_str!("../../tests/golden/S8/rebirth.txt"));
}

#[test]
fn golden_bunker() {
    replay(include_str!("../../tests/golden/S8/bunker.txt"));
}
