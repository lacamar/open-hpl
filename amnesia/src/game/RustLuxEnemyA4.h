#ifndef LUX_RUST_ENEMY_A4_H
#define LUX_RUST_ENEMY_A4_H

// C ABI of rust/src/luxenemy/a4_*.rs: the iLuxEnemy update/animation/sound/glow/damage logic lives in a Rust POD
// embedded in the enemy (members are references into it); engine objects go through the host table.

#include "RustLuxEnemy.h"

#ifndef OHPL_A4_NO_FWD
namespace hpl
{
class cAnimationState;
class cSoundEntity;
}
using hpl::cAnimationState;
using hpl::cSoundEntity;
#endif

struct OhplA4Io
{
	void *p[3];
	int32_t i[4];
	float f[12];
};

struct OhplA4Base;

struct OhplEn1;

struct OhplA4Host
{
	void *ctx;
	int32_t (*call)(void *ctx, uint32_t op, OhplA4Io *io);
	uint64_t nav;
	OhplA4Base *base;
	OhplEn1 *en;
};

enum OhplA4Kind : int32_t
{
	kOhplA4Kind_Grunt = 0,
	kOhplA4Kind_WaterLurker = 1,
	kOhplA4Kind_ManPig = 2,
};

enum OhplA4Op : uint32_t
{
	kOhplA4Op_STEP_SIZE = 2,
	kOhplA4Op_UPDATE_STEP = 3,
	kOhplA4Op_RAND_RECT = 5,
	kOhplA4Op_ANIM_NAME_EQ = 10,
	kOhplA4Op_ANIM_IS_ACTIVE = 11,
	kOhplA4Op_ANIM_IS_OVER = 12,
	kOhplA4Op_ANIM_FIND = 13,
	kOhplA4Op_WARN_NO_ANIM = 14,
	kOhplA4Op_ANIM_SET_ACTIVE = 15,
	kOhplA4Op_ANIM_FADE_OUT = 16,
	kOhplA4Op_ANIM_IS_FADING = 17,
	kOhplA4Op_ANIM_SET_WEIGHT = 18,
	kOhplA4Op_ANIM_FADE_IN = 19,
	kOhplA4Op_ANIM_SET_LOOP = 20,
	kOhplA4Op_ANIM_REL_TIME = 21,
	kOhplA4Op_ANIM_SET_REL_TIME = 22,
	kOhplA4Op_ANIM_SET_TIME = 23,
	kOhplA4Op_ANIM_IS_LOOPING = 24,
	kOhplA4Op_ANIM_PREV_TIME = 25,
	kOhplA4Op_ANIM_EVENT_TIME = 26,
	kOhplA4Op_ANIM_TIME = 27,
	kOhplA4Op_ANIM_SET_SPEED = 28,
	kOhplA4Op_ANIM_LENGTH = 29,
	kOhplA4Op_SOUND_EXISTS = 40,
	kOhplA4Op_SOUND_FADE_OUT = 41,
	kOhplA4Op_SOUND_CREATE = 42,
	kOhplA4Op_SOUND_ID = 43,
	kOhplA4Op_AMBIENT_EMPTY = 44,
	kOhplA4Op_CAM_COLLIDE_MESH = 50,
	kOhplA4Op_CAM_POS = 51,
	kOhplA4Op_PLAYER_SANITY = 52,
	kOhplA4Op_SUBMESH_NUM = 53,
	kOhplA4Op_ADD_GLOW = 54,
	kOhplA4Op_LIGHT_LEVEL_AT = 55,
	kOhplA4Op_MESH_VISIBLE = 56,
	kOhplA4Op_FADE_TO_SMOKE = 60,
	kOhplA4Op_GROUND_RAY = 62,
	kOhplA4Op_SET_ENTITY_OFFSET = 63,
	kOhplA4Op_DEBUG_DAMAGE = 70,
	kOhplA4Op_ON_DAMAGE = 72,
	kOhplA4Op_CALLBACK_DEATH = 73,
	kOhplA4Op_ATTACK_SHAPE = 74,
	kOhplA4Op_ATTACK_HIT_SOUND = 75,
	kOhplA4Op_BODY_EXISTS = 81,
	kOhplA4Op_MESH_EXISTS = 82,
	kOhplA4Op_MESH_SET_ACTIVE = 83,
	kOhplA4Op_ON_RESET_PROPERTIES = 84,
	kOhplA4Op_BODY_SET_FEET = 85,
	kOhplA4Op_FRUSTUM_BODY = 90,
	kOhplA4Op_FRUSTUM_BODY_AT = 91,
	kOhplA4Op_FOOD_BEGIN = 100,
	kOhplA4Op_FOOD_IS_OBJECT = 101,
	kOhplA4Op_FOOD_IS_FOOD = 102,
	kOhplA4Op_FOOD_LOWEST_Y = 103,
	kOhplA4Op_FOOD_POS = 104,
	kOhplA4Op_BODY_RIGHT_UP_FWD = 110,
	kOhplA4Op_PATROL_COUNT = 120,
	kOhplA4Op_NODE_CONTAINER = 130,
	kOhplA4Op_NO_NODE_CONTAINER = 131,
	kOhplA4Op_PATROL_NODE = 136,
	kOhplA4Op_ANIM_NAME = 137,
	kOhplA4Op_PS_EXISTS = 138,
	kOhplA4Op_PS_LOST = 139,
	kOhplA4Op_NODE_ID = 140,
	kOhplA4Op_NODE_FROM_ID = 141,
	kOhplA4Op_SAVE_RESIZE = 142,
	kOhplA4Op_SAVE_PART = 143,
	kOhplA4Op_LOAD_PART = 144,
	kOhplA4Op_PART_COUNT = 145,
	kOhplA4Op_PS_NAME = 146,
	kOhplA4Op_PS_REMOVE = 147,
	kOhplA4Op_ADD_PATROL_NODE = 148,
	kOhplA4Op_WATER = 149,
	kOhplA4Op_ANIM_EVENT_COUNT = 150,
	kOhplA4Op_ANIM_EVENT = 151,
	kOhplA4Op_WATER_SPLASH = 152,
	kOhplA4Op_NO_PATROL_NODE = 153,
	kOhplA4Op_GAME = 154,
	kOhplA4Op_BODY_BV = 155,
	kOhplA4Op_CHAR_SET_ACTIVE = 156,
	kOhplA4Op_TERROR = 157,
	kOhplA4Op_ATTACH_ENTITY = 158,
	kOhplA4Op_SWING_DOOR = 159,
	kOhplA4Op_MESSAGE = 160,
	kOhplA4Op_SOUND_PLAY = 161,
	kOhplA4Op_ACTIVATE_SOUND_MADE = 162,
	kOhplA4Op_DEACTIVATE = 163,
	kOhplA4Op_DRAW = 164,
	kOhplA4Op_FOOD_BODY = 165,
	kOhplA4Op_BODY_IMPULSE = 166,
	kOhplA4Op_FOOD_DAMAGE = 167,
	kOhplA4Op_MESH_SET_VISIBLE = 170, kOhplA4Op_MESH_ILLUMINATION, kOhplA4Op_LIGHT_COLOR, kOhplA4Op_SET_LIGHT_COLOR,
	kOhplA4Op_LIGHTS_VISIBLE, kOhplA4Op_FX_RESET, kOhplA4Op_FADE_ALPHA, kOhplA4Op_GUI_PLAY, kOhplA4Op_GUI_VALID,
	kOhplA4Op_GUI_VOLUME, kOhplA4Op_GUI_FADE_OUT,
};

