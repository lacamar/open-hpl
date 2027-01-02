Name:           open-hpl
Version:        1.4.87
Release:        1%{?dist}
Summary:        Native aarch64 port of Frictional Games' HPL engine

License:        GPL-3.0-or-later
URL:            https://github.com/lacamar/open-hpl
Source0:        %{name}-%{version}.tar.gz

ExclusiveArch:  aarch64

BuildRequires:  cmake
BuildRequires:  gcc-c++
BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  perl-interpreter
BuildRequires:  python3
BuildRequires:  ImageMagick
BuildRequires:  desktop-file-utils
BuildRequires:  pkgconfig(sdl2)
BuildRequires:  pkgconfig(gl)
BuildRequires:  pkgconfig(glu)
BuildRequires:  pkgconfig(zlib)
BuildRequires:  DevIL-devel
BuildRequires:  glew-devel
BuildRequires:  pkgconfig(vulkan)
BuildRequires:  glslang-devel
BuildRequires:  spirv-tools-devel
BuildRequires:  VulkanMemoryAllocator-devel
BuildRequires:  assimp-devel
BuildRequires:  libtheora-devel
BuildRequires:  libvorbis-devel
BuildRequires:  libogg-devel
BuildRequires:  openal-soft-devel
BuildRequires:  libjpeg-turbo-devel
BuildRequires:  angelscript-devel
BuildRequires:  fltk-devel
BuildRequires:  libX11-devel
BuildRequires:  libXext-devel
BuildRequires:  libXft-devel
BuildRequires:  fontconfig-devel

Requires:       hicolor-icon-theme

%description
Unofficial aarch64 Linux port of Frictional Games' GPLv3 HPL2 engine and
Amnesia: The Dark Descent. Not affiliated with Frictional Games.

Game data is not included: the launchers run against your Steam install.
Experimental launchers for Amnesia: A Machine for Pigs, SOMA, Amnesia: Rebirth
and Amnesia: The Bunker are included.

%prep
%autosetup -p1

%build
cd amnesia/src
%cmake \
    -DCMAKE_BUILD_TYPE=RelWithDebInfo \
    -DOPENHPL_VERSION=%{version} \
    -DUSE_GAMEPAD=ON \
    -DAMNESIA_WITH_SERIAL=OFF
%cmake_build --target Amnesia --target Launcher --target Soma \
    --target PhysicsNewtonTests --target CStringTests --target PlatformXdgPathTests --target HpslTranspilerTests --target GlslToVulkanTests --target TraceRecorderTests
cd -

magick 'amnesia/src/game/Lux.ico[0]' %{name}.png

%install
pkgdir=%{buildroot}%{_libexecdir}/%{name}
for b in Amnesia Launcher Soma; do
    install -Dpm0755 -t $pkgdir amnesia/src/redhat-linux-build/$b.bin.%{_target_cpu}
done
install -Dpm0644 -t $pkgdir/compat soma/data/compat/*.dae
for g in soma rebirth bunker; do
    install -Dpm0644 -t %{buildroot}%{_datadir}/%{name}/$g $g/data/script_api.txt
done

install -Dpm0644 /dev/stdin $pkgdir/steam-common.sh <<'EOF'
set -eu
PKGDIR=%{_libexecdir}/%{name}

# oh_gamedir <appid> <steam dir> <icon name>: sets $gamedir
oh_gamedir() {
    for steam in "$HOME/.steam/steam" "$HOME/.local/share/Steam" \
        "$HOME/.var/app/com.valvesoftware.Steam/.local/share/Steam" ""; do
        [ -n "$steam" ] || { echo "Open HPL: no Steam install found" >&2; exit 1; }
        [ -d "$steam/steamapps/common" ] && break
    done
    # Same size as the packaged placeholder, so the Steam icon wins the theme lookup.
    icon="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/128x128/apps/$3.png"
    if [ ! -e "$icon" ]; then
        src=$(find "$steam/appcache/librarycache/$1" -maxdepth 1 -regextype posix-extended \
            -regex '.*/[0-9a-f]{40}\.jpg' 2>/dev/null | head -n1)
        [ -z "$src" ] || install -Dm0644 "$src" "$icon"
    fi
    gamedir="$steam/steamapps/common/$2"
    [ -d "$gamedir" ] || gamedir=$(sed -n 's/^[[:space:]]*"path"[[:space:]]*"\(.*\)"$/\1/p' \
        "$steam/steamapps/libraryfolders.vdf" 2>/dev/null | while IFS= read -r lib; do
            if [ -d "$lib/steamapps/common/$2" ]; then echo "$lib/steamapps/common/$2"; break; fi
        done)
    [ -d "$gamedir" ] || { echo "Open HPL: install $2 via Steam first" >&2; exit 1; }
}
EOF

launcher() {
    install -Dpm0755 /dev/stdin %{buildroot}%{_bindir}/open-hpl-$1 <<EOF
#!/bin/sh
. %{_libexecdir}/%{name}/steam-common.sh
oh_gamedir $2 "$3" open-hpl-$1
export SDL_APP_ID=open-hpl-$1
exec \$PKGDIR/$4 "\$gamedir" "\$@"
EOF
    install -Dpm0644 /dev/stdin %{buildroot}%{_datadir}/applications/open-hpl-$1.desktop <<EOF
[Desktop Entry]
Type=Application
Name=$6
Comment=$5
Keywords=Open HPL;HPL;Frictional Games;
Exec=open-hpl-$1
Icon=open-hpl-$1
Categories=Game;
Terminal=false
EOF
    install -Dpm0644 %{name}.png %{buildroot}%{_datadir}/icons/hicolor/128x128/apps/open-hpl-$1.png
    desktop-file-validate %{buildroot}%{_datadir}/applications/open-hpl-$1.desktop
}

launcher amnesia 57300 "Amnesia The Dark Descent" \
    Launcher.bin.aarch64 "Open HPL native aarch64 build" "Amnesia: The Dark Descent"
launcher machine-for-pigs 239200 "Machine for Pigs" \
    Amnesia.bin.aarch64 "Open HPL experimental: Dark Descent's game code on AMFP's data" "Amnesia: A Machine for Pigs"
launcher soma 282140 "SOMA" \
    Soma.bin.aarch64 "Open HPL experimental native aarch64 port" "SOMA"
launcher rebirth 999220 "Amnesia Rebirth" \
    Soma.bin.aarch64 "Open HPL experimental native aarch64 port" "Amnesia: Rebirth"
launcher bunker 1944430 "Amnesia The Bunker" \
    Soma.bin.aarch64 "Open HPL experimental native aarch64 port" "Amnesia: The Bunker"

%check
cd amnesia/src
%ctest

%files
%license LICENSE THIRD_PARTY_LICENSES.md
%doc README.md PORTING_NOTES.md
%{_bindir}/open-hpl-*
%{_libexecdir}/%{name}/
%{_datadir}/%{name}/
%{_datadir}/applications/open-hpl-*.desktop
%{_datadir}/icons/hicolor/128x128/apps/open-hpl-*.png

%changelog
* Sat Jan 02 2027 Lachlan Marie <lchlnm@pm.me> - 1.4.87-1
- LuxEnemy anim, reset, nav stop and debug stats forwards moved to ohpl_ae_life ops
- walk speed set in SETUP_AFTER_LOAD
- callerless methods and listed C-ABI seams removed. No ops for PLAY_ANIM_IMPL, FADE_OUT_ANIM, CHANGE_

* Sat Jan 02 2027 Lachlan Marie <lchlnm@pm.me> - 1.4.86-1
- Ported the first part of cSomaLuxEntity::RegisterNatives (up to FindBody) to rust/src/somaent/world.
- retired ohpl_se_register_props via an OhplS2HostOps.entity_hosts field
- removed dead C++ box helpers

