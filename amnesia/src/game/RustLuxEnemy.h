#ifndef LUX_RUST_ENEMY_H
#define LUX_RUST_ENEMY_H

// C ABI of rust/src/luxenemy/ffi.rs. OhplGa3Ctx points into the C++ enemy (built once per enemy);
// the enemy state stays in C++ members and Rust edits it in place.

#include <cstddef>
#include <cstdint>

struct OhplGa3Queue;

struct OhplGa3Msg
{
	int ty;
	float time;
	float count;
	float customV[3];
	float customF;
	int customI;
	int state;
};

struct OhplA4Host;
struct OhplAeCfg;

struct OhplGa3Ctx
{
	OhplGa3Queue *queue;
	int *cur;
	int *next;
	int *prev;
	bool *disabled;
	void *mover;
	bool *pfMoving;
	float *pfGoal;
	void *pfWin;
	float *lookCount;
	int *losCount;
	bool *canSee;
	bool *detected;
	bool *inRange;
	float *checkDoorCount;
	bool *stuckAtDoor;
	int *stuckDoorId;
	float *lastPosCount;
	float *lastKnown;
	float *fovMul;
	float *sightRange;
	float *health;
	bool *blind;
	float *darknessSightRange;
	float *inDarknessLightLevel;
	float *crouchVisibleRangeMul;
	bool *skipVisibilityHandicaps;
	float *fov;
	float *fovXMul;
	float *activationDistance;
	float *maxRegenHealth;
	float *regenHealthSpeed;
	float *damageCount;
	float *tempPos;
	float *tempVal;
	float *tempValL;
	int *attackHitCounter;
	float *forwardSpeed;
	float *backwardSpeed;
	float *forwardAcc;
	float *forwardDeacc;
	float (*defForwardSpeed)[2][2];
	float (*defBackwardSpeed)[2][2];
	float (*defForwardAcc)[2][2];
	float (*defForwardDeacc)[2][2];
	int *pose;
	float *startPosition;
	float *hearVolume;
	float *playerSearchTime;
	float *normalAttackDistance;
	int *curPatrol;
	bool *isSeenByPlayer;
	bool *autoRemoveAtPathEnd;
	float *waitTime;
	float *alertRunTowardsCount;
	float *groggyDamageCount;
	float *alertToHuntDistance;
	float *alertToInstantHuntDistance;
	float *huntPauseMinTime;
	float *huntPauseMaxTime;
	float *increaseAlertSpeedDistance;
	float *increasedAlertSpeedMul;
	float *alertRunTowardsToHuntLimit;
	float *alertRunTowardsCheckDistance;
	float *idleExtraTimeMin;
	float *idleExtraTimeMax;
	int *idleExtraNum;
	OhplAeCfg *cfg;
};

enum
{
	eOhplGa3Op_PlayAnim = 15,
};

extern "C" {
void ohpl_ga3_send_message(const OhplGa3Ctx *c, const OhplA4Host *h, int ty, float time, bool local, const float *v, float f, int i);

float ohpl_ga3_mover_speed_mul(const OhplGa3Ctx *c, const OhplA4Host *h);
float ohpl_ga3_mover_move_speed(const OhplA4Host *h);
float ohpl_ga3_mover_wanted_speed_amount(const OhplA4Host *h);

int ohpl_ga3_search_for_player_node(const OhplGa3Ctx *c, const OhplA4Host *h, int iters, float a, float b, float d, const float (*p)[4]);
int ohpl_ga3_patrol_around_player_node(const OhplGa3Ctx *c, const OhplA4Host *h, int iters, float a, float b, float d, const float (*p)[3],
									   const float *start);
bool ohpl_ga3_line_of_sight(const OhplGa3Ctx *c, const OhplA4Host *h, const float *pos, const float *size, bool checkFov, const float *src);
}

// Mover and pathfinder state per enemy (rust/src/luxenemy/nav.rs): handle bits, 0 = none.
extern "C" {
uintptr_t ohpl_a4b_nav_cand(uint64_t nav, int idx);
uintptr_t ohpl_a4b_nav_path_front(uint64_t nav);
void ohpl_a4b_nav_stop(uint64_t nav);
int ohpl_a4b_nav_win_len(uint64_t nav);
float ohpl_a4b_mover_stuck(uint64_t nav);
void ohpl_a4b_nav_render(uint64_t nav, const OhplA4Host *h, const float *bodyPos);
}

struct OhplAeAttack
{
	float minDamage, maxDamage, force, maxImpulse;
	int32_t strength;
	float size[3], offset[3];
};

struct OhplAeBody
{
	float size[3];
	float mass;
	bool accurateClimbing;
	float maxNoSlideSlope, maxPushMass, pushForce, charMaxPushMass, charPushForce, maxStepSize, stepClimbSpeed;
	float offsetRot[3], offsetTrans[3];
};

struct OhplAeCfg
{
	float health, sightRange, darknessSightRange, hearVolume, fov, fovXMul, maxRegenHealth, regenHealthSpeed, activationDistance;
	int32_t dangerMusicPrio, musicPrio[2], toughness;
	bool autoRemoveAtPathEnd;
	float searchMaxAngle, searchMinDistMul, searchMaxDistMul, searchTime, patrolMaxAngle, patrolMinDist, patrolMaxDist;
	float defForwardSpeed[2][2], defBackwardSpeed[2][2], defForwardAcc[2][2], defForwardDeacc[2][2];
	float turnSpeedMul, turnMaxSpeed, turnMinBreakAngle, turnBreakMul, moveSpeedAnimMul;
	float stoppedToWalk[2], walkToStopped[2], walkToRun[2], runToWalk[2];
	float waterStepWalk, waterStepRun, waterStepMisc, normalAttackDistance;
	float ambientMin[4], ambientMax[4];
	OhplAeBody body;
	OhplAeAttack normal, breakDoor;
};

static_assert(sizeof(OhplAeCfg) == 408, "AeCfg layout");

struct OhplAePig
{
	float groggyDamageCount, alertToHuntDistance, alertToInstantHuntDistance, huntPauseMinTime, huntPauseMaxTime;
	float increaseAlertSpeedDistance, increasedAlertSpeedMul, alertRunTowardsToHuntLimit, alertRunTowardsCheckDistance;
	float idleExtraTimeMin, idleExtraTimeMax;
	int32_t idleExtraNum;
	bool isTesla;
};

static_assert(sizeof(OhplAePig) == 52, "AePig layout");

extern "C" void ohpl_ae_load_pig(const void *vars, bool manpig, OhplAeCfg *cfg, OhplAePig *out);

struct OhplAeLoadIo
{
	void *p[4];
	float f[6];
	int32_t i[4];
	const unsigned char *s;
	size_t n;
};
static_assert(sizeof(OhplAeLoadIo) == 88, "AeLoadIo layout");

enum
{
	kOhplAeLoad_Str,
	kOhplAeLoad_PreloadSound,
	kOhplAeLoad_Error,
	kOhplAeLoad_CreateBody,
	kOhplAeLoad_PlaceBody,
	kOhplAeLoad_Attack,
	kOhplAeLoad_AttackShape,
	kOhplAeLoad_PreloadPS,
};

extern "C" void ohpl_ae_after_load(void (*host)(void *, uint32_t, OhplAeLoadIo *), void *ctx, const void *vars, bool hardMode, void *const objs[5]);

#endif
