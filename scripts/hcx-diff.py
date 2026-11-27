#!/usr/bin/env python3
import json, os, re, socket, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
VOLATILE = re.compile(r'"(fps|now|elapsed|total|frame_ms|cpu_ms|gpu_ms|time_ms|ms)":[^,}]*|\d+(\.\d+)?ms|"step":"\d+"')


def cmds(tmp):
    c = lambda cmd, **kw: dict(cmd=cmd, **kw)
    return [
        c("ping"), c("wait_frames", n=20), c("camera_state"),
        c("set_camera", x=1.5, y=2.5, z=-3.5, pitch=0.25, yaw=1.5), c("wait_frames", n=3), c("camera_state"),
        c("player_state"), c("lux_entity", name="Player"), c("lux_entity", name="nope_zz"),
        c("load_report"), c("world_stats"), c("render_stats"), c("render_stats", gpu=0), c("lights", n=3),
        c("set_light", name="nope_zz"), c("set_entity", name="zz_nothing*", visible=True),
        c("set_render_setting", name="ssao", value=True), c("set_render_setting", name="shadow_bias", value=4),
        c("set_render_setting", name="decals", value=True), c("set_render_setting", name="bogus"),
        c("read_gbuffer_stats", target=0), c("read_gbuffer_stats", target=1, x=10, y=10), c("read_gbuffer_stats", target=2),
        c("read_gbuffer_stats", target=4), c("read_gbuffer_stats", target=99),
        c("pick"), c("pick", x="0.25", y="0.75"), c("pick", x="100", y="100"), c("pick_entity"),
        c("pick_entity", x=0, y=0, z=0, x2=0, y2=-10, z2=0),
        c("dump_target", target=4, path=tmp + "/t4.pfm"), c("dump_target", target=0, channel=3, path=tmp + "/t0.pfm"),
        c("dump_target", target=0), c("dump_target", target=99, path=tmp + "/x.pfm"), c("dump_target", camera="zz"),
        c("translucents"), c("uniforms", translucent=0), c("uniforms", translucent=9999),
        c("script_exec", code='__print("hi");'), c("script_exec", code="this is not code"),
        c("script_tick", code='__print("t" + n);', steps=3), c("wait_frames", n=8), c("script_tick"), c("script_tick"),
        c("script_vars"), c("script_vars", name="Map"), c("stub_report", n=10), c("stub_report"),
        c("script_profile", on=1), c("wait_frames", n=5), c("script_profile", n=5),
        c("sound_stats"), c("body_contacts", name="Player"), c("body_contacts", name="nope_zz"),
        c("raycast", x=0, y=50, z=0, x2=0, y2=-50, z2=0), c("raycast", x=1, y=5, z=1, bodies=1, prefilter=0),
        c("physics_stats"), c("physics_stats", n=3),
        c("nav_path", x=0, y=1, z=0, x2=3, y2=1, z2=3), c("nav_path", x=0, y=1, z=0, x2=3, y2=1, z2=3, grid=1, max=2000),
        c("imgui_stats"), c("imgui_ops", name="hud", n=5), c("imgui_ops", name="nope_zz"), c("imgui_cursor", name="nope_zz"),
        c("entity_info", name="nope_zz"), c("start_map"),
    ]


def record(map_name, out):
    sock = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), "ohpl-hcx.sock")
    tmp = os.path.join(os.path.dirname(os.path.abspath(out)), "hcx-pfm-" + os.path.basename(out))
    os.makedirs(tmp, exist_ok=True)
    pid = int(subprocess.check_output([os.path.join(HERE, "soma-run.sh"), map_name, sock], text=True).split()[0])
    res = []
    try:
        for _ in range(600):
            try:
                s = socket.socket(socket.AF_UNIX); s.connect(sock); break
            except OSError:
                time.sleep(0.5)
        else:
            sys.exit("no socket")
        s.settimeout(300)
        buf = b""
        def ask(req):
            nonlocal buf
            s.sendall((json.dumps(req) + "\n").encode())
            while b"\n" not in buf:
                buf += s.recv(1 << 20)
            line, _, buf = buf.partition(b"\n")
            return line.decode("utf-8", "replace")
        ask(dict(cmd="wait_frames", n=60))
        for r in cmds(tmp):
            res.append([r, ask(r)])
        for f in sorted(os.listdir(tmp)):
            res.append([dict(file=f), subprocess.check_output(["md5sum", os.path.join(tmp, f)], text=True).split()[0]])
        try:
            ask(dict(cmd="quit"))
        except Exception:
            pass
    finally:
        time.sleep(1)
        try:
            os.kill(pid, 9)
        except OSError:
            pass
    json.dump(res, open(out, "w"), indent=0)


