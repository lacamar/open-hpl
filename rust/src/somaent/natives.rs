use super::actions;
use super::driver::{Ent, Host};
use super::ent_core::Core;
use super::interact;
use super::interaction::{self, TYPE_PLAYER, entities};
use super::methods;
use super::world;
use crate::somascript::s2_as::{Engine, Frame, Soma};
use crate::string::{
    float_to_string, int_to_string, matches_wildcard, to_bool, token_to_float, token_to_int,
};
use crate::types::Color;
use std::ffi::c_void;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

pub(super) const ENTITY_TYPES: [&str; 6] = [
    "iLuxEntity",
    "cLuxProp",
    "cLuxArea",
    "cLuxAgent",
    "cLuxCritter",
    "cLuxLiquidArea",
];

static CORE_OFFSET: AtomicUsize = AtomicUsize::new(0);
static HOST: AtomicPtr<Host> = AtomicPtr::new(std::ptr::null_mut());
static ENGINE: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

pub(super) fn host() -> &'static Host {
    unsafe { &*HOST.load(Ordering::Relaxed) }
}

pub(super) fn script_engine() -> Engine {
    Engine(ENGINE.load(Ordering::Relaxed))
}

#[cfg(test)]
pub(super) fn install(core_offset: usize, host: &'static Host) {
    CORE_OFFSET.store(core_offset, Ordering::Relaxed);
    HOST.store(std::ptr::from_ref(host).cast_mut(), Ordering::Relaxed);
}

pub(super) fn core_at<'a>(ent: *mut c_void) -> &'a mut Core {
    let slot = ent
        .cast::<u8>()
        .wrapping_add(CORE_OFFSET.load(Ordering::Relaxed));
    unsafe { &mut **slot.cast::<*mut Core>() }
}

#[allow(clippy::mut_from_ref)]
fn core(f: &Frame) -> &mut Core {
    core_at(f.this)
}

pub(super) fn ent_at<'a>(ent: *mut c_void) -> Ent<'a> {
    Ent {
        c: core_at(ent),
        ctx: ent,
        h: host(),
    }
}

pub(super) fn set_gui_active(c: &mut Core, on: bool, fade: f32) {
    c.mbGuiDirty = true;
    if fade > 0.0 {
        c.mfGuiFadeSpeed = if on { 1.0 } else { -1.0 } / fade;
        c.mbGuiActive |= on;
        return;
    }
    c.mfGuiFadeSpeed = 0.0;
    c.mfGuiFade = f32::from(u8::from(on));
    c.mbGuiActive = on;
}

pub(super) fn stop_move(c: &mut Core) {
    c.mMove.stop();
    c.mRotate.stop();
}

pub(super) fn for_matching<F: FnMut(*mut c_void)>(name: &[u8], mut each: F) {
    let map = unsafe { (host().map_or_current)(std::ptr::null_mut()) };
    if map == 0 {
        return;
    }
    let player_pattern = name.eq_ignore_ascii_case(b"player");
    for (ent, core, names) in entities(map) {
        let (core, names) = unsafe { (&*core, &*names) };
        if matches_wildcard(name, names.name()) || (player_pattern && core.meType == TYPE_PLAYER) {
            each(ent as *mut c_void);
        }
    }
}

fn var_of<'a>(ent: *mut c_void, key: &[u8]) -> &'a [u8] {
    unsafe { &*(host().names)(ent) }.var(key)
}

fn set_var(ent: *mut c_void, key: &[u8], value: Vec<u8>) {
    unsafe { &mut *(host().names)(ent) }.set_var(key, value);
}

fn inc_var_int(ent: *mut c_void, key: &[u8], by: i32) {
    let sum = token_to_int(var_of(ent, key)).wrapping_add(by);
    set_var(ent, key, int_to_string(sum, 0));
}

fn inc_var_float(ent: *mut c_void, key: &[u8], by: f32) {
    let sum = token_to_float(var_of(ent, key)) + by;
    set_var(ent, key, float_to_string(sum, 20, false));
}

