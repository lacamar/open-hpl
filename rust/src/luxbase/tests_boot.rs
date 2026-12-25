use super::app::{App, Dirs};
use super::base::w;
use super::boot::*;
use super::ffi::{Arg, Host, MainNums, Ret, ohpl_ga9_ret_bytes, ohpl_ga9_ret_wide};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::PathBuf;

pub(super) const GOLDEN: &str = include_str!("../../tests/golden/A13b/boot-amnesia.txt");

#[derive(Default)]
pub(super) struct Fake {
    pub(super) ops: RefCell<Vec<u32>>,
    cfg: RefCell<Vec<String>>,
    loaders: RefCell<Vec<(i64, String)>>,
    modules: RefCell<Vec<(i64, String)>>,
    flags: i64,
    fail_step: u32,
    pub(super) module_count: i64,
    pub(super) seen: RefCell<Vec<String>>,
    pub(super) values: HashMap<String, String>,
    pub(super) unreadable: Vec<&'static str>,
    pub(super) caps: HashMap<i64, i64>,
    pub(super) build: i64,
    pub(super) open_files: Cell<i32>,
    pub(super) dump: RefCell<Vec<String>>,
}

struct FakeFile {
    fake: *const Fake,
    name: String,
}

fn wtext(a: &Arg) -> String {
    if a.n == 0 {
        return String::new();
    }
    let w = unsafe { std::slice::from_raw_parts(a.p.cast::<u32>(), a.n) };
    w.iter().filter_map(|&c| char::from_u32(c)).collect()
}

fn text(a: &Arg) -> String {
    if a.p.is_null() {
        return String::new();
    }
    String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(a.p, a.n) }).into_owned()
}

fn base_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or_default()
}

fn file_ptr(a: &Arg) -> *mut FakeFile {
    std::ptr::with_exposed_provenance_mut(a.i as usize)
}

fn file_name(a: &Arg) -> String {
    unsafe { file_ptr(a).as_ref() }.map_or_else(|| "none".into(), |f| f.name.clone())
}

fn file_value(file: &FakeFile, op: u32, a: &[Arg], r: &mut Ret) {
    let fake = unsafe { &*file.fake };
    let key = format!("{}.{}", text(&a[0]), text(&a[1]));
    let name = base_name(&file.name);
    if op == 5 {
        let line = format!("set {name} {key}={}", a[2].i != 0);
        fake.seen.borrow_mut().push(line);
        return;
    }
    let value = fake.values.get(&key);
    let shown = value.map_or("<none>", String::as_str);
    let line = format!("cfg {name} {key} = {shown}");
    fake.dump.borrow_mut().push(line);
    match (op, value) {
        (0, v) => r.i = v.map_or(a[2].i, |v| i64::from(v == "true")),
        (3, Some(v)) => unsafe { ohpl_ga9_ret_bytes(r, v.as_ptr(), v.len()) },
        (4, Some(v)) => {
            let v = w(v);
            unsafe { ohpl_ga9_ret_wide(r, v.as_ptr(), v.len()) };
        }
        _ => {}
    }
}