SHAPE = {"player_state", "lux_entity", "load_report", "render_stats", "read_gbuffer_stats", "pick", "uniforms",
         "script_profile", "sound_stats", "body_contacts", "camera_state", "world_stats", "lights", "physics_stats", "raycast"}
NUM = re.compile(r"-?\d+(\.\d+)?(e[+-]?\d+)?")


def norm(req, text):
    text = VOLATILE.sub("", text)
    if isinstance(req, dict) and req.get("cmd") in SHAPE:
        return NUM.sub("N", text)
    return text


def diff(a, b):
    A, B = json.load(open(a)), json.load(open(b))
    bad = 0
    for (ra, xa), (rb, xb) in zip(A, B):
        if norm(ra, xa) != norm(rb, xb):
            bad += 1
            print("DIFF", json.dumps(ra)[:100], "\n  a:", xa[:300], "\n  b:", xb[:300])
    print(f"{len(A)} replies, {bad} differ")
    return bad


def pfm(path):
    import numpy as np
    with open(path, "rb") as f:
        assert f.readline() == b"PF\n"
        w, h = map(int, f.readline().split())
        assert f.readline() == b"-1.0\n"
        return np.frombuffer(f.read(), dtype="<f4").reshape(h, w, 3), w, h


def selfcheck(map_name):
    import numpy as np
    sock = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), "ohpl-hcx.sock")
    tmp = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), "hcx-self")
    os.makedirs(tmp, exist_ok=True)
    pid = int(subprocess.check_output([os.path.join(HERE, "soma-run.sh"), map_name, sock], text=True).split()[0])
    bad = 0
    try:
        for _ in range(600):
            try:
                s = socket.socket(socket.AF_UNIX); s.connect(sock); break
            except OSError:
                time.sleep(0.5)
        s.settimeout(300)
        buf = b""

        def ask(reqs):
            nonlocal buf
            s.sendall(b"".join((json.dumps(r) + "\n").encode() for r in reqs))
            out = []
            while len(out) < len(reqs):
                while b"\n" not in buf:
                    buf += s.recv(1 << 20)
                line, _, buf = buf.partition(b"\n")
                out.append(json.loads(line))
            return out

        ask([dict(cmd="wait_frames", n=60)])
        for target in (0, 1, 2, 4):
            reqs = [dict(cmd="dump_target", target=target, channel=c, path=f"{tmp}/c{c}.pfm") for c in range(4)]
            reqs += [dict(cmd="read_gbuffer_stats", target=target, x=37, y=11), dict(cmd="pick", x="37", y="11")]
            rep = ask(reqs)
            if not all(r["ok"] for r in rep):
                print("target", target, "failed", rep[-2:]); bad += 1; continue
            planes = []
            for c in range(4):
                a, w, h = pfm(f"{tmp}/c{c}.pfm")
                planes.append(a[:, :, 0])
            pix = np.stack(planes, axis=-1).reshape(-1, 4)
            stats = rep[4]
            for c, n in enumerate("rgba"):
                col = pix[:, c]
                ok = ~np.isnan(col)
                f = col[ok]
                mean = np.float32(0) if f.size == 0 else np.add.accumulate(f, dtype=np.float32)[-1] / np.float32(f.size)
                exp = dict(min=float(f.min()) if f.size else 3.4028234663852886e38, max=float(f.max()) if f.size else -3.4028234663852886e38,
                           nan_count=int((~ok).sum()), zero_count=int((f == 0).sum()))
                for k, v in exp.items():
                    if abs(stats[f"{n}_{k}"] - v) > 1e-5 * max(1, abs(v)):
                        print("target", target, n, k, stats[f"{n}_{k}"], v); bad += 1
                if abs(stats[f"{n}_mean"] - float(mean)) > 1e-5 * max(1, abs(float(mean))):
                    print("target", target, n, "mean", stats[f"{n}_mean"], float(mean)); bad += 1
            s_exp = pix[11 * w + 37]
            for c, n in enumerate("rgba"):
                if abs(stats[f"sample_{n}"] - float(s_exp[c])) > 1e-5 * max(1, abs(float(s_exp[c]))):
                    print("target", target, "sample", n, stats[f"sample_{n}"], float(s_exp[c])); bad += 1
            print("target", target, w, "x", h, "checked")
        print("selfcheck", "FAIL" if bad else "ok")
        try:
            ask([dict(cmd="quit")])
        except Exception:
            pass
    finally:
        time.sleep(1)
        try:
            os.kill(pid, 9)
        except OSError:
            pass
        subprocess.call(["rm", "-rf", "--one-file-system", tmp])
    return bad


if __name__ == "__main__":
    if sys.argv[1] == "selfcheck":
        sys.exit(1 if selfcheck(sys.argv[2]) else 0)
    if sys.argv[1] == "record":
        record(sys.argv[2], sys.argv[3])
    else:
        sys.exit(1 if diff(sys.argv[2], sys.argv[3]) else 0)
