#!/usr/bin/python3
import json
import os
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
BUGS = Path(os.environ.get("XDG_DATA_HOME") or Path.home() / ".local/share") / "open-hpl/bugs"
PARENT = "open-hpl-aem"
GAMES = {
    "Amnesia The Dark Descent": "amnesia",
    "Amnesia A Machine For Pigs": "amfp",
    "SOMA": "soma",
    "Amnesia Rebirth": "rebirth",
    "Amnesia The Bunker": "bunker",
}


def bd(*args):
    return subprocess.run(["bd", *args], cwd=REPO, check=True, capture_output=True, text=True).stdout


def game(report):
    folder = Path(report.get("cwd", "")).name
    return GAMES.get(folder, folder.lower().replace(" ", "-") or "unknown")


def body(rid, report):
    cam = ",".join(f"{v:.2f}" for v in report.get("camera", {}).get("pos", []))
    return (
        f"- F9 {rid} ({game(report)} {report.get('version', '?')}, {report.get('map', '?')} cam {cam}): "
        f"\"{report.get('description', '').strip()}\"\n\n"
        f"Report dir: {BUGS / rid}/ (report.json, hpl.log, screenshot.png)."
    )


def main():
    dry = "--dry-run" in sys.argv
    known = bd("list", "--all", "--json", "--limit", "0")
    for line in (BUGS / "index.jsonl").read_text().splitlines():
        rid = json.loads(line)["id"]
        if rid in known:
            continue
        path = BUGS / rid / "report.json"
        report = json.loads(path.read_text()) if path.exists() else json.loads(line)
        title = f"F9: {report.get('description', '').strip().splitlines()[0][:80] if report.get('description', '').strip() else rid}"
        if dry:
            print(rid, title)
            continue
        print(rid, bd("create", title, "--silent", "-t", "bug", "--parent", PARENT,
                      "-l", f"bugs,f9-bug,{game(report)}", "-d", body(rid, report)).strip())


main()
