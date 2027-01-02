#ifndef SOMA_RUST_CORE_H
#define SOMA_RUST_CORE_H

// rust/src/somaent/ent_core.rs: plain-data state of cSomaLuxEntity, allocated and freed by Rust.

#include <cstddef>
#include <cstdint>
#include "RustSomaEntity.h"

#include "hpl.h"

// Layout of hpl::cID (script tID); the map's UID="a b c" attribute
struct cSomaID
{
	uint8_t mA = 0;
	int32_t mB = 0;
	int32_t mC = 0;
	bool operator==(const cSomaID &o) const { return mA == o.mA && mB == o.mB && mC == o.mC; }
};

using hpl::cColor;
using hpl::cMatrixf;
using hpl::cVector2f;
using hpl::cVector3f;

struct OhplSeCore
{
	bool mbSpawned;
	int meType;
	cSomaID mID;
	int mlParentType;
	cSomaID mParentID;
	bool mbActive;
	bool mbSleeping;
	bool mbAutoSleep;
	bool mbShowMesh;
	bool mbIsDoor;
	bool mbIsClosedDoor;
	bool mbInteractionDisabled;
	float mfMaxInteractDistance;
	float mfVariableUpdateRate;
	float mfVariableUpdateAcc;
	bool mbInteractedWith;
	cMatrixf m_mtxOnLoad;
	cVector3f mvScale;
	cVector3f mvMeshScaleMul;
	bool mbGlobalSpaceAnim;
	cVector3f mvSize;
	bool mbCheckOutsidePlayer;
	bool mbCharCollisionUntilStopped;
	bool mbCharCollisionUntilStoppedStarted;
	cVector3f mvBodyOffset;
	bool mbInteractCallbackAutoRemove;
	bool mbAnimMessageCallbackAutoRemove;
	bool mbLookAtCallbackAutoRemove;
	bool mbLookAtCheckCenter;
	bool mbLookAtCheckRay;
	float mfLookAtMaxDistance;
	float mfLookAtDelay;
	bool mbForceLookAtCheck;
	float mfLookAtCheckTimer;
	float mfLookAtCountdown;
	bool mbLookedAt;
	bool mbEffectsActive;
	bool mbStaticPhysics;
	bool mbAllowMapTransfer;
	float mfEffectsAlpha;
	float mfEffectsFadeSpeed;
	float mfEffectsOffAlpha;
	cColor mIllumBaseColor;
	bool mbIllumBaseSet;
	cSomaID mInteractLeaderID;
	float mfInteractConnectionState;
	cColor mEffectBaseColor;
	cColor mEffectColorFrom;
	cColor mEffectColorTo;
	float mfEffectColorTime;
	float mfEffectColorT;
	float mfMeshFadeAlpha;
	float mfMeshFadeSpeed;
	float mfLiquidAmount;
	float mfLiquidTarget;
	float mfLiquidSpeed;
	float mfHealth;
	bool mbBroken;
	bool mbBreakable;
	bool mbScriptCollision;
	bool mbProcDirty;
	bool mbStaticMoveSound;
	int mlStaticMoveLoopID;
	bool mbCameraInLiquid;
	bool mbPlayerInLiquid;
	float mfLiquidTime;
	float mfLiquidSurfaceY;
	cMatrixf m_mtxLiquidPlaced;
	bool mbCheckCollision;
	bool mbCheckCenterInArea;
	bool mbCheckDynamic;
	bool mbCheckStatic;
	bool mbCheckCharacters;
	float mfTimeSinceCheck;
	OhplGs1Move mMove;
	OhplGs1Rotate mRotate;
	int mlCurrentAnim;
	int mlGuiDraws;
	int mlGuiCalls;
	bool mbGuiActive;
	float mfGuiFade;
	float mfGuiFadeSpeed;
	float mfGuiFPS;
	float mfGuiTimeAcc;
	bool mbGuiSetUseInput;
	bool mbGuiUpdateWhenOutOfView;
	bool mbGuiDirty;
	float mfGuiCacheAtScreenSize;
	bool mbGuiCacheForced;
	cVector3f mvGuiOrigin;
	cVector3f mvGuiRight;
	cVector3f mvGuiDown;
	int mlAnimLoopSoundID;
	void *mpLiquidMesh;
	void *mpLiquidFog;
};

