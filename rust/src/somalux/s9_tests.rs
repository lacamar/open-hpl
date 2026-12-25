use super::*;
use crate::somaent::ffi::ohpl_gs1_break_gate;
use std::cell::RefCell;

struct Mock(RefCell<Vec<String>>, fn(usize, &[u8]));

impl Ops for Mock {
    fn go(&self, code: u32, io: Io) -> (i32, Io) {
        if code == op::FIRE {
            let name = io
                .text()
                .split(|&c| c == 0)
                .next()
                .unwrap_or_default()
                .to_vec();
            self.0
                .borrow_mut()
                .push(String::from_utf8_lossy(&name).into_owned());
            (self.1)(io.p[0] as usize, &name);
        }
        (0, io)
    }
}

fn fired(m: usize, dt: f32, act: fn(usize, &[u8])) -> Vec<String> {
    let mock = Mock(RefCell::new(Vec::new()), act);
    timers_update(&mock, m, dt);
    mock.0.into_inner()
}

#[test]
fn timers_fire_in_list_order_and_expire() {
    let m = 0x1000;
    with_map(m, |t| {
        t.add(b"a", 1.0, b"fa");
        t.add(b"b", 0.5, b"fb");
    });
    assert!(fired(m, 0.25, |_, _| {}).is_empty());
    assert_eq!(fired(m, 0.25, |_, _| {}), ["b"]);
    assert_eq!(with_map(m, |t| t.timers.len()), 1);
    assert_eq!(fired(m, 0.5, |_, _| {}), ["a"]);
    assert_eq!(with_map(m, |t| (t.timers.len(), t.stamp)), (0, 3));
    ohpl_s9_map_free(m);
}

#[test]
fn map_time_is_the_time_of_its_own_map() {
    let (a, b) = (0x7200, 0x7300);
    fired(a, 0.75, |_, _| {});
    fired(a, 0.75, |_, _| {});
    fired(b, 0.25, |_, _| {});
    assert_eq!(map_time(a), 1.5);
    assert_eq!(map_time(b), 0.25);
    assert_eq!(map_time(0), 0.0);
    ohpl_s9_map_free(a);
    assert_eq!(map_time(a), 0.0);
    assert_eq!(map_time(b), 0.25);
    ohpl_s9_map_free(b);
}

#[test]
fn break_gate_opens_half_a_second_after_the_start_on_its_own_map() {
    let (a, b) = (0x7400, 0x7500);
    fired(a, 1.0, |_, _| {});
    fired(b, 9.0, |_, _| {});
    let start = map_time(a);
    let gate = |map| ohpl_gs1_break_gate(true, false, true, 1.0, map, start);
    fired(a, 0.5, |_, _| {});
    assert!(!gate(a));
    fired(a, 0.25, |_, _| {});
    assert!(gate(a));
    assert!(!ohpl_gs1_break_gate(true, false, true, 1.0, 0, -1.0));
    ohpl_s9_map_free(a);
    ohpl_s9_map_free(b);
}

#[test]
fn restart_and_remove_inside_callback() {
    let m = 0x2000;
    with_map(m, |t| {
        t.add(b"r", 1.0, b"f");
        t.add(b"x", 1.0, b"g");
    });
    let f = fired(m, 1.0, |m, name| {
        with_map(m, |t| {
            if name == b"x" {
                t.restart_current(-1.0);
                t.remove(b"r");
                t.add(b"n", 0.0, b"h");
            }
        });
    });
    assert_eq!(f, ["x"]);
    let names = with_map(m, |t| {
        t.timers.iter().map(|x| x.name.clone()).collect::<Vec<_>>()
    });
    assert_eq!(names, [b"n".to_vec(), b"x".to_vec()]);
    assert_eq!(with_map(m, |t| t.find(b"n").map(|x| x.time)), Some(0.001));
    ohpl_s9_map_free(m);
}

