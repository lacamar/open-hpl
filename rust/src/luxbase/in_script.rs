use super::input_h::{q, val};
use crate::backend::sdl::fs;
use crate::platform::{Kind, SystemEnv, special_path};
use crate::somascript::cfmt::fmt_g9;
use crate::string::{add_slash_at_end, utf8_to_wide, wide_to_utf8};
use std::fs::File;
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

static DUMP: OnceLock<Option<Mutex<File>>> = OnceLock::new();
static SCRIPTED: AtomicBool = AtomicBool::new(false);
static STEP: AtomicU32 = AtomicU32::new(0);
static KEYS: AtomicI32 = AtomicI32::new(0);

fn dump() -> Option<&'static Mutex<File>> {
    DUMP.get_or_init(|| {
        std::env::var_os("OHPL_A12C_DUMP")
            .filter(|p| !p.is_empty())
            .and_then(|p| File::create(p).ok())
            .map(Mutex::new)
    })
    .as_ref()
}

pub(super) fn log(line: &[u8]) {
    if let Some(Ok(mut f)) = dump().map(Mutex::lock) {
        let _ = f.write_all(&[line, b"\n"].concat());
    }
}

fn g9(v: f64) -> String {
    String::from_utf8_lossy(&fmt_g9(v as f32)).into_owned()
}

pub(super) fn mix(a: u32, b: u32, c: u32) -> u32 {
    let mut h = a.wrapping_mul(2654435761)
        ^ b.wrapping_add(0x9e3779b9).wrapping_mul(2246822519)
        ^ c.wrapping_add(0x85ebca6b).wrapping_mul(3266489917);
    h ^= h >> 15;
    h = h.wrapping_mul(2246822519);
    h ^= h >> 13;
    h = h.wrapping_mul(3266489917);
    h ^ (h >> 16)
}

pub(super) fn scripted() -> bool {
    SCRIPTED.load(Ordering::Relaxed)
}

fn step() -> u32 {
    STEP.load(Ordering::Relaxed)
}

fn set_step(step: u32, roll_keys: bool) {
    STEP.store(step, Ordering::Relaxed);
    if roll_keys {
        let keys = mix(step, 300, 0).wrapping_rem(3) as i32;
        KEYS.store(keys, Ordering::Relaxed);
        log(format!("s step {step} keys {keys}").as_bytes());
    }
}

fn pad_phase() -> bool {
    step().wrapping_div(40) & 1 == 1
}

pub(super) fn trig(kind: i32, action: i32) -> bool {
    let modulus = match kind & 3 {
        2 => 3,
        3 => 8,
        _ => 5,
    };
    let r = mix(step(), (kind + 1) as u32, action as u32).wrapping_rem(modulus) == 0;
    log(format!("c t {kind} {action} {}", u8::from(r)).as_bytes());
    r
}

pub(super) fn value(what: i32, idx: i32) -> f64 {
    let s = step();
    let h = mix(s, (100 + what) as u32, idx as u32);
    let abs = |axis| f64::from(mix(s.wrapping_div(3), 7, axis) & 63);
    let r = match what {
        val::MOUSE_ANY => f64::from(u8::from(h & 3 == 0)),
        val::MOUSE_ABS_X => abs(1),
        val::MOUSE_ABS_Y => abs(2),
        val::MOUSE_REL_X | val::MOUSE_REL_Y => f64::from(h.wrapping_rem(21) as i32 - 10),
        val::SCREEN_W => 1280.0,
        val::SCREEN_H => 720.0,
        val::GAME_TIME => f64::from(s) * 0.75,
        val::PAD_PRESENT => f64::from(u8::from(pad_phase())),
        val::PAD_BUTTON => f64::from(u8::from(h.wrapping_rem(3) == 0)),
        val::PAD_AXIS => f64::from((h.wrapping_rem(2001) as i32 - 1000) as f32 / 1000.0),
        val::PAD_DEAD => f64::from(0.15f32),
        val::FRAME_TIME => f64::from(1.0f32 / 60.0),
        val::STEP_SIZE => f64::from(0.016f32),
        _ => 0.0,
    };
    log(format!("c v {what} {idx} {}", g9(r)).as_bytes());
    r
}

