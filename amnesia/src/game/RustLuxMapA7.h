#ifndef LUX_RUST_LUX_MAP_A7_H
#define LUX_RUST_LUX_MAP_A7_H

// C ABI of rust/src/luxmap/a7_*.rs: per-map arena for cLuxMap lists/timers/callbacks and area state
// blocks (OHPL_IMPL=rust). The blocks are bound to by reference in the C++ area shells.

#include <cstdlib>

#include "RustLuxMap.h"

struct OhplA7Ctx;
struct OhplA7Area;

struct OhplA7Script { bool itemInteraction; };
struct OhplA7Examine { float insaneLimit, playSoundCount; };
struct OhplA7Sign { unsigned char unused; };
struct OhplA7Ladder { OhplGa5Vec3 forward; float maxY, minY; };
struct OhplA7Rope
{
	OhplGa5Vec3 startPos, endPos;
	float minTotalLength, maxTotalLength, segmentLength, damping, strength, stiffness, radius, lengthTileAmount, lengthTileSize;
	float soundStartSpeed, soundStopSpeed, autoMoveAcc, autoMoveMaxSpeed;
	bool ropeCreated, autoMove;
};

static_assert(sizeof(OhplA7Script) == 1 && sizeof(OhplA7Examine) == 8, "pods");
static_assert(sizeof(OhplA7Sign) == 1 && sizeof(OhplA7Ladder) == 20 && sizeof(OhplA7Rope) == 80, "pods");

enum
{
	kOhplA7Script, kOhplA7Examine, kOhplA7Insanity, kOhplA7Flashback, kOhplA7Sign,
	kOhplA7Ladder, kOhplA7Liquid, kOhplA7Sticky, kOhplA7Slime, kOhplA7Rope,
};
enum { kOhplA7Entity, kOhplA7Dissolve, kOhplA7Lamp, kOhplA7Start, kOhplA7Pos, kOhplA7UseItem, kOhplA7Map };
enum { kOhplA7Entities, kOhplA7Enemies, kOhplA7Doomed, kOhplA7StickyList };

enum
{
	kOhplA7mInit, kOhplA7mCanInteract, kOhplA7mCrosshair, kOhplA7mFocusText, kOhplA7mOnInteract, kOhplA7mStartRotation,
	kOhplA7mStr, kOhplA7mUpdate, kOhplA7mDetach, kOhplA7mSave, kOhplA7mLoad,
};
struct OhplA13A;

// Indices of the strings an area keeps (A7Area::strs).
enum { kOhplA7sLadderMaterial = 0, kOhplA7sRopeEndPosNode = 0, kOhplA7sRopeStartBody = 1, kOhplA7sRopeEndBody = 2, kOhplA7sRopeMaterial = 3, kOhplA7sRopeSound = 4 };

typedef void (*OhplA7DissolveFn)(void *, void *, float, bool);
typedef void (*OhplA7PtrFn)(void *, void *);

