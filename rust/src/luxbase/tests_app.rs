use super::app::{
    BUILD_DEMO, BUILD_KEEP_PTEST_CONFIG, BUILD_USER_RESOURCES, parent_dir, run_path_ops,
};
use super::base::{PathOp, w};
use super::ffi::Out;
use super::tests_boot::{Rig, TempDir, golden_between};
use crate::hplmap::abi::engine_log_taken;
use std::ffi::c_void;
use std::fs;
use std::path::Path;

fn masked(rig: &Rig) -> Vec<String> {
    let dir = |name: &str| rig.dir.path(name);
    rig.fake
        .dump
        .borrow()
        .iter()
        .map(|l| {
            l.replace(&dir("data"), "$XDG_DATA_HOME")
                .replace(&dir("config"), "$XDG_CONFIG_HOME")
                .replace(&dir("state"), "$XDG_STATE_HOME")
        })
        .collect()
}

fn logged() -> String {
    engine_log_taken()
        .into_iter()
        .map(|(_, m)| String::from_utf8(m).unwrap())
        .collect()
}

#[test]
fn boot_dump_matches_the_recorded_boot() {
    let rig = Rig::new();
    assert!(rig.boot(b""));
    let ours = masked(&rig);
    let app = golden_between("step InitApp", "step InitMainConfig");
    assert_eq!(app.len(), 23);
    assert_eq!(ours[0], "step InitApp");
    assert_eq!(ours[1..=app.len()], app);
    let main = golden_between("step InitMainConfig", "step InitEngine");
    let ours = &ours[app.len() + 1..];
    assert_eq!(ours[0], "step InitMainConfig");
    assert_eq!(ours[1..7], main[..6]);
    assert_eq!(Some(&ours[7].as_str()), main.last());
    assert_eq!(ours[8], "step CheckFeatureSupport");
}

#[test]
fn boot_opens_every_config_and_creates_the_directories() {
    let rig = Rig::new();
    assert!(rig.boot(b""));
    let seen = rig.fake.seen.borrow();
    let user = rig.dir.path("data/open-hpl/Amnesia/local_resources/");
    let settings = rig
        .dir
        .path("config/open-hpl/Amnesia/Main/main_settings.cfg");
    let expected = [
        "parse 0 0".to_string(),
        format!("new config/main_init.cfg alt={user}"),
        "delete config/main_init.cfg".into(),
        "browser open-hpl/Amnesia/".into(),
    ];
    assert_eq!(seen[..4], expected);
    assert!(seen[4].starts_with(&format!(
        "logs {}",
        rig.dir.path("state/open-hpl/Amnesia/Main/hpl")
    )));
    assert_eq!(
        seen[5..],
        [
            format!("new config/default_main_settings_sdl2.cfg alt={user}"),
            format!("locate {settings}"),
            format!("store 0 {settings}"),
            "update log 0".into(),
            format!("new config/game.cfg alt={user}"),
            "store 3 config/game.cfg".into(),
            format!("new config/menu.cfg alt={user}"),
            "store 4 config/menu.cfg".into(),
            "handler load".into(),
        ]
    );
    for made in [
        "data/open-hpl/Amnesia/Main",
        "data/open-hpl/Amnesia/local_resources/custom_stories",
        "config/open-hpl/Amnesia/Main",
        "state/open-hpl/Amnesia/Main",
    ] {
        assert!(Path::new(&rig.dir.path(made)).is_dir(), "{made}");
    }
}

#[test]
fn saved_main_settings_win_over_the_default() {
    let rig = Rig::new();
    let old = rig.dir.path("data/open-hpl/Amnesia/Main");
    fs::create_dir_all(&old).unwrap();
    fs::write(format!("{old}/main_settings.cfg"), "x").unwrap();
    assert!(rig.boot(b""));
    let settings = rig
        .dir
        .path("config/open-hpl/Amnesia/Main/main_settings.cfg");
    let seen = rig.fake.seen.borrow();
    assert!(seen.contains(&format!("new {settings} alt=")));
    assert!(!seen.iter().any(|l| l.starts_with("locate")));
    assert!(Path::new(&settings).exists() && !Path::new(&old).join("main_settings.cfg").exists());
}

#[test]
fn build_flags_select_user_resources_and_the_demo_config() {
    let mut rig = Rig::new();
    rig.fake.build = BUILD_DEMO;
    assert!(rig.boot(b""));
    let seen = rig.fake.seen.borrow();
    assert!(seen.contains(&"new config/main_init.cfg alt=".to_string()));
    assert!(seen.contains(&"store 5 config/demo.cfg".to_string()));
}

