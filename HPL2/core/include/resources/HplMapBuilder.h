#ifndef HPL_MAP_BUILDER_H
#define HPL_MAP_BUILDER_H

// C ABI between the .map/.map_cache parser and the code that builds engine objects from it.
// Mirrored by rust/src/hplmap/abi.rs.

#include <stddef.h>
#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
#define OHPL_NOEXCEPT noexcept
extern "C" {
#else
#define OHPL_NOEXCEPT
#endif

typedef struct { const char* p; size_t n; } OhplStr;
typedef struct { float x, y, z; } OhplF3;
typedef struct { float x, y; } OhplF2;
typedef struct { float r, g, b, a; } OhplF4;
typedef struct { float v[16]; } OhplMat4;
typedef const void* OhplXmlNode;

typedef void (*OhplNodeSink)(void*, OhplXmlNode) OHPL_NOEXCEPT;

// Read-only view of an element tree; nodes are opaque and stay valid while the tree lives.
typedef struct
{
	void* ctx;
	OhplXmlNode (*first_child)(void*, OhplXmlNode, OhplStr name) OHPL_NOEXCEPT;
	void (*children)(void*, OhplXmlNode, OhplNodeSink sink, void* sinkCtx) OHPL_NOEXCEPT;
	const char* (*attr)(void*, OhplXmlNode, OhplStr name) OHPL_NOEXCEPT;
	const char* (*value)(void*, OhplXmlNode) OHPL_NOEXCEPT;
} OhplXmlView;

typedef struct
{
	unsigned flags;
	bool logCache;
	OhplStr file;
} OhplMapOptions;

typedef struct { int type; OhplF3 size; OhplMat4 offset; } OhplCacheShape;

// Vertex array of a cached mesh. count = vertices * elemNum elements.
// compression != 0: data holds count floats whatever the format.
typedef struct
{
	int type;
	int format;
	int progVar;
	int elemNum;
	int compression;
	const void* data;
	size_t count;
} OhplCacheArray;

enum
{
	OHPL_MAP_PHASE_STATIC,
	OHPL_MAP_PHASE_STATIC_OBJECTS,
	OHPL_MAP_PHASE_PRIMITIVES,
	OHPL_MAP_PHASE_DECALS,
	OHPL_MAP_PHASE_COMBOS,
	OHPL_MAP_PHASE_ENTITIES
};

enum
{
	OHPL_MAP_OK,
	OHPL_MAP_NO_CONTENTS,
	OHPL_MAP_ABORT
};

typedef struct
{
	int minLeafObjects;
	float minSideLength;
	float maxSideLength;
	float maxIntersectionAmount;
	int maxVolumeCalcObjects;
	float minForceIntersectionRelativeSize;
} OhplMapBoxTreeParams;

typedef struct
{
	void* ctx;

	void (*log)(void*, OhplStr) OHPL_NOEXCEPT;
	void (*warning)(void*, OhplStr) OHPL_NOEXCEPT;
	void (*error)(void*, OhplStr) OHPL_NOEXCEPT;
	void (*phase)(void*, int phase, bool begin) OHPL_NOEXCEPT;

	void (*set_fog)(void*, bool active, OhplF4 color, float falloffExp, float start, float end, bool culling) OHPL_NOEXCEPT;
	void (*set_skybox)(void*, bool active, OhplF4 color, OhplStr texture) OHPL_NOEXCEPT;

	void* world;
	void* (*cube_map)(void*, OhplStr texture) OHPL_NOEXCEPT;

	void (*static_begin)(void*, const OhplMapBoxTreeParams*) OHPL_NOEXCEPT;
	void (*static_object)(void*, OhplStr name, OhplStr file, OhplF3 pos, OhplF3 rot, OhplF3 scale,
							bool collides, bool castShadows, int id) OHPL_NOEXCEPT;
	void (*static_plane)(void*, OhplStr name, OhplStr material, bool castShadows, bool collides, int id,
							OhplF3 pos, OhplF3 scale, OhplF3 rot, OhplF3 startCorner, OhplF3 endCorner,
							const OhplF2* uv4) OHPL_NOEXCEPT;
	void (*static_decal)(void*, OhplStr name, OhplF4 color, int id, OhplStr material, OhplXmlNode decalMesh) OHPL_NOEXCEPT;
	void (*static_loading_done)(void*) OHPL_NOEXCEPT;
	void (*static_combo)(void*, int groupId, const int* ids, size_t n) OHPL_NOEXCEPT;
	uintptr_t (*static_compile)(void*) OHPL_NOEXCEPT;
	const void* containerHost;
	void (*static_leaf)(void*, uintptr_t node) OHPL_NOEXCEPT;
	void (*static_end)(void*, int32_t* timeTotals) OHPL_NOEXCEPT;

	void (*set_fastload_material)(void*, bool on) OHPL_NOEXCEPT;
	void (*entity)(void*, OhplStr name, int id, bool active, OhplF3 pos, OhplF3 rot, OhplF3 scale,
					OhplStr file, OhplXmlNode userVars, const OhplMat4* transform, bool skipNonStatic) OHPL_NOEXCEPT;
	int (*area_loader)(void*, OhplStr areaType) OHPL_NOEXCEPT;
	void (*area)(void*, OhplStr name, int id, bool active, OhplF3 pos, OhplF3 rot, OhplF3 scale,
					OhplStr areaType, OhplXmlNode userVars, const OhplMat4* transform) OHPL_NOEXCEPT;
	int (*attach_billboard)(void*, OhplStr light, int billboardId) OHPL_NOEXCEPT;
	void (*fog_area)(void*, OhplXmlNode) OHPL_NOEXCEPT;
	void (*particle_system)(void*, OhplXmlNode) OHPL_NOEXCEPT;
	void (*sound)(void*, OhplXmlNode) OHPL_NOEXCEPT;
	void (*billboard)(void*, OhplXmlNode, void (*sink)(void*, int32_t, const uint8_t*, size_t), void* sinkCtx) OHPL_NOEXCEPT;
	void (*light)(void*, OhplXmlNode) OHPL_NOEXCEPT;

	void (*cache_header)(void*, int meshBodies, int shapeBodies, int meshEntities) OHPL_NOEXCEPT;
	// The mesh shape follows in the cache buffer and is read by the builder.
	void (*cache_mesh_body)(void*, OhplStr name, OhplStr material, bool blocksLight, bool charCollider) OHPL_NOEXCEPT;
	void (*cache_shape_body)(void*, OhplStr material, const OhplMat4* transform, bool charCollider,
								bool blocksLight, const OhplCacheShape* colliders, size_t n) OHPL_NOEXCEPT;
	void (*cache_mesh)(void*, OhplStr name, OhplStr material, bool castShadows, int vertexNum,
						const OhplCacheArray* arrays, size_t nArrays, const unsigned* indices, size_t nIndices) OHPL_NOEXCEPT;
} OhplMapBuilder;

typedef struct { OhplStr name; OhplStr material; bool blocksLight; bool charCollider; } OhplCacheBodyOut;
typedef struct
{
	OhplStr material;
	OhplMat4 transform;
	bool charCollider;
	bool blocksLight;
	size_t nColliders;
} OhplCacheShapeBodyOut;
typedef struct
{
	OhplStr name;
	OhplStr material;
	bool castShadows;
	unsigned long long vertexBuffer;
} OhplCacheMeshOut;

typedef struct
{
	void* ctx;
	void (*error)(void*, OhplStr) OHPL_NOEXCEPT;
	void (*body)(void*, void* body, OhplCacheBodyOut*) OHPL_NOEXCEPT;
	void (*write_body_shape)(void*, void* body) OHPL_NOEXCEPT;
	void (*shape_body)(void*, void* shapeBody, OhplCacheShapeBodyOut*) OHPL_NOEXCEPT;
	void (*collider)(void*, void* shapeBody, size_t i, OhplCacheShape*) OHPL_NOEXCEPT;
	void (*mesh)(void*, void* meshEntity, OhplCacheMeshOut*) OHPL_NOEXCEPT;
	void* const* bodies; size_t nBodies;
	void* const* shapeBodies; size_t nShapeBodies;
	void* const* meshes; size_t nMeshes;
} OhplMapCacheSource;

typedef struct { int vtxNum, idxNum; float matrix[16]; const float *arrays[5]; const unsigned *indices; } OhplMapCombineSrc;
typedef struct { float *arrays[5]; unsigned *indices; size_t vtxTotal, idxTotal; } OhplMapCombineDst;
bool ohpl_map_combine(const OhplMapCombineSrc *srcs, size_t n, bool all, const OhplMapCombineDst *dst);

typedef void (*OhplStrSink)(void*, OhplStr) OHPL_NOEXCEPT;
typedef struct
{
	void* ctx;
	bool (*load_file)(void*) OHPL_NOEXCEPT;
	bool (*load_text)(void*, const char* text) OHPL_NOEXCEPT;
	void (*save_text)(void*, OhplStrSink sink, void* sinkCtx) OHPL_NOEXCEPT;
	void (*error)(void*, OhplStr) OHPL_NOEXCEPT;
} OhplMapDocument;
bool ohpl_map_load_document(const OhplMapDocument *doc, OhplStr file, bool compressedMaps);

enum { kOhplMapSubMeshStatic, kOhplMapSubMeshPlane, kOhplMapSubMeshDecal };
typedef struct { OhplStr name; bool hasSolidCollider, oneSidedReflector; } OhplMapSubMeshIn;
typedef struct { bool keep, collides, charCollider, combine, visible; } OhplMapSubMeshFlags;
void ohpl_map_submesh_flags(unsigned source, bool collides, const OhplMapSubMeshIn *subs, size_t n, OhplMapSubMeshFlags *out);

#ifdef __cplusplus
}
#endif

#endif
