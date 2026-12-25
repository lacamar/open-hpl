use super::a4_state::{H, Io as HostIo, Table};
use super::host::{Io, OP_BODY_POS, OP_BODY_SIZE};
use super::nav::*;
use crate::ai::Graph;
use crate::math::{Vector3f, v3};
use std::ffi::c_void;

const NODES: [f32; 4] = [1.0, 3.0, 5.0, 7.0];
const REACH: f32 = 2.5;

type Rays = Vec<(u32, Vector3f)>;

unsafe extern "C" fn blocks_long_rays(
    rays: *mut c_void,
    flags: u32,
    from: *const Vector3f,
    to: *const Vector3f,
) -> bool {
    let (rays, from, to) = unsafe { (&mut *rays.cast::<Rays>(), *from, *to) };
    rays.push((flags, from));
    (to.x - from.x).abs() > REACH
}

struct World {
    rays: Box<Rays>,
    graph: Box<Graph>,
    nav: Box<Nav>,
    used: Vec<usize>,
}

impl World {
    fn new(at_center: bool) -> Self {
        let mut rays = Box::new(Rays::new());
        let ctx = (&raw mut *rays).cast();
        let mut graph = Box::new(Graph::new(blocks_long_rays, ctx, v3(0.5, 1.8, 0.5)));
        graph.params.at_center = at_center;
        for (id, x) in (1..).zip(NODES) {
            graph.add_named(v3(x, 2.0, 3.0), b"node", id);
        }
        graph.compile();
        rays.clear();
        let mut nav = Box::new(Nav::new());
        nav.nc = 0xAA;
        nav.graph = &raw const *graph as usize;
        Self {
            rays,
            graph,
            nav,
            used: Vec::new(),
        }
    }

    fn node(&self, i: u32) -> usize {
        self.graph.node_ptr(i) as usize
    }

    fn run(&mut self, op: u32, io: &mut Io) -> i32 {
        let used = &self.used;
        let mut engine = |op: u32, io: &mut Io| {
            match op {
                OP_BODY_POS => io.v[0] = [1.0, 2.0, 3.0],
                OP_BODY_SIZE => io.v[0] = [0.5, 1.8, 0.5],
                OP_NODE_USED_AS_GOAL => return used.contains(&get_ptr(io, 0)).into(),
                _ => panic!("unexpected op {op}"),
            }
            0
        };
        unsafe { intercept(&raw mut *self.nav, &mut engine, op, io) }.unwrap_or(-99)
    }

    fn move_to(&mut self, goal: [f32; 3]) -> i32 {
        let mut io = Io::default();
        io.v[0] = goal;
        self.run(OP_PF_MOVE_TO, &mut io)
    }
}

#[test]
fn move_to_fills_path_and_pops_from_the_back() {
    let mut w = World::new(true);
    w.nav.win.len = 7;
    assert_eq!(w.move_to([7.0, 2.0, 3.0]), 1);
    assert!(w.nav.moving && w.nav.win.len == 0);
    assert_eq!(w.nav.goal, [7.0, 2.0, 3.0]);
    assert_eq!(w.rays[0].1, v3(1.0, 2.01, 3.0));
    let nodes = w.nav.path.clone();
    let steps = nodes.len() as i32;
    assert!(steps >= 2, "{steps}");
    assert_eq!(w.run(OP_PF_PATH_LEN, &mut Io::default()), steps);
    let mut back = Io::default();
    w.run(OP_PF_PATH_BACK, &mut back);
    let nearest = node_pos(nodes[nodes.len() - 1]);
    assert_eq!(back.v[0], [nearest.x, 2.0, 3.0]);
    assert!(nearest.x < node_pos(nodes[0]).x);
    w.run(OP_PF_PATH_POP, &mut Io::default());
    assert_eq!(w.nav.path, nodes[..nodes.len() - 1]);
    w.run(OP_PF_PATH_CLEAR, &mut Io::default());
    assert!(w.nav.path.is_empty() && w.nav.moving);
    w.nav.win.len = 3;
    w.run(OP_PF_STOP, &mut Io::default());
    assert!(!w.nav.moving && w.nav.win.len == 0);
}