#[test]
fn collide_groups() {
    let mut g = Vec::new();
    assert_eq!(collide_flag(&mut g, b""), 0);
    assert_eq!(collide_flag(&mut g, b"+player"), 0xFFFF_0001);
    assert_eq!(collide_flag(&mut g, b"-player"), 0xFFFE_FFFF);
    assert_eq!(collide_flag(&mut g, b"+a +b -c"), 0xFFF7_0006);
    assert_eq!(collide_flag(&mut g, b"bogus"), 0);
    assert!(collide_match(0xFFFF_0001, 0xFFFF_0003));
    assert!(!collide_match(0xFFFE_0001, 0xFFFF_0001));
}

#[test]
fn start_map_values() {
    assert_eq!(start_map_value(b"File:m.hpm, Pos:s", b""), b"m.hpm");
    assert_eq!(start_map_value(b"File:m.hpm, Pos:s", b"Pos"), b"s");
    assert_eq!(start_map_value(b"A:x, m.hpm", b"B"), b"m.hpm");
    assert_eq!(start_map_value(b"", b""), b"");
}

#[test]
fn pixel_format_bytes() {
    assert_eq!(bytes_per_pixel(0x1636_2004), 4);
    assert_eq!(bytes_per_pixel(0x1516_1802), 2);
    assert_eq!(bytes_per_pixel(0x3259_5559), 2);
    assert_eq!(bytes_per_pixel(0x3231_564E), 1);
    assert_eq!(bytes_per_pixel(0), 0);
}

#[test]
fn collide_golden_from_cpp() {
    let mut g = Vec::new();
    for l in include_str!("../../tests/golden/S9/collide.txt").lines() {
        let (spec, want) = l.rsplit_once('|').unwrap_or_default();
        let spec = spec.replace("\\t", "\t");
        let want = u32::from_str_radix(want, 16).unwrap_or(u32::MAX);
        assert_eq!(collide_flag(&mut g, spec.as_bytes()), want, "{l}");
    }
}

struct Replay {
    fired: RefCell<String>,
    count: std::cell::Cell<usize>,
}

impl Ops for Replay {
    fn go(&self, code: u32, io: Io) -> (i32, Io) {
        if code != op::FIRE {
            return (0, io);
        }
        let map = io.p[0] as usize;
        let name = io
            .text()
            .split(|&c| c == 0)
            .next()
            .unwrap_or_default()
            .to_vec();
        self.fired
            .borrow_mut()
            .push_str(&format!("{} ", String::from_utf8_lossy(&name)));
        let h = name
            .iter()
            .fold(0u32, |h, &c| h.wrapping_mul(31).wrapping_add(u32::from(c)));
        let c = self.count.get();
        let new = format!("n{}", c % 4).into_bytes();
        self.count.set(c + 1);
        with_map(map, |t| match (h as usize).wrapping_add(c) % 5 {
            0 => t.restart_current(-1.0),
            1 => t.restart_current(0.3),
            2 => t.add(&new, 0.2, b"f"),
            3 => t.remove(&new),
            _ => {}
        });
        (0, io)
    }
}

#[test]
fn timers_golden_from_cpp() {
    let m = 0x3000;
    let rp = Replay {
        fired: RefCell::new(String::new()),
        count: std::cell::Cell::new(0),
    };
    let mut lines = include_str!("../../tests/golden/S9/timers.txt").lines();
    while let Some(op_line) = lines.next() {
        let p: Vec<&str> = op_line.split(' ').collect();
        match p.as_slice() {
            ["A", n, t] => with_map(m, |x| x.add(n.as_bytes(), t.parse().unwrap_or(0.0), b"f")),
            ["R", n] => with_map(m, |x| x.remove(n.as_bytes())),
            ["P", n, b] => with_map(m, |x| {
                x.timers
                    .iter_mut()
                    .filter(|t| t.name == n.as_bytes())
                    .for_each(|t| t.paused = *b == "1")
            }),
            ["U", dt] => {
                rp.fired.borrow_mut().clear();
                timers_update(&rp, m, dt.parse().unwrap_or(0.0));
            }
            _ => panic!("bad op {op_line}"),
        }
        let got = with_map(m, |x| {
            let mut s = String::from("=");
            for t in &x.timers {
                s += &format!(
                    " {}:{:x}:{}{}",
                    String::from_utf8_lossy(&t.name),
                    t.time.to_bits(),
                    u8::from(t.paused),
                    u8::from(t.removed)
                );
            }
            format!("{s} |{}|{}", rp.fired.borrow(), x.stamp)
        });
        assert_eq!(Some(got.as_str()), lines.next(), "after {op_line}");
    }
    ohpl_s9_map_free(m);
}