unsafe extern "C" fn fake_call(ctx: *mut c_void, op: u32, a: *const Arg, n: usize, r: *mut Ret) {
    let r = unsafe { &mut *r };
    let a = if n == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(a, n) }
    };
    if op >= bop::CFG_VALUE {
        let file = unsafe { &*ctx.cast::<FakeFile>() };
        return file_value(file, op - bop::CFG_VALUE, a, r);
    }
    let fake = unsafe { &*ctx.cast::<Fake>() };
    let see = |line: String| fake.seen.borrow_mut().push(line);
    if op != bop::DUMP {
        fake.ops.borrow_mut().push(op);
    }
    match op {
        0..=8 => {
            fake.cfg
                .borrow_mut()
                .push(format!("{}.{}", text(&a[0]), text(&a[1])));
            match op {
                0 | 1 => r.i = a[2].i,
                2 => r.f = a[2].f,
                3 => {
                    unsafe { ohpl_ga9_ret_bytes(r, a[2].p, a[2].n) };
                }
                _ => {}
            }
        }
        bop::FLAGS => r.i = fake.flags,
        bop::MODULE_COUNT => r.i = fake.module_count,
        bop::STEP_PARSE => {
            see(format!("parse {} {}", a[0].i, a[1].i));
            r.i = fake.build;
        }
        bop::CFG_NEW => {
            let name = wtext(&a[0]);
            see(format!("new {name} alt={}", wtext(&a[1])));
            fake.open_files.set(fake.open_files.get() + 1);
            let file = Box::into_raw(Box::new(FakeFile { fake, name }));
            r.i = file.expose_provenance() as i64;
        }
        bop::CFG_LOAD => {
            let name = file_name(&a[0]);
            r.i = i64::from(!fake.unreadable.iter().any(|u| name.ends_with(u)));
        }
        bop::CFG_SAVE => see(format!("save {}", file_name(&a[0]))),
        bop::CFG_LOCATION => {
            see(format!("locate {}", wtext(&a[1])));
            unsafe { (*file_ptr(&a[0])).name = wtext(&a[1]) };
        }
        bop::CFG_DELETE => {
            see(format!("delete {}", file_name(&a[0])));
            fake.open_files.set(fake.open_files.get() - 1);
            drop(unsafe { Box::from_raw(file_ptr(&a[0])) });
        }
        bop::CFG_STORE => see(format!("store {} {}", a[0].i, file_name(&a[1]))),
        bop::CONFIG_HANDLER_LOAD => see("handler load".into()),
        bop::CONFIG_HANDLER_PTEST => see(format!("handler ptest {}", text(&a[0]))),
        bop::CONFIG_HANDLER_SAVE => see("handler save".into()),
        bop::CONFIG_HANDLER_DELETE => see("handler delete".into()),
        bop::SET_UPDATE_LOG_ACTIVE => see(format!("update log {}", a[0].i)),
        bop::FILE_BROWSER => see(format!("browser {}", wtext(&a[0]))),
        bop::LOG_FILES => see(format!("logs {} {}", wtext(&a[0]), wtext(&a[1]))),
        bop::GRAPHICS_CAPS => r.i = fake.caps.get(&a[0].i).copied().unwrap_or(8),
        bop::WARN => see(format!("warn {}", wtext(&a[0]))),
        bop::DUMP => fake.dump.borrow_mut().push(text(&a[0])),
        bop::MODULE_MESSAGE => see(format!("message {} {} {:?}", a[0].i, a[1].i, a[2].p)),
        bop::G_ACHIEVEMENTS => r.i = 1,
        bop::G_MODULE => fake.modules.borrow_mut().push((a[0].i, text(&a[1]))),
        bop::G_LOADER => fake.loaders.borrow_mut().push((a[0].i, text(&a[2]))),
        bop::Q_DEFAULT_LANG => {
            unsafe { ohpl_ga9_ret_bytes(r, b"english.lang".as_ptr(), 12) };
        }
        _ => r.i = i64::from(op != fake.fail_step),
    }
}

pub(super) struct TempDir(pub(super) PathBuf);

