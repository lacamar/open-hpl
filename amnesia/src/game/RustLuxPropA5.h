#ifndef LUX_RUST_PROP_A5_H
#define LUX_RUST_PROP_A5_H

// C ABI of rust/src/luxprop/a5_ffi.rs. The state structs live inside the C++ props; ops go through
// the OhplGa4Sink of RustLuxProp.h and are applied by the prop's Ga4ApplyOp.

#include "RustLuxProp.h"

struct OhplPropRs;
struct OhplLampConn;

enum
{
	kOhplPrsButton = 0,
	kOhplPrsPhotocell = 1,
	kOhplPrsEmotion = 2,
	kOhplPrsOil = 3,
	kOhplPrsLever = 4,
	kOhplPrsWheel = 5,
	kOhplPrsMulti = 6,
	kOhplPrsDoor = 7,
	kOhplPrsItem = 8,
	kOhplPrsChest = 9,
	kOhplPrsMove = 10,
	kOhplPrsSwingDoor = 11,
	kOhplPrsLamp = 12,

	kOhplPrsSdLocked = 0,
	kOhplPrsSdClosed = 1,
	kOhplPrsSdBroken = 2,
	kOhplPrsSdMesh = 3,
	kOhplPrsSdAutoCloseOff = 4,
	kOhplPrsSdBrokenId = 5,
	kOhplPrsSdUpdating = 6,

	kOhplPrsLampLit = 0,
	kOhplPrsLampConnSetup = 1,
	kOhplPrsLampUseOnColor = 2,
	kOhplPrsLampUseSpec = 3,
	kOhplPrsLampCanBeLit = 4,

	kOhplPrsSdCloseOn = 0,
	kOhplPrsSdCloseOff = 1,
	kOhplPrsSdLockOn = 2,
	kOhplPrsSdLockOff = 3,
	kOhplPrsSdInteractLocked = 4,
	kOhplPrsSdDamageMesh1 = 5,
	kOhplPrsSdDamageMesh2 = 6,
	kOhplPrsSdBrokenEntity = 7,
	kOhplPrsSdDamageSound = 8,
	kOhplPrsSdDamagePs = 9,
	kOhplPrsSdBreakSound = 10,
	kOhplPrsSdBreakPs = 11,

	kOhplPrsDoorEnter = 0,
	kOhplPrsDoorExit = 1,
	kOhplPrsDoorTextEntry = 2,
	kOhplPrsDoorMapFile = 3,
	kOhplPrsDoorStartPos = 4,
	kOhplPrsDoorLockedSound = 5,
	kOhplPrsDoorLockedCat = 6,
	kOhplPrsDoorLockedEntry = 7,
	kOhplPrsItemImage = 0,
	kOhplPrsItemPickSound = 1,
	kOhplPrsItemSubType = 2,
	kOhplPrsItemVal = 3,
	kOhplPrsItemExtraVal = 4,
	kOhplPrsMoveArea = 8,

	kOhplPrsStrDescCat = 0,
	kOhplPrsStrDescEntry = 1,
	kOhplPrsStrTextCat = 2,
	kOhplPrsStrTextEntry = 3,
	kOhplPrsStrSound = 4,
	kOhplPrsStrOilFill = 5,
	kOhplPrsStrOilEmpty = 6,
	kOhplPrsStrMinLimit = 0,
	kOhplPrsStrMaxLimit = 1,
	kOhplPrsStrStuck = 2,
	kOhplPrsStrChangeSound = 0,
	kOhplPrsStrMultiStuck = 1,
	kOhplPrsStrMultiCallback = 2,
};

struct OhplA5PhotoHost
{
	void *ctx;
	void (*bounds)(void *ctx, float *size, float *center);
	float (*light_at)(void *ctx, const float *pos);
	bool (*illumination)(void *ctx, float *out);
};

struct OhplA5OilHost
{
	void *ctx;
	bool (*hard_mode)(void *ctx);
	float (*lamp_oil)(void *ctx);
	float (*total_oil)(void *ctx);
};

enum
{
	kOhplA5Op_ConnState = 1001,
	kOhplA5Op_SetEffects = 1002,
	kOhplA5Op_PhotoIllum = 1003,
	kOhplA5Op_DoorLockedFeedback = 1004,
	kOhplA5Op_DoorChangeMap = 1005,
	kOhplA5Op_OilSound = 1006,
	kOhplA5Op_OilMessage = 1007,
	kOhplA5Op_OilSetLamp = 1008,

	kOhplA5Msg_Empty = 0,
	kOhplA5Msg_LanternFull = 1,
	kOhplA5Msg_RefillFull = 2,
	kOhplA5Msg_Refill025 = 3,
	kOhplA5Msg_Refill050 = 4,
	kOhplA5Msg_Refill075 = 5,
	kOhplA5Msg_Refill100 = 6,

	kOhplA5Snd_Empty = 0,
	kOhplA5Snd_Fill = 1,

