use super::super::roster::{self, Roster};
use super::super::s9_map::ohpl_s9_request_map_change;
use super::*;
use crate::somaent::names::{Names, ohpl_se_names_set};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

fn at(x: f32, y: f32, z: f32) -> Matrixf {
    let mut m = Matrixf { m: [[0.0; 4]; 4] };
    for (i, row) in m.m.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    (m.m[0][3], m.m[1][3], m.m[2][3]) = (x, y, z);
    m
}

fn v(x: f32, y: f32, z: f32) -> Vector3f {
    Vector3f { x, y, z }
}

const AREA: usize = 10;
const PROP: usize = 20;
const PROP_BODY: usize = 21;
const FAR_PROP: usize = 30;
const FAR_BODY: usize = 31;

struct Level {
    roster: *mut Roster,
    cores: Vec<*mut Core>,
    names: Vec<*mut Names>,
}

impl Level {
    fn new(entities: &[(usize, &str, i32, Vector3f)]) -> Self {
        let mut level = Self {
            roster: roster::ohpl_so_roster_new(),
            cores: Vec::new(),
            names: Vec::new(),
        };
        for &(ent, name, kind, size) in entities {
            let core = Box::into_raw(Box::new(Core {
                meType: kind,
                mvSize: size,
                ..Core::default()
            }));
            let names = Box::into_raw(Box::new(Names::default()));
            unsafe {
                ohpl_se_names_set(names, 0, name.as_ptr(), name.len());
                roster::ohpl_so_roster_add(level.roster, ent, core, names);
            }
            level.cores.push(core);
            level.names.push(names);
        }
        level
    }
}

impl Drop for Level {
    fn drop(&mut self) {
        unsafe {
            roster::ohpl_so_roster_free(self.roster);
            self.cores.drain(..).for_each(|c| drop(Box::from_raw(c)));
            self.names.drain(..).for_each(|n| drop(Box::from_raw(n)));
        }
    }
}

#[derive(Default)]
struct Host {
    flags: Cell<i32>,
    levels: Vec<Level>,
    level: Cell<usize>,
    matrices: RefCell<HashMap<usize, Matrixf>>,
    bodies: HashMap<usize, Vec<usize>>,
    owned: HashMap<usize, Vec<usize>>,
    objects: Vec<WorldObject>,
    calls: RefCell<Vec<(i32, usize)>>,
    written: RefCell<Vec<(usize, Matrixf)>>,
    arrived: RefCell<Vec<([f32; 4], i32)>>,
    scratch: RefCell<(Vec<usize>, Matrixf)>,
    menu: usize,
}

impl Host {
    fn subs(&self) -> Vec<i32> {
        self.calls.borrow().iter().map(|c| c.0).collect()
    }

    fn objects_of(&self, sub: i32) -> Vec<usize> {
        let calls = self.calls.borrow();
        calls.iter().filter(|c| c.0 == sub).map(|c| c.1).collect()
    }
}

impl Ops for Host {
    fn go(&self, op: u32, mut io: Io) -> (i32, Io) {
        if op != OP {
            return (0, io);
        }
        let (code, object) = (io.i[0], io.p[1] as usize);
        self.calls.borrow_mut().push((code, object));
        let mut scratch = self.scratch.borrow_mut();
        let list = |io: &mut Io, items: &[usize], out: &mut Vec<usize>| {
            *out = items.to_vec();
            io.s = out.as_ptr().cast();
            io.n = out.len();
        };
        let ret = match code {
            sub::STATE => {
                io.p[0] = self
                    .levels
                    .get(self.level.get())
                    .map_or(0, |l| l.roster as usize) as *mut c_void;
                self.flags.get()
            }
            sub::NEW_GAME => {
                io.p[0] = self.menu as *mut c_void;
                0
            }
            sub::PLAYER => {
                io.f = [1.0, 0.0, 0.0, 0.0];
                io.i = [0, 2, 0, 0];
                1
            }
            sub::ENT_MATRIX | sub::BODY_MATRIX => {
                scratch.1 = self.matrices.borrow()[&object];
                io.s = std::ptr::from_ref(&scratch.1).cast();
                0
            }
            sub::BODIES => {
                let items = self.bodies.get(&object).cloned().unwrap_or_default();
                list(&mut io, &items, &mut scratch.0);
                0
            }
            sub::OWNED => {
                let items = self.owned.get(&object).cloned().unwrap_or_default();
                list(&mut io, &items, &mut scratch.0);
                0
            }
            sub::WORLD_OBJECTS => {
                io.s = self.objects.as_ptr().cast();
                io.n = self.objects.len();
                0
            }
            sub::BODY_SET => {
                assert_eq!(io.n, size_of::<Matrixf>());
                let m = unsafe { *io.s.cast::<Matrixf>() };
                self.written.borrow_mut().push((object, m));
                0
            }
            sub::LOAD => {
                self.level.set(1);
                self.matrices.borrow_mut().insert(AREA, at(100.0, 0.0, 0.0));
                io.n = 0;
                1
            }
            sub::ARRIVE => {
                self.arrived.borrow_mut().push((io.f, io.i[1]));
                0
            }
            _ => 0,
        };
        (ret, io)
    }
}

