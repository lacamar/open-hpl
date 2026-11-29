#!/usr/bin/env bash
pid_start(){ local s; { s=$(<"/proc/$1/stat"); } 2>/dev/null || s=; s=${s##*) }; set -- $s; echo "${20:-}"; }
pid_alive(){ [ -n "$2" ] && [ "$(pid_start "$1")" = "$2" ]; }
pid_kill(){ pid_alive "$1" "$2" && kill -9 "$1" 2>/dev/null; return 0; }
ohpl_start(){ read -r PID SOCK < <(scripts/soma-run.sh "$1" "$2"); ST=$(pid_start "$PID"); local i; for i in $(seq "${3:-90}"); do C state >/dev/null 2>&1 && return 0; sleep 2; done; }
ohpl_stop(){ C quit >/dev/null 2>&1; local i; for i in $(seq 30); do pid_alive "$PID" "$ST" || return 0; sleep 1; done; pid_kill "$PID" "$ST"; }