static_assert(sizeof(OhplSeCore) == 680, "OhplSeCore layout");

struct OhplSeText
{
	const unsigned char *p;
	size_t n;
	hpl::tString Str() const { return hpl::tString((const char *)p, n); }
};

enum { kOhplSeArg_FLOAT, kOhplSeArg_INT, kOhplSeArg_ADDRESS, kOhplSeArg_STRING, kOhplSeArg_BOOL };

struct OhplSeArg
{
	int kind;
	float f;
	int i;
	void *p;
	OhplSeText s;
};

static_assert(sizeof(OhplSeArg) == 40, "OhplSeArg layout");

struct OhplSeTrack
{
	hpl::cSubMeshEntity *sub;
	cMatrixf base;
	bool rotate, reverse;
	cVector3f axes;
	float min, max;
	int cycles;
	OhplSeText easing;
};

static_assert(sizeof(OhplSeTrack) == 120, "OhplSeTrack layout");

enum { kOhplSeTexture_USE_MIPMAPS, kOhplSeTexture_SRGB, kOhplSeTexture_ALLOCATE_RGBA_CLAMPED, kOhplSeTexture_FILTER, kOhplSeTexture_ANISOTROPY };

struct OhplSeGui
{
	void *imgui;
	void *sub_mesh;
	bool sub_mesh_rendered;
};

static_assert(sizeof(OhplSeGui) == 24, "OhplSeGui layout");

static_assert(sizeof(hpl::cPhysicsContactData) == 44 && offsetof(hpl::cPhysicsContactData, mfMaxContactTangentSpeed) == 4 && offsetof(hpl::cPhysicsContactData, mvContactNormal) == 8 && offsetof(hpl::cPhysicsContactData, mvContactPosition) == 20, "driver.rs Contact layout");

typedef void (*OhplSePushBox)(void *, const OhplGs1Obb *);

struct OhplSeShape
{
	int kind, subs;
	cMatrixf offset;
	cVector3f min, max, size;
};

static_assert(sizeof(OhplSeShape) == 108, "OhplSeShape layout");

struct OhplSeGridVert
{
	float x, z, u, v;
};

struct OhplSeFog
{
	cVector3f size;
	cColor color;
	float start, end, falloff, brightness;
	bool underwater, skybox;
};

static_assert(sizeof(OhplSeFog) == 48, "OhplSeFog layout");

struct OhplSeHooks
{
	bool (*on_interact)(void *, int type, void *body, const cVector3f &focus, OhplSeText data);
	void (*create_area_body)(void *, void *world);
	void (*clear_ids)();
	void (*register_bodies)(void *const *ents, size_t n);
	void (*object_id)(size_t obj, OhplSeText type, cSomaID *);
	size_t (*object_from_id)(const cSomaID &, OhplSeText type);
	bool (*closest_entity)(size_t map, const cVector3f &start, const cVector3f &dir, float len, int type, void **ent, size_t *body, float *dist);
	bool (*point_in_obb)(const OhplGs1Obb &, const cVector3f &);
	void (*entity_boxes)(void *, bool shapes, void (*push)(void *, const OhplGs1Obb *), void *);
	void (*shape_boxes)(void *shape, const cMatrixf &, OhplSePushBox, void *);
	void (*create_liquid)(void *, void *world);
	void (*place_liquid)(void *);
	void (*update_liquid)(void *, float dt, float step);
	void (*update_check_collision)(void *, float dt);
	float (*liquid_surface)(size_t map);
	bool (*is_on_screen)(void *, bool ray_cast);
	bool (*in_player_los)(void *, bool check_fov);
	bool (*ray_hits_entity)(void *, const cVector3f &start, const cVector3f &dir, float max_dist, float *dist);
	bool (*obb_overlap)(const OhplGs1Obb &, const OhplGs1Obb &);
	bool (*line_of_sight)(const cVector3f *from, const cVector3f *to, void *ignore);
	bool (*script_line_of_sight)(const cVector3f *from, const cVector3f *to, bool shadow, bool only_static, void *skip);
	bool (*player_looks_at)(void *);
	bool (*entities_collide)(void *, void *);
	void (*closest_body_callback)(void *, size_t map, OhplSeText func, const cVector3f *from, const cVector3f *dir, float len);
	size_t (*closest_body)(const cVector3f *from, const cVector3f *dir, float len, float *dist, cVector3f *normal);
	void (*for_matching)(OhplSeText name, void (*each)(void *ent, void *user), void *user);
	void *(*find_entity)(OhplSeText name);
};