#[test]
fn node_container_below_feet_lowers_the_start() {
    let mut w = World::new(false);
    assert_eq!(w.move_to([2.0, 1.1, 3.0]), 1);
    assert!(w.nav.path.is_empty());
    let ray_start = w.rays[0].1;
    assert_eq!(ray_start, v3(1.0, (2.0 - 0.9 + 0.01) + 0.9, 3.0));
}

#[test]
fn unreachable_goal_or_missing_graph_keeps_the_goal_without_a_path() {
    let mut w = World::new(true);
    w.nav.path = vec![0x10];
    assert_eq!(w.move_to([90.0, 2.0, 3.0]), 0);
    assert!(w.nav.moving && w.nav.path.is_empty());
    assert_eq!(w.nav.goal, [90.0, 2.0, 3.0]);
    assert_eq!(w.run(OP_NC_PRESENT, &mut Io::default()), 1);
    assert_eq!(w.run(OP_NC_COUNT, &mut Io::default()), 4);
    (w.nav.nc, w.nav.graph) = (0, 0);
    assert_eq!(w.move_to([2.0, 2.0, 3.0]), 0);
    assert!(w.nav.path.is_empty());
    assert_eq!(w.run(OP_NC_PRESENT, &mut Io::default()), 0);
    assert_eq!(w.run(OP_NC_COUNT, &mut Io::default()), 0);
}

#[test]
fn free_path_hands_the_ray_count_and_flags_to_the_graph() {
    let mut w = World::new(true);
    let mut path = |to: f32| {
        let mut io = Io::default();
        (io.i[0], io.i[1]) = (2, 6);
        io.v = [[1.0, 2.0, 3.0], [to, 2.0, 3.0], [0.0; 3]];
        w.rays.clear();
        (w.run(OP_NC_FREE_PATH, &mut io), w.rays.clone())
    };
    let (free, rays) = path(3.0);
    assert_eq!((free, rays.len()), (1, 2));
    assert!(rays.iter().all(|r| r.0 == 6));
    assert_eq!(path(7.0).0, 0);
}

#[test]
fn node_iteration_skips_the_last_search_and_goal_nodes() {
    let mut w = World::new(true);
    let mut io = Io::default();
    (io.i[0], io.v[0], io.f[0]) = (1, [4.0, 2.0, 3.0], 10.0);
    assert_eq!(w.run(OP_NC_ITER_BEGIN, &mut io), 4);
    let index = |w: &World, node: usize| {
        let at = w.nav.cands.iter().position(|&c| c == node);
        at.expect("all nodes are candidates") as i32
    };
    let (second, third) = (w.node(1), w.node(2));
    let (a, b) = (index(&w, second), index(&w, third));
    w.used = vec![third];
    let node = |i: i32, skip_used: i32| Io {
        i: [i, skip_used, 0, 0, 0, 0, 0, 0],
        ..Io::default()
    };
    let mut found = node(a, 1);
    assert_eq!(w.run(OP_NC_ITER_NODE, &mut found), 1);
    assert_eq!(found.v[0], [3.0, 2.0, 3.0]);
    assert_eq!(w.run(OP_NC_ITER_NODE, &mut node(b, 1)), 0);
    assert_eq!(w.run(OP_NC_ITER_NODE, &mut node(b, 0)), 1);
    w.run(OP_NC_COMMIT_LAST, &mut node(a, 0));
    assert_eq!(w.run(OP_NC_ITER_NODE, &mut node(a, 0)), 0);
    io.i[0] = 0;
    w.run(OP_NC_ITER_BEGIN, &mut io);
    assert_eq!(w.run(OP_NC_ITER_NODE, &mut node(a, 0)), 1);
}

type Drawing = Vec<(i32, [f32; 12])>;