	kOhplA5Slot_DoorEnter = 200,
	kOhplA5Slot_DoorExit = 201,
	kOhplA5Slot_DoorTextEntry = 202,
	kOhplA5Slot_DoorMapFile = 203,
	kOhplA5Slot_DoorStartPos = 204,
	kOhplA5Slot_DoorLockedSound = 205,
	kOhplA5Slot_DoorLockedCat = 206,
	kOhplA5Slot_DoorLockedEntry = 207,
	kOhplA5Slot_OilFill = 208,
	kOhplA5Slot_OilEmpty = 209,
};

extern "C"
{
	OhplPropRs *ohpl_prs_new(int kind);
	void ohpl_prs_free(OhplPropRs *p);
	void ohpl_prs_load_vars(OhplPropRs *p, const OhplGa4Vars *v);
	bool ohpl_prs_move_data(OhplPropRs *p, float *out);
	void ohpl_prs_load_instance(OhplPropRs *p, const OhplGa4Vars *v, const OhplGa4Sink *sink);
	bool ohpl_prs_can_interact(OhplPropRs *p, float mass, bool destroy_me);
	int ohpl_prs_crosshair(OhplPropRs *p);
	bool ohpl_prs_flag(OhplPropRs *p, int which);
	bool ohpl_prs_interact(OhplPropRs *p, const OhplA5OilHost *oil, const OhplGa4Sink *sink);
	bool ohpl_prs_joint_interact(OhplPropRs *p, bool show_hints, const OhplGa4Sink *sink);
	int ohpl_prs_focus(OhplPropRs *p, const OhplA5OilHost *oil);
	void ohpl_prs_update(OhplPropRs *p, float dt, const OhplA5PhotoHost *photo, const OhplGa4Sink *sink);
	void ohpl_prs_joint_update(OhplPropRs *p, float dt, bool interacted, const OhplGa4Sink *sink);
	bool ohpl_prs_joint_setup(OhplPropRs *p, size_t joint, const OhplGa4Sink *sink);
	size_t ohpl_prs_joint_body(OhplPropRs *p);
	void ohpl_prs_pid_reset(OhplPropRs *p, bool auto_move);
	void ohpl_prs_conn(OhplPropRs *p, int state, const OhplGa4Sink *sink);
	void ohpl_prs_set_on(OhplPropRs *p, bool on, bool effects, const OhplGa4Sink *sink);
	void ohpl_prs_set_can(OhplPropRs *p, bool off, bool v);
	void ohpl_prs_set_stuck(OhplPropRs *p, int state, bool effects, const OhplGa4Sink *sink);
	int ohpl_prs_stuck_state(OhplPropRs *p);
	int ohpl_prs_lever_state(OhplPropRs *p);
	void ohpl_prs_set_disables(OhplPropRs *p, bool v);
	void ohpl_prs_set_angle(OhplPropRs *p, float x, bool auto_move, const OhplGa4Sink *sink);
	void ohpl_prs_wheel(OhplPropRs *p, float *out);
	const unsigned char *ohpl_prs_str(OhplPropRs *p, int i, size_t *n);
	void ohpl_prs_set_str(OhplPropRs *p, int i, const unsigned char *s, size_t n);
	void ohpl_prs_save(OhplPropRs *p, void *d);
	int ohpl_prs_load(OhplPropRs *p, void *d, int phase);
	void ohpl_prs_item_set_type(OhplPropRs *p, int raw, int kind);
	float ohpl_prs_item_get(OhplPropRs *p, int what);
	void ohpl_prs_item_set_spawn(OhplPropRs *p, int id);
	bool *ohpl_prs_item_remove_ptr(OhplPropRs *p);
	void ohpl_prs_item_interact(OhplPropRs *p, const OhplGa4cItemHost *host, const OhplGa4Sink *sink);
	void ohpl_prs_item_update(OhplPropRs *p, float dt, const float *camera, const float *body, const OhplGa4cItemHost *host, const OhplGa4Sink *sink);
	int ohpl_prs_move_info(OhplPropRs *p, int what);
	void ohpl_prs_move_setup(OhplPropRs *p, const float *body, const float *local_min, const float *local_max);
	void ohpl_prs_move_set_offset(OhplPropRs *p, const float *pos);
	float ohpl_prs_move_get_state(OhplPropRs *p, const float *body);
	void ohpl_prs_move_to_state(OhplPropRs *p, OhplGa4Base *base, float state, float acc, float max_speed, float slowdown, bool reset, const OhplGa4Sink *sink);
	void ohpl_prs_move_to_state_auto(OhplPropRs *p, OhplGa4Base *base, const float *body, float state, const OhplGa4Sink *sink);
	void ohpl_prs_move_update(OhplPropRs *p, OhplGa4Base *base, const float *body, const OhplGa4Sink *sink);
	void ohpl_prs_move_conn(OhplPropRs *p, OhplGa4Base *base, const float *body, int state, const OhplGa4Sink *sink);
	void ohpl_prs_move_start(OhplPropRs *p);
	void ohpl_prs_move_matrix(OhplPropRs *p, bool open, float *out);
	bool ohpl_prs_door_locked(OhplPropRs *p);
	int ohpl_prs_chest_coins(OhplPropRs *p, bool set, int v);
	int ohpl_prs_chest_interact(OhplPropRs *p, int coins);
	void ohpl_prs_chest_press(OhplPropRs *p, bool yes, const OhplGa4Sink *sink);
	void ohpl_prs_chest_set_locked(OhplPropRs *p, bool new_locked, const float *max_angles, int n, const OhplGa4Sink *sink);
	bool ohpl_prs_chest_conn_locked(int state);
	void ohpl_prs_door_set_locked(OhplPropRs *p, bool v);

	void ohpl_prs_sd_setup(OhplPropRs *p, const size_t *joints, int nj, const size_t *bodies, int nb);
	bool ohpl_prs_sd_can_interact(OhplPropRs *p, float mass, bool in_sticky_area);
	bool ohpl_prs_sd_owns_body(OhplPropRs *p, size_t body);
	void ohpl_prs_sd_load_instance(OhplPropRs *p, const OhplGa4Vars *v, int n_joints, const OhplGa4Sink *sink);
	bool ohpl_prs_sd_interact(OhplPropRs *p, int n_joints, bool show_hints, const OhplGa4Sink *sink);
	void ohpl_prs_sd_update(OhplPropRs *p, int n_joints, float dt, bool interacted, const OhplGa4Sink *sink);
	void ohpl_prs_sd_reset(OhplPropRs *p, int n_joints, const OhplGa4Sink *sink);
	void ohpl_prs_sd_health(OhplPropRs *p, float health, bool has_main, const OhplGa4Sink *sink);
	void ohpl_prs_sd_set_closed(OhplPropRs *p, int n_joints, bool closed, bool effects, const OhplGa4Sink *sink);
	int ohpl_prs_sd_state(OhplPropRs *p);
	void ohpl_prs_sd_set_locked(OhplPropRs *p, int n_joints, bool locked, bool effects, const OhplGa4Sink *sink);
	void ohpl_prs_sd_damage_level(OhplPropRs *p, int level, const OhplGa4Sink *sink);
	void ohpl_prs_sd_conn(OhplPropRs *p, int n_joints, int state, const OhplGa4Sink *sink);
	void ohpl_prs_sd_open_amount(OhplPropRs *p, int n_joints, float open, float duration, bool towards_max, const OhplGa4Sink *sink);
	void ohpl_prs_sd_physics(OhplPropRs *p, int n_joints, float open, bool towards_max, bool apply_always, const OhplGa4Sink *sink);
	float ohpl_prs_sd_break_impulse(OhplPropRs *p);
	int ohpl_prs_sd_get(OhplPropRs *p, int which);
	void ohpl_prs_sd_set(OhplPropRs *p, int which, int v);

	void ohpl_prs_lamp_hw(OhplPropRs *p, const size_t *lights, int n, const float *on_color, const OhplGa4Base *base);
	void ohpl_prs_grab(OhplPropRs *p, OhplGa4Grab *out);
	void ohpl_prs_lamp_load_instance(OhplPropRs *p, const OhplGa4Vars *v, OhplGa4Base *base, const OhplGa4EffectsIn *env, const OhplGa4LightData *lights, int n_lights, const OhplGa4Sink *sink);
	void ohpl_prs_lamp_set_lit(OhplPropRs *p, OhplGa4Base *base, const OhplGa4EffectsIn *env, const OhplGa4LightData *lights, int n_lights, bool lit, bool use_effects, const OhplGa4Sink *sink);
	void ohpl_prs_lamp_conn_state(OhplPropRs *p, OhplGa4Base *base, const OhplGa4EffectsIn *env, const OhplGa4LightData *lights, int n_lights, int state, const OhplGa4Sink *sink);
	bool ohpl_prs_lamp_can_interact(OhplPropRs *p, bool has_callback);
	bool ohpl_prs_lamp_can_ignite(OhplPropRs *p);
	int ohpl_prs_lamp_crosshair(OhplPropRs *p, bool custom_is_default, bool has_callback);
	int ohpl_prs_lamp_get(OhplPropRs *p, int which);
	float ohpl_prs_lamp_amount(OhplPropRs *p);
	void ohpl_prs_lamp_set(OhplPropRs *p, int which, bool v);
	void ohpl_prs_lamp_set_conn(OhplPropRs *p, OhplLampConn *conn);
	void ohpl_prs_lamp_fade(OhplPropRs *p, const float *rgba, float radius, float time, const OhplGa4Sink *sink);
	OhplLampConn *ohpl_lampconn_new(size_t light);
	void ohpl_lampconn_free(OhplLampConn *c);
	void ohpl_lampconn_add(OhplLampConn *c, OhplPropRs *prs, float amount, bool use_on_color, bool use_spec);
	void ohpl_lampconn_update(OhplLampConn *c);
}

#endif