#[test]
fn video_modes_match_libstdcxx_sort_ties() {
    let cases: [(usize, &[i32], &[i32]); 2] = [
        (
            17,
            &[1, 3, 5, 0, 12, 16, 14, 13, 11, 6, 4, 2, 10, 8, 7, 15, 9],
            &[1, 5, 0, 16, 10, 9],
        ),
        (
            40,
            &[
                1, 35, 3, 34, 32, 31, 26, 25, 39, 24, 21, 5, 12, 0, 23, 19, 16, 18, 11, 20, 37, 14,
                2, 4, 13, 6, 17, 38, 29, 27, 7, 8, 10, 15, 28, 30, 33, 9, 36, 22,
            ],
            &[1, 39, 12, 16, 17, 28],
        ),
    ];
    for (n, sorted, unique) in cases {
        let mut s: u32 = 12345;
        let modes: Vec<(i32, i32, i32)> = (0..n as i32)
            .map(|i| {
                s = s.wrapping_mul(1103515245).wrapping_add(12345);
                let k = ((s >> 16) % 6) as i32;
                (1000 + k / 2, 500 + k % 2, i)
            })
            .collect();
        for (dedup, want) in [(false, sorted), (true, unique)] {
            let mut got = modes.clone();
            order_modes(&mut got, dedup);
            let tags: Vec<i32> = got.iter().map(|m| m.2).collect();
            assert_eq!(tags, want, "n={n} unique={dedup}");
        }
    }
}

struct Loader(RefCell<Vec<(i32, i32)>>, std::cell::Cell<u32>);

impl Ops for Loader {
    fn go(&self, code: u32, mut io: Io) -> (i32, Io) {
        if code != op::PRELOAD {
            return (0, io);
        }
        self.0.borrow_mut().push((io.i[0], io.i[1]));
        let step = io.i[0] == op::PRELOAD_STEP;
        self.1.set(self.1.get().saturating_sub(u32::from(step)));
        io.p[0] = 0x50 as *mut c_void;
        (i32::from(step && self.1.get() > 0), io)
    }
}

#[test]
fn preload_steps_per_frame_then_hands_out_or_discards() {
    use op::{PRELOAD_FINISH as FINISH, PRELOAD_STEP as STEP};
    const START: i32 = 0;
    let o = Loader(RefCell::new(Vec::new()), std::cell::Cell::new(2));
    req(|r| r.preload_map = b"a.hpm".to_vec());
    preload_update(&o, 1);
    preload_update(&o, 1);
    preload_update(&o, 2);
    assert!(preload_ready(b"a"));
    assert_eq!(take_preloaded(&o, b"maps/A.hpm"), Some(0x50));
    assert_eq!(o.0.take(), [(START, 0), (STEP, 4), (STEP, 4), (FINISH, 0)]);
    o.1.set(3);
    req(|r| (r.preload_map, r.throttle.prio) = (b"b.hpm".to_vec(), 4));
    preload_update(&o, 3);
    assert_eq!(take_preloaded(&o, b"c.hpm"), None);
    let want = [
        (START, 0),
        (STEP, 25),
        (STEP, 1000),
        (STEP, 1000),
        (FINISH, 2),
    ];
    assert_eq!(o.0.take(), want);
    assert!(!unsafe { ohpl_slx_preload_claim(b"b".as_ptr(), 1) });
    assert_eq!(req(|r| (r.preload_map.len(), r.throttle.prio)), (0, 2));
}

