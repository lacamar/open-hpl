#ifndef HPL_RUST_MESH_H
#define HPL_RUST_MESH_H

// C ABI of rust/src/graphics/ffi.rs.

#include "math/RustTypes.h"
#include "graphics/GraphicsTypes.h"
#include <cstddef>
#include <cstdint>

namespace hpl {
	static_assert(sizeof(cKeyFrame) == 32 && offsetof(cKeyFrame, rotation) == 12 && offsetof(cKeyFrame, time) == 28, "cKeyFrame layout");
	static_assert(sizeof(cVertexBonePair) == 12 && offsetof(cVertexBonePair, boneIdx) == 4 && offsetof(cVertexBonePair, weight) == 8, "cVertexBonePair layout");

	struct OhplMeshData
	{
		const cVector3f* positions;
		const cVector3f* normals;
		const cVector3f* texcoords;
		uint32_t vertexCount;
		const unsigned int* indices;
		uint32_t indexCount;
	};

extern "C" {

OhplMeshData* ohpl_meshgen_box(const cVector3f*);
OhplMeshData* ohpl_meshgen_sky_box(float);
OhplMeshData* ohpl_meshgen_sphere(float, int, int);
OhplMeshData* ohpl_meshgen_cylinder(const cVector2f*, int);
OhplMeshData* ohpl_meshgen_capsule(const cVector2f*, int, int);
OhplMeshData* ohpl_meshgen_cone(const cVector2f*, int);
int ohpl_meshgen_plane(const cVector3f*, const cVector3f*, const cVector2f*, OhplMeshData**);
void ohpl_meshgen_wireframe_into(const unsigned int*, size_t, unsigned int*);
void ohpl_meshgen_free(OhplMeshData*);

}
}

#endif
