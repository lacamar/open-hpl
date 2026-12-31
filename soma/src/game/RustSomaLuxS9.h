#ifndef SOMA_RUST_SOMA_LUX_S9_H
#define SOMA_RUST_SOMA_LUX_S9_H

// C ABI of rust/src/somalux/s9_map.rs: map timers, map-change requests, collide groups, preload/pause state.

#include "RustSomaLux.h"

#include <cstddef>
#include <cstdint>

struct OhplS9Timer
{
	const unsigned char *name;
	size_t name_n;
	const unsigned char *func;
	size_t func_n;
	const unsigned char *user;
	size_t user_n;
	float time, user_float, length;
	int32_t user_int;
	bool paused, live;
};

// ops of the game host table (OhplS5Host) that S9 adds
enum OhplS9Op : uint32_t
{
	kOhplS9_FIRE = 101, kOhplS9_STR_REF, kOhplS9_INIT_CONFIG, kOhplS9_EXIT, kOhplS9_SCRIPT_PAUSED, kOhplS9_PAUSE_OP, kOhplS9_PRELOAD,
	kOhplS9_HIDE_CROSSHAIR, kOhplS9_UPDATES_PER_SEC, kOhplS9_ARR_PUSH_STR, kOhplS9_ARR_RESIZE, kOhplS9_ARR_SET, kOhplS9_APP_TIME, kOhplS9_SLEEP, kOhplS9_GAME_TIME,
	kOhplS9_MAP, kOhplS9_ENT, kOhplS9_UPD,
};

enum
{
	kOhplS9Map_DUMP_ENTER, kOhplS9Map_MESH_CLONE, kOhplS9Map_CALL_F, kOhplS9Map_CRITTER_FRAME, kOhplS9Map_LIGHT_CONN, kOhplS9Map_SOUNDSCAPE,
	kOhplS9Map_LOOK_CAMERA, kOhplS9Map_LOOKAT_CALL, kOhplS9Map_MESH_COVERAGE, kOhplS9Map_MESH_DESTROY,
};
enum
{
	kOhplS9Ent_HAS_SCRIPT, kOhplS9Ent_TIMERS, kOhplS9Ent_CALL_F, kOhplS9Ent_AUTOSLEEP, kOhplS9Ent_CRITTER, kOhplS9Ent_COMPONENTS, kOhplS9Ent_AGENT,
	kOhplS9Ent_CHECK_COLLISION, kOhplS9Ent_LIQUID, kOhplS9Ent_ANIMATION, kOhplS9Ent_SOCKETS, kOhplS9Ent_MOVE, kOhplS9Ent_CHAR_COLLISION,
	kOhplS9Ent_ATTACHMENT, kOhplS9Ent_LOOKS_AT,
	kOhplS9Ent_COLL_NUM, kOhplS9Ent_COLL_GET, kOhplS9Ent_COLL_REMOVE, kOhplS9Ent_COLL_WAS, kOhplS9Ent_COLL_NOW, kOhplS9Ent_COLL_SWAP, kOhplS9Ent_COLL_CALL,
};

enum
{
	kOhplS9Upd_STATE, kOhplS9Upd_AUTOSAVE, kOhplS9Upd_NEW_GAME, kOhplS9Upd_PLAYER, kOhplS9Upd_ENT_MATRIX, kOhplS9Upd_BODIES,
	kOhplS9Upd_BODY_MATRIX, kOhplS9Upd_BODY_SET, kOhplS9Upd_LOAD, kOhplS9Upd_VOICE_FADE, kOhplS9Upd_ARRIVE, kOhplS9Upd_IS_STATIC,
	kOhplS9Upd_MAKE_DYNAMIC, kOhplS9Upd_LOG, kOhplS9Upd_GAME_UPDATE, kOhplS9Upd_MAP_UPDATE, kOhplS9Upd_UPDATE_LOGIC, kOhplS9Upd_POST,
	kOhplS9Upd_OWNED, kOhplS9Upd_WORLD_OBJECTS, kOhplS9Upd_HIDE, kOhplS9Upd_SCRIPT_OF,
};
enum
{
	kOhplS9State_HELD = 1, kOhplS9State_HAS_MAP = 2, kOhplS9State_MAP_ACTIVE = 4, kOhplS9State_REAL_PLAYER = 8, kOhplS9State_PAUSED = 16,
	kOhplS9State_HAS_GAME = 32,
};

struct OhplS9WorldObject
{
	void *mpObject;
	hpl::cVector3f mvMin, mvMax;
};

enum { kOhplS9Preload_START, kOhplS9Preload_STEP, kOhplS9Preload_FINISH };
enum
{
	kOhplS9Pause_SCRIPT, kOhplS9Pause_WORLD_ACTIVE, kOhplS9Pause_MUSIC_RESUME, kOhplS9Pause_MUSIC_PAUSE, kOhplS9Pause_SOUNDS_RESUME,
	kOhplS9Pause_SOUNDS_PAUSE, kOhplS9Pause_SOUNDSCAPE, kOhplS9Pause_VOICES,
};

struct OhplSoRoster;

extern "C" {
	void ohpl_slx_preload_update(uint32_t frame);
	void *ohpl_slx_preload_world(const unsigned char *map, size_t n);
	void *ohpl_slx_take_preloaded(const unsigned char *map, size_t n);
	void ohpl_slx_set_game_paused(bool pause);
	OhplGs3Pause *ohpl_s9_pause_state();
	bool ohpl_s9_collide_match(uint32_t a, uint32_t b);
	uint32_t ohpl_s9_collide_flag(const unsigned char *s, size_t n);
	void ohpl_s9_request_map_change(const unsigned char *a, size_t an, const unsigned char *b, size_t bn, bool new_game);
	bool ohpl_s9_is_transfer();
	void ohpl_s9_set_preload_map(const unsigned char *s, size_t n);
	const unsigned char *ohpl_s9_preload_map(size_t *n);
	void ohpl_s9_register_natives(void *engine);
	void ohpl_s9_map_free(size_t map);
	bool ohpl_s9_timer_get(size_t map, size_t i, OhplS9Timer *out);
	void ohpl_s9_timers_clear(size_t map);
	void ohpl_s9_timer_push_back(size_t map, const OhplS9Timer *t);
	void ohpl_slx_map_update(size_t map, const OhplSoRoster *roster, float dt);
	void ohpl_slx_map_post_update(size_t map, OhplSoRoster *roster, float dt);
}

static_assert(sizeof(OhplS9Timer) == 72);
static_assert(sizeof(OhplS9WorldObject) == 32);
extern "C" {
	void ohpl_slx_updater_update(float dt);
	void ohpl_slx_updater_post_update(float dt);
	void ohpl_slx_register_script_calls(void *engine);
	bool ohpl_slx_entity_is_class(const unsigned char *cls, size_t cls_n, const unsigned char *name, size_t name_n, void *script);
}

#endif