#[test]
fn ptest_forces_the_menus() {
    for (build, forced) in [
        (BUILD_USER_RESOURCES, true),
        (BUILD_USER_RESOURCES | BUILD_KEEP_PTEST_CONFIG, false),
    ] {
        let mut rig = Rig::new()
            .set("Main.ShowMenu", "false")
            .set("Main.ShowPreMenu", "false");
        rig.fake.build = build;
        assert!(rig.boot(b"ptest"));
        assert_eq!(rig.app.flag(0), forced);
        let line = "handler ptest english.lang".to_string();
        assert_eq!(rig.fake.seen.borrow().contains(&line), forced);
    }
}

#[test]
fn unreadable_configs_stop_the_boot_with_a_message() {
    for (file, message) in [
        (
            "main_init.cfg",
            "Could not load main init file: config/main_init.cfg",
        ),
        (
            "default_main_settings_sdl2.cfg",
            "Failed to load config file!",
        ),
        ("game.cfg", "Failed to load game config file!"),
        ("menu.cfg", "Failed to load menu config file!"),
        ("demo.cfg", "Failed to load demo config file!"),
    ] {
        let mut rig = Rig::new();
        rig.fake.build |= BUILD_DEMO;
        rig.fake.unreadable = vec![file];
        assert!(!rig.boot(b""), "{file}");
        assert_eq!(rig.error(), message);
        assert!(!rig.fake.seen.borrow().contains(&"handler load".to_string()));
    }
}

#[test]
fn boot_without_home_reports_it() {
    let rig = Rig::new();
    rig.app.with(|s| s.dirs = None);
    assert!(!rig.boot(b""));
    assert_eq!(rig.error(), "HOME is not set");
}

#[test]
fn missing_entries_come_from_the_default_init_file() {
    let mut rig = Rig::new();
    rig.fake.values.remove("ConfigFiles.DefaultUserKeysSDL2");
    assert!(!rig.boot(b"my.cfg"));
    assert_eq!(
        rig.error(),
        "Could not load default settings files:\n - DefaultUserKeysSDL2"
    );
    let seen = rig.fake.seen.borrow();
    assert!(seen.contains(&"new config/main_init.cfg alt=".to_string()));
    assert_eq!(rig.fake.open_files.get(), 0);
}

#[test]
fn feature_check_asks_the_three_capabilities() {
    for (cap, value, message) in [
        (17, 0, "Shader model 2 not"),
        (13, 3, "Not enough drawbuffers"),
        (14, 0, "Packed Depth and Stencil not"),
    ] {
        let mut rig = Rig::new();
        rig.fake.caps.insert(cap, value);
        assert!(!rig.app.check_feature_support(rig.host()));
        assert!(rig.error().starts_with(message));
    }
    let rig = Rig::new();
    assert!(rig.app.check_feature_support(rig.host()));
}

#[test]
fn user_config_is_replaced_and_announced() {
    let mut rig = Rig::new();
    rig.fake.module_count = 1;
    assert!(rig.boot(b""));
    assert!(rig.app.init_user_config(rig.host()));
    let open = rig.fake.open_files.get();
    rig.fake.seen.take();
    let config = rig.dir.path("config/dev");
    fs::create_dir_all(&config).unwrap();
    fs::write(format!("{config}/user_keys.cfg"), "x").unwrap();
    assert!(rig.app.init_user_config(rig.host()));
    let user = rig.dir.path("data/open-hpl/Amnesia/local_resources/");
    assert_eq!(
        *rig.fake.seen.borrow(),
        [
            "store 1 none".to_string(),
            format!("delete {config}/user_settings.cfg"),
            "store 2 none".into(),
            format!("delete {config}/user_keys.cfg"),
            format!("new config/default_user_settings.cfg alt={user}"),
            format!("locate {config}/user_settings.cfg"),
            format!("store 1 {config}/user_settings.cfg"),
            format!("new {config}/user_keys.cfg alt="),
            format!("store 2 {config}/user_keys.cfg"),
            "message 0 3 0x0".into(),
        ]
    );
    assert_eq!(rig.fake.open_files.get(), open);
}

#[test]
fn unreadable_user_keys_fail_the_user_config() {
    let mut rig = Rig::new();
    assert!(rig.boot(b""));
    rig.fake.unreadable = vec!["default_user_keys_sdl2.cfg"];
    let open = rig.fake.open_files.get();
    assert!(!rig.app.init_user_config(rig.host()));
    assert_eq!(rig.error(), "Failed to load config file!");
    assert_eq!(rig.fake.open_files.get(), open + 1);
}