fn register_vars(s: &Soma, t: &str) {
    s.method_new(t, "void IncVarInt(const tString&in asName, int alX)", |f| {
        inc_var_int(f.this, f.str_arg(0), f.arg(1))
    });
    s.method_new(
        t,
        "void IncVarFloat(const tString&in asName, float afX)",
        |f| inc_var_float(f.this, f.str_arg(0), f.arg(1)),
    );
    s.method_new(t, "bool GetVarBool(const tString&in asName)", |f| {
        f.ret(to_bool(var_of(f.this, f.str_arg(0))))
    });
    s.method_new(t, "int GetVarInt(const tString&in asName)", |f| {
        f.ret(token_to_int(var_of(f.this, f.str_arg(0))))
    });
    s.method_new(t, "float GetVarFloat(const tString&in asName)", |f| {
        f.ret(token_to_float(var_of(f.this, f.str_arg(0))))
    });
}

pub(super) fn mesh_owner(mesh: *mut c_void) -> Option<*mut c_void> {
    let mut owner = None;
    for_matching(b"*", |ent| {
        if owner.is_none() && unsafe { (host().mesh)(ent) } == mesh {
            owner = Some(ent);
        }
    });
    owner
}

macro_rules! getters {
    ($s:expr, $t:expr; $($decl:literal => $field:ident),* $(,)?) => {
        $($s.method_new($t, $decl, |f| f.ret(core(f).$field));)*
    };
}

macro_rules! setters {
    ($s:expr, $t:expr; $($decl:literal => $field:ident: $ty:ty),* $(,)?) => {
        $($s.method_new($t, $decl, |f| core(f).$field = f.arg::<$ty>(0));)*
    };
}

