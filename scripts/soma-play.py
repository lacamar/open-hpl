#!/usr/bin/env python3
"""Drive the script player of a headless open-hpl SOMA instance through the story.

  scripts/soma-play.py start [--map 00_03_laboratory] [--pos PlayerStartArea_1]
  scripts/soma-play.py state                          # map, player state/pose, dialog, fade
  scripts/soma-play.py goto ENTITY [--dist 1.0]       # feet next to an entity, facing it
  scripts/soma-play.py look ENTITY                    # aim the camera at an entity
  scripts/soma-play.py interact ENTITY [--hold 0.1]   # look at it and click
  scripts/soma-play.py drag ENTITY DX DY [--steps 60] [--pump N]  # hold click, move the mouse by DX,DY over STEPS frames (N strokes)
  scripts/soma-play.py throw ENTITY TARGET [--place S] # grab ENTITY, aim at TARGET, throw (or hold S s and release)
  scripts/soma-play.py mouse DX DY [--steps 30] [--key K]  # relative mouse look, K held meanwhile
  scripts/soma-play.py key KEY [--hold 0.1] | click [--hold 0.1] | wait SECS
  scripts/soma-play.py walk SECS [--key w] [--jump T] # hold a movement key, jump T s in
  scripts/soma-play.py walkto ENTITY|X Y Z [--tol 0.5] [--nav|--grid] [--run] # steer with w until within TOL m (stops when stuck)
  scripts/soma-play.py entities [PATTERN] [--near 5]  # entities: active, class, interactable, distance
  scripts/soma-play.py exec 'code' [--module M]       # AngelScript, __print() output; M: inside the first script file matching M
  scripts/soma-play.py log [REGEX] [--all]            # new log lines since the last call
  scripts/soma-play.py gui [TEXT] [--entity E] [--at X Y]  # list GUI texts of the focused screen, or click one
scripts/soma-play.py shot OUT.png | stop
"""
import argparse, math, os, re, signal, subprocess, sys, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from hpl_control import HplControl, HplControlError, GAME, RUNTIME, SCRATCH, pidfile_pid, write_pidfile  # noqa: E402

NAME = os.environ.get("OHPL_PLAY_NAME", "ohpl-play")
SOCK = RUNTIME / f"{NAME}.sock"
PIDFILE = RUNTIME / f"{NAME}.pid"
LOGPOS = RUNTIME / f"{NAME}.logpos"


def send(req, timeout=60):
    try:
        with HplControl(str(SOCK), timeout=timeout) as h:
            r = h.send(req)
    except (HplControlError, OSError) as e:
        raise SystemExit(f"error: {e}")
    if not r.get("ok", True):
        raise SystemExit(r.get("error", "failed") + r.get("output", ""))
    return r


def ex(code, module=""):
    return send({"cmd": "script_exec", "code": code, "module": module}).get("output", "")


def kv(code):
    return dict(l.split("=", 1) for l in ex(code).splitlines() if "=" in l)


def pid():
    return pidfile_pid(PIDFILE)


def running(p):
    try:
        return bool(Path(f"/proc/{p}/cmdline").read_bytes())  # zombies have none
    except OSError:
        return False


def frames(secs):
    send({"cmd": "wait_frames", "n": max(1, int(secs * 60)), "max_ms": int(secs * 1000) + 5000}, timeout=secs + 30)


def log_path():
    p = pid()
    return SCRATCH / f".xdg/state/{GAME.user}/hpl-{p}.log" if p else None


