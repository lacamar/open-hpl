use super::a4_state::{H, Io as HostIo};
use super::ctx::Ctx;
use super::host::{Io, OP_BODY_POS, OP_BODY_SIZE, a_of, v_of};
use super::mover::MoverState;
use super::pathfinder::PfWin;
use crate::ai::{CNode, Graph};
use crate::math::{Vector3f, v3};
use crate::obj::{Arena, Handle};
use std::sync::{Mutex, MutexGuard};

pub const OP_PF_MOVE_TO: u32 = 43;
pub const OP_PF_STOP: u32 = 44;
pub const OP_PF_PATH_LEN: u32 = 45;
pub const OP_PF_PATH_BACK: u32 = 46;
pub const OP_PF_PATH_POP: u32 = 47;
pub const OP_PF_PATH_CLEAR: u32 = 48;
pub const OP_NC_PRESENT: u32 = 49;
pub const OP_NC_COUNT: u32 = 50;
pub const OP_NC_ITER_BEGIN: u32 = 51;
pub const OP_NC_ITER_NODE: u32 = 52;
pub const OP_NC_FREE_PATH: u32 = 53;
pub const OP_NC_COMMIT_LAST: u32 = 54;

pub const OP_NODE_USED_AS_GOAL: u32 = 115;
pub const OP_DRAW: u32 = 164;

const SPHERE: i32 = 0;
const LINE: i32 = 1;
const GREY: [f32; 4] = [0.4, 0.4, 0.4, 1.0];
const MAGENTA: [f32; 4] = [1.0, 0.0, 1.0, 1.0];

pub struct Nav {
    pub mover: MoverState,
    pub moving: bool,
    pub goal: [f32; 3],
    pub win: PfWin,
    pub(super) path: Vec<usize>,
    pub(super) cands: Vec<usize>,
    pub(super) skip_mode: i32,
    pub(super) last_search: usize,
    pub(super) nc: usize,
    pub(super) graph: usize,
}

impl Nav {
    pub(super) fn new() -> Self {
        Self {
            mover: MoverState::default(),
            moving: false,
            goal: [0.0; 3],
            win: PfWin::default(),
            path: Vec::new(),
            cands: Vec::new(),
            skip_mode: 2,
            last_search: 0,
            nc: 0,
            graph: 0,
        }
    }
}

static NAVS: Mutex<Option<Arena<Box<Nav>>>> = Mutex::new(None);

fn navs() -> MutexGuard<'static, Option<Arena<Box<Nav>>>> {
    NAVS.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub fn create() -> u64 {
    let nav = Box::new(Nav::new());
    navs()
        .get_or_insert_with(Arena::default)
        .insert(nav)
        .map_or(0, Handle::to_bits)
}

pub fn stop(bits: u64) {
    if let Some(n) = unsafe { ptr(bits).as_mut() } {
        n.moving = false;
        n.path.clear();
        n.win.len = 0;
    }
}

pub fn destroy(bits: u64) {
    if let Some(h) = Handle::from_bits(bits) {
        navs().as_mut().and_then(|a| a.remove(h));
    }
}

/// Stable address of the nav (the box never moves); null for a stale handle. Callers alias it only
/// through short accesses, as the enemy Ctx pointers do.
pub fn ptr(bits: u64) -> *mut Nav {
    let Some(h) = Handle::from_bits(bits) else {
        return std::ptr::null_mut();
    };
    navs()
        .as_mut()
        .and_then(|a| a.get_mut(h))
        .map_or(std::ptr::null_mut(), |b| &raw mut **b)
}

/// # Safety
/// `nav` is a live pointer from `ptr`.
pub unsafe fn fill_ctx(nav: *mut Nav, c: &mut Ctx) {
    // SAFETY: caller contract; only field addresses are taken.
    unsafe {
        c.mover = &raw mut (*nav).mover;
        c.pf_moving = &raw mut (*nav).moving;
        c.pf_goal = (&raw mut (*nav).goal).cast::<f32>();
        c.pf_win = &raw mut (*nav).win;
    }
}

pub(super) fn put_ptr(io: &mut Io, slot: usize, p: usize) {
    if let Some([lo, hi]) = io.i.get_mut(slot..slot + 2) {
        *lo = p as u32 as i32;
        *hi = (p >> 32) as u32 as i32;
    }
}

pub(super) fn get_ptr(io: &Io, slot: usize) -> usize {
    match io.i.get(slot..slot + 2) {
        Some([lo, hi]) => (*lo as u32 as usize) | ((*hi as u32 as usize) << 32),
        _ => 0,
    }
}

type Inner<'a> = &'a mut dyn FnMut(u32, &mut Io) -> i32;

fn engine(inner: Inner, op: u32, build: impl FnOnce(&mut Io)) -> (i32, Io) {
    let mut io = Io::default();
    build(&mut io);
    let r = inner(op, &mut io);
    (r, io)
}

pub(super) fn node_pos(node: usize) -> Vector3f {
    unsafe { (node as *const CNode).as_ref() }.map_or(v3(0.0, 0.0, 0.0), |n| n.pos)
}

fn graph<'a>(nav: *const Nav) -> Option<&'a Graph> {
    unsafe { ((*nav).graph as *const Graph).as_ref() }
}

fn node_addresses(graph: &Graph, nodes: Vec<u32>) -> Vec<usize> {
    let address = |n| graph.node_ptr(n) as usize;
    nodes.into_iter().map(address).collect()
}

