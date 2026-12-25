#ifndef LUX_RUST_BASE_H
#define LUX_RUST_BASE_H

// C ABI of rust/src/luxbase/ffi.rs. Rust owns the order of every init / config / input / headless
// decision; the engine and game calls it needs come back through one callback
// call(ctx, op, args, nargs, ret). Op numbers are the Rust `op` module. Strings come back
// through ohpl_ga9_ret_bytes / ohpl_ga9_ret_wide or an emit callback (ctx, tag, ptr, len).

#include <cstddef>
#include <cstdint>
#include <string>

struct OhplGa9Arg
{
	int64_t i;
	float f;
	const unsigned char *p;
	size_t n;
};

struct OhplGa9Ret
{
	int64_t i;
	float f;
	double d;
	void *bytes;
	void *wide;
};

typedef void (*OhplGa9Call)(void *ctx, uint32_t op, const OhplGa9Arg *args, size_t nargs, OhplGa9Ret *ret);
typedef void (*OhplGa9Emit)(void *ctx, uint32_t tag, const void *p, size_t n);

struct OhplGa9Str
{
	const unsigned char *p;
	size_t n;
};

enum eOhplGa9Op
{
	eOhplGa9Op_CfgBool = 0,
	eOhplGa9Op_CfgInt = 1,
	eOhplGa9Op_CfgFloat = 2,
	eOhplGa9Op_CfgStr = 3,
	eOhplGa9Op_CfgStrW = 4,
	eOhplGa9Op_CfgSetBool = 5,
	eOhplGa9Op_CfgSetInt = 6,
	eOhplGa9Op_CfgSetFloat = 7,
	eOhplGa9Op_CfgSetStr = 8,
	eOhplGa9Op_Cfg2 = 16,
	eOhplGa9Op_RaiseFirstStart = 44,
	eOhplGa9Op_Gamma = 45,
	eOhplGa9Op_GBufferType = 46,
	eOhplGa9Op_NumGBuffer = 47,
	eOhplGa9Op_Volume = 48,
	eOhplGa9Op_LimitFps = 49,
	eOhplGa9Op_WaitFocus = 50,
	eOhplGa9Op_FirstStartFlag = 51,
	eOhplGa9Op_FileExistsW = 52,
	eOhplGa9Op_MapFolder = 53,
	eOhplGa9Op_LangClear = 54,
	eOhplGa9Op_LangFound = 55,
	eOhplGa9Op_LangAdd = 56,
	eOhplGa9Op_ActionCreate = 60,
	eOhplGa9Op_ActionClear = 61,
	eOhplGa9Op_ActionAdd = 62,
	eOhplGa9Op_ActionCount = 63,
	eOhplGa9Op_ActionType = 64,
	eOhplGa9Op_ActionInput = 65,
	eOhplGa9Op_MapLoaded = 120,
	eOhplGa9Op_RunScript = 121,
	eOhplGa9Op_SetGBuffer = 122,
	eOhplGa9Op_Deferred = 123,
	eOhplGa9Op_GBufferSize = 124,
	eOhplGa9Op_GBufferPixels = 126,
	eOhplGa9Op_MapName = 127,
	eOhplGa9Op_MapFile = 128,
	eOhplGa9Op_Body = 129,
	eOhplGa9Op_BodyValue = 130,
	eOhplGa9Op_Fps = 131,
	eOhplGa9Op_Occlusion = 132,
	eOhplGa9Op_SetOcclusion = 133,
	eOhplGa9Op_GpuTiming = 134,
	eOhplGa9Op_RenderJson = 135,
	eOhplGa9Op_SaveGame = 136,
	eOhplGa9Op_FileExists = 137,
	eOhplGa9Op_LoadGame = 138,
	eOhplGa9Op_Player = 139,
	eOhplGa9Op_Teleport = 140,
	eOhplGa9Op_HaveUserCfg = 141,
	eOhplGa9Op_DefaultProfile = 142,
	eOhplGa9Op_InitUserCfg = 143,
	eOhplGa9Op_EnterGame = 144,
	eOhplGa9Op_StartGame = 145,
	eOhplGa9Op_Camera = 146,
	eOhplGa9Op_CameraValue = 147,
	eOhplGa9Op_SetCameraPos = 148,
	eOhplGa9Op_SetPitch = 149,
	eOhplGa9Op_SetYaw = 150,
};