pub(super) fn register_entity(e: Engine, t: &str) {
    let s = Soma(e);
    register_vars(&s, t);
    s.method_new(t, "const tID& GetID()", |f| f.ret_ref(&raw mut core(f).mID));
    s.method_new(t, "const cMatrixf& GetOnLoadTransform()", |f| {
        f.ret_ref(&raw mut core(f).m_mtxOnLoad)
    });
    s.method_new(t, "const cVector3f& GetOnLoadScale()", |f| {
        f.ret_ref(&raw mut core(f).mvScale)
    });
    getters!(s, t;
        "eLuxEntityType GetEntityType()" => meType,
        "bool IsActive()" => mbActive,
        "cVector3f GetMeshScaleMul()" => mvMeshScaleMul,
        "int GetParentType()" => mlParentType,
        "tID GetParentId()" => mParentID,
        "bool IsSleeping()" => mbSleeping,
        "bool GetAutoSleep()" => mbAutoSleep,
        "bool GetIsBreakable()" => mbBreakable,
        "int GetCurrentAnimationIndex()" => mlCurrentAnim,
        "bool GetGuiSetUseInput()" => mbGuiSetUseInput,
        "bool IsGuiActive()" => mbGuiActive,
        "bool IsInteractedWith()" => mbInteractedWith,
        "float GetVariableUpdateRate()" => mfVariableUpdateRate,
        "bool GetInteractionDisabled()" => mbInteractionDisabled,
        "bool IsLookedAtByPlayer()" => mbLookedAt,
        "bool GetEffectsActive()" => mbEffectsActive,
        "float GetEffectsAlpha()" => mfEffectsAlpha,
    );
    setters!(s, t;
        "void SetIsBreakable(bool abX)" => mbBreakable: bool,
        "void SetGuiVariableFPS(float afX)" => mfGuiFPS: f32,
        "void SetGuiSetUseInput(bool)" => mbGuiSetUseInput: bool,
        "void SetGuiUpdateWhenOutOfView(bool abX)" => mbGuiUpdateWhenOutOfView: bool,
        "void SetGuiCacheAtScreenSize(float afX)" => mfGuiCacheAtScreenSize: f32,
        "void SetIsInteractedWith(bool abX)" => mbInteractedWith: bool,
        "void SetMaxInteractDistance(float afX)" => mfMaxInteractDistance: f32,
        "void SetVariableUpdateRate(float afX)" => mfVariableUpdateRate: f32,
        "void SetInteractionDisabled(bool abX)" => mbInteractionDisabled: bool,
        "void SetForceLookAtCheck(bool abX)" => mbForceLookAtCheck: bool,
        "void SetLookAtCheckCenterOfScreen(bool abX)" => mbLookAtCheckCenter: bool,
        "void SetLookAtCheckRayIntersection(bool abX)" => mbLookAtCheckRay: bool,
        "void SetLookAtMaxDistance(float afX)" => mfLookAtMaxDistance: f32,
        "void SetCustomEffectsOffAlpha(float afAlpha)" => mfEffectsOffAlpha: f32,
    );
    s.method_new(t, "void Sleep()", |f| core(f).mbSleeping = true);
    s.method_new(t, "void StopAllAnimations(float afFadeTime)", |f| {
        ent_at(f.this).stop_animations(f.arg(0))
    });
    s.method_new(
        t,
        "void StopAnimation(const tString&in asName, float afFadeTime)",
        |f| {
            let mut e = ent_at(f.this);
            let i = e.anim_index(f.str_arg(0));
            e.stop_animation(i, f.arg(1));
        },
    );
    s.method_new(t, "void StopAnimation(int alIdx, float afFadeTime)", |f| {
        ent_at(f.this).stop_animation(f.arg(0), f.arg(1))
    });
    s.method_new(
        t,
        "void SetGuiActive(bool abX, float afFadeTime=0.0f)",
        |f| set_gui_active(core(f), f.arg(0), f.arg(1)),
    );
    s.method_new(t, "void ChangeConnectionState(int alState)", |f| {
        interaction::change_connection_state(f.this, f.arg(0))
    });
    s.method_new(
        t,
        "bool OnInteract(int alType, iPhysicsBody@ apBody, const cVector3f &in avFocusPos, const tString&in asData)",
        |f| {
            f.ret(interaction::on_interact(
                f.this,
                f.arg(0),
                f.handle_arg(1),
                f.rf(2),
                f.str_arg(3),
            ));
            f.release_handles();
        },
    );
    s.method_new(t, "void SetDisableBreakable(bool abX)", |f| {
        if f.arg::<bool>(0) {
            core(f).mbBreakable = false;
        }
    });
    s.method_new(t, "void ForceGuiCacheUpdate()", |f| {
        let c = core(f);
        c.mbGuiDirty = true;
        c.mbGuiCacheForced = true;
    });
    s.method_new(t, "float GetMaxInteractDistance()", |f| {
        f.ret(actions::max_interact_distance(f.this))
    });
    s.method_new(
        t,
        "bool CanInteract(int alType, iPhysicsBody@ apBody)",
        |f| {
            f.ret(actions::can_interact(f.this, f.arg(0), f.handle_arg(1)));
            f.release_handles();
        },
    );
    s.method_new(t, "void SetEffectBaseColor(const cColor&in aColor)", |f| {
        set_effect_color(f.this, *f.rf(0))
    });
    s.method_new(
        t,
        "void FadeEffectBaseColor(const cColor &in aDestColor, float afTime)",
        |f| ent_at(f.this).fade_effect_color(*f.rf(0), f.arg(1)),
    );
    s.method_new(t, "bool IsEffectsFading()", |f| {
        f.ret(core(f).mfEffectsFadeSpeed != 0.0)
    });
}

pub(super) fn has_type(e: Engine, t: &str) -> bool {
    cfg!(test) || e.type_by_name(t.as_bytes()).is_some()
}

fn set_effect_color(ent: *mut c_void, col: Color) {
    let mut e = ent_at(ent);
    e.c.mfEffectColorTime = 0.0;
    e.set_effect_base_color(col);
}