fn transfer_level() -> Level {
    Level::new(&[
        (AREA, "Lift", 1, v(4.0, 4.0, 4.0)),
        (PROP, "Crate", TYPE_PROP, v(1.0, 1.0, 1.0)),
        (FAR_PROP, "Barrel", TYPE_PROP, v(1.0, 1.0, 1.0)),
    ])
}

#[test]
fn map_change_carries_player_and_props_inside_the_transfer_area() {
    let host = Host {
        levels: vec![transfer_level(), transfer_level()],
        matrices: RefCell::new(HashMap::from([
            (AREA, at(0.0, 0.0, 0.0)),
            (PROP_BODY, at(0.0, 1.0, 0.0)),
            (FAR_BODY, at(9.0, 0.0, 0.0)),
        ])),
        bodies: HashMap::from([(PROP, vec![PROP_BODY]), (FAR_PROP, vec![FAR_BODY])]),
        ..Host::default()
    };
    host.flags.set(state::HAS_MAP);
    let change_to_next = Change {
        map: b"next.hpm".to_vec(),
        start: Vec::new(),
        transfer: b"Lift".to_vec(),
        new_game: false,
    };
    unsafe { ohpl_s9_request_map_change(b"next".as_ptr(), 4, b"".as_ptr(), 0, false) };
    let preload = b"next.hpm";
    unsafe { super::super::s9_map::ohpl_s9_set_preload_map(preload.as_ptr(), preload.len()) };
    change(&host, &change_to_next);

    let arrived = host.arrived.borrow();
    assert_eq!(arrived.len(), 1);
    assert_eq!((arrived[0].0[0], arrived[0].1), (101.0, 2));
    let written = host.written.borrow();
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].0, PROP_BODY);
    assert_eq!((written[0].1.m[0][3], written[0].1.m[1][3]), (100.0, 1.0));
}

#[test]
fn deload_hides_only_unowned_objects_outside_the_area() {
    let object = |id: usize, x: f32| WorldObject {
        object: id,
        min: v(x, 0.0, 0.0),
        max: v(x + 0.5, 0.5, 0.5),
    };
    let host = Host {
        levels: vec![Level::new(&[(AREA, "Keep", 1, v(2.0, 2.0, 2.0))])],
        matrices: RefCell::new(HashMap::from([(AREA, at(0.0, 0.0, 0.0))])),
        owned: HashMap::from([(AREA, vec![7])]),
        objects: vec![object(5, 0.0), object(6, 5.0), object(7, 5.0)],
        ..Host::default()
    };
    deload(&host, b"Keep");
    assert_eq!(host.objects_of(sub::HIDE), vec![1]);
}

#[test]
fn post_update_runs_once_per_update_and_skips_held_scripts() {
    let host = Host::default();
    host.flags
        .set(state::HAS_MAP | state::MAP_ACTIVE | state::HAS_GAME);
    let posts = || host.subs().iter().filter(|&&s| s == sub::POST).count();
    post_frame(&host, 0.1);
    assert_eq!(posts(), 0);
    frame(&host, 0.1);
    assert_eq!(
        host.subs()
            .iter()
            .filter(|&&s| s == sub::MAP_UPDATE)
            .count(),
        1
    );
    post_frame(&host, 0.1);
    post_frame(&host, 0.1);
    assert_eq!(posts(), 1);
    host.flags.set(state::HELD);
    let before = host.subs().len();
    frame(&host, 0.1);
    assert_eq!(host.subs().len(), before + 1);
}

#[test]
fn only_a_new_game_clears_the_menu_save_files_flag() {
    let flag_after = |new_game| {
        let mut menu = [crate::somaent::fake::SAVE_MENU_TYPE, 1];
        let host = Host {
            menu: menu.as_mut_ptr() as usize,
            ..Host::default()
        };
        let next = Change {
            map: b"first.hpm".to_vec(),
            start: Vec::new(),
            transfer: Vec::new(),
            new_game,
        };
        change(&host, &next);
        unsafe { std::ptr::read_volatile(&menu[1]) }
    };
    assert_eq!(flag_after(false), 1);
    assert_eq!(flag_after(true), 0);
}
