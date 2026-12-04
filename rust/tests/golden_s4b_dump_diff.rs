use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static RUN: AtomicUsize = AtomicUsize::new(0);

fn dump(lines: &[&str]) -> String {
    lines
        .iter()
        .enumerate()
        .flat_map(|(i, l)| [format!("T {i}"), l.to_string()])
        .chain(["T end".to_string()])
        .collect::<Vec<_>>()
        .join("\n")
}

fn has_python3() -> bool {
    Command::new("python3").arg("-V").output().is_ok()
}

fn compare(scenario: &str, a: &[&str], b: &[&str]) -> bool {
    let dir: PathBuf = std::env::temp_dir().join(format!(
        "s4b-dump-diff-{}-{}",
        std::process::id(),
        RUN.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    let pa = dir.join(format!("s4b-{scenario}.txt"));
    let pb = dir.join(format!("s4b-{scenario}-rust.txt"));
    fs::write(&pa, dump(a)).unwrap();
    fs::write(&pb, dump(b)).unwrap();
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/S4b/dump-diff.py");
    let status = Command::new("python3")
        .arg(tool)
        .arg(&pa)
        .arg(&pb)
        .output()
        .unwrap()
        .status;
    fs::remove_dir_all(&dir).unwrap();
    status.success()
}

#[test]
fn delta_kate_idle_extra_timer_has_two_outcomes() {
    if !has_python3() {
        return;
    }
    let a = ["Kate anim=idle@0 | idle_extra=7.588 state=Idle"];
    let b = ["Kate anim=idle@0 | idle_extra=7.838 state=Idle"];
    assert!(compare("soma-02_03_delta", &a, &b));
    assert!(!compare(
        "soma-02_03_delta",
        &a,
        &["Kate anim=idle@0 | idle_extra=7.588 state=Hunt"]
    ));
    assert!(!compare("soma-01_01_upsilon_awake", &a, &b));
}

#[test]
fn omicron_cube_shadow_idle_phase_has_two_outcomes() {
    if !has_python3() {
        return;
    }
    let a = ["CubeShadow anim=idle@0.583333433 | anim=idle"];
    let b = ["CubeShadow anim=idle@0.466666847 | anim=idle"];
    assert!(compare("soma-03_02_omicron_inside", &a, &b));
    assert!(!compare(
        "soma-03_02_omicron_inside",
        &a,
        &["CubeShadow anim=walk@0.583333433 | anim=idle"]
    ));
    assert!(!compare("soma-01_01_upsilon_awake", &a, &b));
}