pub(super) fn query(which: i32) -> bool {
    let r = match which {
        q::KEY_POP => {
            let keys = KEYS.load(Ordering::Relaxed);
            KEYS.store((keys - 1).max(0), Ordering::Relaxed);
            keys > 0
        }
        q::PAD_SETUP => pad_phase(),
        _ => mix(step(), 200, which as u32) & 1 == 0,
    };
    log(format!("c q {which} {}", u8::from(r)).as_bytes());
    r
}

pub(super) fn effect(op: i32, a: i32, b: i32, f: f32) {
    log(format!("c fx {op} {a} {b} {}", g9(f64::from(f))).as_bytes());
}

pub(super) fn shot_dir() -> Vec<u32> {
    if scripted() {
        log(b"c shotdir");
        return utf8_to_wide(b"/shots");
    }
    let pictures = special_path(&SystemEnv, Kind::Pictures).unwrap_or_default();
    let mut dir = add_slash_at_end(&pictures, b'/');
    dir.extend_from_slice(b"OpenHPL");
    if !fs::folder_exists(&dir) {
        fs::create_folder(&dir);
    }
    utf8_to_wide(&dir)
}

pub(super) fn file_exists(path: &[u32]) -> bool {
    if scripted() {
        let r = path.len().wrapping_rem(3) != 0 && path.len() < 40;
        log(format!("c exists {}", u8::from(r)).as_bytes());
        return r;
    }
    fs::file_exists(&wide_to_utf8(path))
}

pub(super) fn shot_save(path: &[u32]) {
    log(format!("c shotsave {}", path.len()).as_bytes());
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_in_set_scripted(on: bool) {
    SCRIPTED.store(on, Ordering::Relaxed);
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn ohpl_in_dump_enabled() -> bool {
    dump().is_some()
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_in_script_step(step: u32, roll_keys: bool) {
    set_step(step, roll_keys);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn ohpl_in_dump_log(p: *const u8, n: usize) {
    if !p.is_null() {
        log(unsafe { std::slice::from_raw_parts(p, n) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOLDEN: &str = include_str!("../../tests/golden/A12c/input_slice.txt");

    fn n(s: &str) -> i32 {
        s.parse().unwrap()
    }

    #[test]
    fn scripted_answers_match_the_cpp_dump() {
        let (mut checked, mut known) = (0, true);
        set_step(1, false);
        for line in GOLDEN.lines() {
            let f: Vec<&str> = line.split(' ').collect();
            let got = match f.as_slice() {
                ["s", "begin", ..] if checked > 0 => {
                    known = false;
                    continue;
                }
                ["s", "step", s, "keys", k] => {
                    known = true;
                    set_step(s.parse().unwrap(), true);
                    KEYS.load(Ordering::Relaxed).to_string() + " " + k
                }
                _ if !known => continue,
                ["c", "t", a, b, _] => u8::from(trig(n(a), n(b))).to_string(),
                ["c", "v", a, b, _] => g9(value(n(a), n(b))),
                ["c", "q", a, _] => u8::from(query(n(a))).to_string(),
                _ => continue,
            };
            assert!(got.ends_with(f.last().unwrap()), "{line}: {got}");
            checked += 1;
        }
        assert!(checked > 100);
    }

    #[test]
    fn shot_dir_and_file_exists_follow_the_mode() {
        assert!(file_exists(&utf8_to_wide(b"/proc/self/status")));
        SCRIPTED.store(true, Ordering::Relaxed);
        assert_eq!(shot_dir(), utf8_to_wide(b"/shots"));
        let answers: Vec<bool> = [1usize, 3, 41]
            .iter()
            .map(|&n| file_exists(&vec![u32::from(b'a'); n]))
            .collect();
        SCRIPTED.store(false, Ordering::Relaxed);
        assert_eq!(answers, [true, false, false]);
    }
}
