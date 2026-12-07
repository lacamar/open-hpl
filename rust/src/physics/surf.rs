//! `cSurfaceData` storage and glue (`OHPL_IMPL=rust`): the scalar state is a repr(C) struct embedded in
//! the C++ object (members are references into it), impact/hit lists and defaults live here.

use super::host::Str;
use super::surface::SurfaceParams;
use super::wreg::{Wa, WorldOp};
use std::sync::{LazyLock, Mutex, MutexGuard};

use crate::obj::{Arena, Handle};

pub const SO_PRELOAD_SOUND: i32 = 206;
pub const SO_PRELOAD_PS: i32 = 207;
pub const SO_MAT_GET: i32 = 210;
pub const SO_MAT_CREATE: i32 = 211;
pub const SO_MAT_SETF: i32 = 212;
pub const SO_MAT_SETMODE: i32 = 213;
pub const SO_MAT_SET_SURFACE: i32 = 214;

/// Scalar surface properties; layout mirrored by `OhplSurfaceState` in `SurfaceData.h`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SurfaceState {
    pub rs: u64,
    pub friction_mode: i32,
    pub elasticity_mode: i32,
    pub elasticity: f32,
    pub static_friction: f32,
    pub kinetic_friction: f32,
    pub priority: i32,
    pub min_scrape_speed: f32,
    pub min_scrape_freq: f32,
    pub min_scrape_freq_speed: f32,
    pub max_scrape_freq: f32,
    pub max_scrape_freq_speed: f32,
    pub middle_scrape_speed: f32,
    pub min_scrape_contacts: i32,
    pub min_roll_speed: f32,
    pub min_roll_freq: f32,
    pub min_roll_volume: f32,
    pub min_roll_freq_speed: f32,
    pub max_roll_freq: f32,
    pub max_roll_volume: f32,
    pub max_roll_freq_speed: f32,
    pub middle_roll_speed: f32,
    pub min_roll_contacts: i32,
    pub roll_axis_flags: u32,
}

const _: () = assert!(std::mem::size_of::<SurfaceState>() == 104);

impl SurfaceState {
    fn f32_mut(&mut self, id: i32) -> Option<&mut f32> {
        Some(match id {
            0 => &mut self.elasticity,
            1 => &mut self.static_friction,
            2 => &mut self.kinetic_friction,
            3 => &mut self.min_scrape_speed,
            4 => &mut self.min_scrape_freq,
            5 => &mut self.min_scrape_freq_speed,
            6 => &mut self.max_scrape_freq,
            7 => &mut self.max_scrape_freq_speed,
            8 => &mut self.middle_scrape_speed,
            9 => &mut self.min_roll_speed,
            10 => &mut self.min_roll_freq,
            11 => &mut self.min_roll_volume,
            12 => &mut self.min_roll_freq_speed,
            13 => &mut self.max_roll_freq,
            14 => &mut self.max_roll_volume,
            15 => &mut self.max_roll_freq_speed,
            16 => &mut self.middle_roll_speed,
            _ => return None,
        })
    }

    pub fn set_f32(&mut self, id: i32, v: f32) {
        if let Some(f) = self.f32_mut(id) {
            *f = v;
        }
    }

    pub fn get_f32(&mut self, id: i32) -> f32 {
        self.f32_mut(id).map_or(0.0, |f| *f)
    }

    pub fn set_i32(&mut self, id: i32, v: i32) {
        match id {
            0 => self.priority = v,
            1 => self.friction_mode = v,
            2 => self.elasticity_mode = v,
            3 => self.min_scrape_contacts = v,
            4 => self.roll_axis_flags = v as u32,
            5 => self.min_roll_contacts = v,
            _ => {}
        }
    }

    pub fn get_i32(&self, id: i32) -> i32 {
        match id {
            0 => self.priority,
            1 => self.friction_mode,
            2 => self.elasticity_mode,
            3 => self.min_scrape_contacts,
            4 => self.roll_axis_flags as i32,
            _ => self.min_roll_contacts,
        }
    }