enum OhplAePart : int32_t
{
	kOhplAePart_Patrol, kOhplAePart_PS, kOhplAePart_Lights, kOhplAePart_Billboards, kOhplAePart_Messages, kOhplAePart_PathIds,
	kOhplAePart_Mesh, kOhplAePart_Body,
};

enum OhplAeSplash : int32_t
{
	kOhplAeSplash_Sound,
	kOhplAeSplash_PS,
};

enum OhplAeTerror : int32_t
{
	kOhplAeTerror_Set,
	kOhplAeTerror_AddEnemy,
	kOhplAeTerror_RemoveEnemy,
};

enum OhplAeMessage : int32_t
{
	kOhplAeMessage_Debug,
	kOhplAeMessage_Progress,
	kOhplAeMessage_Fatal,
	kOhplAeMessage_Error,
};

enum OhplAeDraw : int32_t
{
	kOhplAeDraw_Sphere,
	kOhplAeDraw_Line,
	kOhplAeDraw_Body,
	kOhplAeDraw_Shape,
};

struct OhplAeGame
{
	void *map;
	void *body, *playerBody;
	void *attackSize, *normalDamage, *doorDamage;
	const unsigned char *name;
	size_t nameLen;
	uint64_t music;
	float terror, lightLevel, avgSpeed, playerHealth;
	bool playerDead, lantern, crouching, triggersDisabled, activateSoundAllowed, active;
};