fn register_props(e: Engine) {
    let s = Soma(e);
    for t in ["cLuxProp", "cLuxArea"]
        .into_iter()
        .filter(|t| has_type(e, t))
    {
        s.method(t, "void SetCheckCollision(bool abX)", |f| {
            core(f).mbCheckCollision = f.arg::<bool>(0)
        });
        s.method(t, "bool GetCheckCollision()", |f| {
            f.ret(core(f).mbCheckCollision)
        });
    }
    for t in ["cLuxProp", "cLuxArea", "cLuxLiquidArea"]
        .into_iter()
        .filter(|t| has_type(e, t))
    {
        s.method(t, "void StopMove()", |f| stop_move(core(f)));
    }
    s.func(
        "void Entity_StopAnimation(const tString &in asEntityName)",
        |f| for_matching(f.str_arg(0), |p| ent_at(p).stop_animations(0.0)),
    );
    s.func(
        "void Entity_SetEffectBaseColor(const tString &in asEntityName,const cColor&in aColor)",
        |f| for_matching(f.str_arg(0), |p| set_effect_color(p, *f.rf(1))),
    );
    s.func(
        "void Entity_FadeEffectBaseColor(const tString &in asEntityName,const cColor&in aColor, float afTime)",
        |f| for_matching(f.str_arg(0), |p| ent_at(p).fade_effect_color(*f.rf(1), f.arg(2))),
    );
    s.func(
        "void Entity_PlayProcAnimation(const tString &in asEntityName, const tString &in asAnimation, float afLength, bool abLoop=false, float afAmountFadeTime=0.1, float afSpeedFadeTime = -1.0f)",
        |f| {
            for_matching(f.str_arg(0), |p| {
                actions::play_proc_animation(p, f.str_arg(1), f.arg(2), f.arg(3), f.arg(4), f.arg(5))
            })
        },
    );
    s.method(
        "cMeshEntity",
        "void ProcPlayFadeToName(const tString &in asName,float afAnimTime,bool abLoop, float afFadeTime)",
        |f| {
            if let Some(p) = mesh_owner(f.this) {
                actions::play_proc_animation(p, f.str_arg(0), f.arg(1), f.arg(2), f.arg(3), -1.0)
            }
        },
    );
    s.func(
        "void Terminal_SetGuiActive(const tString& in asName, bool abX, float afFadeTime=0.0f)",
        |f| {
            let (on, fade) = (f.arg(1), f.arg(2));
            for_matching(f.str_arg(0), |p| set_gui_active(core_at(p), on, fade));
        },
    );
    s.func(
        "void Prop_StopMovement(const tString &in asPropName)",
        |f| for_matching(f.str_arg(0), |p| stop_move(core_at(p))),
    );
    for t in ENTITY_TYPES.into_iter().filter(|t| has_type(e, t)) {
        s.method(
            t,
            "void GiveDamage(float afAmount, int alStrength, const tString&in asType, const tString&in asSource)",
            |f| actions::give_damage(f.this, f.arg(0), f.arg(1), f.str_arg(2), f.str_arg(3)),
        );
        s.method(t, "bool CollidesWithPlayer()", |f| {
            f.ret(actions::collides_with_player(f.this))
        });
        s.method(
            t,
            "bool CheckCharacterCollision(iCharacterBody @apBody, cLuxMap @apMap)",
            |f| {
                f.ret(actions::collides_with_character(f.this, f.handle_arg(0)));
                f.release_handles();
            },
        );
        s.method(t, "bool CheckEntityCollision(iLuxEntity@ apEntity)", |f| {
            f.ret(actions::collides_with_entity(f.this, f.handle_arg(0)));
            f.release_handles();
        });
    }
    for t in ["cLuxProp", "cLuxCritter"]
        .into_iter()
        .filter(|t| has_type(e, t))
    {
        s.method(t, "void SetHealth(float afX)", |f| {
            actions::set_health(f.this, f.arg(0))
        });
    }
    s.func(
        "void Prop_SetHealth(const tString &in asPropName, float afHealth)",
        |f| for_matching(f.str_arg(0), |p| actions::set_health(p, f.arg(1))),
    );
    s.func(
        "void Prop_AddHealth(const tString &in asPropName, float afHealth)",
        |f| {
            for_matching(f.str_arg(0), |p| {
                actions::set_health(p, core_at(p).mfHealth + f.arg::<f32>(1))
            })
        },
    );
    if has_type(e, "cLuxProp") {
        register_prop_only(&s);
        interact::register(&s);
    }
    if has_type(e, "cLuxArea") {
        s.method("cLuxArea", "const cVector3f& GetSize()", |f| {
            f.ret_ref(&raw mut core(f).mvSize)
        });
    }
}

