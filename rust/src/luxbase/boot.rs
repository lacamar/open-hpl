//! `cLuxBase` boot and shutdown order: `Init`, `InitEngine`, `InitGame`, `Exit`. Rust owns the
//! order of every step, every config read and the module / loader / container tables; the engine
//! calls (statics, engine creation, module construction) come back as host ops (`bop`).

use super::app::{App, Dirs, dump};
use super::base::{self, StartMode};
use super::cfg::Cfg;
use super::ffi::{Arg, Call, CfgHost, Emit, Host, MainNums, Out, af, ai, astr};
use std::ffi::c_void;
use std::sync::{Mutex, PoisonError};

pub mod bop {
    pub const INIT_BEGIN: u32 = 200;
    pub const STEP_PARSE: u32 = 201;
    pub const LOG_VERSION: u32 = 202;
    pub const SERIAL: u32 = 203;
    pub const LOG_NEWLINE: u32 = 204;
    pub const STEP_ENGINE: u32 = 205;
    pub const STEP_GAME: u32 = 206;
    pub const HEADLESS: u32 = 207;
    pub const FLAGS: u32 = 208;
    pub const START_PRE: u32 = 209;
    pub const START_MENU: u32 = 210;
    pub const START_DIRECT: u32 = 211;
    pub const LOCK_INPUT: u32 = 212;
    pub const RELATIVE_MOUSE: u32 = 213;
    pub const START_GAME: u32 = 214;
    pub const INIT_OVER: u32 = 215;
    pub const EXIT_GAME: u32 = 216;
    pub const MODULE_COUNT: u32 = 217;
    pub const DELETE_MODULE: u32 = 218;
    pub const EXIT_END: u32 = 219;
    pub const RUN: u32 = 220;
    pub const RESET: u32 = 221;
    pub const MODULE_MESSAGE: u32 = 222;

    pub const E_VARS: u32 = 240;
    pub const E_SOUND: u32 = 241;
    pub const E_STATIC_A: u32 = 242;
    pub const E_STATIC_SSAO: u32 = 243;
    pub const E_GBUFFER: u32 = 244;
    pub const E_STATIC_MISC: u32 = 245;
    pub const E_CREATE: u32 = 246;
    pub const E_VSYNC: u32 = 247;
    pub const E_GAMMA: u32 = 248;
    pub const E_LIMIT_FPS: u32 = 249;
    pub const E_WAIT_FOCUS: u32 = 250;
    pub const E_MATERIAL: u32 = 251;
    pub const E_VOLUME: u32 = 252;
    pub const E_RESOURCES: u32 = 253;
    pub const E_SURFACE: u32 = 254;
    pub const E_LANGUAGE_BEGIN: u32 = 255;
    pub const E_LANGUAGE: u32 = 256;
    pub const E_FASTLOAD: u32 = 257;
    pub const E_SOUND_DEVICE: u32 = 258;
    pub const Q_DEFAULT_LANG: u32 = 259;
    pub const Q_GAME_NAME: u32 = 260;
    pub const Q_CURRENT_LANG: u32 = 261;
    pub const Q_RENDERER: u32 = 262;
    pub const Q_COLOR: u32 = 263;

    pub const G_HUD: u32 = 270;
    pub const G_FONT: u32 = 271;
    pub const G_CONTAINERS: u32 = 272;
    pub const G_MODULE: u32 = 273;
    pub const G_ACHIEVEMENTS: u32 = 274;
    pub const G_ACHIEVEMENT: u32 = 275;
    pub const G_ACHIEVEMENTS_END: u32 = 276;
    pub const G_RESET: u32 = 277;
    pub const G_LOADER: u32 = 278;
    pub const G_MESSAGE: u32 = 279;

    pub const CFG_NEW: u32 = 290;
    pub const CFG_LOAD: u32 = 291;
    pub const CFG_SAVE: u32 = 292;
    pub const CFG_LOCATION: u32 = 293;
    pub const CFG_DELETE: u32 = 294;
    pub const CFG_STORE: u32 = 295;
    pub const CONFIG_HANDLER_LOAD: u32 = 296;
    pub const CONFIG_HANDLER_PTEST: u32 = 297;
    pub const CONFIG_HANDLER_SAVE: u32 = 298;
    pub const CONFIG_HANDLER_DELETE: u32 = 299;
    pub const SET_UPDATE_LOG_ACTIVE: u32 = 300;
    pub const UPDATE_LOG_ACTIVE: u32 = 301;
    pub const FILE_BROWSER: u32 = 302;
    pub const LOG_FILES: u32 = 303;
    pub const GRAPHICS_CAPS: u32 = 304;
    pub const WARN: u32 = 305;
    pub const DUMP: u32 = 306;