    /// The constructor defaults (`cSurfaceData::cSurfaceData`); the rest starts at zero.
    pub fn with_defaults(rs: u64) -> Self {
        Self {
            rs,
            elasticity: 0.5,
            static_friction: 0.3,
            kinetic_friction: 0.3,
            min_scrape_speed: 0.6,
            min_scrape_freq: 0.7,
            min_scrape_freq_speed: 1.0,
            max_scrape_freq: 2.0,
            max_scrape_freq_speed: 3.0,
            middle_scrape_speed: 2.0,
            ..Self::default()
        }
    }
}

pub const STR_SCRAPE_SOUND: i32 = 2;
pub const STR_ROLL_SOUND: i32 = 3;
pub const STR_NAME: i32 = 4;

#[repr(C)]
#[derive(Debug, Default, PartialEq)]
pub struct Impact {
    pub min_speed: f32,
    pub ps_prio: i32,
    pub strs: [Vec<u8>; 2],
}

pub fn slot(strs: &mut [Vec<u8>], which: i32) -> Option<&mut Vec<u8>> {
    usize::try_from(which).ok().and_then(|i| strs.get_mut(i))
}

#[derive(Default)]
struct SurfBook {
    state: Box<SurfaceState>,
    op: Option<WorldOp>,
    me: usize,
    strs: [Vec<u8>; 5],
    impacts: Vec<(usize, f32)>,
    hits: Vec<(usize, f32)>,
}

static SURF: LazyLock<Mutex<Arena<SurfBook>>> = LazyLock::new(|| Mutex::new(Arena::default()));

fn surf() -> Option<MutexGuard<'static, Arena<SurfBook>>> {
    SURF.lock().ok()
}

fn with<R>(rs: u64, f: impl FnOnce(&mut SurfBook) -> R) -> Option<R> {
    let h = Handle::from_bits(rs)?;
    surf()?.get_mut(h).map(f)
}

fn op(rs: u64, code: i32, p: [usize; 6], f0: f32, i0: i32) -> Option<Wa> {
    let (op, me) = with(rs, |b| (b.op, b.me))?;
    let mut a = Wa {
        p,
        f: [f0, 0.0],
        i: [i0, 0],
        s: std::ptr::null(),
        n: 0,
        rf: 0.0,
        rv: [0.0; 3],
    };
    a.p[0] = if a.p[0] == 0 { me } else { a.p[0] };
    // SAFETY: the op was registered with the surface and outlives it; `a` is a live block.
    let r = unsafe { op?(code, &mut a) };
    a.p[5] = r;
    Some(a)
}

/// Starts a surface: allocates its list record and its state, which lives as long as the record.
pub fn new(op: WorldOp, me: usize) -> *mut SurfaceState {
    let rs = surf()
        .and_then(|mut s| {
            s.insert(SurfBook {
                op: Some(op),
                me,
                ..SurfBook::default()
            })
        })
        .map_or(0, Handle::to_bits);
    with(rs, |b| {
        *b.state = SurfaceState::with_defaults(rs);
        &raw mut *b.state
    })
    .unwrap_or(std::ptr::null_mut())
}

pub fn free(rs: u64) {
    let book = Handle::from_bits(rs).and_then(|h| surf()?.remove(h));
    for (p, _) in book.iter().flat_map(|b| b.impacts.iter().chain(&b.hits)) {
        drop(unsafe { Box::from_raw(*p as *mut Impact) });
    }
}

pub fn create_impact(rs: u64, min_speed: f32, hit: bool) -> usize {
    with(rs, |b| {
        let p = Box::into_raw(Box::new(Impact {
            min_speed,
            ..Impact::default()
        })) as usize;
        if hit { &mut b.hits } else { &mut b.impacts }.push((p, min_speed));
        p
    })
    .unwrap_or(0)
}

pub fn impact_at(rs: u64, hit: bool, i: i32) -> usize {
    with(rs, |b| {
        let l = if hit { &b.hits } else { &b.impacts };
        usize::try_from(i)
            .ok()
            .and_then(|i| l.get(i))
            .map_or(0, |e| e.0)
    })
    .unwrap_or(0)
}

