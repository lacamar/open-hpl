#ifndef HPL_RUST_RESOURCES_H4_H
#define HPL_RUST_RESOURCES_H4_H

// C ABI of rust/src/resources/h4_ffi.rs, h4_handler.rs and vars.rs.

#include <cstddef>
#include <cstdint>
#include "resources/RustResourcesH3.h"

struct OhplH4Res;
struct OhplH2Vars;
struct OhplLoaderTable;

enum OhplH4Handler
{
	OHPL_H4_MESH_LOAD, OHPL_H4_MESH_SAVE, OHPL_H4_ANIMATION_LOAD, OHPL_H4_BITMAP_LOAD, OHPL_H4_BITMAP_SAVE,
	OHPL_H4_VIDEO_LOAD, OHPL_H4_WORLD_LOAD, OHPL_H4_MESH_SET_FULL_PATH, OHPL_H4_BITMAP_SET_FILE_NAME, OHPL_H4_MESH_CACHE_USABLE
};

struct OhplH4HandlerOps
{
	void* ctx;
	void (*log)(void*, int32_t level, const uint8_t*, size_t);
	void* (*call)(void*, int32_t what, void* loader, OhplH3WStr file, int64_t a, void* b);
};

extern "C" {
	void* ohpl_h4_handler_find(const OhplLoaderTable*, const OhplH4HandlerOps*, const uint8_t* name, size_t n);
	void* ohpl_h4_handler_run(const OhplLoaderTable*, const OhplH4HandlerOps*, int32_t what, const uint32_t* file, size_t n, int64_t a, void* b);

	bool ohpl_h4_res_add_dir(const OhplH4Res*, const uint32_t* dir, size_t dn, bool sub, const uint8_t* mask, size_t mn);
	void ohpl_h4_res_clear_dirs(const OhplH4Res*);
	void ohpl_h4_res_add_loader(OhplH4Res*, bool area, const uint8_t* name, size_t n, void* loader, bool setDefault);
	void* ohpl_h4_res_get_loader(const OhplH4Res*, bool area, const uint8_t* name, size_t n);
	bool ohpl_h4_res_dirs_file(const OhplH4Res*, const uint8_t* file, size_t n, const uint32_t* alt, size_t an);
}

#endif
