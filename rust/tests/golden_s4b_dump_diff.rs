use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static RUN: AtomicUsize = AtomicUsize::new(0);

const KATE: [&str; 2] = ["Kate idle_extra=3/7.838", "Kate idle_extra=3/7.821"];
const KATE_ALT: [&str; 2] = ["Kate idle_extra=3/7.588", "Kate idle_extra=3/7.571"];

fn dump(lines: &[&str]) -> String {
    lines
        .iter()
        .enumerate()
        .flat_map(|(i, l)| [format!("T {i}"), l.to_string(), "Simon a=1".to_string()])
        .chain(["T end".to_string()])
        .collect::<Vec<_>>()
        .join("\n")
}

fn scratch() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "s4b-dump-diff-{}-{}",
        std::process::id(),
        RUN.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(dir.join("known-alt")).unwrap();
    dir
}

fn tool(args: &[&Path]) -> Option<(bool, String)> {
    let out = Command::new("python3")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/S4b/dump-diff.py"))
        .args(args)
        .output()
        .ok()?;
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    ))
}

fn write(dir: &Path, name: &str, lines: &[&str]) -> PathBuf {
    let p = dir.join(name);
    fs::write(&p, dump(lines)).unwrap();
    p
}

fn against_text(b: &[&str]) -> Option<bool> {
    let dir = scratch();
    let refs = [
        write(&dir, "s4b-x.txt", &KATE),
        write(&dir, "alt.txt", &KATE_ALT),
        write(&dir, "s4b-x-rust.txt", b),
    ];
    let r = tool(&refs.iter().map(PathBuf::as_path).collect::<Vec<_>>());
    fs::remove_dir_all(&dir).unwrap();
    Some(r?.0)
}

fn against_digest(b: &[&str], with_alt: bool) -> Option<bool> {
    let dir = scratch();
    let record = |src: &[&str], dst: PathBuf| -> Option<()> {
        let (_, out) = tool(&[Path::new("--record"), &write(&dir, "rec.txt", src)])?;
        fs::write(dst, out).unwrap();
        Some(())
    };
    record(&KATE, dir.join("x.digest"))?;
    if with_alt {
        record(&KATE_ALT, dir.join("known-alt/x.digest"))?;
    }
    let got = write(&dir, "s4b-x-rust.txt", b);
    let r = tool(&[&dir.join("x.digest"), &got]);
    fs::remove_dir_all(&dir).unwrap();
    Some(r?.0)
}

#[test]
fn text_reference_accepts_each_known_outcome_only() {
    let Some(base) = against_text(&KATE) else {
        return;
    };
    assert!(base);
    assert_eq!(against_text(&KATE_ALT), Some(true));
    assert_eq!(
        against_text(&["Kate idle_extra=3/7.838", "Kate idle_extra=3/7.700"]),
        Some(false)
    );
    assert_eq!(
        against_text(&["Kate idle_extra=3/7.838", "Kate idle_extra=3/7.571"]),
        Some(false)
    );
    assert_eq!(
        against_text(&["Kate idle_extra=3/7.838", "Simon idle_extra=3/7.821"]),
        Some(false)
    );
}

#[test]
fn digest_reference_uses_known_alt_digest() {
    let Some(base) = against_digest(&KATE, false) else {
        return;
    };
    assert!(base);
    assert_eq!(against_digest(&KATE_ALT, false), Some(false));
    assert_eq!(against_digest(&KATE_ALT, true), Some(true));
    assert_eq!(
        against_digest(
            &["Kate idle_extra=3/7.838", "Kate idle_extra=3/7.571"],
            true
        ),
        Some(false)
    );
}

#[test]
fn committed_omicron_alt_digest_differs_only_after_load() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/S4b/digests");
    let read = |p: PathBuf| fs::read_to_string(p).unwrap();
    let main = read(dir.join("soma-03_02_omicron_inside.digest"));
    let alt = read(dir.join("known-alt/soma-03_02_omicron_inside.digest"));
    let (main, alt): (Vec<_>, Vec<_>) = (main.lines().collect(), alt.lines().collect());
    assert_eq!(main.len(), alt.len());
    let first = main.iter().zip(&alt).position(|(a, b)| a != b).unwrap();
    assert!(first >= 126, "{first}");
}
