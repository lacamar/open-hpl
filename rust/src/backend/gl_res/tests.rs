//! L3 differential: the ffi call log the C++ shells made (`ffi_*.txt`) replayed through the Rust
//! resources against a recording GL must reproduce the GL call trace of the original C++
//! (`trace_*.txt`). Both were recorded by `rust/tests/golden/L2/harness` (`record_l3.py`).

mod replay;
mod replay_gen;

use std::sync::Mutex;

use replay::Replay;

/// The program-binding state is process-global.
static LOCK: Mutex<()> = Mutex::new(());

fn check(set: &str, ffi: &str, golden: &str) -> usize {
    let _g = LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    crate::backend::gl_ctx::tests::fake::reset(set);
    let mut r = Replay::new();
    let calls = r.run(ffi);
    let rust = crate::backend::gl_ctx::tests::fake::take_trace();
    let (got, want): (Vec<&str>, Vec<&str>) = (rust.lines().collect(), golden.lines().collect());
    if let Some(i) = got.iter().zip(&want).position(|(a, b)| a != b) {
        panic!(
            "line {i}: rust {:?} cpp {:?}\ncontext {:?}",
            got.get(i),
            want.get(i),
            &want[i.saturating_sub(4)..i]
        );
    }
    assert_eq!(got.len(), want.len());
    calls
}

macro_rules! golden {
    ($($name:ident: $set:literal $file:literal;)*) => {$(
        #[test]
        fn $name() {
            let calls = check(
                $set,
                include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/L3/ffi_", $file, ".txt")),
                include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/L3/trace_", $file, ".txt")),
            );
            assert!(calls > 20, "{calls}");
        }
    )*};
}

include!("tests/golden_list.rs");

#[test]
fn stale_and_zero_handles_do_nothing() {
    let _g = LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    crate::backend::gl_ctx::tests::fake::reset("A");
    let _r = Replay::new();
    crate::backend::gl_ctx::tests::fake::take_trace();
    super::ffi::ohpl_gltex_free(0);
    super::ffi::ohpl_gltex_generate_handles(0, 3);
    let h = super::ffi::ohpl_gltex_new();
    super::ffi::ohpl_gltex_free(h);
    super::ffi::ohpl_gltex_generate_handles(h, 3);
    assert_eq!(super::ffi::ohpl_gltex_handle_count(h), 0);
    assert_eq!(super::ffi::ohpl_gltex_handle(h, 0.0), 0);
    assert!(crate::backend::gl_ctx::tests::fake::take_trace().is_empty());
}

#[test]
fn texture_state_starts_at_the_itexture_defaults() {
    let io = super::ffi::ohpl_texstate_new(3, 2);
    assert_eq!((io.tex_type, io.usage), (3, 2));
    assert_eq!((io.filter, io.wrap, io.anim_mode), (1, [0; 3], 1));
    assert_eq!(
        (io.compare_mode, io.compare_func, io.pixel_format),
        (0, 0, 0)
    );
    assert_eq!((io.frame_time, io.aniso), (1.0, 1.0));
    assert_eq!((io.down_level, io.memory), (0, 0));
    let min = crate::types::Vector3l {
        x: 16,
        y: 16,
        z: 16,
    };
    assert_eq!((io.size, io.min_size), (Default::default(), min));
    assert!(!io.use_mips && !io.srgb && !io.compressed);
    super::ffi::ohpl_texstate_free(Some(io));
    super::ffi::ohpl_texstate_free(None);
}

mod shader_source {
    use super::super::prog::{Shader, compile_messages};
    use super::LOCK;
    use crate::backend::gl_ctx::ctx::{LOG_ERROR, LOG_INFO};

    #[test]
    fn failure_logs_path_numbered_code_and_info() {
        let m = compile_messages(
            "a.frag",
            "n",
            b"x\ny\n\0z\n",
            Some(b"bad\0junk"),
            false,
            true,
            false,
        );
        let texts: Vec<&str> = m.iter().map(|(_, s)| s.as_str()).collect();
        assert_eq!(
            m[0],
            (
                LOG_ERROR,
                "Failed to compile GLSL shader 'a.frag'!\n".into()
            )
        );
        assert!(m[1..].iter().all(|(k, _)| *k == LOG_INFO));
        assert!(texts.contains(&"[0002] y\n") && !texts.iter().any(|t| t.contains('z')));
        assert_eq!(
            &texts[texts.len() - 3..],
            [
                "---------------------\n",
                "bad\n",
                "---------------------\n"
            ]
        );
    }

    #[test]
    fn silent_unless_failure_printed_or_debug() {
        assert!(compile_messages("p", "n", b"x", None, false, false, true).is_empty());
        assert!(compile_messages("p", "n", b"x", None, true, true, false).is_empty());
        let d = compile_messages("p", "n", b"x", None, true, false, true);
        assert_eq!(d.len(), 2);
        assert_eq!(d[0].1, "Shader 'n' code:\n-------------------\n");
    }

    #[test]
    fn build_dumps_loaded_file_or_passed_string() {
        let _g = LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let dir = std::env::temp_dir().join(format!("ohpl-glsh-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("src.glsl");
        std::fs::write(&file, b"void main(){}\0tail").unwrap();
        let mut s = Shader::new(0);
        assert!(!s.load(b"/nonexistent/ohpl.glsl"));
        assert!(s.load(file.to_str().unwrap().as_bytes()));
        assert_eq!(s.source(), b"void main(){}\0");
        unsafe { std::env::set_var("OPENHPL_DUMP_SHADERS_DIR", &dir) };
        s.build(b"file", true);
        s.set_source(b"passed");
        s.build(b"str", false);
        unsafe { std::env::remove_var("OPENHPL_DUMP_SHADERS_DIR") };
        let dumped: Vec<Vec<u8>> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p != &file)
            .map(|p| std::fs::read(p).unwrap())
            .collect();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(dumped.len(), 2);
        assert!(
            dumped.contains(&b"void main(){}".to_vec()) && dumped.contains(&b"passed".to_vec())
        );
    }
}