// Emit tags.
enum
{
	eOhplGa9Tag_MainLang = 1, eOhplGa9Tag_MainExt = 2, eOhplGa9Tag_MainRenderer = 3, eOhplGa9Tag_MainColor = 4,
	eOhplGa9Tag_StoryMapsFolder = 1, eOhplGa9Tag_StoryStartMap = 2, eOhplGa9Tag_StoryStartPos = 3, eOhplGa9Tag_StoryName = 4,
	eOhplGa9Tag_StoryAuthor = 5, eOhplGa9Tag_StoryImgFile = 6, eOhplGa9Tag_StoryExtraPrefix = 7,
	eOhplGa9Tag_StoryDefaultExtra = 8, eOhplGa9Tag_StoryError = 9,
	eOhplGa9Tag_StartFile = 1, eOhplGa9Tag_StartFolder = 2, eOhplGa9Tag_StartPos = 3,
	eOhplGa9Tag_ProfileSavePrevious = 20, eOhplGa9Tag_ProfileMainSave = 21,
	eOhplGa9Tag_ProfileSave = 23,
	eOhplGa9Tag_AmfpResources = 1, eOhplGa9Tag_AmfpMaterials = 2, eOhplGa9Tag_AmfpGameName = 3, eOhplGa9Tag_AmfpError = 4,
};

struct OhplGa9StartArgs
{
	OhplGa9Str file, folder, pos;
	bool has_story;
	OhplGa9Str story_map, story_folder, story_pos;
	OhplGa9Str def_file, def_folder, def_pos;
	bool ptest;
};

struct OhplGa9LangArgs
{
	OhplGa9Str name;
	bool force;
	OhplGa9Str current;
	bool has_story;
	OhplGa9Str story_root, story_prefix, story_default;
	OhplGa9Str game_folder, base_folder, default_game, default_base;
};

struct OhplGa9Action
{
	int32_t id;
	bool configurable;
	int32_t cat;
};

// First member of a Rust debug handle: the flags the C++ reads and writes directly.
struct OhplGa9DebugFlags
{
	bool show_fps, show_sound_playing, show_player_info, show_entity_info, show_debug_messages, show_error_messages;
	bool script_debug_on, inspection_mode, disable_flashbacks, draw_physics, reload_from_current_position;
	bool allow_quick_save, window_active, fast_forward, first_update_on_map;
	int32_t temp_count;
};


struct OhplGa9Debug;

// Boot order (rust/src/luxbase/boot.rs): Rust calls these ops in the order of cLuxBase init / exit.
enum eOhplGa13bOp
{
	eOhplGa13bOp_InitBegin = 200, eOhplGa13bOp_StepParse, eOhplGa13bOp_LogVersion, eOhplGa13bOp_Serial, eOhplGa13bOp_LogNewline,
	eOhplGa13bOp_StepEngine, eOhplGa13bOp_StepGame, eOhplGa13bOp_Headless, eOhplGa13bOp_Flags, eOhplGa13bOp_StartPre,
	eOhplGa13bOp_StartMenu, eOhplGa13bOp_StartDirect, eOhplGa13bOp_LockInput, eOhplGa13bOp_RelativeMouse, eOhplGa13bOp_StartGame,
	eOhplGa13bOp_InitOver, eOhplGa13bOp_ExitGame, eOhplGa13bOp_ModuleCount, eOhplGa13bOp_DeleteModule, eOhplGa13bOp_ExitEnd,
	eOhplGa13bOp_Run, eOhplGa13bOp_Reset, eOhplGa13bOp_ModuleMessage,
	eOhplGa13bOp_EVars = 240, eOhplGa13bOp_ESound, eOhplGa13bOp_EStaticA, eOhplGa13bOp_EStaticSsao, eOhplGa13bOp_EGBuffer,
	eOhplGa13bOp_EStaticMisc, eOhplGa13bOp_ECreate, eOhplGa13bOp_EVsync, eOhplGa13bOp_EGamma, eOhplGa13bOp_ELimitFps,
	eOhplGa13bOp_EWaitFocus, eOhplGa13bOp_EMaterial, eOhplGa13bOp_EVolume, eOhplGa13bOp_EResources, eOhplGa13bOp_ESurface,
	eOhplGa13bOp_ELanguageBegin, eOhplGa13bOp_ELanguage, eOhplGa13bOp_EFastload, eOhplGa13bOp_ESoundDevice,
	eOhplGa13bOp_QDefaultLang, eOhplGa13bOp_QGameName, eOhplGa13bOp_QCurrentLang, eOhplGa13bOp_QRenderer, eOhplGa13bOp_QColor,
	eOhplGa13bOp_GHud = 270, eOhplGa13bOp_GFont, eOhplGa13bOp_GContainers, eOhplGa13bOp_GModule, eOhplGa13bOp_GAchievements,
	eOhplGa13bOp_GAchievement, eOhplGa13bOp_GAchievementsEnd, eOhplGa13bOp_GReset, eOhplGa13bOp_GLoader, eOhplGa13bOp_GMessage,
	eOhplGa13bOp_CfgNew = 290, eOhplGa13bOp_CfgLoad, eOhplGa13bOp_CfgSave, eOhplGa13bOp_CfgLocation, eOhplGa13bOp_CfgDelete,
	eOhplGa13bOp_CfgStore, eOhplGa13bOp_ConfigHandlerLoad, eOhplGa13bOp_ConfigHandlerPTest, eOhplGa13bOp_ConfigHandlerSave,
	eOhplGa13bOp_ConfigHandlerDelete, eOhplGa13bOp_SetUpdateLogActive, eOhplGa13bOp_UpdateLogActive, eOhplGa13bOp_FileBrowser,
	eOhplGa13bOp_LogFiles, eOhplGa13bOp_GraphicsCaps, eOhplGa13bOp_Warn, eOhplGa13bOp_Dump,
	eOhplGa13bOp_CfgValue = 320,
};