#[derive(Default)]
struct PauseHost {
    script_paused: std::cell::Cell<bool>,
    seen: RefCell<Vec<(i32, i32, usize)>>,
}

impl Ops for PauseHost {
    fn go(&self, code: u32, io: Io) -> (i32, Io) {
        if code == op::SCRIPT_PAUSED {
            return (self.script_paused.get().into(), io);
        }
        assert_eq!(code, op::PAUSE_OP);
        if io.i[0] == 0 {
            self.script_paused.set(io.i[1] != 0);
        }
        let listed = req(|r| r.update_when_paused.len());
        self.seen.borrow_mut().push((io.i[0], io.i[1], listed));
        (0, io)
    }
}

#[test]
fn game_pause_replays_each_group_and_resume_clears_the_list_after_the_script_flag() {
    const SCRIPT: i32 = 0;
    const WORLD: i32 = 1;
    const MUSIC_RESUME: i32 = 2;
    const MUSIC_PAUSE: i32 = 3;
    const SOUNDS_RESUME: i32 = 4;
    const SOUNDS_PAUSE: i32 = 5;
    const SOUNDSCAPE: i32 = 6;
    const VOICES: i32 = 7;
    let resumed = [
        (SCRIPT, 0, 1),
        (WORLD, 1, 0),
        (MUSIC_RESUME, 0, 0),
        (SOUNDS_RESUME, -1, 0),
        (SOUNDSCAPE, 0, 0),
        (VOICES, 0, 0),
    ];
    let music = (MUSIC_PAUSE, 0, 1);
    let sounds = (SOUNDS_PAUSE, 6, 1);
    let scape_off = (SOUNDSCAPE, 0, 1);
    let scape_on = (SOUNDSCAPE, 1, 1);
    let host = std::rc::Rc::new(PauseHost::default());
    let list_mesh = || req(|r| r.update_when_paused = vec![0x10]);

    list_mesh();
    set_game_paused(&*host, false, true, true, true, 6);
    assert!(host.seen.take().is_empty());
    assert_eq!(req(|r| r.update_when_paused.len()), 1);

    for (m, s, a, groups) in [
        (false, false, false, vec![]),
        (false, false, true, vec![scape_on]),
        (false, true, false, vec![sounds, scape_off]),
        (false, true, true, vec![sounds]),
        (true, false, false, vec![music]),
        (true, false, true, vec![music, scape_on]),
        (true, true, false, vec![music, sounds, scape_off]),
        (true, true, true, vec![music, sounds]),
    ] {
        list_mesh();
        set_game_paused(&*host, true, m, s, a, 6);
        let flags = vec![(SCRIPT, 1, 1), (WORLD, 0, 1)];
        assert_eq!(host.seen.take(), [flags, groups].concat(), "{m} {s} {a}");
        set_game_paused(&*host, false, m, s, a, 6);
        assert_eq!(host.seen.take(), resumed, "{m} {s} {a}");
    }

    use super::super::s5c_game::TEST_OPS;
    TEST_OPS.with(|t| *t.borrow_mut() = Some(host.clone()));
    list_mesh();
    ohpl_slx_set_game_paused(true);
    let all = (SOUNDS_PAUSE, -1, 1);
    let want = [(SCRIPT, 1, 1), (WORLD, 0, 1), music, all];
    assert_eq!(host.seen.take(), want);
    ohpl_slx_set_game_paused(false);
    assert_eq!(host.seen.take(), resumed);
    TEST_OPS.with(|t| *t.borrow_mut() = None);
}