def cmd_start(a):
    cmd_stop(a)
    m = a.map if a.map.endswith(GAME.map_ext) else a.map + GAME.map_ext
    env = dict(os.environ, OPENHPL_SOMA_FREECAM="0")
    if a.pos:
        env["OPENHPL_SOMA_MAP_STARTPOS"] = a.pos
    r = subprocess.run([str(HERE / "soma-run.sh"), m, str(SOCK)], env=env, capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(f"soma-run.sh failed ({r.returncode}): {r.stderr.strip()}")
    out = r.stdout.split()
    write_pidfile(PIDFILE, int(out[0]))
    LOGPOS.write_text("0")
    t = time.time()
    while not SOCK.exists():
        if pid() is None:
            raise SystemExit("instance exited during load")
        time.sleep(0.5)
    if not GAME.hpl3:
        while True:
            try:
                with HplControl(str(SOCK), timeout=5) as h:
                    h.send({"cmd": "ping"})
                break
            except (HplControlError, OSError):
                time.sleep(0.5)
        send(dict({"cmd": "start_map", "map": m}, **({"start_pos": a.pos} if a.pos else {})), timeout=300)
    send({"cmd": "wait_frames", "n": 60, "max_ms": 120000}, timeout=150)
    if a.pos and GAME.hpl3:
        ex(f'Entity_PlaceAtEntity("Player", "{a.pos}");')
    if a.save:
        saves = SCRATCH / f".xdg/data/{GAME.user}/saves"
        # the boot map's checkpoint would otherwise win on game-over retry
        (saves / "CheckPoint.sav").write_bytes((saves / a.save).read_bytes())
        ex(f'cLux_GetSaveHandler().LoadGameFromFile("{a.save}");')
        send({"cmd": "wait_frames", "n": 120, "max_ms": 120000}, timeout=150)
    print(f"pid {out[0]} {m} in {time.time() - t:.0f}s")


def cmd_stop(a):
    p = pid()
    if p:
        os.kill(p, signal.SIGKILL)
        while running(p):
            time.sleep(0.2)
        print(f"killed {p}")
    PIDFILE.unlink(missing_ok=True)


STATE = (
    '__print("map=" + cLux_GetCurrentMap().GetName());'
    'cLuxPlayer@ p = cLux_GetPlayer(); iCharacterBody@ b = p.GetCharacterBody(); cVector3f f = b.GetFeetPosition();'
    '__print("feet=" + f.x + " " + f.y + " " + f.z);'
    '__print("yaw=" + cMath_ToDeg(p.GetCamera().GetYaw()) + " pitch=" + cMath_ToDeg(p.GetCamera().GetPitch()));'
    '__print("state=" + p.GetCurrentStateName() + " active=" + p.IsActive() + " paused=" + cLux_GetGamePaused());'
    '__print("voice=" + cLux_GetVoiceHandler().AnySceneIsActive());'
)


def cmd_state(a):
    if not GAME.hpl3:
        return print("\n".join(f"{k}={v}" for k, v in send({"cmd": "state"}).items()))
    out = ex(STATE)
    print(out.rstrip())
    r = send({"cmd": "player_state"})
    print("move_state=" + str(r.get("move_state")))


def ent_pos(name):
    d = kv(f'iLuxEntity@ e = cLux_GetCurrentMap().GetEntityByName("{name}"); if(e is null) {{ __print("err=missing"); return; }}'
           'cVector3f p = e.GetPosition(); __print("p=" + p.x + " " + p.y + " " + p.z);'
           'cBoundingVolume@ bv = null; if(e.GetMainBody() !is null) @bv = e.GetMainBody().GetBoundingVolume();'
           'if(bv !is null) { cVector3f c = bv.GetWorldCenter(); __print("c=" + c.x + " " + c.y + " " + c.z); }')
    if "err" in d:
        raise SystemExit(f"no entity {name}")
    return [float(v) for v in d.get("c", d["p"]).split()]


def camera_pos():
    d = kv('cVector3f c = cLux_GetPlayer().GetCamera().GetPosition(); __print("c=" + c.x + " " + c.y + " " + c.z);'
           'cVector3f f = cLux_GetPlayer().GetCharacterBody().GetFeetPosition(); __print("f=" + f.x + " " + f.y + " " + f.z);')
    return [float(v) for v in d["c"].split()], [float(v) for v in d["f"].split()]


def aim(target):
    # the camera pivots with pitch: re-aim from the moved position
    for _ in range(3):
        cam, _ = camera_pos()
        dx, dy, dz = (target[i] - cam[i] for i in range(3))
        yaw = -math.atan2(dx, -dz)
        pitch = math.atan2(dy, math.hypot(dx, dz))
        ex(f"cLuxPlayer@ p = cLux_GetPlayer(); p.GetCharacterBody().SetYaw({yaw}); p.GetCamera().SetYaw({yaw});"
           f"p.GetCamera().SetPitch({pitch});")
        frames(0.05)
    if max(map(abs, aim_error(target))) > 2:
        mouse_aim(target)


def aim_error(target):
    d = kv('cCamera@ c = cLux_GetPlayer().GetCamera(); cVector3f p = c.GetPosition(), f = c.GetForward();'
           '__print("p=" + p.x + " " + p.y + " " + p.z); __print("f=" + f.x + " " + f.y + " " + f.z);')
    p, f = ([float(v) for v in d[k].split()] for k in "pf")
    t = [target[i] - p[i] for i in range(3)]
    ang = lambda v: (math.atan2(v[0], v[2]), math.atan2(v[1], math.hypot(v[0], v[2])))
    (ty, tp), (fy, fp) = ang(t), ang(f)
    return (math.degrees(ty - fy) + 180) % 360 - 180, math.degrees(tp - fp)


def mouse_aim(target):
    # cutscene states own the camera: closed-loop mouse look, speed-capped by the state
    gain = [0.03, 0.03]
    e = aim_error(target)
    for _ in range(40):
        if max(map(abs, e)) < 0.5:
            break
        d = [max(-40, min(40, round(-e[k] / gain[k] * 0.7))) for k in (0, 1)]
        send({"cmd": "input", "type": "mouse_move", "xrel": str(d[0]), "yrel": str(d[1])})
        frames(0.1)
        e2 = aim_error(target)
        if max(abs(e2[k] - e[k]) for k in (0, 1)) < 0.02:
            break
        for k in (0, 1):
            if abs(d[k]) >= 5 and (e2[k] - e[k]) / d[k] > 0.003:
                gain[k] = (e2[k] - e[k]) / d[k]
        e = e2


def focused(name):
    # cutscene states pick in their own scripts: fall back to the render ray
    if ex('__print(cLux_GetPlayer().GetCurrentStateName());').strip() != "State_Normal":
        return send({"cmd": "pick_entity"}).get("hits", "").split("/")[0].split(" ")[-1] == name
    # the game's own pick: range, CanInteract, offset rays
    if GAME.name == "soma":
        tool = 'cScrPlayerToolHandler@ h = cast<cScrPlayerToolHandler>(cLux_GetUserModuleFromName("PlayerToolHandler"));'
        # a tool's offset ray sticks while it hits anything
        ex(tool + 'h.mPickBasics.mlLastHitRay = -1;', "PlayerToolHandler")
        frames(0.15)
        # a usable tool target takes the click from the normal state
        t = ex(tool + 'if(h.mbCanInteract) __print(h.mPickBasics.msFocusedEntityName);', "PlayerToolHandler").strip()
        if t:
            return t == name
    f = kv('cScript_RunGlobalFunc("State_Normal", "", "_Global_GetFocusEntityName");'
           '__print("f=" + cScript_GetGlobalReturnString());').get("f")
    if f == name:
        return True
    # InteractAux areas forward interaction to their parent
    out = send({"cmd": "script_vars", "name": f}).get("output", "") if f else ""
    return f'msInteractParent="{name}"' in out


def aim_entity(name):
    target = ent_pos(name)
    # static main bodies (lever bases) take focus but not the grab
    d = kv(f'iLuxEntity@ e = cLux_GetCurrentMap().GetEntityByName("{name}"); iPhysicsBody@ h = null;'
           'for(int i = 0; i < e.GetBodyNum(); ++i) if(h is null || e.GetBody(i).GetMass() > h.GetMass()) @h = e.GetBody(i);'
           'if(h !is null && h.GetMass() > 0) { cVector3f c = h.GetBoundingVolume().GetWorldCenter(); __print("c=" + c.x + " " + c.y + " " + c.z); }')
    if "c" in d:
        aim([float(v) for v in d["c"].split()])
        if focused(name):
            return
    aim(target)
    if focused(name):
        return
    cam, _ = camera_pos()
    d = kv(f'iLuxEntity@ e = cLux_GetCurrentMap().GetEntityByName("{name}"); if(e.GetBodyNum() == 0) return;'
           'cVector3f a = e.GetBody(0).GetBoundingVolume().GetMin(), b = e.GetBody(0).GetBoundingVolume().GetMax();'
           'for(int i = 1; i < e.GetBodyNum(); ++i) { cBoundingVolume@ bv = e.GetBody(i).GetBoundingVolume();'
           'a = cMath_Vector3Min(a, bv.GetMin()); b = cMath_Vector3Max(b, bv.GetMax()); }'
           '__print("a=" + a.x + " " + a.y + " " + a.z); __print("b=" + b.x + " " + b.y + " " + b.z);')
    if "a" not in d:
        return aim(target)
    lo, hi = [float(v) for v in d["a"].split()], [float(v) for v in d["b"].split()]
    n = 4
    pts = [[lo[k] + (hi[k] - lo[k]) * (0.03 + 0.94 * (i, j, l)[k] / n) for k in range(3)]
           for i in range(n + 1) for j in range(n + 1) for l in range(n + 1)]
    # interact range is short: nearest points first
    pts.sort(key=lambda q: math.dist(q, cam))
    for q in pts:
        h = raycast(cam, [c + (v - c) * 1.5 for c, v in zip(cam, q)], name)
        if h and h[0][2] == name:
            aim(q)
            # camera moves with pitch
            if focused(name):
                return
            cam, _ = camera_pos()
    aim(target)


def cmd_look(a):
    aim([float(v) for v in a.entity]) if len(a.entity) == 3 else aim_entity(a.entity[0])
    frames(0.2)


def raycast(a, b, keep=None):
    r = send(dict(cmd="raycast", **{k: str(v) for k, v in zip(("x", "y", "z", "x2", "y2", "z2"), (*a, *b))}))
    out = []
    for l in r.get("hits", "").splitlines():
        if "char=1" not in l and f"entity={keep} " not in l:
            continue
        f = l.split()
        if f[1] == "Player":
            continue
        out.append((float(f[0]), f[1], f[2].split("=", 1)[1]))
    return out


def screen_normal(name):
    m = send({"cmd": "lux_entity", "name": name}).get("gui_mtx")
    if not m:
        return None
    rows = [[float(v) for v in r.split(":")] for r in m.strip("[]").split("] [")]
    return rows[0][2], rows[2][2]


def stand_spot(target, feet, dist, name):
    front = screen_normal(name)
    base = math.atan2(*front) if front else math.atan2(feet[0] - target[0], feet[2] - target[2])
    best = None
    for i in range(24):
        ang = base + (i + 1) // 2 * (1 if i % 2 else -1) * math.pi / 12
        x, z = target[0] + math.sin(ang) * dist, target[2] + math.cos(ang) * dist
        if front and (x - target[0]) * front[0] + (z - target[2]) * front[1] < 0.2 * dist:
            continue
        top = target[1] + 0.3
        hits = raycast((x, top, z), (x, top - 4.0, z))
        if not hits or hits[0][0] < 0.05:
            continue
        floor = top - hits[0][0]
        if raycast((x, floor + 0.1, z), (x, floor + 1.9, z)):
            continue
        eye = (x, floor + 1.6, z)
        los = raycast(eye, target)
        seg = math.dist(eye, target)
        if los and los[0][0] < seg - 0.25 and name not in (los[0][1], los[0][2]):
            continue
        # block boxes below eye height: spot would be outside the playable area
        if any((h := raycast((x, floor + y, z), (target[0], floor + y, target[2])))
               and h[0][0] < math.dist((x, z), (target[0], target[2])) - 0.4 and name not in h[0][1:]
               for y in (0.4, 1.0)):
            continue
        score = abs(floor + 1.6 - target[1]) + i * 0.02
        if best is None or score < best[0]:
            best = (score, x, floor, z)
    return best


def cmd_goto(a):
    target = ent_pos(a.entity)
    _, feet = camera_pos()
    spot = None if a.keep_height else stand_spot(target, feet, a.dist, a.entity)
    if spot:
        _, x, y, z = spot
        y += 0.05
    else:
        dx, dz = feet[0] - target[0], feet[2] - target[2]
        n = math.hypot(dx, dz) or 1.0
        x, z = target[0] + dx / n * a.dist, target[2] + dz / n * a.dist
        top = target[1] + 2.0
        hits = raycast((x, top, z), (x, top - 40.0, z))
        y = top - hits[0][0] + 0.05 if hits else target[1]
    ex(f'iCharacterBody@ b = cLux_GetPlayer().GetCharacterBody(); b.SetFeetPosition(cVector3f({x}, {y}, {z}), true);'
       'b.SetForceVelocity(cVector3f_Zero); b.StopMovement();')
    frames(0.3)
    aim(target)
    frames(0.2)
    cmd_state(a)


def press(kind, name, hold, xy=(0, 0)):
    if kind == "key":
        send({"cmd": "input", "type": "key", "key": name, "action": "down"})
        frames(hold)
        send({"cmd": "input", "type": "key", "key": name, "action": "up"})
    else:
        x, y = xy
        send({"cmd": "input", "type": "mouse_button", "button": name, "action": "down", "x": x, "y": y})
        frames(hold)
        send({"cmd": "input", "type": "mouse_button", "button": name, "action": "up", "x": x, "y": y})
    frames(0.2)


def cmd_interact(a):
    aim_entity(a.entity)
    if not focused(a.entity):
        print(f"not focused: {a.entity}")
    frames(0.3)
    press("mouse", "left", a.hold)
    cmd_log(argparse.Namespace(regex=None, all=False))


def cmd_drag(a):
    aim_entity(a.entity)
    if not focused(a.entity):
        print(f"not focused: {a.entity}")
    frames(0.3)
    send({"cmd": "input", "type": "mouse_button", "button": "left", "action": "down"})
    frames(0.2)
    # interact states ignore look input under 0.01 screen heights per frame and cap the speed
    path = 2 * math.pi * abs(a.dx) * a.circles if a.circles else math.hypot(a.dx, a.dy)
    a.steps = max(1, min(a.steps, int(path / 10)), int(40 * a.circles))
    if a.circles:
        px = py = 0
        steps = []
        for i in range(1, a.steps + 1):
            t = 2 * math.pi * a.circles * i / a.steps * (1 if a.dy >= 0 else -1)
            x, y = round(a.dx * math.cos(t)) - a.dx, round(a.dx * math.sin(t))
            steps.append(f"{x - px},{y - py}")
            px, py = x, y
        send({"cmd": "input", "type": "mouse_move", "path": ";".join(steps)})
        send({"cmd": "wait_frames", "n": a.steps + 5, "max_ms": 30000}, timeout=60)
    else:
        # same motion every logic step: slide/wheel states zero their speed on steps without mouse input
        for i in range(a.pump):
            sign = -1 if i % 2 else 1
            send({"cmd": "input", "type": "mouse_move", "xrel": str(sign * round(a.dx / a.steps)), "yrel": str(sign * round(a.dy / a.steps)), "frames": a.steps})
            send({"cmd": "wait_frames", "n": a.steps, "max_ms": 30000}, timeout=60)
    frames(0.3)
    send({"cmd": "input", "type": "mouse_button", "button": "left", "action": "up"})
    frames(0.3)
    cmd_log(argparse.Namespace(regex=None, all=False))


def cmd_throw(a):
    def track():
        print(ex('iPhysicsBody@ b = cast<cLuxProp>(cLux_GetCurrentMap().GetEntityByName("%s")).GetMainBody();'
                 'cVector3f p = b.GetWorldPosition(), v = b.GetLinearVelocity();'
                 '__print("t=" + cLux_GetGameTime() + " pos=" + p.x + "," + p.y + "," + p.z + " vel=" + v.x + "," + v.y + "," + v.z'
                 ' + " grav=" + b.GetGravity() + " mass=" + b.GetMass() + " max=" + b.GetMaxLinearSpeed());' % a.entity).strip())
    aim_entity(a.entity)
    frames(0.3)
    send({"cmd": "input", "type": "mouse_button", "button": "left", "action": "down"})
    frames(0.5)
    print(ex('__print(cLux_GetPlayer().GetCurrentStateName());').strip())
    if a.track:
        track()
    aim(ent_pos(a.target))
    frames(a.place or 1.5)
    if not a.place:
        press("mouse", "right", 0.1)
    send({"cmd": "input", "type": "mouse_button", "button": "left", "action": "up"})
    for _ in range(a.track):
        track()
        frames(0.1)
    frames(1.0)
    cmd_log(argparse.Namespace(regex=None, all=False))


def cmd_mouse(a):
    if a.key:
        send({"cmd": "input", "type": "key", "key": a.key, "action": "down"})
    for _ in range(a.steps):
        send({"cmd": "input", "type": "mouse_move", "xrel": str(int(a.dx / a.steps)), "yrel": str(int(a.dy / a.steps))})
        send({"cmd": "wait_frames", "n": 1, "max_ms": 1000})
    if a.key:
        send({"cmd": "input", "type": "key", "key": a.key, "action": "up"})
    frames(0.2)
    cmd_state(a)


def cmd_key(a):
    press("key", a.key, a.hold)


def cmd_click(a):
    press("mouse", a.button, a.hold)


def cmd_walk(a):
    if a.trace:
        send({"cmd": "input", "type": "key", "key": a.key, "action": "down"})
        for i in range(int(a.secs / a.trace)):
            if a.jump is not None and abs(i * a.trace - a.jump) < a.trace / 2:
                send({"cmd": "input", "type": "key", "key": "space", "action": "down"})
            if a.jump is not None and abs(i * a.trace - a.jump - 0.2) < a.trace / 2:
                send({"cmd": "input", "type": "key", "key": "space", "action": "up"})
            frames(a.trace)
            print(f"{(i + 1) * a.trace:.2f}", " ".join(f"{v:.3f}" for v in camera_pos()[1]))
        send({"cmd": "input", "type": "key", "key": a.key, "action": "up"})
    elif a.jump is None:
        press("key", a.key, a.secs)
    else:
        send({"cmd": "input", "type": "key", "key": a.key, "action": "down"})
        frames(a.jump)
        press("key", "space", 0.2)
        frames(max(a.secs - a.jump - 0.4, 0))
        send({"cmd": "input", "type": "key", "key": a.key, "action": "up"})
    cmd_state(a)


def crouching():
    return kv('cScript_RunGlobalFunc("MoveState_Normal", "", "_Global_GetCrouching");'
              '__print("c=" + cScript_GetGlobalReturnBool());').get("c") == "true"


def steer(target, tol, deadline, back=False, prev=None, watch=None):
    best, stuck = 1e9, 0
    while time.time() < deadline:
        _, feet = camera_pos()
        if watch:
            print(f"{time.time():.1f} feet={feet[0]:.1f},{feet[1]:.1f},{feet[2]:.1f} " + ex(
                f'cLuxPlayer@ p = cLux_GetPlayer(); __print("v=" + p.GetAverageMoveSpeed() + " d=" + '
                f'cMath_Vector3Dist(cLux_GetCurrentMap().GetEntityByName("{watch}").GetPosition(), p.GetCharacterBody().GetFeetPosition()));').strip())
        d = math.hypot(target[0] - feet[0], target[2] - feet[2])
        if d < tol:
            return True
        # overshot an intermediate waypoint between polls
        if prev and (target[0] - feet[0]) * (target[0] - prev[0]) + (target[2] - feet[2]) * (target[2] - prev[2]) < 0:
            return True
        stuck = 0 if d < best - 0.05 else stuck + 1
        best = min(best, d)
        if stuck > 20 and prev and d < 1.5:
            return True
        if stuck > 20:
            print(f"stuck at {d:.2f} m from {target}")
            return False
        yaw = -math.atan2(target[0] - feet[0], feet[2] - target[2]) + (math.pi if back else 0)
        ex(f"cLuxPlayer@ p = cLux_GetPlayer(); p.GetCharacterBody().SetYaw({yaw}); p.GetCamera().SetYaw({yaw});")
        send({"cmd": "wait_frames", "n": 9, "max_ms": 100})
    return False


def open_near_door():
    doors = ex('array<iLuxEntity@> v; cLux_GetCurrentMap().GetEntityArray("*", eLuxEntityType_LastEnum, "", v);'
               'cVector3f c = cLux_GetPlayer().GetCamera().GetPosition(); float bd = 3; iLuxEntity@ b = null;'
               'for(uint i = 0; i < v.length(); ++i) { iLuxEntity@ e = v[i]; float d = cMath_Vector3Dist(e.GetPosition(), c);'
               'if(e.GetClassName() == "cScrPropSlideDoor" && d < bd && SlideDoor_GetOpenAmount(e.GetName()) < 0.5) { bd = d; @b = e; } }'
               'if(b !is null) __print(b.GetName());').strip()
    if not doors:
        return False
    stem, _, n = doors.rpartition("_")
    doors = ex('array<iLuxEntity@> v; cVector3f c = cLux_GetPlayer().GetCamera().GetPosition(); float bd = 4;'
               f'cLux_GetCurrentMap().GetEntityArray("{doors}_panel*", eLuxEntityType_LastEnum, "", v);'
               f'cLux_GetCurrentMap().GetEntityArray("{stem}Button_*_{n}", eLuxEntityType_LastEnum, "", v);'
               'for(uint i = 0; i < v.length(); ++i) { float d = cMath_Vector3Dist(v[i].GetPosition(), c);'
               'if(d < bd) { bd = d; __print(v[i].GetName()); } }').split()
    if not doors:
        return False
    print(f"opening door via {doors[-1]}")
    cmd_goto(argparse.Namespace(entity=doors[-1], dist=0.9, keep_height=False))
    aim_entity(doors[-1])
    press("mouse", "left", 0.1)
    frames(4)
    return True


def cmd_walkto(a):
    target = [float(v) for v in a.target[:3]] if len(a.target) > 2 else ent_pos(a.target[0])
    route = [target + a.target[3:]]
    if a.nav or a.grid:
        _, feet = camera_pos()
        path = send({"cmd": "nav_path", "x": feet[0], "y": feet[1], "z": feet[2],
                     "x2": target[0], "y2": target[1], "z2": target[2], "grid": "1" if a.grid else ""}).get("path", "")
        route = [l.split() for l in path.splitlines() if l != "partial"] + [target]
        print(f"nav: {len(route) - 1} nodes" + (" (partial)" if path.startswith("partial") else "") if path else "nav: no path")
    deadline = time.time() + a.max

    def key(k, down):
        send({"cmd": "input", "type": "key", "key": k, "action": "down" if down else "up"})

    move = "s" if a.back else "w"
    key(move, True)
    try:
        for i, p in enumerate(route):
            crouch = len(p) > 3 and p[3] == "c"
            if crouch != crouching():
                key("left shift", False)
                press("key", "left ctrl", 0.1)
            key("left shift", a.run and not crouch)
            last = i == len(route) - 1
            args = [float(v) for v in p[:3]], a.tol if last else 0.5, deadline, a.back, None if last or i == 0 else [float(v) for v in route[i - 1][:3]], a.watch
            if not steer(*args):
                key(move, False)
                opened = open_near_door()
                key(move, True)
                if not (opened and steer(*args)):
                    break
    finally:
        key(move, False)
        key("left shift", False)
        if crouching():
            press("key", "left ctrl", 0.1)
    frames(0.2)
    cmd_state(a)
    cmd_log(argparse.Namespace(regex=None, all=False))


def cmd_wait(a):
    frames(a.secs)
    cmd_log(argparse.Namespace(regex=None, all=False))


def cmd_entities(a):
    code = ('array<iLuxEntity@> v; cLux_GetCurrentMap().GetEntityArray("%s", eLuxEntityType_LastEnum, "", v);'
            'cVector3f c = cLux_GetPlayer().GetCamera().GetPosition();'
            'for(uint i = 0; i < v.length(); ++i) { iLuxEntity@ e = v[i]; cVector3f p = e.GetPosition();'
            'float d = cMath_Vector3Dist(p, c); if(d > %f) continue;'
            '__print(e.GetName() + "=" + (e.IsActive() ? "on " : "off ") + e.GetClassName() + " d=" + d + " @" + p.x + "," + p.y + "," + p.z'
            ' + (e.GetInteractionDisabled() ? " nointeract" : "")); }') % (a.pattern, a.near)
    for l in sorted(ex(code).splitlines(), key=lambda l: float(re.search(r"d=([\d.e+-]+)", l).group(1)) if "d=" in l else 0):
        print(l)


def cmd_exec(a):
    print(ex(a.code, a.module).rstrip())


NOISE = re.compile(r"script warning|Sampler \w+ does not exist|Signed/Unsigned")


def cmd_log(a):
    p = log_path()
    if p is None or not p.exists():
        return
    data = p.read_bytes()
    start = 0 if a.all else int(LOGPOS.read_text() or 0) if LOGPOS.exists() else 0
    LOGPOS.write_text(str(len(data)))
    for line in data[start:].decode(errors="replace").splitlines():
        if NOISE.search(line):
            continue
        if a.regex is None or re.search(a.regex, line):
            print(line)


OP = re.compile(r"(gfx|text '(.*?)') ([-\d.]+),([-\d.]+),[-\d.]+ ([-\d.]+)x([-\d.]+)")


def gui_texts(entity):
    req = {"cmd": "imgui_ops"}
    if entity:
        req["name"] = entity
    ops = send(req)["ops"].split(": ", 1)[-1].split("; ")
    return [(m.group(2), float(m.group(3)), float(m.group(4)), float(m.group(6))) for m in map(OP.match, ops) if m and m.group(2)]


def gui_click(entity, x, y):
    req = {"cmd": "imgui_cursor", "x": x, "y": y}
    if entity:
        req["name"] = entity
    r = send(req)
    xy = (0, 0)
    if "screen_x" in r:
        xy = (r["screen_x"], r["screen_y"])
        send({"cmd": "input", "type": "mouse_move", "x": xy[0], "y": xy[1], "xrel": 1, "yrel": 1})
    frames(0.1)
    press("mouse", "left", 0.1, xy)


def cmd_gui(a):
    if a.at:
        gui_click(a.entity, *a.at)
        print(f"clicked {a.at[0]:.0f},{a.at[1]:.0f}")
        return
    texts = gui_texts(a.entity)
    if a.text is None:
        for t, x, y, h in texts:
            print(f"{x:7.1f} {y:7.1f}  {t}")
        return
    hits = [t for t in texts if a.text.lower() == t[0].lower()] or [t for t in texts if a.text.lower() in t[0].lower()]
    if len(hits) <= a.nth:
        raise SystemExit(f"no text matching {a.text!r}")
    if len(hits) > 1:
        print(f"{len(hits)} matches, using --nth {a.nth}: " + ", ".join(f"{x:.0f},{y:.0f}" for _, x, y, _ in hits), file=sys.stderr)
    t, x, y, h = hits[a.nth]
    gui_click(a.entity, x + 4, y + h * 0.5)
    print(f"clicked {t!r} at {x + 4:.0f},{y + h * 0.5:.0f}")


def cmd_shot(a):
    bmp = Path(a.out).resolve().with_suffix(".bmp")
    hud = GAME.hpl3 and not a.no_hud and not send({"cmd": "dev_hud", "value": True})["prev"]
    if hud:
        send({"cmd": "wait_frames", "n": 3, "max_ms": 5000})
    send({"cmd": "screenshot", "path": str(bmp)})
    if hud:
        send({"cmd": "dev_hud", "value": False})
    for _ in range(50):
        if bmp.exists() and bmp.stat().st_size:
            break
        time.sleep(0.1)
    subprocess.run(["magick", str(bmp), "-alpha", "off", str(Path(a.out).resolve())], check=True)
    bmp.unlink()


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("start"); s.add_argument("--map", default="00_03_laboratory"); s.add_argument("--pos"); s.add_argument("--save", help="save file name in the saves dir")
    sub.add_parser("stop"); sub.add_parser("state")
    s = sub.add_parser("goto"); s.add_argument("entity"); s.add_argument("--dist", type=float, default=1.0)
    s.add_argument("--keep-height", action="store_true")
    s = sub.add_parser("look"); s.add_argument("entity", nargs="+", help="name or X Y Z")
    s = sub.add_parser("interact"); s.add_argument("entity"); s.add_argument("--hold", type=float, default=0.1)
    s = sub.add_parser("drag"); s.add_argument("entity"); s.add_argument("dx", type=int); s.add_argument("dy", type=int)
    s.add_argument("--steps", type=int, default=60)
    s.add_argument("--circles", type=float, default=0, help="circle mouse: radius dx, sign of dy = direction")
    s.add_argument("--pump", type=int, default=1, help="strokes back and forth while held")
    s = sub.add_parser("throw"); s.add_argument("entity"); s.add_argument("target"); s.add_argument("--place", type=float)
    s.add_argument("--track", type=int, default=0, help="print the body state this many times after release")
    s = sub.add_parser("mouse"); s.add_argument("dx", type=int); s.add_argument("dy", type=int)
    s.add_argument("--steps", type=int, default=30); s.add_argument("--key", help="hold this key meanwhile")
    s = sub.add_parser("key"); s.add_argument("key"); s.add_argument("--hold", type=float, default=0.1)
    s = sub.add_parser("click"); s.add_argument("--button", default="left"); s.add_argument("--hold", type=float, default=0.1)
    s = sub.add_parser("walk"); s.add_argument("secs", type=float); s.add_argument("--key", default="w")
    s.add_argument("--jump", type=float, help="press space after this many seconds")
    s.add_argument("--trace", type=float, help="print feet every N seconds")
    s = sub.add_parser("walkto"); s.add_argument("target", nargs="+", help="name or X Y Z [c]")
    s.add_argument("--tol", type=float, default=0.5); s.add_argument("--max", type=float, default=30)
    s.add_argument("--nav", action="store_true", help="follow the agent node graph")
    s.add_argument("--grid", action="store_true", help="player-size grid A* (crouches where needed)")
    s.add_argument("--run", action="store_true", help="hold shift")
    s.add_argument("--back", action="store_true", help="walk backwards, facing away from the target")
    s.add_argument("--watch", metavar="ENT", help="print avg speed and distance to ENT each step")
    s = sub.add_parser("wait"); s.add_argument("secs", type=float)
    s = sub.add_parser("entities"); s.add_argument("pattern", nargs="?", default="*"); s.add_argument("--near", type=float, default=1e9)
    s = sub.add_parser("exec"); s.add_argument("code"); s.add_argument("--module", default="")
    s = sub.add_parser("log"); s.add_argument("regex", nargs="?"); s.add_argument("--all", action="store_true")
    s = sub.add_parser("shot"); s.add_argument("out"); s.add_argument("--no-hud", action="store_true")
    s = sub.add_parser("gui"); s.add_argument("text", nargs="?"); s.add_argument("--entity"); s.add_argument("--at", type=float, nargs=2); s.add_argument("--nth", type=int, default=0)
    a = ap.parse_args()
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))  # run finally blocks: release held keys
    globals()["cmd_" + a.cmd](a)


if __name__ == "__main__":
    main()