enum eOhplGa13bFlag
{
	eOhplGa13bFlag_DebugWindow = 1, eOhplGa13bFlag_Fullscreen = 2,
};

enum eOhplLuxBuild
{
	eOhplLuxBuild_UserResources = 1, eOhplLuxBuild_Demo = 2, eOhplLuxBuild_KeepPTestConfig = 4,
};

enum eOhplLuxText
{
	eOhplLuxText_Error, eOhplLuxText_UserResourceDir, eOhplLuxText_BaseSave, eOhplLuxText_BaseConfig, eOhplLuxText_BaseState,
	eOhplLuxText_FirstStartFlag, eOhplLuxText_DefaultProfile, eOhplLuxText_PreMenuConfig,
	eOhplLuxText_GameName = 20, eOhplLuxText_Resources, eOhplLuxText_Materials, eOhplLuxText_DefaultBaseLanguage,
	eOhplLuxText_DefaultGameLanguage, eOhplLuxText_BaseLanguageFolder, eOhplLuxText_GameLanguageFolder, eOhplLuxText_CustomStoryPath,
	eOhplLuxText_StartMapFile, eOhplLuxText_StartMapFolder, eOhplLuxText_StartMapPos,
};

enum eOhplLuxFlag
{
	eOhplLuxFlag_ShowMenu, eOhplLuxFlag_ExitMenuDirectly, eOhplLuxFlag_AllowHardmode,
};

struct OhplA12bMainNums;

extern "C"
{
	bool ohpl_ga13b_init_engine(void *ctx, OhplGa9Call call, const OhplA12bMainNums *nums);
	bool ohpl_ga13b_init_game(void *ctx, OhplGa9Call call);
	void ohpl_lux_boot_host(OhplGa9Call call);
	bool ohpl_lux_init(const char *cmd, size_t n);
	void ohpl_lux_exit(void);
	bool ohpl_lux_init_user_config(void);
	void ohpl_lux_save_config(void);
	void ohpl_lux_text(uint32_t which, OhplGa9Emit emit, void *ectx);
	bool ohpl_lux_flag(uint32_t which);
	void ohpl_lux_run(void);
	void ohpl_lux_reset(void);
	void ohpl_lux_module_message(int32_t msg, void *data);
}