pub fn impact_num(rs: u64, hit: bool) -> i32 {
    with(rs, |b| {
        i32::try_from(if hit { b.hits.len() } else { b.impacts.len() }).unwrap_or(0)
    })
    .unwrap_or(0)
}

/// First entry whose minimum speed is not above `speed` (lists are stored fastest first).
pub fn impact_from_speed(rs: u64, hit: bool, speed: f32) -> usize {
    with(rs, |b| {
        let l = if hit { &b.hits } else { &b.impacts };
        l.iter().find(|e| speed >= e.1).map_or(0, |e| e.0)
    })
    .unwrap_or(0)
}

pub fn str(rs: u64, which: i32) -> Str {
    with(rs, |b| slot(&mut b.strs, which).map(|v| Str::new(v)))
        .flatten()
        .unwrap_or(Str::new(&[]))
}

pub fn set_str(rs: u64, which: i32, s: &[u8]) {
    with(rs, |b| slot(&mut b.strs, which).map(|v| *v = s.to_vec()));
}

fn preload(rs: u64, ps: bool, s: &[u8]) {
    if !s.is_empty() {
        let code = if ps { SO_PRELOAD_PS } else { SO_PRELOAD_SOUND };
        op(rs, code, [0, s.as_ptr() as usize, s.len(), 0, 0, 0], 0.0, 0);
    }
}

pub fn preload_data(rs: u64) {
    let list = with(rs, |b| {
        let mut l = vec![(false, b.strs[3].clone()), (false, b.strs[2].clone())];
        for &(p, _) in b.impacts.iter().chain(&b.hits) {
            let imp = unsafe { &*(p as *const Impact) };
            l.push((false, imp.strs[0].clone()));
            l.push((true, imp.strs[1].clone()));
        }
        l
    });
    for (ps, s) in list.unwrap_or_default() {
        preload(rs, ps, &s);
    }
}

pub fn to_material(rs: u64, st: &SurfaceState, world: usize) -> usize {
    let name = with(rs, |b| b.strs[4].clone()).unwrap_or_default();
    let n = [name.as_ptr() as usize, name.len()];
    let mut mat = op(rs, SO_MAT_GET, [0, world, n[0], n[1], 0, 0], 0.0, 0).map_or(0, |a| a.p[5]);
    if mat == 0 {
        mat = op(rs, SO_MAT_CREATE, [0, world, n[0], n[1], 0, 0], 0.0, 0).map_or(0, |a| a.p[5]);
    }
    for (which, v) in [
        (0, st.elasticity),
        (1, st.kinetic_friction),
        (2, st.static_friction),
    ] {
        op(rs, SO_MAT_SETF, [0, mat, 0, 0, 0, 0], v, which);
    }
    for (which, v) in [(0, st.elasticity_mode), (1, st.friction_mode)] {
        op(
            rs,
            SO_MAT_SETMODE,
            [0, mat, 0, 0, 0, 0],
            0.0,
            which | (v << 8),
        );
    }
    op(rs, SO_MAT_SET_SURFACE, [0, mat, 0, 0, 0, 0], 0.0, 0);
    mat
}

