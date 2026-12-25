use super::hc::*;
use crate::engine::h22_hc::{Request, Response};
use crate::somaent::actions::set_health;
use crate::somaent::driver::tests::{log, take};
use crate::somaent::fake::FakeEnt;
use crate::somalux::map_loop::post_update;
use crate::somalux::roster::Roster;
use crate::somalux::s5_input_ffi::Io;
use crate::somalux::s5c_game::Ops;
use std::cell::RefCell;
use std::sync::{Mutex, PoisonError};

static TICK_TESTS: Mutex<()> = Mutex::new(());

fn req(kv: &[(&str, &str)]) -> Request {
    let mut r = Request::default();
    for (k, v) in kv {
        r.fields
            .insert(k.as_bytes().to_vec(), v.as_bytes().to_vec());
    }
    r
}

#[derive(Default)]
struct Fake {
    pixels: Vec<f32>,
    bodies: Vec<(Vec<u8>, BodyKind, f32)>,
    stubs: Vec<(i32, Vec<u8>)>,
    nav: RefCell<Vec<bool>>,
    exec: RefCell<Vec<Vec<u8>>>,
    silent: bool,
}

fn sound_row(name: &str, set: &[(usize, f32)]) -> SoundRow {
    let mut channel = [0.0; 18];
    for &(i, v) in set {
        channel[i] = v;
    }
    SoundRow {
        name: name.into(),
        data: b"d.ogg".to_vec(),
        entry_type: 4,
        volume_mul: 0.5,
        channel,
    }
}

impl Host for Fake {
    fn sound(&self) -> Sound {
        if self.silent {
            return Sound::default();
        }
        Sound {
            rows: vec![
                sound_row("w", &[(0, 0.25), (8, 1.0), (10, 5.0), (17, 9.0)]),
                sound_row("r", &[(6, 1.0), (7, 1.0), (8, 1.0), (9, 1.0), (15, 2.0)]),
                sound_row("w", &[]),
            ],
            recent: b"a\nb\n".to_vec(),
            listener: [1.0, 0.0, 0.0],
            entities: Some(vec![b"x".to_vec(), b"e".to_vec(), b"x".to_vec()]),
            now: 7,
            soundscape: b"sc".to_vec(),
            events: b"ev\n".to_vec(),
            music: b"m.ogg".to_vec(),
            music_volume: 0.5,
            music_stream: Some(sound_row("", &[(0, 1.0), (3, 0.5), (4, 2.0), (6, 1.0)]).channel),
        }
    }
    fn camera(&self) -> Option<Camera> {
        Some(Camera {
            pos: [1.0, 2.0, 3.0],
            pitch: 0.5,
            yaw: -1.0,
            fov: 1.0,
        })
    }
    fn camera_set(&self, _: Option<[f32; 3]>, _: Option<f32>, _: Option<f32>) {}
    fn fps(&self) -> f32 {
        60.0
    }
    fn player(&self) -> Option<Player> {
        None
    }
    fn texture(&self, q: &TexQuery) -> Result<Tex<'_>, i32> {
        if q.target == 99 {
            return Err(2);
        }
        Ok(Tex {
            width: 2,
            height: 2,
            pixels: &self.pixels,
        })
    }
    fn json(&self, _: i32, _: &[u8], _: i32) -> Result<Vec<u8>, i32> {
        Err(1)
    }
    fn set_light(&self, _: &[u8], _: bool, _: Option<bool>) -> i32 {
        2
    }
    fn render_setting(&self, id: i32, _: bool, _: f32) -> i32 {
        if id < 0 { 2 } else { 0 }
    }
    fn raycast(
        &self,
        _: [f32; 3],
        _: [f32; 3],
        _: bool,
        _: bool,
    ) -> Option<(Vec<Hit>, Vec<BodyRow>)> {
        let hit = |d, n: &str| Hit {
            dist: d,
            name: n.into(),
            owner: b"own".to_vec(),
            mass: 0.5,
            collide: 1,
            character: 0,
        };
        Some((vec![hit(2.0, "far"), hit(0.25, "near")], Vec::new()))
    }
    fn bodies(&self) -> Option<Vec<(Vec<u8>, BodyKind, f32)>> {
        Some(self.bodies.clone())
    }
    fn stubs(&self) -> Vec<(i32, Vec<u8>)> {
        self.stubs.clone()
    }
    fn profile(&self, _: bool) -> Option<Vec<(f64, i32, Vec<u8>)>> {
        Some(vec![(0.0015, 3, b"a".to_vec()), (0.0025, 1, b"b".to_vec())])
    }
    fn exec(&self, code: &[u8], _: &[u8]) -> Option<Exec> {
        self.exec.borrow_mut().push(code.to_vec());
        log("exec".into());
        let bad = code.ends_with(b"boom");
        Some(Exec {
            ok: !bad,
            error: if bad { b"E".to_vec() } else { Vec::new() },
            output: b"o".to_vec(),
        })
    }
    fn nav(&self, grid: bool, _: [f32; 3], _: [f32; 3], _: i32) -> Vec<u8> {
        self.nav.borrow_mut().push(grid);
        if grid { b"g\n".to_vec() } else { Vec::new() }
    }
    fn load_map(&self, _: &[u8], _: [f32; 3], _: &[u8]) -> Result<(), Vec<u8>> {
        Err(b"bad".to_vec())
    }
    fn load_report(&self) -> Vec<u8> {
        Vec::new()
    }
}