extern "C"
{
	void ohpl_ga9_ret_bytes(OhplGa9Ret *r, const unsigned char *p, size_t n);
	void ohpl_ga9_ret_wide(OhplGa9Ret *r, const uint32_t *p, size_t n);

	bool ohpl_ga9_custom_story(void *ctx, OhplGa9Call call, const uint32_t *root, size_t root_n, const unsigned char *default_lang, size_t lang_n, OhplGa9Emit emit, void *ectx);
	void ohpl_ga9_custom_story_save_path(const uint32_t *profile, size_t profile_n, const uint32_t *root, size_t root_n, OhplGa9Emit emit, void *ectx);
	void ohpl_ga9_resolve_start(void *ctx, OhplGa9Call call, const OhplGa9StartArgs *a, OhplGa9Emit emit, void *ectx);
	bool ohpl_ga9_load_language(void *ctx, OhplGa9Call call, const OhplGa9LangArgs *a, OhplGa9Emit emit, void *ectx);
	void ohpl_ga9_set_profile(OhplGa9Str prev, bool have_user_config, OhplGa9Str name, OhplGa9Str base_save, OhplGa9Str base_config, OhplGa9Emit emit, void *ectx);
	bool ohpl_ga9_profile_folder(OhplGa9Str base_save, OhplGa9Str name, bool exists, OhplGa9Emit emit, void *ectx);
	void ohpl_ga9_calc_gui_set_offset(float vx, float vy, float sx, float sy, float *out);
	int32_t ohpl_ga9_axis_from_name(const unsigned char *s, size_t n, bool *ok);

	uint64_t ohpl_in_new();
	void ohpl_in_free(uint64_t h);
	void ohpl_in_set_host(OhplGa9Call call);
	void ohpl_in_set_scripted(bool on);
	bool ohpl_in_dump_enabled(void);
	void ohpl_in_script_step(uint32_t step, bool roll_keys);
	void ohpl_in_dump_log(const unsigned char *p, size_t n);
	void ohpl_in_update(uint64_t h);
	void ohpl_in_post_render(uint64_t h);
	void ohpl_in_change_state(uint64_t h, int32_t state);
	int32_t ohpl_in_state(uint64_t h);
	void ohpl_in_load_user_config(uint64_t h);
	void ohpl_in_save_user_config(uint64_t h);
	void ohpl_in_smooth_reset(uint64_t h);
	void ohpl_in_smooth_push(uint64_t h, float x, float y, float *out);
	float ohpl_in_get(uint64_t h, int32_t which);
	void ohpl_in_set(uint64_t h, int32_t which, float v);

	size_t ohpl_ga9_action_count();
	bool ohpl_ga9_action(size_t index, OhplGa9Action *out, OhplGa9Emit emit, void *ectx);
	size_t ohpl_ga9_input_count();
	bool ohpl_ga9_input(size_t index, int32_t *value, int32_t *action, OhplGa9Emit emit, void *ectx);
	int32_t ohpl_ga9_action_by_name(const unsigned char *s, size_t n);
	int32_t ohpl_ga9_action_by_id(int32_t id);
	size_t ohpl_ga9_actions_by_category(int32_t cat, int32_t *out, size_t cap);
	size_t ohpl_ga9_default_inputs(int32_t id, int32_t *out, size_t cap);

	OhplGa9Debug *ohpl_ga9_debug_new();
	void ohpl_ga9_debug_free(OhplGa9Debug *d);
	OhplGa9DebugFlags *ohpl_ga9_debug_flags(OhplGa9Debug *d);
	void ohpl_ga9_debug_load_user_config(OhplGa9Debug *d, bool ptest, void *ctx, OhplGa9Call call);
	void ohpl_ga9_debug_save_user_config(OhplGa9Debug *d, void *ctx, OhplGa9Call call);
	void ohpl_ga9_debug_add_error(OhplGa9Debug *d, const uint32_t *p, size_t n);
	void ohpl_ga9_debug_add_message(OhplGa9Debug *d, const uint32_t *p, size_t n, bool check_duplicates);

	void ohpl_dbg_init(OhplGa9Debug *d);
	void ohpl_dbg_shutdown(OhplGa9Debug *d);
	void ohpl_dbg_on_start(OhplGa9Debug *d);
	void ohpl_dbg_update(OhplGa9Debug *d, float dt);
	void ohpl_dbg_reset(OhplGa9Debug *d);
	void ohpl_dbg_on_map_enter(OhplGa9Debug *d);
	void ohpl_dbg_on_map_leave(OhplGa9Debug *d);
	void ohpl_dbg_set_window_active(OhplGa9Debug *d, bool active);
	void ohpl_dbg_on_draw(OhplGa9Debug *d);
	void ohpl_dbg_render_solid(OhplGa9Debug *d);
	void ohpl_dbg_set_fast_forward(OhplGa9Debug *d, bool on);
	void ohpl_dbg_quick_reload(OhplGa9Debug *d);
	void ohpl_dbg_event(OhplGa9Debug *d, int32_t id, int32_t uv, int32_t val);
	int32_t ohpl_dbg_root(OhplGa9Debug *d, int32_t which);
	uint64_t ohpl_dbg_inspect(OhplGa9Debug *d);

	void ohpl_ga9_headless_register(OhplGa9Call call, bool amfp);
	void ohpl_ga9_amfp_init_config_file(const unsigned char *cmd, size_t n, OhplGa9Emit emit, void *ectx);
	bool ohpl_ga9_amfp_load_vars(void *ctx, OhplGa9Call call, bool loaded, const uint32_t *file, size_t n, OhplGa9Emit emit, void *ectx);
	void ohpl_ga9_amfp_text(int32_t kind, const unsigned char *name, size_t n, OhplGa9Emit emit, void *ectx);
}