extern OhplSeHooks gSomaSeHooks;

struct OhplSeSubMesh
{
	bool parent_is_body, has_material, translucent, shadow_caster;
};

struct OhplSeHost
{
	void (*get_matrix)(void *, cMatrixf *);
	void (*set_matrix_main)(void *, const cMatrixf *);
	void (*run_callback)(void *, int which);
	void *(*mesh)(void *);
	void (*mesh_coverage)(void *, float);
	void (*mesh_liquid)(void *, float);
	void (*capture_effect_defaults)(void *);
	void (*apply_effects_alpha)(void *);
	int (*anim_count)(void *);
	int (*anim_index)(void *, const unsigned char *, size_t);
	bool (*anim_active)(void *, int);
	void (*anim_fade_out)(void *, int, float);
	void (*anim_off)(void *, int);
	void (*anim_reset)(void *);
	void (*call_entity)(void *, OhplSeText decl, const OhplSeArg *, size_t, bool *ret);
	void (*call_map)(size_t map, OhplSeText decl, const OhplSeArg *, size_t);
	size_t (*map_or_current)(void *);
	const void *(*vars)(void *, bool instance);
	void *const *(*bodies)(void *, size_t *);
	void (*break_joints)(void *);
	size_t (*break_callback)(void *);
	void *(*create_entity)(size_t map, OhplSeText name, OhplSeText file, const cMatrixf *, const cVector3f *scale);
	void (*destroy_entity)(size_t map, void *);
	void (*play_sound)(size_t map, OhplSeText name, OhplSeText file, const cMatrixf *);
	void (*play_particles)(size_t map, OhplSeText name, OhplSeText file, const cMatrixf *);
	size_t (*own_map)(void *);
	bool (*arm_contacts)(void *, double start);
	void (*set_hooks)(void (*collide)(void *, void *body, void *other, const hpl::cPhysicsContactData *, double armed_at), const OhplSeHooks *);
	struct OhplSeNames *(*names)(void *);
	void (*update_gui_screen)(void *);
	void (*gui)(void *, OhplSeGui *);
	const void *(*roster)(size_t map);
	size_t (*screen_texture)(OhplSeText name);
	void (*screen_texture_set)(size_t texture, int op, int x, int y);
	size_t (*screen_buffer)(OhplSeText name, size_t texture);
	void (*screen_destroy)(size_t texture, size_t buffer);
	void *(*material)(void *sub_mesh, bool custom);
	bool (*material_named)(void *, OhplSeText name);
	void *(*material_new)(OhplSeText name, void *original);
	hpl::OhplH7Mat *(*material_state)(void *);
	void (*material_set)(void *sub_mesh, void *);
	void (*free_vars)(void *);
	hpl::OhplBv *(*screen_bounds)(void *);
	hpl::iFrameBuffer *(*frame_buffer)(hpl::cRendererCallbackFunctions *);
	void (*bind)(hpl::cRendererCallbackFunctions *, hpl::iFrameBuffer *, bool use_pos_and_size, const cColor *clear_color);
	void (*render_set)(hpl::cRendererCallbackFunctions *, hpl::cGuiSet *);
	void (*mipmaps)(hpl::iTexture *);
	void (*reset_projection)(hpl::cRendererCallbackFunctions *);
	void (*connections)(void *, void (*push)(void *, OhplSeText name, int states_used, bool invert), void *);
	void (*create_area_body)(void *, void *world, const cMatrixf *, const cVector3f *size);
	bool (*object_alive)(size_t obj, OhplSeText type, int creation);
	int (*sound_creation_id)(size_t obj);
	size_t (*cast_entity)(size_t obj, OhplSeText type);
	size_t (*cast_joint)(size_t obj, OhplSeText type);
	void (*shape)(void *, OhplSeShape *);
	void *(*sub_shape)(void *, int);
	void *(*body_shape)(size_t body);
	void (*body_bounds)(size_t body, cVector3f *min, cVector3f *max);
	bool (*mesh_bounds)(void *, cVector3f *min, cVector3f *max);
	bool (*player_box)(cVector3f *center, cVector3f *size);
	bool (*cast_ray)(size_t map, const cVector3f *from, const cVector3f *to, void (*push)(void *, float dist, size_t body, const cVector3f *normal), void *);
	void *(*character_owner)(size_t body);
	void *(*mesh_new)(OhplSeText name);
	void (*mesh_add_grid)(void *mesh, OhplSeText sub, OhplSeText material, float normal_y, const OhplSeGridVert *, size_t, const int *indices, size_t);
	void *(*mesh_entity)(void *world, OhplSeText name, void *mesh);
	void *(*fog_new)(void *world, OhplSeText name, const OhplSeFog *);
	void (*place_liquid)(void *mesh, void *fog, const cMatrixf *rotation, const cMatrixf *, const cVector3f *position, bool mesh_visible, bool fog_visible);
	void (*impact)(size_t map, OhplSeText material, float speed, void (*push)(void *, OhplSeText particles, OhplSeText sound), void *);
	size_t (*player_motion)(float dt, cVector3f *velocity);
	bool (*bodies_in_box)(size_t map, const cVector3f *min, const cVector3f *max, void (*push)(void *, size_t body), void *);
	void (*underwater)(bool enter);
	bool (*player_camera)(cVector3f *position, cVector3f *forward);
	bool (*player_dead)();
	bool (*camera_sees)(const cVector3f *min, const cVector3f *max);
	size_t (*agent_body)(void *);
	bool (*sub_meshes)(size_t body, void *ent, void (*push)(void *, const OhplSeSubMesh *), void *);
	void (*camera_axes)(cVector3f *up, cVector3f *right);
};

