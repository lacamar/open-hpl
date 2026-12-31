#ifndef SOMA_RUST_SOMA_LUX_H
#define SOMA_RUST_SOMA_LUX_H

// C ABI of rust/src/somalux/. Plans and decisions come back as values or ordered ops; C++ replays them.

#include "hpl.h"

#include <cstddef>
#include <cstdint>

struct OhplGs3Pause
{
	bool mbMusic, mbSounds, mbAmbience, mbSavingEnabled;
	float mfSavingDisabledTime;
};

extern "C" {
	// scriptable
	uint64_t ohpl_gs3_hash64(const unsigned char *s, size_t n);
	float ohpl_gs3_easing(int kind, float t);

	// game
	float ohpl_slx_start_yaw(const hpl::cMatrixf *area);
	float ohpl_gs3_string_duration(float min, float start, float per_char, size_t chars);
}

static_assert(sizeof(OhplGs3Pause) == 8);
static_assert(sizeof(hpl::cMatrixf) == 64 && sizeof(hpl::cVector3f) == 12);

#endif // SOMA_RUST_SOMA_LUX_H
