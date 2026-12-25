use super::base::{self, AppVars, CmdLine, MainVars, PathOp, cat, narrow, w, wide};
use super::boot::{bop, module_message};
use super::cfg::Cfg;
use super::ffi::{CfgHost, Host, Out, ab, ai, astr, aw};
use crate::backend::sdl::fs;
use crate::hplmap::abi::{LogKind, engine_log};
use crate::platform::{Kind, SystemEnv, special_path};
use std::ffi::OsStr;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::sync::{Mutex, PoisonError};

pub(super) const BUILD_USER_RESOURCES: i64 = 1;
pub(super) const BUILD_DEMO: i64 = 2;
pub(super) const BUILD_KEEP_PTEST_CONFIG: i64 = 4;

const CAPS_MAX_DRAW_BUFFERS: i64 = 13;
const CAPS_PACKED_DEPTH_STENCIL: i64 = 14;
const CAPS_SHADER_MODEL_2: i64 = 17;

const MESSAGE_SAVE_MAIN_CONFIG: i64 = 0;
const MESSAGE_SAVE_USER_CONFIG: i64 = 1;
const MESSAGE_LOAD_USER_CONFIG: i64 = 3;

#[derive(Clone, Copy)]
pub(super) enum Slot {
    Main,
    User,
    UserKeys,
    Game,
    Menu,
    Demo,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct File(i64);

impl File {
    fn open(h: Host, path: &[u32], alt_dir: &[u32]) -> Self {
        Self(h.i(bop::CFG_NEW, &[aw(path), aw(alt_dir)]))
    }

    fn load(self, h: Host) -> bool {
        h.b(bop::CFG_LOAD, &[ai(self.0)])
    }

    fn save(self, h: Host) {
        h.go(bop::CFG_SAVE, &[ai(self.0)]);
    }

    fn delete(self, h: Host) {
        h.go(bop::CFG_DELETE, &[ai(self.0)]);
    }

    fn values(self, h: Host) -> CfgHost {
        CfgHost {
            h: Host {
                ctx: std::ptr::with_exposed_provenance_mut(self.0 as usize),
                call: h.call,
            },
            base: bop::CFG_VALUE,
        }
    }
}

pub(super) struct InitFiles<'a> {
    h: Host,
    cmd: &'a CmdLine,
    user_dir: &'a [u32],
    init: Option<File>,
    defaults: Option<File>,
}

impl<'a> InitFiles<'a> {
    fn new(h: Host, cmd: &'a CmdLine, user_dir: &'a [u32]) -> Self {
        Self {
            h,
            cmd,
            user_dir,
            init: None,
            defaults: None,
        }
    }

    pub(super) fn load_init(&mut self) -> Option<CfgHost> {
        let file = File::open(self.h, &self.cmd.init_file, self.user_dir);
        self.init = Some(file);
        file.load(self.h).then(|| file.values(self.h))
    }

    pub(super) fn load_defaults(&mut self) -> Option<CfgHost> {
        let file = File::open(self.h, &self.cmd.default_init, &[]);
        self.defaults = Some(file);
        file.load(self.h).then(|| file.values(self.h))
    }

    pub(super) fn warn(&self, text: &[u32]) {
        self.h.go(bop::WARN, &[aw(text)]);
    }
}

