#ifndef SOMA_RUST_HC_H
#define SOMA_RUST_HC_H

#include <cstddef>
#include <cstdint>

typedef void (*OhplSoHcSink)(void *, const unsigned char *, size_t);
typedef void (*OhplSoHcKeySink)(void *, const char *, const unsigned char *, size_t);
typedef void (*OhplSoHcHitCb)(void *, float, const unsigned char *, size_t, const unsigned char *, size_t, float, int, int);
typedef void (*OhplSoHcBodyCb)(void *, const unsigned char *, size_t, int, int, const float *, const float *);
typedef void (*OhplSoHcPhysCb)(void *, const unsigned char *, size_t, int, float);
typedef void (*OhplSoHcStubCb)(void *, int, const unsigned char *, size_t);
typedef void (*OhplSoHcProfCb)(void *, double, int, const unsigned char *, size_t);

struct OhplSoPlayer
{
	bool active, has_body, on_ground;
	float health;
	float feet[3];
	float yaw, max_fwd;
	const unsigned char *state;
	size_t state_len;
	const unsigned char *move_state;
	size_t move_len;
};

struct OhplSoTexQuery
{
	int target;
	const unsigned char *light;
	size_t light_len;
	bool has_light;
	const unsigned char *screen;
	size_t screen_len;
	bool has_screen;
	const unsigned char *camera;
	size_t camera_len;
	bool has_camera;
};

struct OhplSoTex
{
	int width, height;
	const float *pixels;
};

struct OhplSoSound
{
	void *handler;
	void *music_stream;
	float music_volume;
	int now;
	bool has_world;
};

struct OhplSeCore;
struct OhplSeNames;

struct OhplSoEnt
{
	size_t ent;
	const OhplSeCore *core;
	const OhplSeNames *names;
	void *imgui;
	float pos[3];
	bool has_screen;
	float bv_min[3], bv_max[3], color_mul[4];
};

struct OhplSoHc
{
	void *ctx;
	bool (*camera)(void *, float *);
	void (*camera_set)(void *, const float *, const float *, const float *);
	float (*fps)(void *);
	bool (*player)(void *, OhplSoPlayer *);
	int (*texture)(void *, const OhplSoTexQuery *, OhplSoTex *);
	int (*json)(void *, int, const unsigned char *, size_t, int, OhplSoHcSink, void *);
	int (*set_light)(void *, const unsigned char *, size_t, bool, int);
	int (*render_setting)(void *, int, bool, float);
	bool (*raycast)(void *, const float *, const float *, bool, bool, OhplSoHcHitCb, OhplSoHcBodyCb, void *);
	bool (*bodies)(void *, OhplSoHcPhysCb, void *);
	void (*stubs)(void *, OhplSoHcStubCb, void *);
	bool (*profile)(void *, bool, OhplSoHcProfCb, void *);
	int (*exec)(void *, const unsigned char *, size_t, const unsigned char *, size_t, OhplSoHcSink, void *, OhplSoHcSink, void *);
	void (*nav)(void *, bool, const float *, const float *, int, OhplSoHcSink, void *);
	bool (*load_map)(void *, const unsigned char *, size_t, const float *, const unsigned char *, size_t, OhplSoHcSink, void *);
	void (*load_report)(void *, OhplSoHcSink, void *);
	void (*sound)(void *, OhplSoSound *, OhplSoHcKeySink, void *);
	const unsigned char *(*sound_data_name)(void *, size_t *);
	bool (*entity)(void *, const unsigned char *, size_t, OhplSoEnt *, OhplSoHcKeySink, void *);
};

extern "C"
{
	void ohpl_so_body_contacts(void *world, void *const *bodies, size_t n, bool character, const float *at, void *ctx, OhplSoHcSink sink);
	void ohpl_so_hc_install(OhplSoHc *host);
}

#endif