unsafe extern "C" fn record_drawing(ctx: *mut c_void, op: u32, io: *mut HostIo) -> i32 {
    let (drawing, io) = unsafe { (&mut *ctx.cast::<Drawing>(), &*io) };
    assert_eq!(op, OP_DRAW);
    drawing.push((io.i[0], io.f));
    0
}

#[test]
fn debug_drawing_shows_the_graph_then_the_lifted_path() {
    let mut w = World::new(false);
    let draw = |w: &World| {
        let mut drawing = Drawing::new();
        let table = Table::to_host((&raw mut drawing).cast(), record_drawing);
        unsafe { render_debug(&raw const *w.nav, &H(&table), v3(1.0, 2.0, 3.0)) };
        drawing
    };
    let count = |d: &Drawing, shape: i32| d.iter().filter(|s| s.0 == shape).count();
    let still = draw(&w);
    let edges: usize = (0..4).map(|n| w.graph.edges(n).len()).sum();
    assert!(edges > 0);
    assert_eq!((count(&still, 0), count(&still, 1)), (4, edges));
    let first = [1.0, 2.0, 3.0, 1.0, 2.0, 3.0, 0.3, 0.4, 0.4, 0.4, 1.0, 0.0];
    assert_eq!(still[0], (0, first));

    (w.nav.moving, w.nav.goal, w.nav.path) = (true, [7.0, 2.0, 3.0], vec![w.node(1)]);
    let moving = draw(&w);
    assert_eq!(moving[..still.len()], still[..]);
    let path: Vec<_> = moving[still.len()..]
        .iter()
        .map(|(shape, f)| (*shape, [f[0], f[1], f[3], f[4]], f[8]))
        .collect();
    let (lifted, green) = (2.0 + 1.8 / 2.0, 0.0);
    assert_eq!(
        path,
        [
            (0, [7.0, lifted, 7.0, lifted], green),
            (0, [3.0, lifted, 3.0, lifted], green),
            (1, [7.0, lifted, 3.0, lifted], green),
            (0, [1.0, 2.0, 1.0, 2.0], green),
            (1, [3.0, lifted, 1.0, 2.0], green),
        ]
    );
}

#[test]
fn handles_resolve_until_destroyed() {
    let bits = create();
    let p = ptr(bits);
    assert!(!p.is_null());
    let other = create();
    destroy(bits);
    assert!(ptr(bits).is_null() && !ptr(other).is_null());
    destroy(bits);
    assert!(!ptr(other).is_null());
    destroy(other);
    assert!(ptr(0).is_null());
}

fn field<'a>(line: &'a str, key: &str) -> &'a str {
    line.split_once(key)
        .map_or("", |(_, r)| r.split(' ').next().unwrap_or(""))
}

fn golden_replay(dump: &str) -> (usize, usize) {
    let mut last: std::collections::HashMap<&str, (Vec<&str>, i32)> =
        std::collections::HashMap::new();
    let (mut pops, mut fresh) = (0, 0);
    for line in dump.lines().take_while(|l| *l != "END") {
        let name = line.split(' ').next().unwrap_or("");
        let ids: Vec<&str> = field(line, "ids=")
            .split(',')
            .filter(|s| !s.is_empty())
            .collect();
        let win: i32 = field(line, "win=").parse().unwrap_or(-1);
        if let Some((pids, pwin)) = last.get(name) {
            if ids == *pids {
                assert!(win == pwin + 1 || win == 0, "{line}");
            } else if !pids.is_empty() && ids[..] == pids[..pids.len() - 1] {
                pops += 1;
                assert_eq!(win, 0, "{line}");
            } else {
                fresh += 1;
            }
        }
        last.insert(name, (ids, win));
    }
    (pops, fresh)
}

#[test]
fn golden_dumps_pop_from_the_back_and_restart_the_window() {
    assert_eq!(
        golden_replay(include_str!("../../tests/golden/A4b/a4b-prison.txt")),
        (12, 12)
    );
    assert_eq!(
        golden_replay(include_str!("../../tests/golden/A4b/a4b-archives.txt")),
        (3, 1)
    );
}