fn register_prop_only(s: &Soma) {
    s.method("cLuxProp", "void Break()", |f| {
        actions::break_entity(f.this)
    });
    s.method("cLuxProp", "bool IsMoving()", |f| {
        f.ret(core(f).mMove.moving)
    });
    s.method("cLuxProp", "void SetLiquidAmount(float afAmount)", |f| {
        ent_at(f.this).set_liquid(f.arg(0))
    });
    s.method(
        "cLuxProp",
        "void FadeLiquidAmountTo(float afTargetAmount, float afTime)",
        |f| ent_at(f.this).fade_liquid(f.arg(0), f.arg(1)),
    );
    s.method("cLuxProp", "float GetHealth()", |f| f.ret(core(f).mfHealth));
    s.method("cLuxProp", "float GetLastInteractConnectionState()", |f| {
        f.ret(core(f).mfInteractConnectionState)
    });
    s.method("cLuxProp", "void SetAllowMapTransfer(bool abX)", |f| {
        core(f).mbAllowMapTransfer = f.arg::<bool>(0)
    });
    s.method("cLuxProp", "bool GetAllowMapTransfer()", |f| {
        f.ret(core(f).mbAllowMapTransfer)
    });
    s.method("cLuxProp", "bool GetStaticPhysics()", |f| {
        f.ret(core(f).mbStaticPhysics)
    });
    s.method("cLuxProp", "void EnableCharCollisionUntilStopped()", |f| {
        let c = core(f);
        c.mbCharCollisionUntilStopped = true;
        c.mbCharCollisionUntilStoppedStarted = false;
    });
    s.method_new(
        "cLuxProp",
        "void SetScriptCollisionCallbackActive(bool abX)",
        |f| actions::set_script_collision(f.this, f.arg(0)),
    );
}

#[repr(C)]
pub struct Hosts {
    host: *const Host,
    methods: *const methods::MethodHost,
    world: *const world::WorldHost,
    core_offset: usize,
    extra_offset: usize,
}