extern "C" {
	void ohpl_a7_teardown(OhplA7Ctx *m);
	void ohpl_a7_destroy_entities(OhplA7Ctx *m);
	void ohpl_a7_destroy_all(OhplA7Ctx *m);
	void ohpl_a7_ent_add(OhplA7Ctx *m, void *p, void *typed, const char *name, size_t name_n, int id, bool is_enemy, bool is_area, bool is_sticky);
	void ohpl_a7_list_add(OhplA7Ctx *m, void *p);
	void ohpl_a7_list_destroy(OhplA7Ctx *m, void *p);
	void *ohpl_a7_ent_find_name(OhplA7Ctx *m, const char *name, size_t n);
	void *ohpl_a7_ent_find_id(OhplA7Ctx *m, int id);
	bool ohpl_a7_ent_exists(OhplA7Ctx *m, const void *p);
	void *ohpl_a7_ent_latest(OhplA7Ctx *m);
	void ohpl_a7_ent_reset_latest(OhplA7Ctx *m);
	int ohpl_a7_ent_free_id(OhplA7Ctx *m);
	bool ohpl_a7_deleting_all(OhplA7Ctx *m);
	void ohpl_a7_doom_push(OhplA7Ctx *m, void *p);
	void ohpl_a7_doom_clear(OhplA7Ctx *m);
	void ohpl_a7_ent_unlink(OhplA7Ctx *m, void *p, void *typed, bool is_enemy, bool is_area, bool is_sticky);
	uint64_t ohpl_a7_cur_begin(OhplA7Ctx *m, unsigned which);
	void *ohpl_a7_cur_get(OhplA7Ctx *m, unsigned which, uint64_t cur);
	uint64_t ohpl_a7_cur_next(OhplA7Ctx *m, unsigned which, uint64_t cur);
	int ohpl_a7_commentary_sync(OhplA7Ctx *m, bool show);

	void ohpl_a7_timer_add(OhplA7Ctx *m, const char *name, size_t name_n, float time, const char *func, size_t func_n);
	void ohpl_a7_timer_push(OhplA7Ctx *m, const char *name, size_t name_n, const char *func, size_t func_n, float count, bool destroy_me);
	void ohpl_a7_timers_clear(OhplA7Ctx *m);
	void ohpl_a7_timer_remove(OhplA7Ctx *m, const char *name, size_t n);
	bool ohpl_a7_timer_get(OhplA7Ctx *m, const char *name, size_t n, float *out);
	void ohpl_a7_timers_begin(OhplA7Ctx *m, float step);
	bool ohpl_a7_timer_poll(OhplA7Ctx *m, size_t *cursor, OhplGa5Sink8 sink, void *name_ctx, void *func_ctx);
	void ohpl_a7_timer_finish(OhplA7Ctx *m, size_t cursor);
	void ohpl_a7_timers_end(OhplA7Ctx *m);
	size_t ohpl_a7_timer_len(OhplA7Ctx *m);
	bool ohpl_a7_timer_at(OhplA7Ctx *m, size_t i, OhplGa5Sink8 sink, void *name_ctx, void *func_ctx, float *count, bool *destroy_me);

	void ohpl_a7_use_add(OhplA7Ctx *m, void *p, const char *name, size_t name_n, const char *item, size_t item_n, const char *entity, size_t entity_n);
	size_t ohpl_a7_use_len(OhplA7Ctx *m);
	void *ohpl_a7_use_at(OhplA7Ctx *m, size_t i);
	bool ohpl_a7_use_remove_name(OhplA7Ctx *m, const char *name, size_t n);
	void ohpl_a7_use_remove_ptr(OhplA7Ctx *m, void *p, const char *name, size_t n);
	void *ohpl_a7_use_find(OhplA7Ctx *m, const char *item, size_t item_n, const char *entity, size_t entity_n);
	void ohpl_a7_use_clear(OhplA7Ctx *m);

	void ohpl_a7_dissolve_add(OhplA7Ctx *m, void *obj, float time);
	void ohpl_a7_dissolve_update(OhplA7Ctx *m, float step, OhplA7DissolveFn cb, void *ctx);
	void ohpl_a7_lamp_add(OhplA7Ctx *m, void *conn, const void *light);
	void ohpl_a7_lamp_each(OhplA7Ctx *m, OhplA7PtrFn cb, void *ctx);
	void ohpl_a7_start_add(OhplA7Ctx *m, void *p, const char *name, size_t n);
	void *ohpl_a7_start_find(OhplA7Ctx *m, const char *name, size_t n);
	void *ohpl_a7_start_first(OhplA7Ctx *m);
	size_t ohpl_a7_start_num(OhplA7Ctx *m);
	void *ohpl_a7_start_at(OhplA7Ctx *m, size_t i);
	void ohpl_a7_pos_add(OhplA7Ctx *m, void *p, const char *name, size_t n);
	void *ohpl_a7_pos_find(OhplA7Ctx *m, const char *name, size_t n);

	struct OhplA7Open { OhplA7Area *area; void *pod; void **body; };
	OhplA7Open ohpl_a7_area_open(OhplA7Ctx *m, int areaType);
	void ohpl_a7_area_close(OhplA7Ctx *m, OhplA7Area *a, void *shell);
	void ohpl_a7_area_loader_load(void *loader, void *world, int areaType, const char *name, size_t n, int id, bool active, const void *size, const void *mtx);
	size_t ohpl_a7_area_pod_len(const OhplA7Area *a);
	void ohpl_a7_area_call(int method, OhplA7Area *a, void *shell, OhplA13A *io);
	void ohpl_a7_area_reattach(OhplA7Area *a, OhplA7Ctx *ctx);
	void ohpl_a7_area_set_active(OhplA7Area *a, bool active);
	bool ohpl_a7_area_tick(OhplA7Area *a, float step, float engine_step);
	size_t ohpl_a7_area_sticky_attached(const OhplA7Area *a);
	void ohpl_a7_area_sticky_attach_body(OhplA7Area *a, void *body);
	bool ohpl_a7_sticky_allow(bool set, bool value);
	bool ohpl_a7_area_sticky_can_detach(OhplA7Area *a);
	void ohpl_a7_area_sticky_attach(OhplA7Area *a, const OhplGa5Mtx *start, bool gravity, float mass, int entity_saved);
	bool ohpl_a7_area_sticky_step(OhplA7Area *a, const OhplGa5Mtx *area_world, const OhplGa5Vec3 *area_pos, const OhplGa5Vec3 *mass_centre,
									const OhplGa5Vec3 *attached_pos, float step, OhplGa5StickyOut *out);
}

namespace ohpl_a7
{
// Walks a list of the Rust-owned map (cursor); same HasNext/Next/PeekNext as cSTLIterator.
template<class T>
class Iterator
{
public:
	Iterator(OhplA7Ctx *apCtx, unsigned alWhich) : mpCtx(apCtx), mWhich(alWhich), mCur(ohpl_a7_cur_begin(apCtx, alWhich)) {}

	bool HasNext() { return ohpl_a7_cur_get(mpCtx, mWhich, mCur) != NULL; }

	T Next()
	{
		T val = static_cast<T>(ohpl_a7_cur_get(mpCtx, mWhich, mCur));
		mCur = ohpl_a7_cur_next(mpCtx, mWhich, mCur);
		return val;
	}

	T PeekNext() { return static_cast<T>(ohpl_a7_cur_get(mpCtx, mWhich, mCur)); }

private:
	OhplA7Ctx *mpCtx;
	unsigned mWhich;
	uint64_t mCur;
};

// The position advances after the body, so an element appended during the body is still visited.
template<class CONT>
class Walk
{
public:
	typedef typename CONT::value_type V;

	Walk(OhplA7Ctx *apCtx, unsigned alWhich) : mpCtx(apCtx), mWhich(alWhich), mCur(ohpl_a7_cur_begin(apCtx, alWhich)) {}

	bool Has() const { return ohpl_a7_cur_get(mpCtx, mWhich, mCur) != NULL; }

	V Get() const { return static_cast<V>(ohpl_a7_cur_get(mpCtx, mWhich, mCur)); }

	void Advance() { mCur = ohpl_a7_cur_next(mpCtx, mWhich, mCur); }

private:
	OhplA7Ctx *mpCtx;
	unsigned mWhich;
	uint64_t mCur;
};

inline const char *Data(const std::string &s) { return s.data(); }
inline size_t Size(const std::string &s) { return s.size(); }
}

#define OHPL_A7_S(s) (s).data(), (s).size()

#endif
