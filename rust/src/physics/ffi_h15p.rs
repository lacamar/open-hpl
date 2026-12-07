use super::host::Str;
use super::preg::{self, PhysState};
use super::surf::{self, Impact, SurfaceState};
use super::surface::SurfaceParams;
use super::wreg::WorldOp;

unsafe fn bytes<'a>(p: *const u8, n: usize) -> &'a [u8] {
    unsafe { Str { p, n }.bytes() }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h15p_new(op: WorldOp, me: usize, state: *mut *mut PhysState) -> u64 {
    let (book, s) = preg::new(op, me);
    if let Some(o) = unsafe { state.as_mut() } {
        *o = s;
    }
    book
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_h15p_free(book: u64) {
    preg::free(book);
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_h15p_surface_len(book: u64) -> usize {
    preg::surface_len(book)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h15p_surface_at(
    book: u64,
    i: usize,
    name: *mut Str,
    obj: *mut usize,
) -> bool {
    let Some((p, n, h)) = preg::surface_at(book, i) else {
        return false;
    };
    unsafe {
        if let Some(o) = name.as_mut() {
            *o = Str { p, n };
        }
        if let Some(o) = obj.as_mut() {
            *o = h;
        }
    }
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_h15s_new(op: WorldOp, me: usize) -> *mut SurfaceState {
    surf::new(op, me)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h15s_free(state: *const SurfaceState) {
    if let Some(s) = unsafe { state.as_ref() } {
        surf::free(s.rs);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h15s_to_material(
    rs: u64,
    state: *const SurfaceState,
    world: usize,
) -> usize {
    unsafe { state.as_ref() }.map_or(0, |st| surf::to_material(rs, st, world))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h15s_params(
    state: *const SurfaceState,
    me: usize,
    physics: usize,
    out: *mut SurfaceParams,
) {
    if let (Some(st), Some(out)) = unsafe { (state.as_ref(), out.as_mut()) } {
        *out = surf::params(st, me, physics);
    }
}

unsafe fn out_str(s: Str, n: *mut usize) -> *const u8 {
    if let Some(n) = unsafe { n.as_mut() } {
        *n = s.n;
    }
    s.p
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h15s_str(
    st: *const SurfaceState,
    w: i32,
    n: *mut usize,
) -> *const u8 {
    let s = unsafe { st.as_ref() }.map_or(Str::new(&[]), |st| surf::str(st.rs, w));
    unsafe { out_str(s, n) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h15s_set_str(
    st: *const SurfaceState,
    w: i32,
    p: *const u8,
    n: usize,
) {
    if let Some(st) = unsafe { st.as_ref() } {
        surf::set_str(st.rs, w, unsafe { bytes(p, n) });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h15s_impact_str(
    imp: *mut Impact,
    w: i32,
    n: *mut usize,
) -> *const u8 {
    let v = unsafe { imp.as_mut() }.and_then(|i| surf::slot(&mut i.strs, w));
    unsafe { out_str(v.map_or(Str::new(&[]), |v| Str::new(v)), n) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h15s_impact_set_str(
    imp: *mut Impact,
    w: i32,
    p: *const u8,
    n: usize,
) {
    if let Some(v) = unsafe { imp.as_mut() }.and_then(|i| surf::slot(&mut i.strs, w)) {
        *v = unsafe { bytes(p, n) }.to_vec();
    }
}
