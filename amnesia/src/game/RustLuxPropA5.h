#ifndef LUX_RUST_PROP_A5_H
#define LUX_RUST_PROP_A5_H

// C ABI of rust/src/luxprop/a5_ffi.rs. The state structs live inside the C++ props; ops go through
// the OhplGa4Sink of RustLuxProp.h and are applied by the prop's Ga4ApplyOp.

#include "RustLuxProp.h"

struct OhplPropRs;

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
	void ohpl_prs_load_instance(OhplPropRs *p, const OhplGa4Vars *v, const OhplGa4Host *host, const OhplGa4Sink *sink);
	bool ohpl_prs_can_interact(OhplPropRs *p, float mass, bool destroy_me);
	int ohpl_prs_crosshair(OhplPropRs *p);
	bool ohpl_prs_flag(OhplPropRs *p, int which);
	bool ohpl_prs_interact(OhplPropRs *p, const OhplA5OilHost *oil, const OhplGa4Sink *sink);
	bool ohpl_prs_joint_interact(OhplPropRs *p, bool show_hints, const OhplGa4Host *host, const OhplGa4Sink *sink);
	int ohpl_prs_focus(OhplPropRs *p, const OhplA5OilHost *oil);
	void ohpl_prs_update(OhplPropRs *p, float dt, const OhplA5PhotoHost *photo, const OhplGa4Sink *sink);
	void ohpl_prs_joint_update(OhplPropRs *p, float dt, bool interacted, const OhplGa4Host *host, const OhplGa4Sink *sink);
	void ohpl_prs_setup(OhplPropRs *p, float min, float max, const OhplGa4Sink *sink);
	void ohpl_prs_conn(OhplPropRs *p, int state, const OhplGa4Host *host, const OhplGa4Sink *sink);
	void ohpl_prs_set_on(OhplPropRs *p, bool on, bool effects, const OhplGa4Sink *sink);
	void ohpl_prs_set_can(OhplPropRs *p, bool off, bool v);
	void ohpl_prs_set_stuck(OhplPropRs *p, int state, bool effects, const OhplGa4Host *host, const OhplGa4Sink *sink);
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
}

#endif