    pub const CFG_VALUE: u32 = 320;
}

pub const FLAG_DEBUG_WINDOW: i64 = 1;
pub const FLAG_FULLSCREEN: i64 = 2;

pub const CONTAINERS: [&[u8]; 6] = [
    b"PreMenu",
    b"MainMenu",
    b"Inventory",
    b"Journal",
    b"Credits",
    b"LoadScreen",
];

const GLOBAL: &[u8] = b"";
const DEFAULT: &[u8] = b"Default";

/// Modules in creation order: (module id of the host switch, updater container; empty = global).
pub const MODULES_BEFORE_ACHIEVEMENTS: [(i64, &[u8]); 19] = [
    (0, GLOBAL),
    (1, GLOBAL),
    (2, GLOBAL),
    (3, GLOBAL),
    (4, GLOBAL),
    (5, DEFAULT),
    (6, DEFAULT),
    (7, DEFAULT),
    (8, DEFAULT),
    (9, DEFAULT),
    (10, DEFAULT),
    (11, DEFAULT),
    (12, DEFAULT),
    (13, DEFAULT),
    (14, DEFAULT),
    (15, DEFAULT),
    (16, DEFAULT),
    (17, DEFAULT),
    (18, DEFAULT),
];

pub const MODULES_AFTER_ACHIEVEMENTS: [(i64, &[u8]); 7] = [
    (19, b"PreMenu"),
    (20, b"MainMenu"),
    (21, b"Inventory"),
    (22, b"Journal"),
    (23, b"Credits"),
    (24, b"DemoEnd"),
    (25, b"LoadScreen"),
];

pub const ENTITY_LOADERS: [&[u8]; 22] = [
    b"StaticProp",
    b"Object",
    b"SwingDoor",
    b"Lever",
    b"Wheel",
    b"Lamp",
    b"Photocell",
    b"MoveObject",
    b"Item",
    b"Chest",
    b"LevelDoor",
    b"Button",
    b"OilBarrel",
    b"EmotionStone",
    b"NPC",
    b"MultiSlider",
    b"CritterBug",
    b"CritterSpider",
    b"Enemy_Grunt",
    b"Enemy_WaterLurker",
    b"Enemy_ManPig",
    b"CommentaryIcon",
];

pub const AREA_LOADERS: [&[u8]; 13] = [
    b"PlayerStart",
    b"PathNode",
    b"PosNode",
    b"Script",
    b"Flashback",
    b"Ladder",
    b"Liquid",
    b"Sticky",
    b"Insanity",
    b"Examine",
    b"Sign",
    b"SlimeDamage",
    b"Rope",
];

pub const MSG_LOAD_FONTS: i64 = 0;
pub const MSG_LOAD_MAIN_CONFIG: i64 = 1;

/// `eDeferredGBuffer_32Bit`.
const GBUFFER_32BIT: i32 = 0;

fn b(v: bool) -> i64 {
    i64::from(v)
}

/// `Init`.
pub(super) fn init(app: &App, h: Host, cmd: &[u8]) -> bool {
    h.go(bop::INIT_BEGIN, &[]);
    app.parse_command_line(h, cmd);
    if !app.init_app(h) || !app.init_main_config(h) {
        return false;
    }
    h.go(bop::LOG_VERSION, &[]);
    if !h.b(bop::SERIAL, &[]) {
        return app.fail(&base::w("Serial key needed to run game!\n"));
    }
    h.go(bop::LOG_NEWLINE, &[]);
    if !h.b(bop::STEP_ENGINE, &[]) || !app.check_feature_support(h) || !h.b(bop::STEP_GAME, &[]) {
        return false;
    }
    h.go(bop::HEADLESS, &[]);
    let flags = h.i(bop::FLAGS, &[]);
    let (show_pre_menu, show_menu) = app.with(|s| (s.main.show_pre_menu, s.main.show_menu));
    match base::start_mode(show_pre_menu, show_menu) {
        StartMode::PreMenu => {
            h.go(bop::START_PRE, &[]);
        }
        StartMode::Menu => {
            h.go(bop::START_MENU, &[]);
        }
        StartMode::Direct => {
            h.go(bop::START_DIRECT, &[]);
            if !app.init_user_config(h) {
                return false;
            }
            if let Some(lock) = base::direct_start_input(
                flags & FLAG_DEBUG_WINDOW != 0,
                flags & FLAG_FULLSCREEN != 0,
            ) {
                if lock {
                    h.go(bop::LOCK_INPUT, &[]);
                }
                h.go(bop::RELATIVE_MOUSE, &[]);
            }
            h.go(bop::START_GAME, &[]);
        }
    }
    h.go(bop::INIT_OVER, &[]);
    true
}