struct OhplSeAttachment
{
	OhplSeText parent, socket;
	void *body;
	hpl::cMatrixf parent_prev, offset;
	bool use_rotation, locked;
};

struct OhplSeSocket
{
	OhplSeText name;
	void *bone;
	cMatrixf offset;
	void *node;
};

struct OhplSeAttachParts
{
	size_t camera, main_body, mesh, player_body;
};

struct OhplSeMethodHost
{
	void *(*str_ref)(void *, int);
	void *(*var_ref)(void *, OhplSeText);
	OhplSeText (*script_class)(void *);
	void (*set_active)(void *, bool);
	void (*set_matrix)(void *, const cMatrixf *);
	void (*set_saved)(void *, bool);
	void (*set_effects)(void *, bool, bool);
	void (*enable_body)(void *);
	void (*release)(void *);
	void *(*main_body)(void *);
	void *(*soma_body)(void *);
	OhplSeText (*body_name)(void *);
	int (*body_id)(void *);
	void *const *(*joints)(void *, size_t *);
	void (*wake)(void *);
	void (*auto_sleep)(void *, bool);
	float (*limit_max_speed)(void *, bool);
	void (*set_limit_sound)(void *, bool, OhplSeText, float, float);
	void *(*sub_mesh)(void *, int);
	void (*local_matrix)(void *, cMatrixf *);
	void (*world_matrix)(void *, cMatrixf *);
	void (*set_entity_matrix)(void *, const cMatrixf *);
	void (*set_entity_position)(void *, const cVector3f *);
	void (*add_child)(void *, void *);
	void (*attach_parts)(void *, OhplSeAttachParts *);
	int (*call_int)(void *, OhplSeText, int, void *);
	bool (*anim_playing)(void *);
	int (*play_animation)(void *, OhplSeText, float, bool, OhplSeText);
	void (*queue_animation)(void *, OhplSeText, bool);
	void (*normalize_animations)(void *, bool);
	void *(*anim_state)(void *, int);
	void (*anim_pause)(void *, int, bool);
	OhplSeText (*anim_name)(void *, int);
	void (*create_gui)(void *, const cVector2f *, const cColor *, const cColor *);
	bool (*setup_gui_screen)(void *, OhplSeText);
	void (*set_gui_3d)(void *, const cColor *);
	void (*warning)(OhplSeText);
	void (*clear_gui_input)();
	void (*set_input_focus)(void *, bool);
	void *(*script_focus)();
	void *(*world_of_map)(size_t);
	void *(*world_of_mesh)(void *);
	void *(*create_sound)(void *, OhplSeText, OhplSeText, bool);
	void *(*create_particles)(void *, OhplSeText, OhplSeText);
	void *(*sound_entity)(void *);
	bool (*sound_exists)(void *, void *, int);
	void (*sound_fade)(void *, bool);
	void (*dont_save)(void *);
	OhplSeText (*entity_name)(void *);
	void (*error)(OhplSeText);
	bool (*part)(void *, int, int, void **, OhplSeText *);
	void (*add_connection)(void *, OhplSeText, OhplSeText, bool, int);
	void (*remove_connections)(void *, const OhplSeText *);
	void (*add_collide)(void *, OhplSeText, OhplSeText);
	void (*remove_collide)(void *, OhplSeText);
	bool (*has_collide)(void *);
	bool (*socket)(void *, int, OhplSeSocket *);
	void (*new_socket_node)(void *, int);
	void (*set_node_matrix)(void *, const cMatrixf *);
	void (*bone_matrix)(void *, cMatrixf *);
	void (*bone_add)(void *, void *);
};