static_assert(sizeof(OhplAeGame) == 96, "A4 layout");

enum OhplAeLife : uint32_t
{
	kOhplAeLife_New, kOhplAeLife_Free, kOhplAeLife_SetupAfterLoad, kOhplAeLife_AfterWorldLoad, kOhplAeLife_MapEnter,
	kOhplAeLife_Step,
	kOhplAeLife_Save, kOhplAeLife_Load, kOhplAeLife_SetupSave, kOhplAeLife_MoveAnim, kOhplAeLife_NavState, kOhplAeLife_NodeContainer,
	kOhplAeLife_SetActive, kOhplAeLife_DistToPlayer, kOhplAeLife_PlayerTowardAmount, kOhplAeLife_SeenByPlayer,
	kOhplAeLife_InFovAtFeet, kOhplAeLife_VisibleAtFeet, kOhplAeLife_ClosestFood, kOhplAeLife_DamageShapeMatrix,
	kOhplAeLife_End, kOhplAeLife_InstanceVars, kOhplAeLife_ChangePose, kOhplAeLife_TeslaOption, kOhplAeLife_ForceSighting,
	kOhplAeLife_InRangeOfFood, kOhplAeLife_DisableTriggers, kOhplAeLife_RenderSolid, kOhplAeLife_CreateSave,
};

struct OhplAeSave
{
	void *data;
	const char *fileName;
	float *transform;
	float *scale;
	bool *disableTriggers;
	bool *deaf;
};

struct OhplAeNavState
{
	bool turning;
	bool overrideMoveState;
	bool moving;
	float turnGoalAngle;
	float turnSpeed;
	float turnBreakAcc;
	float stuckCounter;
	int32_t moveState;
	float goal[3];
	const uintptr_t *path;
	size_t pathLen;
};

struct OhplA4Base
{
	OhplGa3Ctx *c;
	cAnimationState *curAnim;
	cSoundEntity *curSound;
	int32_t kind;
	float glowAlpha, glowGoal, glowUpdateCount, glowMaxDist;
	float hallucinationEndDist, groundRayCount, animSpeedMul, ambientCount;
	float moveSpeedAnimMul;
	int32_t groundN, soundState, curSoundId, toughness;
	float ground[4];
	float ambientMin[4], ambientMax[4];
	bool hallucination, alignGroundRay, useAnimations, animSpeedDependant;
	bool useMoveAnimWhenOver, causesSanity, causesSanityDefault;
	uint8_t pad;
};


static_assert(sizeof(OhplA4Io) == 88, "A4 layout");
static_assert(sizeof(OhplA4Base) == 136, "A4 layout");
static_assert(sizeof(OhplAeSave) == 48, "A4 layout");
static_assert(sizeof(OhplAeNavState) == 56, "A4 layout");

template<class T> struct OhplA4Holder
{
	T mA4 = {};
};

extern "C" {
uint64_t ohpl_ae_life(OhplA4Base *b, const OhplA4Host *a4, uint32_t op, const OhplA4Io *io);
void ohpl_a4_on_update(OhplA4Base *b, const OhplA4Host *h, float dt);
void ohpl_a4_give_damage(OhplA4Base *b, const OhplA4Host *h, float amount, int32_t strength);
void ohpl_a4_alert_of_player_presence(OhplA4Base *b, const OhplA4Host *h);
void ohpl_a4_show_player_position(OhplA4Base *b, const OhplA4Host *h);
void ohpl_a4_change_state(OhplA4Base *b, int32_t state);
bool ohpl_a4_play_anim(OhplA4Base *b, const OhplA4Host *h, const char *name, bool loop, float fade, bool dependsOnSpeed, float speedMul, bool sync, bool overideMove, bool useMoveWhenOver);
bool ohpl_a4_play_anim_impl(OhplA4Base *b, const OhplA4Host *h, const char *name, bool loop, float fade, bool dependsOnSpeed, float speedMul, bool sync, bool useMoveWhenOver);
void ohpl_a4_fade_out_current_anim(OhplA4Base *b, const OhplA4Host *h, float fade);
void ohpl_a4_reset_properties(OhplA4Base *b, const OhplA4Host *h);
void ohpl_a4_update_animation(OhplA4Base *b, const OhplA4Host *h, float dt);
bool ohpl_a4_attack(OhplA4Base *b, const OhplA4Host *h, const void *size, const void *damage, float mul);
void ohpl_a4_set_move_speed(OhplA4Base *b, int32_t speed);
}

#endif
