use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static RUN: AtomicUsize = AtomicUsize::new(0);

const KATE: &[&str] = &["Kate idle_extra=3/7.838", "Kate idle_extra=3/7.821"];
const KATE_ALT: &[&str] = &["Kate idle_extra=3/7.588", "Kate idle_extra=3/7.571"];
const MIXED: &[&str] = &["Kate idle_extra=3/7.838", "Kate idle_extra=3/7.571"];
const THIRD: &[&str] = &["Kate idle_extra=3/7.838", "Kate idle_extra=3/7.700"];
const OTHER: &[&str] = &["Kate idle_extra=3/7.838", "Simon idle_extra=3/7.821"];

fn tool(args: &[&Path]) -> Option<Output> {
    Command::new("python3")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/S4b/dump-diff.py"))
        .args(args)
        .output()
        .ok()
}

fn same(digest: bool, alt: Option<&[&str]>, b: &[&str]) -> Option<bool> {
    let dir: PathBuf = std::env::temp_dir().join(format!(
        "s4b-dump-diff-{}-{}",
        std::process::id(),
        RUN.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(dir.join("known-alt")).unwrap();
    let write = |name: &str, lines: &[&str]| {
        let p = dir.join(name);
        let text: String = lines
            .iter()
            .map(|l| format!("T _\n{l}\nSimon a=1\n"))
            .collect();
        fs::write(&p, text + "T end\n").unwrap();
        p
    };
    let record = |lines: &[&str], dst: PathBuf| -> Option<PathBuf> {
        let out = tool(&[Path::new("--record"), &write("rec.txt", lines)])?;
        fs::write(&dst, out.stdout).unwrap();
        Some(dst)
    };
    let mut refs = vec![if digest {
        record(KATE, dir.join("x.digest"))?
    } else {
        write("s4b-x.txt", KATE)
    }];
    match alt {
        Some(alt) if digest => drop(record(alt, dir.join("known-alt/x.digest"))?),
        Some(alt) => refs.push(write("alt.txt", alt)),
        None => {}
    }
    refs.push(write("s4b-x-rust.txt", b));
    let r = tool(&refs.iter().map(PathBuf::as_path).collect::<Vec<_>>());
    fs::remove_dir_all(&dir).unwrap();
    Some(r?.status.success())
}

#[test]
fn text_and_digest_references_accept_each_known_outcome_only() {
    for digest in [false, true] {
        if same(digest, None, KATE).is_none() {
            return;
        }
        assert_eq!(same(digest, None, KATE_ALT), Some(false));
        for (b, want) in [
            (KATE, true),
            (KATE_ALT, true),
            (MIXED, false),
            (THIRD, false),
            (OTHER, false),
        ] {
            assert_eq!(
                same(digest, Some(KATE_ALT), b),
                Some(want),
                "{digest} {b:?}"
            );
        }
    }
}

#[test]
fn committed_omicron_alt_digest_differs_only_after_load() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/S4b/digests");
    let read = |p: &str| fs::read_to_string(dir.join(p)).unwrap();
    let (main, alt) = (
        read("soma-03_02_omicron_inside.digest"),
        read("known-alt/soma-03_02_omicron_inside.digest"),
    );
    assert_eq!(main.lines().count(), alt.lines().count());
    let first = main.lines().zip(alt.lines()).position(|(a, b)| a != b);
    assert!(first.is_some_and(|t| t >= 126), "{first:?}");
}
