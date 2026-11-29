#!/usr/bin/env bash
set -u
. "$(dirname "$0")/lib-pid.sh"
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
mkdir "$T/scripts"
printf '#!/bin/sh\nsetsid sleep 300 >/dev/null 2>&1 </dev/null &\necho "$! $2"\n' > "$T/scripts/soma-run.sh"
chmod +x "$T/scripts/soma-run.sh"
cd "$T"
C(){ echo "$*" >> calls; [ "$1" = quit ] && kill "$PID"; [ "$(wc -l < calls)" -ge 2 ]; }
fail(){ echo "FAIL: $*" >&2; exit 1; }
ohpl_start map.map "$T/x.sock" 5
[ "$SOCK" = "$T/x.sock" ] || fail "SOCK=$SOCK"
pid_alive "$PID" "$ST" || fail "instance not alive"
[ "$(cat calls)" = $'state\nstate' ] || fail "state polls: $(cat calls)"
ohpl_stop
sleep 0.2
pid_alive "$PID" "$ST" && fail "instance still alive"
[ "$(tail -1 calls)" = quit ] || fail "no quit"
: > calls
ohpl_start boot "$T/y.sock" 0
[ ! -s calls ] || fail "polled with 0 tries"
pid_kill "$PID" "$ST"
echo ok