/// `InitEngine`; `n` are the config handler's numbers.
pub(super) fn init_engine(h: Host, n: &MainNums) -> bool {
    let mut main = CfgHost { h, base: 0 };
    let name = h.go(bop::Q_GAME_NAME, &[]).bytes;
    let renderer = h.go(bop::Q_RENDERER, &[]).bytes;
    let color = h.go(bop::Q_COLOR, &[]).bytes;
    h.go(
        bop::E_VARS,
        &[
            ai(i64::from(n.screen_width)),
            ai(i64::from(n.screen_height)),
            ai(i64::from(n.display)),
            ai(b(n.fullscreen)),
            af(n.paper_white),
            af(n.peak_nits),
            astr(&renderer),
            astr(&color),
            astr(&name),
        ],
    );
    h.go(
        bop::E_SOUND,
        &[
            ai(i64::from(n.sound_dev_id)),
            ai(i64::from(n.max_sound_channels)),
            ai(i64::from(n.sound_stream_buffers)),
            ai(i64::from(n.sound_stream_buffer_size)),
        ],
    );
    h.go(
        bop::E_STATIC_A,
        &[
            ai(i64::from(n.shadow_quality)),
            ai(i64::from(n.shadow_res)),
            ai(i64::from(n.parallax_quality)),
            ai(b(n.parallax_enabled)),
            ai(i64::from(n.gui_scale)),
            ai(b(n.refraction)),
        ],
    );
    h.go(
        bop::E_STATIC_SSAO,
        &[
            ai(if n.ssao_resolution == 0 { 2 } else { 1 }),
            ai(i64::from(n.ssao_samples)),
            ai(b(n.ssao_active)),
        ],
    );
    let gbuffer = main.int(b"Graphics", b"GBufferType", GBUFFER_32BIT);
    let textures = main.int(b"Graphics", b"NumOfGBufferTextures", 3);
    h.go(
        bop::E_GBUFFER,
        &[ai(i64::from(gbuffer)), ai(i64::from(textures))],
    );
    h.go(
        bop::E_STATIC_MISC,
        &[
            ai(b(n.edge_smooth)),
            ai(b(n.occlusion_test_lights)),
            ai(b(n.force_sm34_off)),
            ai(b(n.force_cache)),
        ],
    );
    h.go(bop::E_CREATE, &[]);
    h.go(bop::E_VSYNC, &[ai(b(n.vsync)), ai(b(n.adaptive_vsync))]);
    let gamma = main.float(b"Graphics", b"Gamma", 1.0);
    h.go(bop::E_GAMMA, &[af(gamma)]);
    let limit = main.bool(b"Engine", b"LimitFPS", false);
    h.go(bop::E_LIMIT_FPS, &[ai(b(limit))]);
    let wait = main.bool(b"Engine", b"SleepWhenOutOfFocus", true);
    h.go(bop::E_WAIT_FOCUS, &[ai(b(wait))]);
    h.go(
        bop::E_MATERIAL,
        &[
            ai(i64::from(n.texture_quality)),
            ai(i64::from(n.texture_filter)),
            af(n.texture_anisotropy),
        ],
    );
    let volume = main.float(b"Sound", b"Volume", 1.0);
    h.go(bop::E_VOLUME, &[af(volume)]);
    h.go(bop::E_RESOURCES, &[]);
    h.go(bop::E_SURFACE, &[]);
    h.go(bop::E_LANGUAGE_BEGIN, &[]);
    let default_lang = h.go(bop::Q_DEFAULT_LANG, &[]).bytes;
    let lang = main.string(b"Main", b"StartLanguage", &default_lang);
    h.go(bop::E_LANGUAGE, &[astr(&lang)]);
    h.go(bop::E_FASTLOAD, &[]);
    h.go(bop::E_SOUND_DEVICE, &[]);
    true
}

