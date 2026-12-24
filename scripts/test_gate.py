#!/usr/bin/env python3
import os, pathlib, shutil, subprocess, tempfile, unittest

SCRIPTS = pathlib.Path(__file__).resolve().parent
KNOWN = (SCRIPTS / "soma-roundtrip-known.diff").read_text().splitlines()

STUBS = {
    "scripts/soma-init.sh": "",
    "scripts/soma-sweep.py": '''out=; while [ $# -gt 0 ]; do [ "$1" = --out ] && out=$2; shift; done
[ -n "${OHPL_H4_SEQDUMP:-}" ] && echo x > "$OHPL_H4_SEQDUMP"
echo '{"maps":{"m":{"status":"ok","frame":{"lum_mean":1}}}}' > "$out"''',
    "scripts/soma-save-roundtrip.py": 'cat "$RT_LOG"',
    "scripts/amnesia-save-roundtrip.sh": 'echo "structure diffs A-B: 0  B-C: 0"',
    "scripts/a11a-inv-roundtrip.sh": 'echo "A==B: True B==C: True"',
    "scripts/a11c-journal-roundtrip.sh": 'echo "A==B: True B==C: True"',
    "scripts/amnesia-look-check.sh": 'echo "look check: ok"',
    "scripts/a11a-inv-gui.sh": "",
    "scripts/a11a-inv-compare.py": 'echo "steps 3 failed 0"',
    "bin/make": "",
    "bin/ctest": '''echo "tests passed"
exit "${CTEST_EXIT:-0}"''',
    "bin/rustc": "",
    "bin/gcc": "",
    "bin/sleep": "",
}


class GateTest(unittest.TestCase):
    def setUp(self):
        self.work = pathlib.Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.work)
        for name, body in STUBS.items():
            path = self.work / name
            path.parent.mkdir(exist_ok=True)
            path.write_text("#!/bin/sh\n" + body + "\n")
            path.chmod(0o755)
        for name in ("gate.sh", "soma-roundtrip-known.diff"):
            shutil.copy(SCRIPTS / name, self.work / "scripts")
        (self.work / "baseline").mkdir()

    def gate(self, games="soma", quick=True, diffs=(), count=None, ctest_exit=0):
        log = self.work / "rt.log"
        count = len(diffs) // 2 if count is None else count
        log.write_text(f"changes applied: 29 | round-trip diffs: {count}\n" + "".join(d + "\n" for d in diffs))
        out = self.work / "out"
        shutil.rmtree(out, ignore_errors=True)
        env = {
            "PATH": f"{self.work / 'bin'}:{os.environ['PATH']}",
            "HOME": str(self.work),
            "XDG_CACHE_HOME": str(self.work / "cache"),
            "XDG_RUNTIME_DIR": str(self.work),
            "RT_LOG": str(log),
            "CTEST_EXIT": str(ctest_exit),
        }
        args = ["bash", str(self.work / "scripts/gate.sh"), "--games", games, "--out", str(out),
                "--build-dir", str(self.work), "--baseline", str(self.work / "baseline")]
        run = subprocess.run(args + (["--quick"] if quick else []), env=env, capture_output=True, text=True, timeout=120)
        return run.returncode, run.stdout

    def assertGate(self, result, failures):
        code, out = result
        verdict = f"GATE FAIL ({failures})" if failures else "GATE PASS"
        self.assertEqual(out.count(verdict), 1, out)
        self.assertEqual(code, 1 if failures else 0, out)

    def test_clean_run_passes(self):
        self.assertGate(self.gate(), 0)

    def test_ctest_failure_fails(self):
        self.assertGate(self.gate(ctest_exit=8), 1)

    def test_known_soma_diffs_pass_with_any_timer_value(self):
        diffs = [line.replace("|tm", "|tm1234") for line in KNOWN]
        self.assertGate(self.gate(diffs=diffs), 0)

    def test_unknown_soma_diff_fails(self):
        self.assertGate(self.gate(diffs=["-door|d1", "+door|d0"]), 1)

    def test_soma_diffs_absent_from_log_fail(self):
        self.assertGate(self.gate(count=3), 1)

    def test_missing_gui_baseline_fails(self):
        self.assertGate(self.gate(games="amnesia"), 1)
        (self.work / "baseline/gui").mkdir()
        self.assertGate(self.gate(games="amnesia"), 0)

    def test_missing_dump_baseline_fails(self):
        def failures():
            out = self.gate(quick=False)[1]
            return int(out.rsplit("GATE FAIL (", 1)[1].split(")")[0]), out
        absent, out = failures()
        self.assertIn("h4seq-soma rust vs baseline: no baseline dump", out)
        (self.work / "baseline/h4seq-soma.txt").write_text("x\n")
        self.assertEqual(failures()[0], absent - 1)


if __name__ == "__main__":
    unittest.main()