impl Drop for InitFiles<'_> {
    fn drop(&mut self) {
        for file in [self.init, self.defaults].into_iter().flatten() {
            file.delete(self.h);
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Dirs {
    pub(super) home: Option<Vec<u8>>,
    pub(super) data: Vec<u8>,
    pub(super) config: Vec<u8>,
    pub(super) state: Vec<u8>,
}

impl Dirs {
    pub(super) fn from_env() -> Option<Self> {
        Some(Self {
            home: std::env::var_os("HOME").map(OsStringExt::into_vec),
            data: special_path(&SystemEnv, Kind::DataHome)?,
            config: special_path(&SystemEnv, Kind::ConfigHome)?,
            state: special_path(&SystemEnv, Kind::StateHome)?,
        })
    }
}

fn os(p: &[u8]) -> &OsStr {
    OsStr::from_bytes(p)
}

fn text(s: &[u32]) -> String {
    lossy(&narrow(s))
}

fn lossy(s: &[u8]) -> String {
    String::from_utf8_lossy(s).into_owned()
}

fn log(line: &str) {
    engine_log(LogKind::Log, line.as_bytes());
}

pub(super) fn parent_dir(path: &[u8]) -> &[u8] {
    std::path::Path::new(os(path))
        .parent()
        .map_or(b"", |p| p.as_os_str().as_bytes())
}

fn migrate_legacy(home: &[u8], new_dir: &[u8]) {
    let new_dir = new_dir.strip_suffix(b"/").unwrap_or(new_dir);
    let parent = parent_dir(new_dir);
    if !fs::folder_exists(parent) {
        fs::create_folder(parent);
    }
    let old_dir = [home, b"/.frictionalgames/Amnesia"].concat();
    let exists = |p: &[u8]| std::path::Path::new(os(p)).exists();
    if !exists(&old_dir) || exists(new_dir) {
        return;
    }
    let (from, to) = (lossy(&old_dir), lossy(new_dir));
    match std::fs::rename(os(&old_dir), os(new_dir)) {
        Ok(()) => log(&format!(
            "Migrated legacy save/config directory '{from}' -> '{to}'\n"
        )),
        Err(e) => log(&format!(
            "Could not migrate legacy save/config directory '{from}' -> '{to}': {e} (starting fresh there instead)\n"
        )),
    }
}

pub(super) fn run_path_ops(ops: &[PathOp], home: Option<&[u8]>) {
    for op in ops {
        match op {
            PathOp::Migrate(to) => {
                if let Some(home) = home {
                    migrate_legacy(home, &narrow(to));
                }
            }
            PathOp::CreateIfMissing(dir) => {
                let dir = narrow(dir);
                if !fs::folder_exists(&dir) {
                    fs::create_folder(&dir);
                }
            }
            PathOp::Mkdir(dir) => {
                fs::create_folder(&narrow(dir));
            }
            PathOp::MoveIfMissing(from, to) => {
                let (from, to) = (narrow(from), narrow(to));
                if fs::file_exists(&from) && !fs::file_exists(&to) {
                    std::fs::rename(os(&from), os(&to)).ok();
                }
            }
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct State {
    pub(super) cmd: CmdLine,
    pub(super) dirs: Option<Dirs>,
    build: i64,
    user_dir: Vec<u32>,
    pub(super) vars: AppVars,
    base_save: Vec<u32>,
    base_config: Vec<u32>,
    base_state: Vec<u32>,
    crash_flag: Vec<u32>,
    first_start_flag: Vec<u32>,
    pub(super) main: MainVars,
    profile_name: Vec<u32>,
    profile_config: Vec<u32>,
    pub(super) error: Vec<u32>,
    files: [Option<File>; 6],
}

pub(super) struct App(Mutex<Option<State>>);

impl App {
    pub(super) const fn new() -> Self {
        Self(Mutex::new(None))
    }

    pub(super) fn with<R>(&self, f: impl FnOnce(&mut State) -> R) -> R {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        f(state.get_or_insert_default())
    }

    fn state(&self) -> State {
        self.with(|s| s.clone())
    }

    pub(super) fn fail(&self, message: &[u32]) -> bool {
        self.with(|s| s.error = message.to_vec());
        false
    }

    fn file(&self, slot: Slot) -> Option<File> {
        self.with(|s| s.files.get(slot as usize).copied().flatten())
    }

    fn store(&self, h: Host, slot: Slot, file: Option<File>) {
        self.with(|s| {
            if let Some(entry) = s.files.get_mut(slot as usize) {
                *entry = file;
            }
        });
        h.go(
            bop::CFG_STORE,
            &[ai(slot as i64), ai(file.map_or(0, |f| f.0))],
        );
    }

    fn close(&self, h: Host, slot: Slot) {
        if let Some(file) = self.file(slot) {
            self.store(h, slot, None);
            file.delete(h);
        }
    }

    pub(super) fn parse_command_line(&self, h: Host, cmd: &[u8]) {
        let cmd = base::parse_command_line(cmd);
        let build = h.i(bop::STEP_PARSE, &[ab(cmd.ptest), ab(cmd.hard_mode)]);
        self.with(|s| {
            s.cmd = cmd;
            s.build = build;
        });
    }

    pub(super) fn init_app(&self, h: Host) -> bool {
        dump(h, "step InitApp");
        let State {
            cmd, dirs, build, ..
        } = self.state();
        let Some(dirs) = dirs else {
            return self.fail(&w("HOME is not set"));
        };
        let personal = wide(&dirs.data);
        let user_dir = if build & BUILD_USER_RESOURCES != 0 {
            cat(&[&personal, &w(base::GAME_DIR), &w(base::RESOURCES_DIR)])
        } else {
            vec![]
        };
        let (vars, error) = base::init_app(&mut InitFiles::new(h, &cmd, &user_dir), &cmd);
        self.with(|s| {
            s.user_dir = user_dir;
            s.vars = vars.clone();
        });
        if let Some(error) = error {
            return self.fail(&error);
        }

        let headless = std::env::var_os("OPENHPL_HEADLESS_SOCKET").is_some();
        let plan = base::plan_paths(
            &personal,
            &wide(&dirs.config),
            &wide(&dirs.state),
            &vars.main_save_folder,
            &wide(&vars.custom_story_path),
            headless.then(std::process::id),
        );
        h.go(bop::FILE_BROWSER, &[aw(&plan.game_relative)]);
        run_path_ops(&plan.ops, dirs.home.as_deref());
        h.go(
            bop::LOG_FILES,
            &[aw(&plan.log_file), aw(&plan.update_log_file)],
        );
        self.with(|s| {
            s.base_save = plan.base_save;
            s.base_config = plan.base_config;
            s.base_state = plan.base_state;
            s.crash_flag = plan.crash_flag;
            s.first_start_flag = plan.first_start_flag;
        });
        dump_app(h, &self.state());
        true
    }

    pub(super) fn check_feature_support(&self, h: Host) -> bool {
        dump(h, "step CheckFeatureSupport");
        let caps = |which| h.i(bop::GRAPHICS_CAPS, &[ai(which)]) as i32;
        base::feature_error(
            caps(CAPS_SHADER_MODEL_2),
            caps(CAPS_MAX_DRAW_BUFFERS),
            caps(CAPS_PACKED_DEPTH_STENCIL),
        )
        .is_none_or(|m| self.fail(&w(m)))
    }

    fn load_settings(&self, h: Host, slot: Slot, default: &[u32], wanted: &[u32]) -> bool {
        let have_wanted = fs::file_exists(&narrow(wanted));
        let file = if have_wanted {
            File::open(h, wanted, &[])
        } else {
            File::open(h, default, &self.with(|s| s.user_dir.clone()))
        };
        if !file.load(h) {
            file.delete(h);
            return self.fail(&w("Failed to load config file!"));
        }
        if !have_wanted {
            h.go(bop::CFG_LOCATION, &[ai(file.0), aw(wanted)]);
        }
        self.store(h, slot, Some(file));
        true
    }

    fn load_data(&self, h: Host, slot: Slot, path: &[u32], alt_dir: &[u32], what: &str) -> bool {
        let file = File::open(h, path, alt_dir);
        self.store(h, slot, Some(file));
        file.load(h) || self.fail(&w(&format!("Failed to load {what} config file!")))
    }

    pub(super) fn init_main_config(&self, h: Host) -> bool {
        dump(h, "step InitMainConfig");
        let State {
            cmd,
            build,
            user_dir,
            vars,
            base_config,
            ..
        } = self.state();
        let settings = cat(&[&base_config, &w("main_settings.cfg")]);
        if !self.load_settings(h, Slot::Main, &vars.default_main_config, &settings) {
            return false;
        }
        let Some(file) = self.file(Slot::Main) else {
            return false;
        };
        let mut main = base::main_vars(&mut file.values(h));
        h.go(bop::SET_UPDATE_LOG_ACTIVE, &[ab(main.update_log_active)]);
        self.with(|s| s.main = main.clone());

        if !self.load_data(h, Slot::Game, &vars.game_config, &user_dir, "game")
            || !self.load_data(h, Slot::Menu, &vars.menu_config, &user_dir, "menu")
            || build & BUILD_DEMO != 0
                && !self.load_data(h, Slot::Demo, &vars.demo_config, &[], "demo")
        {
            return false;
        }

        h.go(bop::CONFIG_HANDLER_LOAD, &[]);
        if cmd.ptest && build & BUILD_KEEP_PTEST_CONFIG == 0 {
            main.show_menu = true;
            main.show_pre_menu = true;
            h.go(bop::CONFIG_HANDLER_PTEST, &[astr(b"english.lang")]);
        }
        dump(
            h,
            &format!(
                "main saveAtExit={} exitMenu={} preMenu={} menu={} profile={}",
                u8::from(main.save_config_at_exit),
                u8::from(main.exit_menu_directly),
                u8::from(main.show_pre_menu),
                u8::from(main.show_menu),
                text(&main.default_profile_name)
            ),
        );
        self.with(|s| s.main = main);
        true
    }

    pub(super) fn init_user_config(&self, h: Host) -> bool {
        self.close(h, Slot::User);
        self.close(h, Slot::UserKeys);
        let State {
            vars,
            profile_name,
            profile_config,
            ..
        } = self.state();
        if profile_name.is_empty() {
            return false;
        }
        let wanted = |name: &str| cat(&[&profile_config, &w(name)]);
        if !self.load_settings(
            h,
            Slot::User,
            &vars.default_user_config,
            &wanted("user_settings.cfg"),
        ) || !self.load_settings(
            h,
            Slot::UserKeys,
            &vars.default_user_key_config,
            &wanted("user_keys.cfg"),
        ) {
            return false;
        }
        module_message(h, MESSAGE_LOAD_USER_CONFIG, std::ptr::null());
        true
    }

    pub(super) fn exit_config(&self, h: Host) {
        dump(h, "step ExitConfig");
        h.go(bop::CONFIG_HANDLER_DELETE, &[]);
        log(" Deleting config files.\n");
        for slot in [
            Slot::Main,
            Slot::User,
            Slot::UserKeys,
            Slot::Game,
            Slot::Menu,
            Slot::Demo,
        ] {
            self.close(h, slot);
        }
    }

    pub(super) fn save_config(&self, h: Host) {
        let Some(file) = self.file(Slot::Main) else {
            return;
        };
        let user = self.file(Slot::User);
        h.go(bop::CONFIG_HANDLER_SAVE, &[]);
        module_message(h, MESSAGE_SAVE_MAIN_CONFIG, std::ptr::null());
        if user.is_some() {
            module_message(h, MESSAGE_SAVE_USER_CONFIG, std::ptr::null());
        }
        let (show_menu, show_pre_menu) = self.with(|s| (s.main.show_menu, s.main.show_pre_menu));
        let mut main = file.values(h);
        main.set_bool(b"Main", b"ShowMenu", show_menu);
        main.set_bool(b"Main", b"ShowPreMenu", show_pre_menu);
        main.set_bool(
            b"Main",
            b"UpdateLogActive",
            h.b(bop::UPDATE_LOG_ACTIVE, &[]),
        );
        log(" Saving main config.\n");
        file.save(h);
        if let Some(user) = user {
            log(" Saving user config.\n");
            user.save(h);
            if let Some(keys) = self.file(Slot::UserKeys) {
                keys.save(h);
            }
        }
    }

    pub(super) fn set_profile(&self, name: &[u32], config_dir: &[u32], ops: &[PathOp]) {
        run_path_ops(ops, None);
        self.with(|s| {
            s.profile_name = name.to_vec();
            s.profile_config = config_dir.to_vec();
        });
    }

    pub(super) fn send_text(&self, which: u32, out: Out) {
        let s = self.state();
        let v = &s.vars;
        match which {
            0 => out.wide(0, &base::error_text(&s.error)),
            1 => out.wide(0, &s.user_dir),
            2 => out.wide(0, &s.base_save),
            3 => out.wide(0, &s.base_config),
            4 => out.wide(0, &s.base_state),
            5 => out.wide(0, &s.first_start_flag),
            6 => out.wide(0, &s.main.default_profile_name),
            7 => out.wide(0, &v.pre_menu_config),
            20 => out.bytes(0, &v.game_name),
            21 => out.bytes(0, &v.resource_config),
            22 => out.bytes(0, &v.material_config),
            23 => out.bytes(0, &v.default_base_language),
            24 => out.bytes(0, &v.default_game_language),
            25 => out.bytes(0, &v.base_language_folder),
            26 => out.bytes(0, &v.game_language_folder),
            27 => out.bytes(0, &v.custom_story_path),
            28 => out.bytes(0, &v.start_map_file),
            29 => out.bytes(0, &v.start_map_folder),
            30 => out.bytes(0, &v.start_map_pos),
            _ => {}
        }
    }

    pub(super) fn flag(&self, which: u32) -> bool {
        self.with(|s| match which {
            0 => s.main.show_menu,
            1 => s.main.exit_menu_directly,
            2 => s.vars.allow_hardmode,
            _ => false,
        })
    }
}

pub(super) fn dump(h: Host, line: &str) {
    h.go(bop::DUMP, &[astr(line.as_bytes())]);
}

fn dump_app(h: Host, s: &State) {
    let v = &s.vars;
    dump(
        h,
        &format!(
            "app saveFolder={} userCfg={} userKeys={} mainCfg={} gameCfg={} menuCfg={} preMenuCfg={} demoCfg={}",
            text(&v.main_save_folder),
            text(&v.default_user_config),
            text(&v.default_user_key_config),
            text(&v.default_main_config),
            text(&v.game_config),
            text(&v.menu_config),
            text(&v.pre_menu_config),
            text(&v.demo_config)
        ),
    );
    dump(
        h,
        &format!(
            "app resources={} materials={} baseLang={} gameLang={} baseLangFolder={} gameLangFolder={} story={} name={} hard={}",
            lossy(&v.resource_config),
            lossy(&v.material_config),
            lossy(&v.default_base_language),
            lossy(&v.default_game_language),
            lossy(&v.base_language_folder),
            lossy(&v.game_language_folder),
            lossy(&v.custom_story_path),
            lossy(&v.game_name),
            u8::from(v.allow_hardmode)
        ),
    );
    dump(
        h,
        &format!(
            "app start={}/{}/{} base={}/{}/{} flags={}/{}",
            lossy(&v.start_map_folder),
            lossy(&v.start_map_file),
            lossy(&v.start_map_pos),
            text(&s.base_save),
            text(&s.base_config),
            text(&s.base_state),
            text(&s.crash_flag),
            text(&s.first_start_flag)
        ),
    );
}
