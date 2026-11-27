#!/usr/bin/env bash
pid_start(){ local s; { s=$(<"/proc/$1/stat"); } 2>/dev/null || s=; s=${s##*) }; set -- $s; echo "${20:-}"; }
pid_alive(){ [ -n "$2" ] && [ "$(pid_start "$1")" = "$2" ]; }
pid_kill(){ pid_alive "$1" "$2" && kill -9 "$1" 2>/dev/null; return 0; }