// Adapters: lambdas as C callbacks, and argument / result helpers.
template <class F> struct OhplGa9CallOf
{
	static void Thunk(void *c, uint32_t op, const OhplGa9Arg *a, size_t na, OhplGa9Ret *r) { (*static_cast<F *>(c))(op, a, na, r); }
	static OhplGa9Call Fn() { return &Thunk; }
};

template <class F> struct OhplGa9EmitOf
{
	static void Thunk(void *c, uint32_t tag, const void *p, size_t n) { (*static_cast<F *>(c))(tag, p, n); }
	static OhplGa9Emit Fn() { return &Thunk; }
};

inline std::string OhplGa9GetS(const OhplGa9Arg &a) { return std::string((const char *)a.p, a.n); }
inline std::wstring OhplGa9GetW(const OhplGa9Arg &a) { return std::wstring((const wchar_t *)a.p, a.n); }
inline OhplGa9Str OhplGa9StrOf(const std::string &s) { OhplGa9Str r = {(const unsigned char *)s.data(), s.size()}; return r; }
inline OhplGa9Str OhplGa9StrOfW(const std::wstring &s) { OhplGa9Str r = {(const unsigned char *)s.data(), s.size()}; return r; }
inline void OhplGa9RetS(OhplGa9Ret *r, const std::string &s) { ohpl_ga9_ret_bytes(r, (const unsigned char *)s.data(), s.size()); }
inline void OhplGa9RetW(OhplGa9Ret *r, const std::wstring &s) { ohpl_ga9_ret_wide(r, (const uint32_t *)s.data(), s.size()); }
inline std::string OhplGa9EmitS(const void *p, size_t n) { return std::string((const char *)p, n); }
inline std::wstring OhplGa9EmitW(const void *p, size_t n) { return std::wstring((const wchar_t *)p, n); }

inline std::string LuxAppS(eOhplLuxText aText)
{
	std::string s;
	auto emit = [&](uint32_t, const void *p, size_t n) { s = OhplGa9EmitS(p, n); };
	ohpl_lux_text(aText, OhplGa9EmitOf<decltype(emit)>::Fn(), &emit);
	return s;
}

inline std::wstring LuxAppW(eOhplLuxText aText)
{
	std::wstring s;
	auto emit = [&](uint32_t, const void *p, size_t n) { s = OhplGa9EmitW(p, n); };
	ohpl_lux_text(aText, OhplGa9EmitOf<decltype(emit)>::Fn(), &emit);
	return s;
}

// cConfigFile as a Rust config host: runs ops 0..8 (get/set bool, int, float, string, wide string).
template <class C> inline bool OhplGa9CfgCall(C *c, uint32_t op, const OhplGa9Arg *a, OhplGa9Ret *r)
{
	if(op > eOhplGa9Op_CfgSetStr) return false;
	std::string sLevel = OhplGa9GetS(a[0]), sKey = OhplGa9GetS(a[1]);
	switch(op)
	{
	case eOhplGa9Op_CfgBool: r->i = c->GetBool(sLevel, sKey, a[2].i != 0); break;
	case eOhplGa9Op_CfgInt: r->i = c->GetInt(sLevel, sKey, (int)a[2].i); break;
	case eOhplGa9Op_CfgFloat: r->f = c->GetFloat(sLevel, sKey, a[2].f); break;
	case eOhplGa9Op_CfgStr: OhplGa9RetS(r, c->GetString(sLevel, sKey, OhplGa9GetS(a[2]))); break;
	case eOhplGa9Op_CfgStrW: OhplGa9RetW(r, c->GetStringW(sLevel, sKey, OhplGa9GetW(a[2]))); break;
	case eOhplGa9Op_CfgSetBool: c->SetBool(sLevel, sKey, a[2].i != 0); break;
	case eOhplGa9Op_CfgSetInt: c->SetInt(sLevel, sKey, (int)a[2].i); break;
	case eOhplGa9Op_CfgSetFloat: c->SetFloat(sLevel, sKey, a[2].f); break;
	case eOhplGa9Op_CfgSetStr: c->SetString(sLevel, sKey, OhplGa9GetS(a[2])); break;
	}
	return true;
}

#endif // LUX_RUST_BASE_H