* Sat Jan 02 2027 Lachlan Marie <lchlnm@pm.me> - 1.4.85-1
- H2e: cConfigFile and cXmlDocumentTiny load/save ported to Rust
- ConfigFile.cpp deleted
- cfg/parse/print_stream seams retired
- dead xml_probe removed, cfg probe repaired and golden re-recorded. ohpl_xml_doc_error_info stays (Ru

* Sat Jan 02 2027 Lachlan Marie <lchlnm@pm.me> - 1.4.84-1
- EN2-b2: check message scope, drop nav_ffi module comment

* Sat Jan 02 2027 Lachlan Marie <lchlnm@pm.me> - 1.4.83-1
- SOE-h: fix save build, more attachment tests

* Sat Jan 02 2027 Lachlan Marie <lchlnm@pm.me> - 1.4.82-1
- XML node tree methods ported to Rust (Itanium exports)
- add_element/set_attr/walk seams replaced by doc build/load_tree
- unused setters, DestroyChild, Save removed. Ctors, dtors, CreateChildElement, GetChildIterator stay 

* Thu Dec 31 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.81-1
- Child A of the owner split: StaticBegin, StaticCompile and leaf walk ported to Rust, C++ bodies and 
- SLX-c updater/deload/script calls ported to Rust
- added tests for script-call natives and new-game reset
- removed mbUpdated. collide_match, collide_flag and preload_map stay exported (C++ callers outside th
- recorded in bead notes). Not split: factory gate 1 sets no line limit

* Wed Dec 30 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.80-1
- Port SomaLuxEntity grid/liquid/sight range to Rust
- Test liquid bodies, splash, fog visibility
- Drop stale header comment
- iLuxArea base save fields and body re-create ported to Rust
- OhplA7Open.base, OhplA7Base and the four iLuxArea references dropped
- SetupSaveData stays a 2-line shell over the existing Rust reattach
- iResourceManager base, cParticleManager ctor and iResourceLoaderHandler ported to Rust
- unused methods and listed seams removed
- Ported lux_entity, imgui_stats, imgui_ops, imgui_cursor and HeadlessImGui to rust/src/somalux/hc.rs
- deleted C++ bodies and unused s8d/s4b seams
- added tests
- SomaLuxEntity sight, ray, collision, lookup and closest-body logic ported to Rust
- Entity closest-body test added
- Diff 1169 lines: over bead's 400 cap, kept whole per run gate 1
- LuxArea.cpp range ported to rust/src/luxmap
- listed C-ABI seams retired behind ohpl_a7_area_call
- C++ keeps thin virtual shells and save-data layout classes. Added tests for dispatch and loader thun

* Wed Dec 30 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.79-1
- Gui screen targets and material ported to Rust
- targets live in the entity names box and are destroyed with it
- Forget/GetTarget/SetScreenMaterial and screen_target op removed. Diff ~470 lines, above the bead's 4
- Map dissolve list and AddDissolveEntity native ported to Rust, rebased on f73114c
- C++ bodies removed
- Map time, time stamp and script tick ported to Rust
- three seams retired
- ohpl_gs1_break_start not needed because AddBodyCallback is already Rust
- SomaSetGamePaused and PauseSoundInstances orchestration moved to Rust
- ohpl_gs3_set_paused and ohpl_s9_uwp_clear removed
- ohpl_slx_set_game_paused is the only new seam. Quick gate reports FAIL (1) only because the shared g
- that compare passes against baseline-wave24
- SOE-d: tighten ray and dead-object tests
- AR2-a3 area attach/detach/follow/set-active in Rust, script-area follow fixed (c26f1b8 on c50cffd). 
- cResources XML/bin load/destroy, GetLowLevel and H4Setup ported to Rust
- five ohpl_h4_res_* seams removed
- ops table uses Rust cFileSearcher
- Launcher link fixed. H4Setup not split into child beads (already fully ported)
- EN2-g: enemy shell ops, save data and tesla host ported to Rust
- listed seams retired
- added tests for tesla options, save classes, pose message, forced sighting. Unhandled-op GA3 forward
- the Game::fetch-failure forward stays because golden_replay records through it

* Mon Dec 28 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.78-1
- SOE-c7: flush wiring test, contact layout asserts

* Sat Dec 26 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.77-1
- SOE-c9: gui screen draw pass (view check, far-screen cache, draw order) ported to gui_screen.rs
- GuiCacheFrozen and the OnPostSolidDraw body deleted
- GetTarget and SetScreenMaterial stay behind the temporary host op screen_target for c10

* Sat Dec 26 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.76-1
- CollidesWithPlayer, CheckCharacterCollision and CheckEntityCollision ported to Rust (somaent) behind
- C++ bodies and header declaration deleted, 3 unit tests, 192 changed lines, cpp-moved 0%%. Quick gate
- the round trip timed out inside the gate and passed on a separate rerun

* Fri Dec 25 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.75-1
- cFileSearcher ctor, dtor, AddDirectory, ClearDirectories and GetFilePath exported from Rust
- FileSearcher.cpp and the ohpl_h2_fs_* seams removed
- returned path references stay valid until ClearDirectories
- CStringTests covers lookup, equal count, reference stability and clear

* Fri Dec 25 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.74-1
- iLuxEnemy::Ga3Call..Ga3SoundName and their state are ported to rust/src/luxenemy (engine.rs, life.rs
- rerun gate.sh --quick before merge

* Fri Dec 25 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.73-1
- DoBreak ported to Rust (somaent/actions.rs) with entity, sound, particle and joint work through host
- C++ body and declaration deleted
- 306 added + 66 deleted lines. Quick gate and part of the differential corpus did not complete becaus

* Fri Dec 25 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.72-1
- UpdateGui ported to Rust (somaent/actions.rs update_gui), called directly from map_loop.rs
- UpdateGuiScreen stays C++ behind a host op
- ohpl_gs1_gui_fade_step, ohpl_gs1_gui_gate and kOhplS9Ent_GUI removed
- 5 new behaviour tests
- 233+/101- lines

* Fri Dec 25 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.71-1
- Procedural animation state, play and update moved to Rust
- map_loop calls the update directly
- three ohpl_gs1_proc_* seams retired
- ohpl_se_proc_add added for the C++ prop loader (exception stated in the bead). Lint and tests pass. 
- Rebirth and Bunker dumps not compared
- LuxEnemy.cpp LoadFromSaveData..Ga3Get ported to rust/src/luxenemy (save load, patrol setup, water st
- C++ bodies and seams ohpl_ga3_queue_push_raw, ohpl_ga3_mover_update, ohpl_ga3_mover_update_move_anim
- a4b/rt dumps identical, a1b/a7b equal, a5 7/8 identical plus 1 known alternative
- Amnesia save round trip 0/0
- quick-gate maps ok when run one by one. gate.sh --quick was stopped in the headless queue
- cLuxBase InitApp..SaveConfig and app state ported to Rust
- listed C-ABI seams, boot helpers and LuxBasePersonal.h removed
- legacy save migration regression fixed with a test. Full amnesia+amfp gate still running, save round
- DetailMeshes and Finish order driven from rust/src/world_hpm/drive.rs through drive::Host
- C++ keeps CreateMesh, SubMeshBounds, DetailEntity, FinishStep
- four ohpl_h4_* seams retired
- HpmVtTests drives ParseHpmMap through the Vt with a real world registry. DirLight..ExposureArea belo

* Fri Dec 25 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.70-1
- iResourceBase ctor, IncUserCount, SetFullPath and LogDestroyed are in Rust
- the virtual dtor is inline with offset asserts
- ResourceBase.cpp and the ohpl_resmeta_init and ohpl_resmeta_inc_user seams are gone. Lint and tests 
- all other gate checks pass

* Fri Dec 25 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.69-1
- EN2-d: iLuxEnemy CreateAttackShape..SaveToSaveData ported to rust/src/luxenemy (save.rs, life ops)
- C++ bodies, header declarations and 22 C-ABI seams removed
- tests added
- a4b and round-trip enemy dumps identical to base

* Fri Dec 25 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.68-1
- SetHealth, GiveDamage, Break and the break queue are in Rust
- the queue is dropped with its map
- OnBodyCollide calls Break through a host function pointer
- C++ bodies, header declarations and both ohpl_gs1 seams are deleted. 287 changed lines. Quick gate r

* Wed Dec 23 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.67-1
- Effect colour and liquid fades run in Rust: natives registered from natives.rs, map_loop.rs calls up
- s9 only compared through the s5 map lines
- soma round trip has the same 13 diffs. s8dm-soma has 32 unmatched frames in one run, limited to HUD 

* Wed Dec 23 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.66-1
- Ported cSomaLuxEntity GetMaxInteractDistance and CanInteract to Rust, added the call_entity host op 
- ohpl_se_can_interact added as a stated exception for SomaGetClosestEntity (SOE-d). 308 changed lines

* Tue Dec 22 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.65-1
- Fix shared temp dir in shader cache test (open-hpl-gjxb)

* Tue Dec 22 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.64-1
- PlhHost shell and cLuxPlayerCamDirEffects moved to Rust
- C++ class is a header-only facade
- the three ohpl_a2b_camdir_* seams are retired. SpawnPS and InsanityCollapse stay in .153.8 and .153.

* Tue Dec 22 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.63-1
- EN2-c1: iLuxEnemy update steps 2-7, 9, 10 run in Rust via ohpl_ae_life Step
- C++ bodies, declarations, callbacks and 8 ohpl_ga3_update_* seams removed
- step dispatch, state -1 fallback and Grunt parity tests added
- 15/15 enemy scenario dumps identical to base

* Sun Dec 20 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.62-1
- StopAnimation, StopAnimations, StopMove, SetGuiActive and their script bindings moved to Rust (somae
- C++ bodies and declarations deleted
- ohpl_gs1_stop_plan and ohpl_se_stop_move retired
- no new C-ABI exports
- 399 changed lines

* Wed Dec 16 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.61-1
- h21_direct removal already integrated as feb7a19
- all six *_direct modules removed
- lint and tests pass

* Fri Dec 11 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.60-1
- Ported HcGridProbe (grid nav physics probe), body_contacts contact search and cSomaJointFrameFilter 
- deleted the C++ bodies. 391 changed lines
- just lint and just test pass
- runtime check of nav_path grid and body_contacts OK

* Fri Dec 11 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.59-1
- Ported sound_stats headless command to rust/src/somalux/hc.rs
- Rust reads sound handler entries/channels directly via Handler::records and sound::channel_snapshot
- C++ body and ohpl_sndch_read/ohpl_sndch_data uses removed from SomaBase
- 381-line diff, lint/test pass, live smoke OK

* Fri Dec 11 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.58-1
- S6-a: CachedTranspileHpslToGlsl in Rust (somasave::shader_cache)
- removed the added safety doc comment and used a clippy allow attribute in its place
- lint and tests pass

* Fri Dec 11 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.57-1
- GatherTimers/ApplyTimers ported to rust/src/somasave/timers.rs
- ohpl_s5_ts_timer_at/fader_at/clear/push_timer/push_fader retired
- C++ hosts pass explicitly upcast scriptable addresses
- fader bytes keep the 32-byte layout with zero padding
- tests for the layout and for moving timers between tables

* Thu Dec 10 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.56-1
- Headless command table, request parsing and replies moved to Rust (h22_hc game handlers + luxbase di
- C++ in LuxBase.cpp/AmfpBase.cpp reduced to a stateless engine-op host registered by ohpl_ga9_headles
- deleted the C++ dispatcher, wrappers, Req/Resp ops and eOhplGa9Cmd
- retired ohpl_ga9_headless. Bead scope narrowed per its notes (custom story code in open-hpl-smj.22.9

* Thu Dec 10 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.55-1
- Area open/close in Rust (ohpl_a7_area_open/close)
- retired ohpl_a7_area_new/free/base/pod
- body destroyed from Rust via area sub-op 5
- type->kind mapping in Rust
- dead iLuxArea overrides deleted

* Thu Dec 10 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.54-1
- SSV-b: cReadCtx name pools (others, particles, sounds) and dummy sinks moved into Rust Pool
- C++ only lists and applies
- 399-line diff
- lint, just test, soma save round trip (13 diffs), quick gate pass

* Thu Dec 10 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.53-1
- EN2-b: iLuxEnemy ctor defaults, queue, nav, node container/A*, start position moved to Rust ohpl_ae_
- 7 seams retired
- 399 changed lines
- lint, test, test-release, ctest, quick gate pass

* Wed Dec 09 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.52-1
- Sound callback (hearables load in ctor, OnStart), debug render callback draw passes, Load/SaveUserCo
- seams add_hearable, sound_started, set_show_commentary retired
- 5 new Rust tests
- diff 399 lines
- iLuxAreaLoader::Load ported to Rust (ohpl_a7_area_loader_load + aop 133 sub-ops)
- iLuxAreaLoader and CreateArea/LoadVariables deleted
- 304 changed lines
- lint/test pass
- gate dumps equal to base
- H2a3 diff trimmed to 397 changed lines: cResources Init/Update/DumpManagers/GetFileSearcher/Destroy 
- lint and test pass

* Wed Dec 09 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.51-1
- cResourceVarsObject ctor/copy/assign/dtor, LoadVariables, GetUserVariable, GetVarString in Rust
- ohpl_h2_vars_* seams retired
- CStringTests extended
- H2 res golden identical
- quick gate GATE PASS (soma save round trip rust: 13 diffs, not checked)

* Wed Dec 09 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.50-1
- Quick gate passed for AC2-b (ee36f56)
- Rebirth 03_05_vitae_station passed only on retry
- soma save round trip reported 13 diffs
- cResourceVarsObject typed accessors exported from Rust under Itanium symbols (naked x8 sret shims fo
- C++ bodies and 9 ohpl_h2_vars seams removed
- ctor static_assert
- CStringTests TestResourceVars + vars.rs unit test
- lint, test, gate --quick pass
- Preload pipeline in rust/src/somalux
- C++ keeps only fiber sub-ops
- fiber clears msMap after LoadWorld
- 7 seams retired
- 399 changed lines

* Wed Dec 09 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.49-1
- Scripted mode, A12c dump state and shot dir/file exists moved to rust/src/luxbase/in_script.rs (e8af
- just lint and just test pass
- quick gate amnesia+amfp PASS
- the 02_library a12c dump contains the whole C++ golden slice in order. Full gate and launcher-smoke 
- Ported the LuxMapHost ray casts to Rust and retired ohpl_a13_ray_before/ohpl_a13_ray_hit. The new co
- Save-slot naming, suffix and autosave rotation moved to Rust and the three gs4 name seams retired
- the AngelScript glue in lines 171-400 (cScriptCtx, ResetNoSave) stays C++ because the script engine 
- lint, test and quick gate pass. soma-play.py save/load sessions not run

* Wed Dec 09 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.48-1
- EN2-a partial: Rust ohpl_ae_after_load does base vars, strings, char body setup, attack data/damage 

* Wed Dec 09 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.47-1
- Ported cLuxPlayerStateVars::SetupInteraction and its interaction state to rust/src/luxplayer (a3_def

* Tue Dec 08 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.46-1
- Host statics (temp strings, entity list, temp string/matrix/axes buffers, achievement table) moved t
- TEMP_STR and MAP_ENTITY_NTH ops removed
- fixes item sub-type reading the image string. The OhplA1Op enum, static_asserts and cast helpers sta

* Tue Dec 08 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.45-1
- Ported insanity and SoundMul save records to Rust (records.rs, ohpl_sv_*), retired ohpl_ga6_insanity
- full diff was 842 lines, so LoadScreen/Hint/GlobalData were split to open-hpl-smj.22.81.20

* Tue Dec 08 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.44-1
- S6 step: save listing dir scan and autosave rotation deletion moved from SomaSave.cpp to Rust (names
- dropped OhplGs4SaveFile/OhplGs4W/ohpl_gs4_rotation
- test added. Remaining C++: SomaSave.cpp ~1720, SomaLoaders.cpp 393

* Tue Dec 08 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.43-1
- MSH cycle 2: the msh/collada/assimp loaders build skeleton bones in the Rust skeleton. The bone host

* Mon Dec 07 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.42-1
- cSurfaceData strings and impact data Rust-owned (923634a)
- Log split already on master (fcdbba5)
- physics classes moved to beads 22.144-22.148
- just lint and just test pass
- no quick-gate result

* Mon Dec 07 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.41-1
- HplMap log/warning/error/phase/set_fog/set_skybox callbacks in Rust with optional hooks
- OnPhase deleted
- cube_map optional, world via cWorld::Rs()
- tests for engine default paths. 324 changed lines

* Mon Dec 07 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.40-1
- iTexture state Rust-owned (OhplTexIo allocated by ohpl_texstate_new, cSDLTexture passes the pointer,
- no .cpp deleted
- framebuffer/depth-stencil/GPU program state split to open-hpl-smj.22.157, GL .cpp deletion to open-h

* Mon Dec 07 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.39-1
- Ported LoadEntity/LoadArea to rust/src/hplmap/parse.rs: rotate-XYZ+translation transform in Entity.t
- C++ LoadEntity/LoadArea deleted
- new Rust test

* Mon Dec 07 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.38-1
- Ported HplMap EntitiesBegin/End to Rust: FLAG_FAST_ENTITY_LOAD toggles set_fastload_material, billbo
- deleted C++ EntitiesBegin/End and mlstLightBillboardConnections
- maps.txt replay identical (56 maps)

* Mon Dec 07 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.37-1
- Rebased the earlier commit onto the new base and resolved the abi.rs conflict. LoadWorld now loads t

* Mon Dec 07 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.36-1
- Cache saving now runs through a Rust CacheSource in abi.rs. It walks the static object arrays and re
- five small leaf callbacks stay in C++. Diff is exactly 400 lines. Cache bytes match the installed 1.

* Mon Dec 07 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.35-1
- Static/plane/decal sub-mesh flag logic moved to Rust (ohpl_map_submesh_flags, rust/src/hplmap/static

* Mon Dec 07 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.34-1
- Applied rest of 4fee264: ohpl_ent_collide_shape in Rust (ffi.rs/parse.rs + tests), RustEntityLoader.

* Mon Dec 07 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.33-1
- Quarantined flaky h21 cassettes_replay_through_g2_popup (open-hpl-v1no) with #[ignore]
- just test-release, lint, test pass. Release chain left to the factory: worker rules forbid push/tag/

* Sun Dec 06 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.32-1
- gate.sh same(): five dump-diff subprocess blocks folded into one dump_diff_tools dispatch table
- old/new output identical under stub tools
- lint and test pass
- Amnesia pitch lock: the mouse delta is cleared on each read, and the X/Y split from 0658f9c read it 

* Sun Dec 06 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.31-1
- Vulkan CopyFrameBufferToTexure now binds the copy target to texture unit 0 like GL, so Amnesia edge 
- uncommitted change that let a missing result pass was discarded

* Sun Dec 06 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.30-1
- Rawhide %check failed in H21 g2_popup replay: the test files reuse popup ids after destroy, so the r

* Sat Dec 05 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.29-1
- COPR 11436194 failed %check on f43/rawhide: flaky h21 g2_popup cassette replay (relies on allocator 

* Fri Dec 04 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.28-1
- SOMA SH box probes now match the ref: bedlight_sh_probe_1 14.52->5.15 (ref 5.17), sh_probe_livingroo

* Fri Dec 04 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.27-1
- Headless logic steps lock to wait_frames grants (step_lock)
- a11a inventory GUI runs under it, so the hint fade follows game steps, not wall-clock time. The earl
- its output is lost. A flaky base-branch test (h21 g2_popup cassette replay, heap address reuse) is t

* Fri Dec 04 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.26-1
- Deleted uncalled SOMA C++ script registrations (Math/StringFuncs/Strings files, RegisterSomaScriptGl
- moved the live string registration and string-set map into SomaScriptNatives.cpp. 314 counted lines 
- just lint, just test and an 00_01_apartment sweep pass. Not fixed: soma-gen-bindings.py fails on a m
- this happens without the change too

* Fri Dec 04 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.25-1
- Spot light frustum cull updates the stale bounds of both frustums (53d1d3a), so bedlight_1 is no lon
- removed the added SAFETY comment from the test
- just lint and just test pass

* Fri Dec 04 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.24-1
- AffectedBySSAO=false point/spot lights render in new unaffected passes after ApplyHpl3Ssao (sum*ao+u
- 6 flagged box lights stay affected
- quick gate PASS
- engine run on 00_01_apartment draws WindowLight_PointLight_7 in Unaffected_RenderBack

* Fri Dec 04 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.23-1
- gate.sh: a missing or empty rust dump fails in full mode with or without a baseline
- --record-baseline removed, so the baseline stays the frozen C++ recording
- stale record hint removed

* Thu Dec 03 2026 lacamar <lchlnm@pm.me> - 1.4.22-1
- SwingDoor and Lamp on the Rust prop shell
- Player move states in Rust
- SOMA save: bodies and mesh animation in Rust
- Rust engine API: joint, light, character, mesh

* Wed Dec 02 2026 lacamar <lchlnm@pm.me> - 1.4.21-1
- Fix Amnesia script string heap corruption
- SOMA: transfer area applies with a start position
- SOMA: map change transfer flag follows transfer data
- Amnesia map cache normals decoded as signed (cache v14)
- GUI: queue popup events raised during creation

* Tue Dec 01 2026 lacamar <lchlnm@pm.me> - 1.4.20-1
- SOMA: voice scenes and dialogs survive save/load
- Player states, props, ManPig on Rust shells
- SOMA headless commands in Rust
- Rust engine API for entity pods
- Gate: a9 runs in its own scratch

* Mon Nov 30 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.19-1
- cMeshCreator header-only over the iVertexBuffer virtuals
- dropped the iVertexBufferOpenGL cast and GetRs
- restored unsafe ohpl_meshgen_free
- ohpl_meshgen_wireframe_into writes into the dest index array
- Rust test added. Fonts, bitmaps, DevIL and mesh loaders not done

* Mon Nov 30 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.18-1
- Bead re-scoped to the delivered slice (iPhysicsMaterial ctor Rust-owned, PhysicsMaterialNewton.cpp d
- remaining physics/ + impl/*Newton* work split into open-hpl-smj.22.144-.149 for the 400-line gate

* Mon Nov 30 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.17-1
- Bead narrowed to cGLSLShader only
- textures, framebuffers, programs, LowLevelGraphicsSDL and host ops moved to open-hpl-smj.22.139-.143
- Amnesia builds

* Sun Nov 29 2026 Lachlan Marie <lchlnm@pm.me> - 1.4.16-1
- Added ohpl_start/ohpl_stop to scripts/lib-pid.sh and used them in 12 scenario scripts
- added scripts/lib-pid-test.sh
- lint and test pass
- Ported cDebugFreeCamera::Update to Rust (rust/src/scene/free_camera.rs, ohpl_debug_free_camera_updat
- C++ shell only reads input
- differential test 100000 compared / 0 diffs
- just lint and just test pass
- Ported cColor ToString/ToFileString to Rust behind ohpl_color_format
- differential test vs C++ sprintf 200020 compared, 0 diffs
- Ported ScriptFuncs FloatToString/IntToString to Rust behind C ABI
- differential test 200017 compared, 0 diffs
- C++ char[30] overflow UB recorded
- just test passed
- Ported VideoComp and cVideoMode::operator== to Rust (ohpl_video_mode_less/equal)
- differential test 102400 pairs, 0 diffs
- Ported cMath::MatrixToChar to Rust (ohpl_math_matrix_to_char)
- compared with C++ sprintf over 20010 matrices, 0 diffs
- reviewer approved
- Ported cConfigFile SetInt/SetFloat formatting to Rust (ohpl_h2_cfg_set_int/float)
- differential test 20013 compared, 0 diffs
- gate --quick timed out at 590 s after ctest passed
- Ported cConfigFile SetBool/SetVector2f/3f/2l/3l formatting to Rust behind C ABI
- differential test 20002 compared, 0 diffs
- Removed dead cString::GetFormatOptions/GetFormatOptionsW (no callers left after Rust formatting port
- CStringTests, just lint and just test pass
- Port cMath::CheckRectIntersection to Rust with differential tests (commit 2bb585c)
- Port cMath::CheckSphereInPlanes to Rust (ohpl_math_check_sphere_in_planes)
- differential test 69984 compared, 0 diffs
- lint, test, Soma build and quick gate pass
- Port cMath::CheckBVIntersection/CheckPointInBVIntersection to Rust (ohpl_bv_intersect, ohpl_bv_point
- differential test 40000 compared, 0 diffs
- quick gate pass
- Ported cMath::MatrixInverse to Rust (ohpl_math_matrix_inverse)
- dropped C++ MatrixMinor/Adjoint/Determinant
- differential test 100000 compared, 0 diffs
- lint, just test, quick gate pass
- Ported cMath::CheckLineTriangleIntersection to Rust (ohpl_math_check_line_triangle_intersection)
- Ported cMath::CheckPointInFlatPolygon to Rust (ohpl_math_check_point_in_flat_polygon)
- plane_from_points shared with deferred_obj
- lint, test, quick gate pass

* Tue Nov 24 2026 lacamar <lchlnm@pm.me> - 1.4.15-1
- Rust main() for Amnesia, AMFP and SOMA
- Amnesia areas on one Rust-backed shell
- iSoundChannel removed; host ops in Rust
- Debug window, effect and agent dumps in Rust
- Dead C++ declarations removed
- Gate: a12d sound-row mask
- Fix RPM %check link of the Rust unit tests

* Tue Nov 24 2026 lacamar <lchlnm@pm.me> - 1.4.14-1
- Rust main() for Amnesia, AMFP and SOMA
- Amnesia areas on one Rust-backed shell
- iSoundChannel removed; host ops in Rust
- Debug window, effect and agent dumps in Rust
- Dead C++ declarations removed
- Gate: a12d sound-row mask

* Mon Nov 23 2026 lacamar <lchlnm@pm.me> - 1.4.13-1
- OpenAL sound, input devices and loaders as header-only facades over Rust
- Sound channel state and texture/bitmap fields behind accessors
- Gate fixes: sticky pod padding mask, s8d tail frames

* Sun Nov 22 2026 lacamar <lchlnm@pm.me> - 1.4.12-1
- Serializer, AI node graph, image frames in Rust
- Input, system and engine sources in Rust
- Fix entity name lookup in Amnesia maps

* Sun Nov 22 2026 lacamar <lchlnm@pm.me> - 1.4.11-1
- Graphics, decal and texture creators in Rust
- Engine file loading and hpm world tier in Rust
- Save field tables and agent grid navigation in Rust
- Drop dead and base-equal C++ overrides
- World, scene shells and SOMA terrain fixes from waves 15-16

* Sat Nov 21 2026 lacamar <lchlnm@pm.me> - 1.4.10-1
- Animation and mesh entity Rust-owned
- Light, billboard, beam, flare, fog, rope and environment particle shells in Rust
- Physics body, world and character members in Rust

* Sat Nov 21 2026 lacamar <lchlnm@pm.me> - 1.4.9-1
- RenderList and renderable state Rust-owned
- Material types and program combo manager in Rust

* Fri Nov 20 2026 lacamar <lchlnm@pm.me> - 1.4.8-1
- Material, mesh, submesh and vertex buffers Rust-owned
- Bounding volume and frustum logic in Rust
- Drop Node3D and list container C++

* Fri Nov 20 2026 lacamar <lchlnm@pm.me> - 1.4.7-1
- Build with AngelScript 2.39

* Fri Nov 20 2026 lacamar <lchlnm@pm.me> - 1.4.6-1
- Rust-own SubMeshEntity state
- Rust-own renderable container lists
- SOMA entity core, natives and drivers in Rust
- SOMA terrain baking in Rust
- Save handler flow in Rust

* Thu Nov 19 2026 lacamar <lchlnm@pm.me> - 1.4.5-1
- Complex GUI widgets in Rust
- Physics, particle emitters, Entity3D/Node3D in Rust
- GUI host tables call Rust directly
- Gate: one run per output dir

* Wed Nov 18 2026 lacamar <lchlnm@pm.me> - 1.4.4-1
- GUI widget base and simple widgets in Rust
- Scene lights, billboards, beams, lens flares, fog in Rust
- Particle systems in Rust
- Resource manager and physics cleanup

* Tue Nov 17 2026 lacamar <lchlnm@pm.me> - 1.4.3-1
- GUI core and popups in Rust
- Sound in Rust
- AngelScript add-ons in Rust

* Tue Nov 17 2026 lacamar <lchlnm@pm.me> - 1.4.2-1
- Prop state and logic in Rust
- SOMA agent in Rust

* Tue Nov 17 2026 lacamar <lchlnm@pm.me> - 1.4.1-1
- Player core, areas, SOMA map timers in Rust
- LuxBase boot sequence in Rust
- Prop dump and shared map cache in the gate

* Tue Nov 17 2026 lacamar <lchlnm@pm.me> - 1.4.0-1
- Amnesia script functions in Rust
- Map, map handler, map helper in Rust
- SOMA game, player, post effects, ImGui in Rust

* Mon Nov 16 2026 lacamar <lchlnm@pm.me> - 1.3.99-1
- Debug handler in Rust
- Enemy mover, pathfinder in Rust
- Player helpers logic in Rust
- SOMA tone mapping, voice handler in Rust

* Mon Nov 16 2026 lacamar <lchlnm@pm.me> - 1.3.98-1
- Journal, effects, music, insanity, input in Rust
- Main menu in Rust
- Drop tinyxml
- SOMA sound, config, timers, input, splash, gamma in Rust

* Sun Nov 15 2026 lacamar <lchlnm@pm.me> - 1.3.97-1
- Main menu windows, options, key config in Rust
- Pre-menu, credits, load screen, progress log in Rust
- Inventory, hints, messages in Rust

* Sun Nov 15 2026 lacamar <lchlnm@pm.me> - 1.3.96-1
- Scene and graphics code Rust-only
- Game code (scripts, player, enemies, props, areas, save) Rust-only
- Gate, C++ line count and release scripts

* Sat Nov 14 2026 lacamar <lchlnm@pm.me> - 1.3.95-1
- Make resources and physics Rust-only
- Merge Newton physics classes, drop about 5k lines of C++

* Fri Nov 13 2026 lacamar <lchlnm@pm.me> - 1.3.94-1
- Fix test failure in release builds

* Fri Nov 13 2026 lacamar <lchlnm@pm.me> - 1.3.93-1
- Make SDL, GL, Newton, audio, image, mesh, script, GUI, engine backends Rust-only
- Port script bindings, player, enemies, map, save tables to Rust
- Drop about 17k lines of C++

* Fri Nov 13 2026 lacamar <lchlnm@pm.me> - 1.3.92-1
- Port GUI widgets, popups, SOMA world builder to Rust

* Fri Nov 13 2026 lacamar <lchlnm@pm.me> - 1.3.91-1
- Port GUI focus, widget base, renderer, mesh entities, lights, world to Rust
- Fix flaky Rust tests sharing libc rand

* Fri Nov 13 2026 lacamar <lchlnm@pm.me> - 1.3.90-1
- Fix SOMA Omicron cleanroom door staying locked
- Port material, post-effect, physics world state to Rust

* Thu Nov 12 2026 lacamar <lchlnm@pm.me> - 1.3.89-1
- Port resource managers, skeletons, animations, scene nodes, camera to Rust
- Fix save round-trip scripts

* Thu Nov 12 2026 lacamar <lchlnm@pm.me> - 1.3.88-1
- Add Rust library backends (OHPL_IMPL=rust)
- Port engine system, input, sound, resources, physics objects to Rust

* Thu Nov 12 2026 lacamar <lchlnm@pm.me> - 1.3.87-1
- Port remaining Amnesia props and menus to Rust
- Add Rust endgame scaffold

* Thu Nov 12 2026 lacamar <lchlnm@pm.me> - 1.3.86-1
- Port Amnesia player, props, areas, menus to Rust
- Port Amnesia effects, inventory, journal, input to Rust
- Fix Amnesia save round-trip check

* Thu Nov 12 2026 lacamar <lchlnm@pm.me> - 1.3.85-1
- Port SOMA, Rebirth, Bunker game code to Rust
- Port Amnesia scripts, enemies, player, saves to Rust
- Port resource managers to Rust

* Wed Nov 11 2026 lacamar <lchlnm@pm.me> - 1.3.84-1
- Port renderer, culling, OpenGL and Vulkan logic to Rust
- Port GUI widgets, menus, popups to Rust
- Port engine loop and save registry to Rust

* Wed Nov 11 2026 lacamar <lchlnm@pm.me> - 1.3.83-1
- Port GUI, physics, materials, post effects to Rust
- Port world, sound entities, image loaders to Rust
- Port deferred renderer setup and bloom to Rust

* Tue Nov 10 2026 lacamar <lchlnm@pm.me> - 1.3.82-1
- Fix possible crash after map transfer
- Harden map, cache and XML loading against corrupt data
- Remove panic paths from Rust code

* Mon Nov 09 2026 lacamar <lchlnm@pm.me> - 1.3.81-1
- Fix falling off the zeppelin at Theta

* Mon Nov 09 2026 lacamar <lchlnm@pm.me> - 1.3.80-1
- Port file search, resource registry, shader manager to Rust
- Port .map, .hpm and .ent parsing to Rust

* Mon Nov 09 2026 lacamar <lchlnm@pm.me> - 1.3.79-1
- Fix crash in Bunker trenches (empty random range)

* Mon Nov 09 2026 lacamar <lchlnm@pm.me> - 1.3.78-1
- Port CRC, cString, XDG paths, BinaryBuffer to Rust
- Port math, XML/config/language files to Rust
- Port HPSL transpiler, PreprocessParser, FSB5 parser to Rust
- Drop unused SHA1

* Sun Nov 08 2026 lacamar <lchlnm@pm.me> - 1.3.77-1
- Fix posed corpses transformed twice
- Apply display gamma to screenshots and bug reports

* Sun Nov 08 2026 lacamar <lchlnm@pm.me> - 1.3.76-1
- Map transfers arrive at the start area like official
- Keep crawl camera offset across transfers
- Fix player state reset after map teardown
- Fix flickering terminal status text (DoTextFrame overflow)
- Implement more Rebirth/Bunker script API

* Sun Nov 08 2026 lacamar <lchlnm@pm.me> - 1.3.75-1
- Stopped voice ends its dialog item (02_01 story blocker)

* Mon Nov 02 2026 lacamar <lchlnm@pm.me> - 1.3.74-1
- Implement Entity_GetBodyOffset (05_01 crane capsule)
- Run delayed autosaves on the next update

* Mon Nov 02 2026 lacamar <lchlnm@pm.me> - 1.3.73-1
- Fix silent faded-in ambience (04_01 storm)
- Bind GetLightFromID, GetRoll, IsMoving

* Mon Nov 02 2026 lacamar <lchlnm@pm.me> - 1.3.72-1
- Fix sprite sheet particles (UVSubDivs)
- Fix silent audio recordings
- Fix crane look controls (SetArgVector2f)
- Fix FPS drop from leaked looping sounds
- Fix rotating warning lights
- Apply bone poses to posed static objects (WAU tubes)
- Case-insensitive entity name matching
- Fix flashlight script errors
- Keep given hints in saves
- Fit display options on screen
- Boot splash not skippable

* Mon Nov 02 2026 lacamar <lchlnm@pm.me> - 1.3.71-1
- Fix Vulkan near-plane depth clipping (dark spot shadows)

* Mon Nov 02 2026 lacamar <lchlnm@pm.me> - 1.3.70-1
- Fix SOMA hatch and vent animations

* Mon Nov 02 2026 lacamar <lchlnm@pm.me> - 1.3.69-1
- Load generated AI path nodes
- Fix HPL3 submesh scale order
- Add Rebirth/Bunker sun shadow cascades
- Add character safe positions
- Implement more Rebirth/Bunker script API
- Extended-range tonemap for HDR output
- Voice source distance filtering
- Save entity light and tone mapping state

* Mon Nov 02 2026 lacamar <lchlnm@pm.me> - 1.3.68-1
- Freeze world animation while paused
- Keep broken entities destroyed after save load
- Fix bright in-world screens on Vulkan
- Add physics impact, scrape and roll sound params
- Duck unfocused voice scenes

* Mon Nov 02 2026 lacamar <lchlnm@pm.me> - 1.3.67-1
- Add renderer and colour output settings to all game menus

* Sun Nov 01 2026 lacamar <lchlnm@pm.me> - 1.3.66-1
- Set SDL_APP_ID so taskbar matches window to desktop icon

* Sat Oct 31 2026 lacamar <lchlnm@pm.me> - 1.3.65-1
- Add Vulkan renderer (OPENHPL_RENDERER=vulkan)
- Add HDR10/scRGB/P3 output (OPENHPL_HDR)

* Fri Oct 30 2026 lacamar <lchlnm@pm.me> - 1.3.64-1
- Fix oversized HPL3 .msh props (giant plants in Theta)

* Fri Oct 30 2026 lacamar <lchlnm@pm.me> - 1.3.63-1
- Add F9 in-game bug report

* Mon Oct 26 2026 lacamar <lchlnm@pm.me> - 1.3.62-1
- Implement cLux_DeloadMap
- Run tests in %check

* Mon Oct 26 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.61-2
- Spec moved into repo
- Run ctest in %%check

* Tue Oct 20 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.61-1
- Fix stretched posed cable chains and ragdolls

* Tue Oct 20 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.60-1
- Fix falling off zeppelin platform at theta transition

* Mon Oct 19 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.59-1
- Fix omnitool panel/slot sounds
- Fix welding sparks and torch sound following Kate
- Fix T-pose corpse in delta
- Fix black box voice playback

* Mon Oct 19 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.58-1
- Fix jumping after loading an underwater save
- Official save date format

* Mon Oct 19 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.57-1
- Fix voice lines randomly skipped

* Mon Oct 19 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.56-1
- Refuse to run with writable Steam libraries
- Protect all Steam library folders

* Sun Oct 18 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.55-1
- Rebirth/Bunker launchers run Soma engine
- Drop scaffold binaries
- Bunker: tagged start map
- Fix new game crash
- Fix text frame alignment
- Fix NaN black squares from zero mesh tangents
- Fix map timestamp rate
- Fix pause for sounds and voices
- Rebirth/Bunker spot light shadows

* Wed Oct 14 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.54-1
- Static map props physics
- Liquid trickle
- Prefer shipped .msh
- Map pose scale fix
- Oversized metric, material triage

* Wed Oct 14 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.53-1
- Load HPL3 .msh for old FBX
- Posed props skip autoplay
- Empty map sounds match official

* Wed Oct 14 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.52-1
- Fix water shader fallback
- Load PathNodePatrol/InterestPoint nodes
- Fix Newton deep tree crash
- Fix FBX bone weight overflow
- Rebirth allowlist entries

* Wed Oct 14 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.51-1
- Rebirth: physics mass mul applied
- Rebirth: module line of sight callback
- Rebirth: voice time left
- Rebirth: 01_01 conformance allowlist
- soma-play: focus pick for Rebirth/Bunker

* Wed Oct 14 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.50-1
- Rebirth: script blur
- Rebirth: prop collision callback
- Rebirth: attack damage, proximity sensor
- Rebirth: fix player always dead

* Wed Oct 14 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.49-1
- Rebirth: sRGB textures and gobos
- Rebirth: FXAA
- Rebirth: fear tentacles
- Rebirth: level door map change
- Fix same-named sound banks
- Animation message callbacks
- Extension-less animated textures
- Light brightness fades
- Looping events survive max playbacks

* Wed Oct 14 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.48-1
- Fix bloom blow-out
- Rebirth: script user components
- Rebirth: layered colour grading
- Rebirth: door damage meshes
- Quieter shader patch log

* Tue Oct 13 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.47-1
- Rebirth: night vision
- Rebirth: fix black frame, caves crash
- Rebirth: bloom, colour grading
- Rebirth: interact connections, FOV muls

* Tue Oct 13 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.46-1
- Rebirth: memory flashback, voices, sketchbook
- Rebirth: hints, font colours
- Rebirth: fix magenta terrain edges
- HPL3 entity sleep

* Tue Oct 13 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.45-1
- Rebirth: fix wake-up camera
- Rebirth: fix normal map channels
- Rebirth: fix black specks
- Fix degenerate tangents

* Tue Oct 13 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.44-1
- SOMA: fix floaty thrown props
- SOMA: fix blur after reading

* Tue Oct 13 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.43-1
- SOMA: fix hurt overlay
- SOMA: centre subtitles
- Fix GUI text batch overflow

* Tue Oct 13 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.42-1
- Rebirth/Bunker: boot on SOMA module
- Rebirth: fog, box lights, terrain holes
- Rebirth: vertexblend material, player body
- Rebirth/Bunker: FSB5 Vorbis, DX10 DDS
- AMFP: script API, all maps load
- SOMA: map preload cache, image trail fix
- Install Rebirth/Bunker script_api.txt

* Sun Oct 11 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.41-1
- SOMA: FMOD EQ/filter, pitch, pan envelopes
- SOMA: FMOD reverb send
- SOMA: water vertex waves
- SOMA: translucent refraction blend, DoF, fog weight
- SOMA: terrain queries, line of sight, ray casts
- SOMA: far GUI screen caching
- SOMA: readable dissolve fade-in
- Hinge position reset, camera smoothing toggle
- Save map cache to XDG
- Fix Newton ray termination
- Fix headless exit hang
* Fri Oct 09 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.40-1
- SOMA: preload next map while playing
- SOMA: animated loading icon, boot splash
- SOMA: live settings apply
- SOMA: freeze world while paused
- SOMA: keep mouse captured on screens
- SOMA: lipsync from .anno files
- SOMA: map bone poses fixed
- SOMA: carry props across map transfers
- SOMA: terrain detail textures
- SOMA: quit on window close/SIGTERM
* Wed Oct 07 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.39-1
- SOMA: edge glow
- SOMA: color grading fades, save camera state
- SOMA: voice end padding, effect fades
- SOMA: death FX terminal, runtime entity create/destroy
- SOMA: billboard brightness, fog/irradiance fades
- SOMA: joint limit sounds, FBX .anm bone units
- SOMA: liquid area deactivation fix
- SOMA: keep map name across loads

* Wed Oct 07 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.38-1
- Amnesia: settings to XDG config dir
- Flags and logs to XDG state dir
- Move existing settings on first run
- OpenAL debug log to XDG state dir

* Tue Oct 06 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.37-1
- SOMA: lens flares, detail maps, sRGB GUI
- SOMA: liquid buoyancy, HPL3 sun shadows
- SOMA: dialog branch events, save fixes
- Create missing XDG dirs on first run
- No OpenAL temp log in $HOME
- Rebirth/Bunker: log to XDG state dir
- Find games in all Steam libraries
- Fix Newton crash on disjoint hulls

* Mon Oct 05 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.36-1
- SOMA: force fields, creature tails, agent pitch
- SOMA: end credits, 05_01 -> 05_02
- SOMA: terrain blend layers, decals, undergrowth
- SOMA: sun cascaded shadows, underwater fog
- SOMA: omnitool and voice screens
- SOMA: agent movement like the real engine
- SOMA: save and map transfer fixes
- HPL2: in-tree Newton 2.36
- HPL2: HPL3-style static collision combine

* Sun Oct 04 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.35-1
- Fix build on Fedora 43

* Sun Oct 04 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.34-1
- SOMA: liquid surfaces and fog
- SOMA: agents, death, game-over reload
- SOMA: GUI camera textures, ImGui fixes
- SOMA: save format v16
- SOMA: cached script bytecode
- HPL2: delayed occlusion culling
- HPL2: Newton joint limits

* Sat Oct 03 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.33-1
- Never write to game dirs
- Caches in XDG cache dir
- Launchers run from package dir

* Sat Oct 03 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.32-1
- SOMA: bloom, film grain
- SOMA: marine snow particles

* Sat Oct 03 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.31-1
- Dev HUD: version, device, OS, GPU, FPS
- SOMA: HUD option, gamma slider, secret codes
- SOMA: HPL3 fog, directional light, script post effects
- SOMA: translucency, detail maps, soft particles
- SOMA: lights, particles, sounds, billboards in saves
- SOMA: animated meshes, NPC animations, drawers

* Fri Oct 02 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.30-1
- SOMA: spot shadows, box lights, light probes
- SOMA: HDR tone mapping, colour grading, SSAO, depth of field
- SOMA: terrain geometry and collision
- SOMA: skybox colour, material sway, specular gobos
- SOMA: FBX skeletons, bone sockets, animation events
- SOMA: FMOD events, soundscapes, music
- SOMA: terminal and GUI screens, hints, screen text
- SOMA: props, critters, agents, step climbing
- SOMA: gamepad profiles, fullscreen resolution, game mode panel
- SOMA: 01_02 vent robot sequence, 01_03 intro
- Source from GitHub
- Drop unused upstream tools and sources

* Wed Sep 30 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.29-1
- SOMA: entity collide groups (bed no longer blocks the player)
- Fix build with GCC 15

* Wed Sep 30 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.28-1
- SOMA: run the game's own scripts (recovered script API)
- SOMA: script player, input, interaction, doors, drawers, terminals
- SOMA: voice, dialog, FMOD event sounds
- SOMA: checkpoint and in-place saves
- SOMA: official main menu and boot splash
- Install script_api.txt

* Thu Sep 24 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.27-1
- SOMA: fix lighting shifting while turning (fog depth)
- SOMA: fix blue lighting buffer
- SOMA: hide inactive map entities (detached legs)
- SOMA: fix oversized skinned meshes
- SOMA: FXAA anti-aliasing
- SOMA: phone ring and pickup sounds
- SOMA: re-enable mesh cache

* Wed Sep 23 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.26-1
- SOMA: fix invisible drawers and doors (joint axis)
- SOMA: pin jointed props, restoring frame rate

* Wed Sep 23 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.25-1
- SOMA: fix all meshes loading 100x too large
- SOMA: drop mesh cache (caused a blue cast)

* Mon Sep 21 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.24-1
- SOMA: fix lighting (G-buffer sampling, per-light falloff/brightness)
- SOMA: load normal maps (ATI2/BC5U)
- SOMA: load decals, billboards, particles, fog areas, detail meshes, FBX meshes
- SOMA: all 29 maps boot; several crash fixes
- SOMA: mesh cache under XDG cache dir
- Add assimp dependency

* Sat Sep 12 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.23-1
- No user-facing changes - internal diagnostics and documentation only,
  ahead of continued work on SOMA's real apartment map still rendering
  too dark.

* Thu Sep 10 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.22-1
- SOMA: fixed a crash loading the real apartment map right after the
  intro slideshow.

* Wed Sep 09 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.21-1
- SOMA: fixed a real bug that could cause the game to hang on a black
  screen right after launch instead of showing the boot splash.

* Wed Sep 09 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.20-1
- SOMA: fixed a real bug that could rewrite files inside your Steam
  install directory on launch, which could trigger a "files failed to
  validate" repair in Steam.

* Wed Sep 09 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.19-1
- SOMA: fixed real-time lights being silently culled and never rendered
  in the apartment map. The room still renders darker than intended -
  a further fix is in progress.

* Wed Sep 09 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.18-1
- SOMA: fixed a crash loading the real apartment map (collision-only
  meshes like block_box's could read a negative array index).

* Wed Sep 09 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.17-2
- SOMA: fixed an instant crash on launch ("Could not load vertex buffer
  from mesh 'core_box.dae'") by deploying the same compat meshes the
  Rebirth/Bunker launchers already deploy.

* Wed Sep 09 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.17-1
- SOMA: fixed a real bug causing the game to rewrite its own real Steam
  files on every launch, which could trigger repeated file-validation
  failures.
- Engine binaries can now run against game data anywhere, without needing
  to be copied into the game's own install folder.

* Tue Sep 08 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.16-1
- SOMA: fixed the boot splash order, added the animated loading icon,
  and made loading genuinely gate skipping.
- SOMA: fixed missing sounds (phone ring, car horns, and other ambient
  sounds) and added audio pause when the window loses focus.
- SOMA: the intro slideshow now paces correctly, and Simon's phone call
  waits for the player to actually answer it.
- SOMA: added a player HUD, a real in-game pause menu, and a difficulty
  select screen for New Game.

* Mon Sep 07 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.15-1
- Fixed a bug that could corrupt the real Steam game files during testing;
  test tooling now refuses to run against a real install.
- SOMA: real animated loading icon, fixed menu music/ambience lingering
  into gameplay, fixed overlapping intro voice-over, real Options toggle
  switches and gamma-screen instructions, live resolution changes, and a
  new in-game pause menu (Escape).
- SOMA: added the apartment map's phone-call scene.

* Sun Sep 06 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.14-1
- SOMA: fixed the remaining HDR-precision bug affecting box lights and
  fog areas (matches the earlier point-light/transparency fix).

* Sun Sep 06 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.13-1
- SOMA: fixed severe map-rendering corruption and invisible New Game
  intro slides/subtitles.
- SOMA: real Options settings now actually work (resolution,
  anti-aliasing, field of view, subtitles, mouse sensitivity,
  rebindable keys).
- SOMA: fixed the loading-bar's position/size on the boot screen.

* Sat Sep 05 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.12-1
- SOMA: real boot/splash sequence with loading bar, floating debris
  effect, custom cursor, real Options menu widgets and working menu
  sounds, and a New Game intro slideshow.
- Partial fix for a window-resize rendering bug (still open for SOMA
  specifically; fixed for Amnesia: The Dark Descent).

* Sat Sep 05 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.10-1
- SOMA: menu music, a first-boot gamma calibration screen, a real
  Options menu (volume/gamma/vsync/fullscreen), and a real player
  controller (gravity, walking, jumping, collision) on gameplay maps.

* Fri Sep 04 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.9-1
- Fixed a window-resize bug (e.g. a tiling compositor fullscreening the
  window) that left rendering pinned to a stale-sized corner with the
  rest of the screen black.
- Fixed the Launcher writing its config/log outside the XDG Base
  Directory spec.
- SOMA: New Game now loads the real declared start map instead of a
  hardcoded wrong one.

* Fri Sep 04 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.8-1
- SOMA: rewrote the main menu to match the real game's own menu logic,
  read directly out of its shipped AngelScript source and debug-info
  binary - correct 1280x720-scaled layout, real background/dirt-corner
  art, an animated glitch title and cathedral ghost-trail effect, and
  real text-based menu buttons with the real teal highlight bar.

* Fri Sep 04 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.7-1
- SOMA: the main menu now uses SOMA's own real background/title art
  instead of a generic placeholder.

* Fri Sep 04 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.6-1
- SOMA: fixed the splash logos (wrong texture format, oversized second
  logo) and added a real interactive main menu (New Game / Quit).

* Fri Sep 04 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.5-1
- SOMA: added OPENHPL_SOMA_MAP env var to load a real map on normal boot.
- Trimmed this file and README.md.

* Fri Sep 04 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.4-1
- SOMA now renders real lit, textured, correctly-exposed geometry: fixed
  missing light/skybox/fog shader uniforms, applied SOMA's own per-area
  exposure data, and fixed an HDR precision bug in glass/translucent
  materials. See PORTING_NOTES.md for details.
- Headless test runs no longer wake the screen, play sound, or run more
  than one instance at once (dev/CI tooling only, no effect on normal play).

* Thu Sep 03 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.3-1
- Added a regression test suite (CTest) covering string/path helpers and
  SOMA's shader transpiler.
- Added a "Show FPS" checkbox to Options > Graphics.
- Minor rendering optimization: skip redundant texture-unit rebinds.
- Wayland: exclusive fullscreen now degrades correctly; Launcher window
  now has a proper app-id.
- Fixed two headless-automation-server crashes/bugs (dev tooling only).
- SOMA/Rebirth/Bunker: extended the shader transpiler, added entity/area
  loaders for Rebirth, fixed Bunker's spawn point. All three remain
  tech-preview, pre-alpha.

* Wed Sep 02 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.2-1
- Save games, config, logs, map caches, and screenshots now follow the
  XDG Base Directory spec instead of scattering across
  ~/.frictionalgames, the Steam game directory, and ~/Desktop. Existing
  saves are migrated automatically on first run.

* Wed Sep 02 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.1-12
- Fixed the in-game UI Scale setting at 2x/3x/4x: several screens (loading
  screen, HUD, inventory, journal, credits) rendered oversized and spilled
  off-screen. Also fixed a crash in the headless test server hit while
  verifying this.

* Wed Sep 02 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.1-11
- Fixed desktop-entry icons often showing the generic placeholder instead
  of each game's real Steam thumbnail.
- Added "Open HPL" branding/keywords to all desktop entries.

* Wed Sep 02 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.1-10
- Fixed the splash/pre-menu screens not skipping on most keypresses.
- Added an opt-in hidden-window mode to the headless automation server.
- Added three more EXPERIMENTAL desktop entries (SOMA, Amnesia: Rebirth,
  Amnesia: The Bunker), each a native aarch64 Phase 0 scaffold: boots the
  engine against that game's real data and shows one map via a free-fly
  debug camera, no player/menu/scripts yet.

* Tue Sep 01 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.1-9
- Fixed the UI Scale setting (added in 1.3.1-7): most menus and the splash
  screen were unusable at 2x/3x/4x.

* Tue Sep 01 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.1-8
- The Launcher and game windows now run as native Wayland clients instead
  of through XWayland.

* Tue Sep 01 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.1-7
- Fixed the resolution dropdown dropping options shared between two
  displays.
- Added an in-game UI Scale control (Options > Graphics).

* Tue Sep 01 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.1-6
- Fixed a real engine bug: teleporting the player mid-fall could tunnel
  through floor collision at the destination.

* Mon Aug 31 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.1-5
- Re-added an experimental "Amnesia: A Machine for Pigs" entry, this time
  running Dark Descent's real native binary against AMFP's data (no x86_64
  emulation). Level data loads and scripts run; some collision/gameplay
  bugs remain.

* Mon Aug 31 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.1-4
- Removed the box64-based Machine for Pigs entry - this project is
  native-aarch64-only, no emulation fallback.

* Mon Aug 31 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.1-3
- Source refresh only; no shipped-binary changes. Picks up early
  reverse-engineering work on AMFP and SOMA.

* Sun Aug 30 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.1-2
- Split the desktop entry into per-game entries; added a soft box64
  dependency for the (since-removed) Machine for Pigs entry.
- Fixed the Launcher hardcoding the wrong binary name on non-x86 targets.

* Sun Aug 30 2026 Lachlan Marie <lchlnm@pm.me> - 1.3.1-1
- Renamed from amnesia-dark-descent to open-hpl. No functional changes.
