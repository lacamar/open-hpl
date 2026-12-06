#!/usr/bin/env bash
set -uo pipefail
R=$(cd "$(dirname "$0")/.." && pwd); cd "$R"
. scripts/lib-pid.sh
export OHPL_GAME=amnesia; eval "$(scripts/soma-init.sh --env-only amnesia 2>/dev/null)"
BIN=${1:-${OPENHPL_BUILD_DIR:-$R/amnesia/src/build}/Amnesia.bin.aarch64}
INTRO_FRAMES=${LOOK_INTRO_FRAMES:-6000}
C(){ scripts/hpl_control.py --timeout 900 --socket "$SOCK" "$@"; }
scripts/deploy-test-binary.sh "$BIN" "$OPENHPL_AMNESIA_SCRATCH" >/dev/null
ohpl_start 00_rainy_hall.map "$XDG_RUNTIME_DIR/${OHPL_PLAY_NAME:-ohpl-look}.sock" 60
trap ohpl_stop EXIT
C step_lock on=1 >/dev/null
C start_map map=00_rainy_hall.map >/dev/null
C wait_frames n="$INTRO_FRAMES" max_ms=900000 >/dev/null
pose(){ C camera_state | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d["pitch"], d["yaw"])'; }
move(){ local i; for i in $(seq "$3"); do C input type=mouse_move xrel="$1" yrel="$2" >/dev/null; C wait_frames n=1 >/dev/null; done; C wait_frames n=30 >/dev/null; pose; }
P0=$(pose); UP=$(move 0 -40 5); DOWN=$(move 0 40 5); YAW=$(move 40 0 5)
TOP=$(move 0 -400 30); BOTTOM=$(move 0 400 30)
python3 - "$P0" "$UP" "$DOWN" "$YAW" "$TOP" "$BOTTOM" <<'EOF'
import math, sys
p0, up, down, yaw, top, bottom = ([float(v) for v in a.split()] for a in sys.argv[1:])
limit = math.radians(70)
checks = [
    ("mouse up raises pitch", up[0] > p0[0] + 0.01),
    ("mouse down lowers pitch", down[0] < up[0] - 0.01),
    ("mouse right turns yaw", abs(yaw[1] - down[1]) > 0.01),
    ("vertical moves keep yaw", abs(down[1] - p0[1]) < 1e-3),
    ("pitch clamps at +70 deg", abs(top[0] - limit) < 0.01),
    ("pitch clamps at -70 deg", abs(bottom[0] + limit) < 0.01),
]
for name, a in zip(("start", "up", "down", "yaw", "top", "bottom"), (p0, up, down, yaw, top, bottom)):
    print(f"{name}: pitch {math.degrees(a[0]):.2f} yaw {math.degrees(a[1]):.2f}")
for name, good in checks:
    print(f"{name}: {'ok' if good else 'FAIL'}")
print("look check: " + ("ok" if all(g for _, g in checks) else "FAIL"))
EOF
