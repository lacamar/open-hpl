use super::nav::{self, Nav};

fn with<R>(bits: u64, d: R, f: impl FnOnce(*mut Nav) -> R) -> R {
    let n = nav::ptr(bits);
    if n.is_null() { d } else { f(n) }
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_a4b_nav_cand(nav: u64, idx: i32) -> usize {
    // SAFETY: `n` is live for the call.
    with(nav, 0, |n| unsafe { nav::cand(n, idx) })
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_a4b_nav_path_front(nav: u64) -> usize {
    // SAFETY: `n` is live for the call.
    with(nav, 0, |n| unsafe {
        (*n).path.first().copied().unwrap_or(0)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_a4b_nav_win_len(nav: u64) -> i32 {
    // SAFETY: `n` is live for the call.
    with(nav, 0, |n| unsafe { (*n).win.len })
}