impl TempDir {
    pub(super) fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("ohpl-luxapp-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    pub(super) fn path(&self, name: &str) -> String {
        format!("{}/{name}", self.0.display())
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

pub(super) struct Rig {
    pub(super) app: App,
    pub(super) fake: Fake,
    pub(super) dir: TempDir,
}

impl Rig {
    pub(super) fn new() -> Self {
        let dir = TempDir::new();
        let app = App::new();
        let sub = |name: &str| dir.path(name).into_bytes();
        app.with(|s| {
            s.dirs = Some(Dirs {
                home: Some(sub("home")),
                data: sub("data/"),
                config: sub("config/"),
                state: sub("state/"),
            });
        });
        app.set_profile(&w("dev"), &w(&dir.path("config/dev/")), &[]);
        let values = GOLDEN
            .lines()
            .filter_map(|l| l.strip_prefix("cfg main_"))
            .filter_map(|l| l.split_once(' ')?.1.split_once(" = "))
            .filter(|(_, v)| *v != "<none>")
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Self {
            app,
            dir,
            fake: Fake {
                values,
                build: super::app::BUILD_USER_RESOURCES,
                ..Fake::default()
            },
        }
    }

    pub(super) fn set(mut self, key: &str, value: &str) -> Self {
        self.fake.values.insert(key.into(), value.into());
        self
    }

    pub(super) fn host(&self) -> Host {
        host(&self.fake)
    }

    pub(super) fn boot(&self, cmd: &[u8]) -> bool {
        init(&self.app, self.host(), cmd)
    }

    pub(super) fn error(&self) -> String {
        self.app
            .with(|s| s.error.iter().filter_map(|&c| char::from_u32(c)).collect())
    }
}

fn host(f: &Fake) -> Host {
    Host {
        ctx: std::ptr::from_ref(f).cast_mut().cast(),
        call: fake_call,
    }
}

fn run_init(pre_menu: &str, menu: &str, flags: i64) -> Vec<u32> {
    let mut rig = Rig::new()
        .set("Main.ShowPreMenu", pre_menu)
        .set("Main.ShowMenu", menu);
    rig.fake.flags = flags;
    assert!(rig.boot(b""));
    rig.fake.ops.take()
}

fn after(ops: &[u32], op: u32) -> Vec<u32> {
    let at = ops.iter().position(|o| *o == op).unwrap();
    ops[at..]
        .iter()
        .copied()
        .filter(|o| *o < bop::CFG_NEW)
        .collect()
}

fn tail(ops: &[u32], n: usize) -> Vec<u32> {
    ops[ops.len() - n..].to_vec()
}

#[test]
fn start_modes() {
    let pre = run_init("true", "true", 0);
    assert_eq!(tail(&pre, 2), [bop::START_PRE, bop::INIT_OVER]);
    let menu = run_init("false", "true", 0);
    assert_eq!(tail(&menu, 2), [bop::START_MENU, bop::INIT_OVER]);
    let direct = run_init("true", "false", 0);
    assert_eq!(
        after(&direct, bop::START_DIRECT),
        [
            bop::START_DIRECT,
            bop::MODULE_COUNT,
            bop::LOCK_INPUT,
            bop::RELATIVE_MOUSE,
            bop::START_GAME,
            bop::INIT_OVER
        ]
    );
    let fullscreen = run_init("false", "false", FLAG_FULLSCREEN);
    assert_eq!(
        after(&fullscreen, bop::START_DIRECT),
        [
            bop::START_DIRECT,
            bop::MODULE_COUNT,
            bop::RELATIVE_MOUSE,
            bop::START_GAME,
            bop::INIT_OVER
        ]
    );
    let debug = run_init("false", "false", FLAG_DEBUG_WINDOW);
    assert_eq!(
        after(&debug, bop::START_DIRECT),
        [
            bop::START_DIRECT,
            bop::MODULE_COUNT,
            bop::START_GAME,
            bop::INIT_OVER
        ]
    );
}

#[test]
fn init_stops_at_the_failed_step() {
    for step in [bop::SERIAL, bop::STEP_ENGINE, bop::STEP_GAME] {
        let mut rig = Rig::new();
        rig.fake.fail_step = step;
        assert!(!rig.boot(b""));
        assert_eq!(rig.fake.ops.borrow().last(), Some(&step));
        let serial = "Serial key needed to run game!\n";
        assert_eq!(rig.error(), if step == bop::SERIAL { serial } else { "" });
    }
}

#[test]
fn direct_start_needs_a_profile() {
    let rig = Rig::new().set("Main.ShowMenu", "false");
    rig.app.set_profile(&[], &[], &[]);
    assert!(!rig.boot(b""));
    assert_eq!(rig.fake.ops.borrow().last(), Some(&bop::START_DIRECT));
}

#[test]
fn init_order() {
    let ops = run_init("false", "true", 0);
    let steps: Vec<u32> = ops.into_iter().filter(|o| *o < bop::CFG_NEW).collect();
    assert_eq!(
        &steps[..9],
        [
            bop::INIT_BEGIN,
            bop::STEP_PARSE,
            bop::LOG_VERSION,
            bop::SERIAL,
            bop::LOG_NEWLINE,
            bop::STEP_ENGINE,
            bop::STEP_GAME,
            bop::HEADLESS,
            bop::FLAGS
        ]
    );
}

#[test]
fn exit_order() {
    let mut rig = Rig::new();
    rig.fake.module_count = 3;
    assert!(rig.boot(b""));
    rig.fake.ops.take();
    rig.fake.seen.take();
    exit(&rig.app, rig.host());
    let ops = rig.fake.ops.borrow();
    let from = ops.iter().position(|o| *o == bop::EXIT_GAME).unwrap();
    assert!(ops[..from].contains(&bop::CONFIG_HANDLER_SAVE));
    assert_eq!(
        ops[from..from + 6],
        [
            bop::EXIT_GAME,
            bop::MODULE_COUNT,
            bop::DELETE_MODULE,
            bop::DELETE_MODULE,
            bop::DELETE_MODULE,
            bop::CONFIG_HANDLER_DELETE
        ]
    );
    assert_eq!(ops.last(), Some(&bop::EXIT_END));
    assert_eq!(rig.fake.open_files.get(), 0);

    let quiet = Rig::new().set("Main.SaveConfig", "false");
    assert!(quiet.boot(b""));
    exit(&quiet.app, quiet.host());
    assert!(!quiet.fake.ops.borrow().contains(&bop::CONFIG_HANDLER_SAVE));
}

pub(super) fn golden_between(from: &str, to: &str) -> Vec<&'static str> {
    GOLDEN
        .lines()
        .skip_while(|l| *l != from)
        .skip(1)
        .take_while(|l| *l != to)
        .collect()
}

fn run_engine() -> Fake {
    let f = Fake::default();
    // SAFETY: `MainNums` is plain old data; all-zero is a valid value.
    let n: MainNums = unsafe { std::mem::zeroed() };
    assert!(init_engine(host(&f), &n));
    f
}

#[test]
fn engine_config_reads_match_the_recorded_boot() {
    let expected: Vec<String> = golden_between("step InitEngine", "step CheckFeatureSupport")
        .into_iter()
        .filter_map(|l| l.strip_prefix("cfg main_settings.cfg "))
        .map(|l| l.split(" = ").next().unwrap_or_default().to_string())
        .collect();
    assert_eq!(expected.len(), 7);
    assert_eq!(*run_engine().cfg.borrow(), expected);
}

#[test]
fn engine_ops_follow_the_recorded_boot() {
    let table = [
        ("engine vars", bop::E_VARS),
        ("engine sound ", bop::E_SOUND),
        ("static shadowQuality", bop::E_STATIC_A),
        ("static ssaoDiv", bop::E_STATIC_SSAO),
        ("static edgeSmooth", bop::E_STATIC_MISC),
        ("engine create", bop::E_CREATE),
        ("engine vsync", bop::E_VSYNC),
        ("engine material", bop::E_MATERIAL),
        ("engine resourceDirs", bop::E_RESOURCES),
        ("engine surfaceData", bop::E_SURFACE),
        ("engine language", bop::E_LANGUAGE_BEGIN),
        ("engine fastload", bop::E_FASTLOAD),
        ("engine sounddev", bop::E_SOUND_DEVICE),
    ];
    let expected: Vec<u32> = golden_between("step InitEngine", "step CheckFeatureSupport")
        .into_iter()
        .filter(|l| !l.starts_with("cfg "))
        .filter_map(|l| {
            table
                .iter()
                .find(|(p, _)| l.starts_with(p))
                .map(|&(_, o)| o)
        })
        .collect();
    assert_eq!(expected.len(), table.len());
    let logged: Vec<u32> = run_engine()
        .ops
        .take()
        .into_iter()
        .filter(|o| table.iter().any(|&(_, t)| t == *o))
        .collect();
    assert_eq!(logged, expected);
}

#[test]
fn game_tables_match_the_recorded_boot() {
    let f = Fake::default();
    assert!(init_game(host(&f)));
    let golden_modules = GOLDEN.lines().filter(|l| l.starts_with("module ")).count();
    let ours: Vec<String> = f
        .modules
        .borrow()
        .iter()
        .filter(|(id, _)| *id != 24)
        .map(|(_, c)| c.clone())
        .collect();
    assert_eq!(ours.len(), golden_modules);
    let golden_containers: Vec<String> = GOLDEN
        .lines()
        .filter_map(|l| l.strip_prefix("module "))
        .filter_map(|l| l.split("container=").nth(1))
        .map(|c| {
            if c == "<global>" {
                String::new()
            } else {
                c.to_string()
            }
        })
        .collect();
    assert_eq!(ours, golden_containers);
    let keys = |kind: &str| -> Vec<String> {
        GOLDEN
            .lines()
            .filter_map(|l| l.strip_prefix(&format!("loader {kind} ")))
            .filter_map(|l| l.split(' ').nth(1))
            .map(str::to_string)
            .collect()
    };
    let got = |kind: i64| -> Vec<String> {
        f.loaders
            .borrow()
            .iter()
            .filter(|(k, _)| *k == kind)
            .map(|(_, key)| key.clone())
            .collect()
    };
    assert_eq!(got(0), keys("entity"));
    assert_eq!(got(1), keys("area"));
    let containers: Vec<&str> = GOLDEN
        .lines()
        .find_map(|l| l.strip_prefix("containers "))
        .map(|l| l.split(' ').collect())
        .unwrap_or_default();
    let ours: Vec<&str> = CONTAINERS
        .iter()
        .map(|c| std::str::from_utf8(c).unwrap_or_default())
        .collect();
    assert_eq!(ours, containers);
}

#[test]
fn achievements_follow_the_default_modules() {
    let f = Fake::default();
    assert!(init_game(host(&f)));
    let ops = f.ops.borrow();
    let at = |op: u32| ops.iter().position(|o| *o == op);
    assert!(at(bop::G_ACHIEVEMENTS) < at(bop::G_ACHIEVEMENTS_END));
    assert_eq!(ops.iter().filter(|o| **o == bop::G_ACHIEVEMENT).count(), 18);
    assert_eq!(tail(&ops, 2), [bop::G_MESSAGE, bop::G_MESSAGE]);
}

#[test]
fn init_uses_the_parsed_command_line() {
    let def = "config/main_init.cfg";
    for (cmd, file, parsed) in [
        (&b"hardmode"[..], def, "parse 0 1"),
        (b"", def, "parse 0 0"),
        (b"my.cfg", "my.cfg", "parse 0 0"),
        (b"ptest", "", "parse 1 0"),
    ] {
        let rig = Rig::new();
        rig.boot(cmd);
        let seen = rig.fake.seen.borrow();
        assert_eq!(seen[0], parsed);
        assert!(seen[1].starts_with(&format!("new {file}")), "{}", seen[1]);
    }
}

#[test]
fn module_message_reaches_every_module_in_order() {
    let f = Fake {
        module_count: 3,
        ..Fake::default()
    };
    let data = [0u8; 1];
    module_message(host(&f), 10, data.as_ptr());
    let p = data.as_ptr();
    assert_eq!(
        f.seen.take(),
        [0, 1, 2].map(|i| format!("message {i} 10 {p:?}"))
    );
}

static BOOT_OPS: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());

unsafe extern "C" fn boot_record(_: *mut c_void, op: u32, _: *const Arg, _: usize, r: *mut Ret) {
    BOOT_OPS.lock().unwrap().push(op);
    unsafe { (*r).i = i64::from(op == bop::MODULE_COUNT) };
}

#[test]
fn boot_host_exports() {
    ohpl_lux_boot_host(None);
    assert!(!unsafe { ohpl_lux_init(std::ptr::null(), 0) });
    ohpl_lux_run();
    ohpl_lux_reset();
    ohpl_lux_exit();
    assert!(BOOT_OPS.lock().unwrap().is_empty());
    ohpl_lux_boot_host(Some(boot_record));
    ohpl_lux_run();
    ohpl_lux_reset();
    ohpl_lux_exit();
    assert!(!unsafe { ohpl_lux_init(std::ptr::null(), 0) });
    ohpl_lux_boot_host(None);
    let ops = BOOT_OPS.lock().unwrap();
    assert_eq!(ops[..4], [bop::RUN, bop::RESET, bop::DUMP, bop::EXIT_GAME]);
    assert!(ops[3..].contains(&bop::CFG_LOAD) && !ops.contains(&bop::LOG_VERSION));
}