struct OhplSeWorldHost
{
	void *(*vertex_buffer)(void *);
	void (*buffer_bounds)(void *, cVector3f *, cVector3f *);
	void (*anim_relative_time)(void *, int, float);
	void *(*body_extra)(void *, int);
	void (*custom_material)(void *, OhplSeText, OhplSeText);
	void (*set_static_physics)(void *, bool);
	void (*disable_collision_outside)(void *, bool);
	void (*set_collide_character)(size_t, bool);
	bool (*collides_character)(size_t);
	void (*module_call)(void *, OhplSeText, const OhplSeArg *, size_t);
	int (*joint_type)(void *);
};

struct OhplSeHosts
{
	const OhplSeHost *host;
	const OhplSeMethodHost *methods;
	const OhplSeWorldHost *world;
	size_t core_offset;
	size_t extra_offset;
};

extern "C"
{
	void ohpl_se_update_move(OhplSeCore *, void *ent, const OhplSeHost *, float dt);
	void *ohpl_se_attach_entity(void *ent);
	void ohpl_se_animation_event(void *ent, void *mesh, int type, OhplSeText value, OhplSeText socket);
	bool ohpl_se_socket_matrix(void *ent, OhplSeText name, cMatrixf *out);
	void *ohpl_se_socket_node(void *ent, int idx);
	void ohpl_se_update_socket_nodes(void *ent);
	void ohpl_se_draw_screens(const void *ents, size_t, const hpl::cCamera *, const hpl::cFrustum *, void *functions, hpl::OhplRenderState *, const hpl::OhplRfBackend *);
	OhplSeCore *ohpl_se_core_new();
	void ohpl_se_destroy(void *ent, OhplSeCore *, struct OhplSeNames *);
	struct OhplSeNames;
	OhplSeNames *ohpl_se_names_new();
	void *ohpl_se_body_by_name(void *ent, OhplSeText name);
	void ohpl_se_attach_to(void *ent, void *parent, void *body, OhplSeText socket, bool use_rotation, bool snap, bool locked);
	void ohpl_se_remove_attachment(void *ent);
	void ohpl_se_update_attachment(void *ent);
	bool ohpl_se_attachment_get(void *ent, OhplSeAttachment *out);
	void ohpl_se_attachment_set(void *ent, const OhplSeAttachment *);
	void ohpl_se_proc_add(OhplSeNames *, OhplSeText name, const OhplSeTrack *, size_t);
	const unsigned char *ohpl_se_names_get(const OhplSeNames *, size_t, size_t *len);
	const unsigned char *ohpl_se_var_get(OhplSeNames *, const unsigned char *, size_t, bool insert, size_t *len);
	void ohpl_se_var_set(OhplSeNames *, const unsigned char *, size_t, const unsigned char *, size_t);
	void ohpl_se_var_clear(OhplSeNames *);
	const unsigned char *ohpl_se_var_at(const OhplSeNames *, size_t, const unsigned char **k, size_t *kl, size_t *vl);
	void ohpl_se_names_set(OhplSeNames *, size_t, const unsigned char *, size_t len);
}

#endif
