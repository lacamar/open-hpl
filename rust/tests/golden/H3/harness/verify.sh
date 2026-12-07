#!/bin/bash
set -u
OUT=$(cd "${1:?out dir}" && pwd)
C=${2:-$HOME/.local/share/Steam/steamapps/common}
G=$(cd "$(dirname "$0")/.." && pwd)
declare -A GAMES=([soma]=SOMA [amnesia]="Amnesia The Dark Descent" [rebirth]="Amnesia Rebirth" [bunker]="Amnesia The Bunker")
mkdir -p "$OUT/run" "$OUT/new"
for f in mgr; do : > "$OUT/new/$f.txt"; done

for g in soma amnesia rebirth bunker; do
	R="$C/${GAMES[$g]}"
	[ -d "$R" ] || continue
	L="$OUT/run/$g"
	MOPS=6000
	"$OUT/mgr_probe" "$R" "$MOPS" "$L.mgr" > "$L.mgr.sum" 2>/dev/null
	printf '%s\t%s\t%s\n' "$g" "$MOPS" "$(sed 's/.*digest=//' "$L.mgr.sum")" >> "$OUT/new/mgr.txt"
done

bad=0
for f in mgr; do
	if [ -n "${GOLDEN_WRITE:-}" ]; then cp "$OUT/new/$f.txt" "$G/$f.txt"; continue; fi
	cmp -s "$OUT/new/$f.txt" "$G/$f.txt" || { echo "DIFF $f"; bad=$((bad+1)); }
done
echo "diffs=$bad"