pub(crate) unsafe fn register_natives(engine: *mut c_void, hosts: &Hosts) {
    CORE_OFFSET.store(hosts.core_offset, Ordering::Relaxed);
    HOST.store(hosts.host.cast_mut(), Ordering::Relaxed);
    methods::set_host(hosts.methods);
    world::set_host(hosts.world, hosts.extra_offset);
    ENGINE.store(engine, Ordering::Relaxed);
    unsafe { ((*hosts.host).set_hooks)(actions::collide_from_contact, &interaction::HOOKS) };
    let e = Engine(engine);
    world::register_mesh(e);
    for t in ENTITY_TYPES.into_iter().filter(|t| has_type(e, t)) {
        methods::register(e, t);
    }
    register_props(e);
    world::register(e);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::somaent::driver::tests::{MESH, take};
    use crate::somaent::fake::FakeEnt;
    use crate::somaent::fake::PHYSICS;
    use crate::somalux::roster::Roster;
    use crate::somascript::s2_as::testreg;

    #[test]
    fn set_effect_color_cancels_a_running_fade() {
        let mut e = FakeEnt::new();
        let p = e.ptr();
        let color = |r| Color {
            r,
            ..Default::default()
        };
        ent_at(p).fade_effect_color(color(1.0), 2.0);
        assert_eq!(core_at(p).mfEffectColorTime, 2.0);
        assert!(take().is_empty());
        set_effect_color(p, color(0.5));
        actions::update_fades(p, 1.0);
        assert_eq!(core_at(p).mEffectBaseColor, color(0.5));
        assert_eq!(take(), ["fx", "fx"]);
    }

    #[test]
    fn gui_active_snaps_without_fade_and_fades_with_it() {
        let mut c = Core::default();
        set_gui_active(&mut c, true, 0.0);
        assert!(c.mbGuiActive && c.mbGuiDirty);
        assert_eq!((c.mfGuiFade, c.mfGuiFadeSpeed), (1.0, 0.0));
        set_gui_active(&mut c, false, 0.5);
        assert!(c.mbGuiActive);
        assert_eq!(c.mfGuiFadeSpeed, -2.0);
        set_gui_active(&mut c, false, 0.0);
        assert!(!c.mbGuiActive && c.mfGuiFade == 0.0);
    }

    #[test]
    fn script_variables_increment_from_missing_or_present_values() {
        let mut e = FakeEnt::named("door");
        inc_var_int(e.ptr(), b"n", 3);
        inc_var_int(e.ptr(), b"n", -5);
        assert_eq!(var_of(e.ptr(), b"n"), b"-2");
        set_var(e.ptr(), b"f", b"1.5".to_vec());
        inc_var_float(e.ptr(), b"f", 0.25);
        assert_eq!(token_to_float(var_of(e.ptr(), b"f")), 1.75);
        assert_eq!(var_of(e.ptr(), b"absent"), b"");
    }

    #[test]
    fn mesh_owner_is_the_first_entity_with_that_mesh() {
        let (mut first, mut second) = (FakeEnt::named("door"), FakeEnt::named("player"));
        let mut map = Roster::default();
        first.join(&mut map);
        second.join(&mut map);
        PHYSICS.with_borrow_mut(|p| p.current_map = &raw const map as usize);
        assert_eq!(mesh_owner(MESH), Some(first.ptr()));
        let found = |pattern: &[u8]| {
            let mut out = Vec::new();
            for_matching(pattern, |e| out.push(e));
            out
        };
        assert_eq!(found(b"do*"), [first.ptr()]);
        second.core.meType = TYPE_PLAYER;
        assert_eq!(found(b"PLAYER"), [second.ptr()]);
        assert_eq!(mesh_owner(std::ptr::null_mut()), None);
    }

    #[test]
    fn stop_move_halts_move_and_rotate() {
        let mut c = Core::default();
        c.mMove.moving = true;
        c.mRotate.mode = 1;
        stop_move(&mut c);
        assert!(!c.mMove.moving && c.mRotate.mode == 0);
    }

    #[test]
    fn script_collision_native_arms_the_entity_when_switched_on() {
        let mut e = FakeEnt::new();
        register_prop_only(&Soma(Engine(std::ptr::null_mut())));
        let entries = testreg::REG.with(|r| std::mem::take(&mut *r.borrow_mut()));
        let decl = b"void SetScriptCollisionCallbackActive(bool abX)";
        let natives: Vec<_> = entries.iter().filter(|n| n.1 == decl).collect();
        assert_eq!(natives.len(), 1);
        assert_eq!(natives[0].0.as_deref(), Some(&b"cLuxProp"[..]));
        let mut call = |mut on: bool| {
            let mut f = Frame::mock(e.ptr(), std::ptr::null_mut());
            f.set_slot(0, (&raw mut on).cast());
            testreg::call(&natives[0].2, &f);
            (e.core.mbScriptCollision, e.armed_at.is_some())
        };
        assert_eq!(call(false), (false, false));
        assert_eq!(call(true), (true, true));
        assert_eq!(call(false), (false, true));
    }
}