/// `InitGame`.
pub(super) fn init_game(h: Host) -> bool {
    h.go(bop::G_HUD, &[]);
    let lang = h.go(bop::Q_CURRENT_LANG, &[]).bytes;
    h.go(bop::G_FONT, &[astr(base::default_font(&lang).as_bytes())]);
    let names: Vec<_> = CONTAINERS.iter().map(|c| astr(c)).collect();
    h.go(bop::G_CONTAINERS, &names);
    for (id, container) in MODULES_BEFORE_ACHIEVEMENTS {
        h.go(bop::G_MODULE, &[ai(id), astr(container)]);
    }
    if h.b(bop::G_ACHIEVEMENTS, &[]) {
        for (id, name) in base::ACHIEVEMENTS {
            h.go(
                bop::G_ACHIEVEMENT,
                &[ai(i64::from(id)), astr(name.as_bytes())],
            );
        }
        h.go(bop::G_ACHIEVEMENTS_END, &[]);
    }
    for (id, container) in MODULES_AFTER_ACHIEVEMENTS {
        h.go(bop::G_MODULE, &[ai(id), astr(container)]);
    }
    h.go(bop::G_RESET, &[]);
    for (i, key) in (0..).zip(ENTITY_LOADERS) {
        h.go(bop::G_LOADER, &[ai(0), ai(i), astr(key)]);
    }
    for (i, key) in (0..).zip(AREA_LOADERS) {
        h.go(bop::G_LOADER, &[ai(1), ai(i), astr(key)]);
    }
    h.go(bop::G_MESSAGE, &[ai(MSG_LOAD_FONTS)]);
    h.go(bop::G_MESSAGE, &[ai(MSG_LOAD_MAIN_CONFIG)]);
    true
}

/// `Exit`.
pub(super) fn exit(app: &App, h: Host) {
    let save = app.with(|s| s.main.save_config_at_exit);
    dump(h, &format!("exit begin saveAtExit={}", u8::from(save)));
    if save {
        app.save_config(h);
    }
    h.go(bop::EXIT_GAME, &[]);
    for i in 0..h.i(bop::MODULE_COUNT, &[]) {
        h.go(bop::DELETE_MODULE, &[ai(i)]);
    }
    app.exit_config(h);
    h.go(bop::EXIT_END, &[]);
}

pub(super) fn module_message(h: Host, msg: i64, data: *const u8) {
    for i in 0..h.i(bop::MODULE_COUNT, &[]) {
        h.go(
            bop::MODULE_MESSAGE,
            &[ai(i), ai(msg), Arg { p: data, ..ai(0) }],
        );
    }
}

pub(super) static APP: App = App::new();
static BOOT_CALL: Mutex<Option<Call>> = Mutex::new(None);

fn boot_host() -> Option<Host> {
    let call = *BOOT_CALL.lock().unwrap_or_else(PoisonError::into_inner);
    call.map(|call| Host {
        ctx: std::ptr::null_mut(),
        call,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_lux_boot_host(call: Option<Call>) {
    *BOOT_CALL.lock().unwrap_or_else(PoisonError::into_inner) = call;
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn ohpl_lux_init(cmd: *const u8, n: usize) -> bool {
    APP.with(|s| s.dirs = Dirs::from_env());
    boot_host().is_some_and(|h| init(&APP, h, crate::luxmap::mhost::slice_of(cmd, n)))
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_lux_exit() {
    if let Some(h) = boot_host() {
        exit(&APP, h);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_lux_init_user_config() -> bool {
    boot_host().is_some_and(|h| APP.init_user_config(h))
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_lux_save_config() {
    if let Some(h) = boot_host() {
        APP.save_config(h);
    }
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn ohpl_lux_text(which: u32, emit: Emit, ctx: Ctx) {
    APP.send_text(which, Out { emit, ctx });
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_lux_flag(which: u32) -> bool {
    APP.flag(which)
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_lux_run() {
    if let Some(h) = boot_host() {
        h.go(bop::RUN, &[]);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_lux_reset() {
    if let Some(h) = boot_host() {
        h.go(bop::RESET, &[]);
    }
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn ohpl_lux_module_message(msg: i32, data: *mut c_void) {
    if let Some(h) = boot_host() {
        module_message(h, i64::from(msg), data.cast());
    }
}

type Ctx = *mut c_void;

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn ohpl_ga13b_init_engine(
    ctx: Ctx,
    call: super::ffi::Call,
    nums: *const MainNums,
) -> bool {
    // SAFETY: `nums` is null or points to the config handler's numbers for the whole call.
    unsafe { nums.as_ref() }.is_some_and(|n| init_engine(Host { ctx, call }, n))
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn ohpl_ga13b_init_game(ctx: Ctx, call: super::ffi::Call) -> bool {
    init_game(Host { ctx, call })
}
