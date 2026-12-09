#ifndef HPL_RUST_RES_MGR_H
#define HPL_RUST_RES_MGR_H

// C ABI of rust/src/resmgr_ffi.rs.

#include <cstddef>
#include <cstdint>
#include <vector>

#include "system/SystemTypes.h"
#include "resources/FileSearcher.h"
#include "resources/ResourceManager.h"
#include "resources/RustResources.h"

struct OhplRmCustom;
struct OhplRmLoaders;

struct OhplRmBytes
{
	const uint8_t* p;
	size_t n;
};

extern "C" {

	OhplRmCustom* ohpl_rm_custom_new();
	void ohpl_rm_custom_free(OhplRmCustom*);

	int32_t ohpl_rm_mat_anim_mode(const uint8_t*, size_t);
	bool ohpl_rm_mat_texture_is_srgb(int32_t type);
	bool ohpl_rm_mat_anisotropy_accepted(float x, int32_t caps, int32_t max, float current);

	bool ohpl_rm_world_decal_vertices(const float* const* arrays, const size_t* lens, size_t verts, float* out);
}

#ifndef RM_STR
#define RM_STR(s) reinterpret_cast<const uint8_t*>((s).data()), (s).size()
#endif

namespace hpl {
	class iResourceBase;

	inline OhplRmBytes RmBytes(const tString& asStr) { return OhplRmBytes{reinterpret_cast<const uint8_t*>(asStr.data()), asStr.size()}; }

	// Names and extension lists handed to Rust.
	class cRmExts
	{
	public:
		template<class C>
		explicit cRmExts(const C& aList) { for(const tString& s : aList) mvBytes.push_back(RmBytes(s)); }
		const OhplRmBytes* data() const { return mvBytes.data(); }
		const OhplH3Str* h3() const { return reinterpret_cast<const OhplH3Str*>(mvBytes.data()); }
		size_t size() const { return mvBytes.size(); }
	private:
		std::vector<OhplRmBytes> mvBytes;
	};
}

#endif