pub fn params(st: &SurfaceState, me: usize, physics: usize) -> SurfaceParams {
    SurfaceParams {
        this: me,
        physics,
        min_scrape_speed: st.min_scrape_speed,
        min_scrape_freq: st.min_scrape_freq,
        min_scrape_freq_speed: st.min_scrape_freq_speed,
        max_scrape_freq: st.max_scrape_freq,
        max_scrape_freq_speed: st.max_scrape_freq_speed,
        middle_scrape_speed: st.middle_scrape_speed,
        min_scrape_contacts: st.min_scrape_contacts,
        min_roll_speed: st.min_roll_speed,
        min_roll_freq: st.min_roll_freq,
        min_roll_volume: st.min_roll_volume,
        min_roll_freq_speed: st.min_roll_freq_speed,
        max_roll_freq: st.max_roll_freq,
        max_roll_volume: st.max_roll_volume,
        max_roll_freq_speed: st.max_roll_freq_speed,
        middle_roll_speed: st.middle_roll_speed,
        roll_axis_flags: st.roll_axis_flags,
        scrape_sound: str(st.rs, STR_SCRAPE_SOUND),
        roll_sound: str(st.rs, STR_ROLL_SOUND),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::ffi_h15p::*;
    use std::cell::RefCell;

    thread_local! {
        static CALLS: RefCell<String> = const { RefCell::new(String::new()) };
    }

    unsafe extern "C" fn record(code: i32, a: *mut Wa) -> usize {
        let a = unsafe { &*a };
        let at = match code {
            SO_PRELOAD_SOUND | SO_PRELOAD_PS => 1,
            SO_MAT_GET | SO_MAT_CREATE => 2,
            _ => 4,
        };
        let s = view(a.p[at] as *const u8, a.p[at + 1]);
        let s = format!("{code}:{} ", String::from_utf8_lossy(&s));
        CALLS.with(|c| c.borrow_mut().push_str(&s));
        usize::from(code == SO_MAT_GET)
    }

    fn start() -> (u64, *mut SurfaceState) {
        calls();
        let st = new(record, 7);
        (unsafe { (*st).rs }, st)
    }

    fn view(p: *const u8, n: usize) -> Vec<u8> {
        unsafe { Str { p, n }.bytes() }.to_vec()
    }

    fn calls() -> String {
        CALLS.with(|c| c.take())
    }

    fn out(f: impl FnOnce(*mut usize) -> *const u8) -> Vec<u8> {
        let mut n = 0;
        view(f(&mut n), n)
    }

    fn get(st: *const SurfaceState, which: i32) -> Vec<u8> {
        out(|n| unsafe { ohpl_h15s_str(st, which, n) })
    }

    fn impact<'a>(p: usize) -> &'a mut Impact {
        unsafe { &mut *(p as *mut Impact) }
    }

    fn set_impact(p: usize, which: i32, s: &[u8]) {
        unsafe { ohpl_h15s_impact_set_str(impact(p), which, s.as_ptr(), s.len()) };
    }

    #[test]
    fn surface_strings_round_trip_and_name_reaches_to_material() {
        let (rs, st) = start();
        for which in 0..6 {
            assert!(get(st, which).is_empty());
            unsafe { ohpl_h15s_set_str(st, which, [b'a' + which as u8].as_ptr(), 1) };
        }
        for which in 0..5 {
            assert_eq!(get(st, which), [b'a' + which as u8]);
        }
        assert!(get(st, 5).is_empty());
        assert_eq!(to_material(rs, unsafe { &*st }, 9), 1);
        assert!(calls().starts_with("210:e 212: 212: 212: 213: 213: 214: "));
        free(rs);
        assert_eq!(unsafe { str(rs, STR_NAME).bytes() }, b"");
    }

    #[test]
    fn impacts_are_found_by_speed_and_preloaded_in_order() {
        let (rs, st) = start();
        unsafe { ohpl_h15s_set_str(st, STR_SCRAPE_SOUND, b"scrape".as_ptr(), 6) };
        set_str(rs, STR_ROLL_SOUND, b"roll");
        let hit = create_impact(rs, 1.0, true);
        let fast = create_impact(rs, 4.0, false);
        let slow = create_impact(rs, 0.5, false);
        set_impact(fast, 0, b"is");
        set_impact(fast, 1, b"ip");
        set_impact(hit, 0, b"hs");
        let ps = out(|n| unsafe { ohpl_h15s_impact_str(impact(fast), 1, n) });
        assert_eq!(ps, b"ip");
        assert_eq!((impact_num(rs, false), impact_num(rs, true)), (2, 1));
        assert_eq!(impact_at(rs, false, 1), slow);
        assert_eq!(impact_at(rs, false, 2), 0);
        assert_eq!(impact_from_speed(rs, false, 5.0), fast);
        assert_eq!(impact_from_speed(rs, false, 1.0), slow);
        assert_eq!(impact_from_speed(rs, false, 0.1), 0);
        assert_eq!(impact_from_speed(rs, true, 2.0), hit);
        preload_data(rs);
        assert_eq!(calls(), "206:roll 206:scrape 206:is 207:ip 206:hs ");
        free(rs);
    }
}