fn run(h: &Fake, cmd: &str, kv: &[(&str, &str)]) -> String {
    let mut resp = Response::default();
    assert!(handle_with(h, cmd.as_bytes(), &req(kv), &mut resp));
    String::from_utf8_lossy(&resp.to_json()).into_owned()
}

#[derive(Clone, Copy)]
struct Hc;

impl Hc {
    const BODIES: [(&'static str, BodyKind, f32); 7] = [
        ("wall_01", BodyKind::Static, 0.0),
        ("wall_02", BodyKind::Static, 0.0),
        ("crate_3", BodyKind::Static, 0.0),
        ("__12", BodyKind::Static, 0.0),
        ("box", BodyKind::Awake, 2.5),
        ("ball", BodyKind::Awake, 2.5),
        ("npc", BodyKind::Character, 0.0),
    ];
}

#[test]
fn gbuffer_stats_counts_channels() {
    let nan = f32::NAN;
    let h = Fake {
        pixels: vec![
            0.0, 1.0, nan, 2.0, 0.5, -1.0, nan, 0.0, 0.0, 0.0, 3.0, 0.0, 1.5, 1.0, 0.0, 4.0,
        ],
        ..Fake::default()
    };
    let out = run(&h, "read_gbuffer_stats", &[("x", "1"), ("y", "0")]);
    assert!(out.starts_with(r#"{"ok":true,"width":2,"height":2,"r_min":0,"r_max":1.5,"r_mean":0.5,"r_nan_count":0,"r_zero_count":2,"g_min":-1,"#), "{out}");
    assert!(out.contains(r#""b_nan_count":2,"b_zero_count":1"#), "{out}");
    assert!(
        out.ends_with(r#""sample_r":0.5,"sample_g":-1,"sample_b":null,"sample_a":0}"#),
        "{out}"
    );
    assert_eq!(
        run(&h, "read_gbuffer_stats", &[("target", "99")]),
        r#"{"ok":false,"error":"no such G-buffer target"}"#
    );
}

#[test]
fn pick_flips_rows_and_nulls_nan() {
    let h = Fake {
        pixels: vec![
            1.0,
            2.0,
            3.0,
            4.0,
            f32::NAN,
            0.5,
            0.0,
            1.0,
            5.0,
            6.0,
            7.0,
            8.0,
            9.0,
            9.0,
            9.0,
            9.0,
        ],
        ..Fake::default()
    };
    let out = run(&h, "pick", &[("x", "0"), ("y", "0")]);
    assert_eq!(
        out,
        r#"{"ok":true,"gbuffer":[[5,6,7,8],[5,6,7,8],[5,6,7,8],[5,6,7,8]]}"#
    );
    let out = run(&h, "pick", &[("x", "0.75"), ("y", "0.25")]);
    assert!(
        out.contains("[null,0.5,0,1]") || out.contains("[9,9,9,9]"),
        "{out}"
    );
}

#[test]
fn physics_stats_groups_and_sorts() {
    let h = Fake {
        bodies: Hc::BODIES
            .iter()
            .map(|(n, k, s)| (n.as_bytes().to_vec(), *k, *s))
            .collect(),
        ..Fake::default()
    };
    let out = run(&h, "physics_stats", &[("n", "1")]);
    assert_eq!(
        out,
        r#"{"ok":true,"static":4,"dynamic":2,"awake":2,"character":1,"awake_top":"2.50000000000000000000 box\n","static_top":"2 wall\n"}"#
    );
}

#[test]
fn stub_report_orders_by_count_then_name() {
    let h = Fake {
        stubs: vec![(1, b"a".to_vec()), (2, b"b".to_vec()), (2, b"c".to_vec())],
        ..Fake::default()
    };
    assert_eq!(
        run(&h, "stub_report", &[("n", "2")]),
        r#"{"ok":true,"count":3,"stubs":"2 c\n2 b\n"}"#
    );
}

#[test]
fn profile_and_raycast_format() {
    let h = Fake::default();
    assert_eq!(
        run(&h, "script_profile", &[]),
        r#"{"ok":true,"profile":"2.5ms 1 b\n1.5ms 3 a\n"}"#
    );
    let out = run(&h, "raycast", &[("x", "1")]);
    assert!(out.starts_with(r#"{"ok":true,"hits":"0.25000000000000000000 near entity=own mass=0.50000000000000000000 collide=1 char=0\n2.0"#), "{out}");
}

#[test]
fn nav_falls_back_to_grid() {
    let h = Fake::default();
    assert_eq!(run(&h, "nav_path", &[]), r#"{"ok":true,"path":"g\n"}"#);
    assert_eq!(*h.nav.borrow(), vec![false, true]);
    h.nav.borrow_mut().clear();
    run(&h, "nav_path", &[("grid", "1")]);
    assert_eq!(*h.nav.borrow(), vec![true]);
}

#[test]
fn camera_and_settings() {
    let h = Fake::default();
    assert_eq!(
        run(&h, "camera_state", &[]),
        r#"{"ok":true,"pos_x":1,"pos_y":2,"pos_z":3,"pitch":0.5,"yaw":-1,"fps":60,"fov_deg":57.295776}"#
    );
    assert_eq!(
        run(&h, "set_render_setting", &[("name", "ssao")]),
        r#"{"ok":true}"#
    );
    assert_eq!(
        run(&h, "set_render_setting", &[("name", "bogus")]),
        r#"{"ok":false,"error":"unknown setting 'bogus'"}"#
    );
    assert_eq!(
        run(&h, "start_map", &[]),
        r#"{"ok":false,"error":"missing 'map' field"}"#
    );
    assert_eq!(
        run(&h, "start_map", &[("map", "m")]),
        r#"{"ok":false,"error":"bad"}"#
    );
    assert_eq!(
        run(&h, "load_report", &[]),
        r#"{"ok":false,"error":"no hpm map loaded yet"}"#
    );
}

#[test]
fn script_tick_runs_steps_and_stops_on_error() {
    let _guard = TICK_TESTS.lock().unwrap_or_else(PoisonError::into_inner);
    let h = Fake::default();
    assert_eq!(
        run(&h, "script_tick", &[("code", "go"), ("steps", "2")]),
        r#"{"ok":true,"step":"0","output":""}"#
    );
    script_tick(&h);
    script_tick(&h);
    script_tick(&h);
    assert_eq!(
        run(&h, "script_tick", &[]),
        r#"{"ok":true,"step":"2","output":"oo"}"#
    );
    assert_eq!(
        *h.exec.borrow(),
        vec![b"int n = 0;\ngo".to_vec(), b"int n = 1;\ngo".to_vec()]
    );
    run(&h, "script_tick", &[("code", "boom"), ("steps", "5")]);
    script_tick(&h);
    script_tick(&h);
    assert_eq!(
        run(&h, "script_tick", &[]),
        r#"{"ok":true,"step":"1","output":"E\no"}"#
    );
}

#[test]
fn map_post_update_ticks_the_script_once_after_pending_calls_and_breaks() {
    struct Log;
    impl Ops for Log {
        fn go(&self, _: u32, io: Io) -> (i32, Io) {
            (0, io)
        }
    }
    let _guard = TICK_TESTS.lock().unwrap_or_else(PoisonError::into_inner);
    let h = Fake::default();
    let mut e = FakeEnt::on_map(0x7100);
    set_health(e.ptr(), 0.0);
    take();
    run(&h, "script_tick", &[("code", "go"), ("steps", "5")]);
    let mut roster = Roster::default();
    post_update(&Log, Some(&h), 0x7100, &mut roster, 0.5);
    let log = take();
    assert_eq!(log[log.len() - 2..], ["destroy 28928 ", "exec"]);
    assert_eq!(log.iter().filter(|l| *l == "exec").count(), 1);
    post_update(&Log, None, 0x7100, &mut roster, 0.5);
    assert!(!take().contains(&"exec".to_string()));
    run(&h, "script_tick", &[("code", ""), ("steps", "0")]);
}

#[test]
fn sound_stats_matches_the_cpp_fields() {
    let out = run(&Fake::default(), "sound_stats", &[]).replace("0000000000000000", "");
    let want = concat!(
        r#"{"ok":true,"count":3,"entries":"1 r (loop)\n2 w\n","detail":""#,
        r#"w|d.ogg|4|0.2500|0.5000|0|1|4.0000|0.0000|9.0000|0.0000|0.0000|0\n"#,
        r#"r|d.ogg|4|0.0000|0.5000|1|1|2.0000|0.0000|0.0000|0.0000|0.0000|1\n"#,
        r#"w|d.ogg|4|0.0000|0.5000|0|0|0.0000|0.0000|0.0000|0.0000|0.0000|0\n","recent":"a\nb\n","#,
        r#""entities":"1 e\n2 x\n","now":7,"listener":"1.000000 : 0.000000 : 0.000000","#,
        r#""soundscape":"sc","events":"ev\n","music":"m.ogg","music_volume":0.5,"#,
        r#""music_stream":"1.0000 0.5000/2.0000 stopped paused"}"#
    );
    assert_eq!(out, want);
}

#[test]
fn sound_stats_without_world_or_song_omits_their_keys() {
    let quiet = Fake {
        silent: true,
        ..Fake::default()
    };
    let out = run(&quiet, "sound_stats", &[]);
    assert!(
        out.starts_with(r#"{"ok":true,"count":0,"entries":"","#),
        "{out}"
    );
    assert!(
        !out.contains("entities") && !out.contains("music_stream"),
        "{out}"
    );
}

#[test]
fn contact_text_lists_points_and_marks_inactive() {
    let text = contact_text(
        b"crate",
        b"floor",
        false,
        &[(0.5, [0.0, 1.0, 0.0], [1.0, 2.0, 3.0])],
    );
    let want = "crate x floor (inactive)\n  depth 0.50000000000000000000 n 0.000000 : 1.000000 : 0.000000 at 1.000000 : 2.000000 : 3.000000\n";
    assert_eq!(String::from_utf8_lossy(&text), want);
    assert_eq!(contact_text(b"a", b"b", true, &[]), b"a x b\n");
}
