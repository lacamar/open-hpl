use super::super::s9_map::ohpl_s9_map_free;
use super::*;
use std::cell::{Cell, RefCell};

#[derive(Default)]
struct Engine {
    log: RefCell<Vec<(i32, usize, f32)>>,
    clone: Cell<usize>,
}

fn fake_entity() -> usize {
    let pod = crate::scene::h10::ent_new(0);
    Box::into_raw(Box::new([0, pod as usize])) as usize
}

impl Ops for Engine {
    fn go(&self, code: u32, mut io: Io) -> (i32, Io) {
        assert_eq!(code, op::MAP);
        let mesh = io.p[1] as usize;
        self.log.borrow_mut().push((io.i[0], mesh, io.f[0]));
        if io.i[0] == map_op::MESH_CLONE {
            assert_eq!(io.text(), b"_Dissolve");
            io.p[1] = self.clone.get() as *mut c_void;
        }
        (0, io)
    }
}

fn step(map: usize, dt: f32) -> Vec<(i32, usize, f32)> {
    let e = Engine::default();
    update(&e, map, dt);
    e.log.take()
}

const COVERAGE: i32 = map_op::MESH_COVERAGE;
const DESTROY: i32 = map_op::MESH_DESTROY;

#[test]
fn fades_over_its_time_then_destroys_after_the_last_coverage() {
    let m = 0xD100;
    push(m, 7, 2.0);
    assert_eq!(step(m, 0.5), [(COVERAGE, 7, 0.75)]);
    assert_eq!(step(m, 1.0), [(COVERAGE, 7, 0.25)]);
    assert_eq!(step(m, 0.5), [(COVERAGE, 7, 0.0), (DESTROY, 7, 0.0)]);
    assert!(step(m, 0.5).is_empty());
    ohpl_s9_map_free(m);
}

#[test]
fn a_finished_middle_entry_leaves_its_neighbours_in_order() {
    let m = 0xD200;
    push(m, 1, 4.0);
    push(m, 2, 1.0);
    push(m, 3, 2.0);
    assert_eq!(
        step(m, 1.0),
        [
            (COVERAGE, 1, 0.75),
            (COVERAGE, 2, 0.0),
            (DESTROY, 2, 0.0),
            (COVERAGE, 3, 0.5),
        ]
    );
    assert_eq!(step(m, 0.5), [(COVERAGE, 1, 0.625), (COVERAGE, 3, 0.25)]);
    ohpl_s9_map_free(m);
}

#[test]
fn a_time_of_zero_or_less_fades_a_thousand_times_a_second() {
    let m = 0xD300;
    push(m, 1, 0.0);
    push(m, 2, -3.0);
    let half = 1.0 / 2048.0;
    let left = 1.0 - 1000.0 / 2048.0;
    assert_eq!(step(m, half), [(COVERAGE, 1, left), (COVERAGE, 2, left)]);
    let ops: Vec<_> = step(m, 1.0 / 60.0).iter().map(|c| (c.0, c.1)).collect();
    assert_eq!(
        ops,
        [(COVERAGE, 1), (DESTROY, 1), (COVERAGE, 2), (DESTROY, 2)]
    );
    ohpl_s9_map_free(m);
}

#[test]
fn each_map_fades_and_drops_its_own_list() {
    let (a, b) = (0xD400, 0xD500);
    push(a, 1, 2.0);
    push(b, 2, 4.0);
    assert_eq!(step(a, 1.0), [(COVERAGE, 1, 0.5)]);
    assert_eq!(step(b, 1.0), [(COVERAGE, 2, 0.75)]);
    ohpl_s9_map_free(a);
    assert!(step(a, 1.0).is_empty());
    assert_eq!(step(b, 1.0), [(COVERAGE, 2, 0.5)]);
    ohpl_s9_map_free(b);
}

#[test]
fn adding_lists_the_clone_and_ignores_a_null_mesh() {
    let m = 0xD600;
    let e = Engine::default();
    add(&e, m, 0, 1.0);
    assert!(e.log.take().is_empty());
    assert!(step(m, 0.5).is_empty());
    let (source, clone) = (fake_entity(), fake_entity());
    e.clone.set(clone);
    add(&e, m, source, 1.0);
    assert_eq!(e.log.take(), [(map_op::MESH_CLONE, source, 0.0)]);
    assert_eq!(step(m, 0.25), [(COVERAGE, clone, 0.75)]);
    ohpl_s9_map_free(m);
}