pub unsafe fn intercept(nav: *mut Nav, inner: Inner, op: u32, io: &mut Io) -> Option<i32> {
    // SAFETY: caller contract for every field access below.
    unsafe {
        Some(match op {
            OP_PF_MOVE_TO => move_to(nav, inner, v_of(io.v[0])),
            OP_PF_STOP => {
                (*nav).moving = false;
                (*nav).path.clear();
                (*nav).win.len = 0;
                0
            }
            OP_PF_PATH_LEN => i32::try_from((*nav).path.len()).unwrap_or(i32::MAX),
            OP_PF_PATH_BACK => {
                if let Some(&n) = (*nav).path.last() {
                    io.v[0] = a_of(node_pos(n));
                }
                0
            }
            OP_PF_PATH_POP => {
                (*nav).path.pop();
                0
            }
            OP_PF_PATH_CLEAR => {
                (*nav).path.clear();
                0
            }
            OP_NC_PRESENT => i32::from((*nav).nc != 0),
            OP_NC_COUNT => graph(nav).map_or(0, Graph::node_count) as i32,
            OP_NC_ITER_BEGIN => {
                (*nav).skip_mode = io.i[0];
                (*nav).cands = graph(nav).map_or_else(Vec::new, |g| {
                    node_addresses(g, g.query(v_of(io.v[0]), io.f[0]))
                });
                let cands: &Vec<usize> = &(*nav).cands;
                cands.len() as i32
            }
            OP_NC_ITER_NODE => {
                let node = cand(nav, io.i[0]);
                let skip = if (*nav).skip_mode == 1 {
                    (*nav).last_search
                } else {
                    0
                };
                if node == skip {
                    return Some(0);
                }
                if io.i[1] != 0 {
                    let (used, _) = engine(inner, OP_NODE_USED_AS_GOAL, |i| put_ptr(i, 0, node));
                    if used != 0 {
                        return Some(0);
                    }
                }
                io.v[0] = a_of(node_pos(node));
                1
            }
            OP_NC_FREE_PATH => {
                let (from, to) = (v_of(io.v[0]), v_of(io.v[1]));
                let [rays, flags, ..] = io.i;
                graph(nav)
                    .is_some_and(|g| g.free_path(from, to, rays, flags as u32))
                    .into()
            }
            OP_NC_COMMIT_LAST => {
                (*nav).last_search = cand(nav, io.i[0]);
                0
            }
            _ => return None,
        })
    }
}

unsafe fn move_to(nav: *mut Nav, inner: Inner, pos: Vector3f) -> i32 {
    // SAFETY: caller contract.
    unsafe {
        (*nav).win.len = 0;
        (*nav).path.clear();
        (*nav).moving = true;
        (*nav).goal = a_of(pos);
        let Some(graph) = graph(nav) else {
            return 0;
        };
        let (_, io) = engine(inner, OP_BODY_POS, |_| {});
        let mut start = v_of(io.v[0]);
        if !graph.params.at_center {
            let (_, sz) = engine(inner, OP_BODY_SIZE, |_| {});
            start = v3(start.x, start.y - v_of(sz.v[0]).y / 2.0, start.z);
        }
        start.y += 0.01;
        let found = graph.astar(start, pos, -1, None, std::ptr::null_mut());
        let reached = found.is_some();
        (*nav).path = node_addresses(graph, found.unwrap_or_default());
        reached.into()
    }
}

fn draw(h: &H, shape: i32, color: [f32; 4], a: Vector3f, b: Vector3f, radius: f32) {
    let mut io = HostIo::new();
    io.i[0] = shape;
    let ([ax, ay, az], [bx, by, bz], [r, g, b, alpha]) = (a_of(a), a_of(b), color);
    io.f = [ax, ay, az, bx, by, bz, radius, r, g, b, alpha, 0.0];
    h.call(OP_DRAW, &mut io);
}

pub unsafe fn render_debug(nav: *const Nav, h: &H, body_pos: Vector3f) {
    let Some(graph) = graph(nav) else {
        return;
    };
    let sphere = |color, p, radius| draw(h, SPHERE, color, p, p, radius);
    let line = |color, a, b| draw(h, LINE, color, a, b, 0.0);
    for node in graph.nodes() {
        let node = unsafe { &*node };
        sphere(GREY, node.pos, 0.3);
        node.linked()
            .for_each(|to| line(GREY, node.pos, node_pos(to)));
    }
    let (moving, goal, path) = unsafe { ((*nav).moving, (*nav).goal, (*nav).path.clone()) };
    if !moving {
        return;
    }
    let lift = if graph.params.at_center {
        0.0
    } else {
        graph.size.y / 2.0
    };
    let up = |p: Vector3f| v3(p.x, p.y + lift, p.z);
    let goal = up(v_of(goal));
    sphere(MAGENTA, goal, 0.2);
    let mut last = goal;
    for node in path {
        let p = up(node_pos(node));
        sphere(MAGENTA, p, 0.2);
        line(MAGENTA, last, p);
        last = p;
    }
    sphere(MAGENTA, body_pos, 0.2);
    line(MAGENTA, last, body_pos);
}

/// # Safety
/// `nav` is a live pointer from `ptr`.
pub unsafe fn cand(nav: *mut Nav, i: i32) -> usize {
    // SAFETY: caller contract; the reference ends with the call.
    let cands: &Vec<usize> = unsafe { &(*nav).cands };
    usize::try_from(i)
        .ok()
        .and_then(|i| cands.get(i).copied())
        .unwrap_or(0)
}