#[test]
fn save_config_writes_main_then_user_files() {
    let mut rig = Rig::new().set("Main.ShowPreMenu", "false");
    rig.fake.module_count = 1;
    assert!(rig.boot(b""));
    let settings = rig
        .dir
        .path("config/open-hpl/Amnesia/Main/main_settings.cfg");
    let main = [
        "handler save".to_string(),
        "message 0 0 0x0".into(),
        "set main_settings.cfg Main.ShowMenu=true".into(),
        "set main_settings.cfg Main.ShowPreMenu=false".into(),
        "set main_settings.cfg Main.UpdateLogActive=true".into(),
        format!("save {settings}"),
    ];
    rig.fake.seen.take();
    logged();
    rig.app.save_config(rig.host());
    assert_eq!(rig.fake.seen.take(), main);
    assert_eq!(logged(), " Saving main config.\n");

    assert!(rig.app.init_user_config(rig.host()));
    rig.fake.seen.take();
    rig.app.save_config(rig.host());
    let mut with_user = main.to_vec();
    with_user.insert(2, "message 0 1 0x0".into());
    with_user.push(format!(
        "save {}",
        rig.dir.path("config/dev/user_settings.cfg")
    ));
    with_user.push(format!("save {}", rig.dir.path("config/dev/user_keys.cfg")));
    assert_eq!(rig.fake.seen.take(), with_user);
    assert_eq!(logged(), " Saving main config.\n Saving user config.\n");
}

#[test]
fn path_ops_keep_existing_targets() {
    let dir = TempDir::new();
    let write = |name: &str| fs::write(dir.path(name), name).unwrap();
    let read = |name: &str| fs::read_to_string(dir.path(name)).unwrap();
    for name in ["old", "taken", "kept"] {
        write(name);
    }
    let wide = |name: &str| w(&dir.path(name));
    run_path_ops(
        &[
            PathOp::Mkdir(wide("a/b/")),
            PathOp::CreateIfMissing(wide("c/")),
            PathOp::MoveIfMissing(wide("old"), wide("a/new")),
            PathOp::MoveIfMissing(wide("taken"), wide("kept")),
            PathOp::MoveIfMissing(wide("absent"), wide("a/absent")),
        ],
        None,
    );
    assert_eq!(read("a/new"), "old");
    assert_eq!(
        (read("taken"), read("kept")),
        ("taken".into(), "kept".into())
    );
    assert!(Path::new(&dir.path("a/b")).is_dir() && Path::new(&dir.path("c")).is_dir());
    assert!(!Path::new(&dir.path("a/absent")).exists());
}

#[test]
fn parent_dir_needs_no_dot_in_the_path() {
    assert_eq!(parent_dir(b"/data/open-hpl/Amnesia"), b"/data/open-hpl");
    assert_eq!(
        parent_dir(b"/h/.local/open-hpl/Amnesia"),
        b"/h/.local/open-hpl"
    );
    assert_eq!(parent_dir(b"/data"), b"/");
    assert_eq!(parent_dir(b""), b"");
}

#[test]
fn legacy_saves_move_once() {
    let dir = TempDir::new();
    let home = dir.path("home");
    let legacy = format!("{home}/.frictionalgames/Amnesia");
    let target = dir.path("data/open-hpl/Amnesia");
    let migrate = [PathOp::Migrate(w(&format!("{target}/")))];
    fs::create_dir_all(&legacy).unwrap();
    fs::write(format!("{legacy}/save"), "first").unwrap();
    logged();
    run_path_ops(&migrate, Some(home.as_bytes()));
    assert!(logged().starts_with("Migrated legacy"));
    fs::create_dir_all(&legacy).unwrap();
    fs::write(format!("{legacy}/save"), "second").unwrap();
    run_path_ops(&migrate, Some(home.as_bytes()));
    assert_eq!(logged(), "");
    assert_eq!(
        fs::read_to_string(format!("{target}/save")).unwrap(),
        "first"
    );
    assert!(Path::new(&legacy).exists());
}

unsafe extern "C" fn collect(ctx: *mut c_void, _: u32, p: *const c_void, n: usize) {
    unsafe { (*ctx.cast::<Vec<(usize, usize)>>()).push((p.addr(), n)) };
}

#[test]
fn every_text_and_flag_is_served() {
    let rig = Rig::new();
    assert!(rig.boot(b""));
    let mut got: Vec<(usize, usize)> = vec![];
    let ctx = (&raw mut got).cast();
    let ids = (0..=7).chain(20..=30);
    for id in ids.clone() {
        rig.app.send_text(id, Out { emit: collect, ctx });
    }
    rig.app.send_text(99, Out { emit: collect, ctx });
    assert_eq!(got.len(), ids.count());
    assert!(got.iter().all(|&(_, n)| n > 0));
    assert_eq!(got[0].1, "Error occured".len());
    assert_eq!(got[6].1, "dev_user".len());
    assert_eq!(got[8].1, "Amnesia - The Dark Descent -".len());
    assert!(rig.app.flag(0) && !rig.app.flag(1) && rig.app.flag(2) && !rig.app.flag(9));
}
