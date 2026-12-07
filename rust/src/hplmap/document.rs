use std::ffi::{CString, OsStr};
use std::os::unix::ffi::OsStrExt;

use crate::backend::sdl::fs::{Date, file_date, file_exists};
use crate::binary_buffer::BinaryBuffer;
use crate::string::{file_ext, set_file_ext};

pub const ENCRYPT_KEY: i32 = 0x4E5F16F0;

pub trait Document {
    fn load_file(&mut self) -> bool;
    fn load_text(&mut self, text: &CString) -> bool;
    fn save_text(&mut self) -> Vec<u8>;
    fn error(&mut self, msg: &[u8]);
}

fn file_error(doc: &mut impl Document, what: &str, file: &[u8]) {
    let mut msg = format!("Could not {what} binary file '").into_bytes();
    msg.extend_from_slice(file);
    msg.extend_from_slice(b"'\n");
    doc.error(&msg);
}

fn read_file(file: &[u8], doc: &mut impl Document) -> Option<Vec<u8>> {
    let Ok(data) = std::fs::read(OsStr::from_bytes(file)) else {
        file_error(doc, "open", file);
        return None;
    };
    if data.is_empty() {
        file_error(doc, "read from", file);
        return None;
    }
    Some(data)
}

fn date_order(d: Date) -> [i32; 6] {
    [d.year, d.month, d.month_day, d.hours, d.minutes, d.seconds]
}

fn buffer_bytes(buffer: &mut BinaryBuffer) -> Vec<u8> {
    let mut out = vec![0; buffer.size()];
    buffer.set_pos(0);
    buffer.get_data(&mut out);
    out
}

fn load_compressed(file: &[u8], doc: &mut impl Document) -> bool {
    let Some(data) = read_file(file, doc) else {
        return false;
    };
    let mut comp = BinaryBuffer::new();
    comp.assign(&data);
    comp.xor_transform(&ENCRYPT_KEY.to_le_bytes());
    let mut text = BinaryBuffer::new();
    if !text.decompress_from(&mut comp, false) {
        return false;
    }
    let mut text = buffer_bytes(&mut text);
    text.truncate(text.iter().position(|&b| b == 0).unwrap_or(text.len()));
    let Ok(text) = CString::new(text) else {
        return false;
    };
    doc.load_text(&text)
}

fn save_compressed(file: &[u8], doc: &mut impl Document) {
    let comp_file = set_file_ext(file, b"cmap");
    if file_exists(&comp_file)
        && date_order(file_date(&comp_file, false)) >= date_order(file_date(file, false))
    {
        return;
    }
    let mut text = doc.save_text();
    text.push(0);
    let mut comp = BinaryBuffer::new();
    comp.compress_and_add(&text, -1, false);
    comp.xor_transform(&ENCRYPT_KEY.to_le_bytes());
    if std::fs::write(OsStr::from_bytes(&comp_file), buffer_bytes(&mut comp)).is_err() {
        file_error(doc, "open", &comp_file);
    }
}

pub fn load_document(file: &[u8], compressed_maps: bool, doc: &mut impl Document) -> bool {
    if !file_ext(file).eq_ignore_ascii_case(b"cmap") {
        if !doc.load_file() {
            return false;
        }
        if compressed_maps {
            save_compressed(file, doc);
        }
        return true;
    }
    !compressed_maps || load_compressed(file, doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[derive(Default)]
    struct FakeDoc {
        file_ok: bool,
        text: Option<Vec<u8>>,
        errors: Vec<Vec<u8>>,
    }

    impl Document for FakeDoc {
        fn load_file(&mut self) -> bool {
            self.file_ok
        }
        fn load_text(&mut self, text: &CString) -> bool {
            self.text = Some(text.as_bytes().to_vec());
            !text.as_bytes().is_empty()
        }
        fn save_text(&mut self) -> Vec<u8> {
            b"<Level/>".to_vec()
        }
        fn error(&mut self, msg: &[u8]) {
            self.errors.push(msg.to_vec());
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ohpl-mapdoc-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn bytes(p: &std::path::Path) -> Vec<u8> {
        p.as_os_str().as_bytes().to_vec()
    }

    #[test]
    fn map_file_saves_xor_compressed_cmap() {
        let dir = scratch("save");
        let map = dir.join("level.map");
        std::fs::write(&map, b"<Level/>").unwrap();
        let mut doc = FakeDoc {
            file_ok: true,
            ..Default::default()
        };
        assert!(load_document(&bytes(&map), true, &mut doc));
        let mut raw = std::fs::read(dir.join("level.cmap")).unwrap();
        let key = 0x4E5F16F0i32.to_le_bytes();
        raw.iter_mut()
            .zip(key.iter().cycle())
            .for_each(|(b, k)| *b ^= k);
        let mut text = BinaryBuffer::new();
        assert!(text.decompress_and_add(&raw));
        assert_eq!(buffer_bytes(&mut text), b"<Level/>\0");

        std::fs::rename(dir.join("level.cmap"), dir.join("level.CMAP")).unwrap();
        let mut again = FakeDoc::default();
        assert!(load_document(
            &bytes(&dir.join("level.CMAP")),
            true,
            &mut again
        ));
        assert_eq!(again.text.as_deref(), Some(&b"<Level/>"[..]));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn fresh_cmap_is_kept_and_compression_off_skips_it() {
        let dir = scratch("fresh");
        let map = dir.join("a.map");
        std::fs::write(&map, b"x").unwrap();
        std::fs::write(dir.join("a.cmap"), b"old").unwrap();
        let mut doc = FakeDoc {
            file_ok: true,
            ..Default::default()
        };
        assert!(load_document(&bytes(&map), true, &mut doc));
        assert_eq!(std::fs::read(dir.join("a.cmap")).unwrap(), b"old");
        let old = std::fs::File::options()
            .write(true)
            .open(dir.join("a.cmap"))
            .unwrap();
        old.set_modified(std::time::UNIX_EPOCH).unwrap();
        assert!(load_document(&bytes(&map), true, &mut doc));
        assert_ne!(std::fs::read(dir.join("a.cmap")).unwrap(), b"old");

        std::fs::remove_file(dir.join("a.cmap")).unwrap();
        assert!(load_document(&bytes(&map), false, &mut doc));
        assert!(!dir.join("a.cmap").exists());

        let mut cmap = FakeDoc::default();
        assert!(load_document(&bytes(&dir.join("a.cmap")), false, &mut cmap));
        assert!(cmap.text.is_none() && cmap.errors.is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn failures_return_false() {
        let dir = scratch("fail");
        let mut doc = FakeDoc::default();
        assert!(!load_document(&bytes(&dir.join("m.map")), true, &mut doc));

        let missing = bytes(&dir.join("m.cmap"));
        assert!(!load_document(&missing, true, &mut doc));
        let mut want = b"Could not open binary file '".to_vec();
        want.extend_from_slice(&missing);
        want.extend_from_slice(b"'\n");
        assert_eq!(doc.errors, vec![want]);

        std::fs::write(dir.join("m.cmap"), b"").unwrap();
        assert!(!load_document(&missing, true, &mut doc));
        assert!(
            doc.errors
                .last()
                .unwrap()
                .starts_with(b"Could not read from")
        );

        std::fs::write(dir.join("m.cmap"), b"not zlib").unwrap();
        assert!(!load_document(&missing, true, &mut doc));
        assert!(doc.text.is_none());

        let mut empty = BinaryBuffer::new();
        empty.compress_and_add(b"\0", -1, false);
        empty.xor_transform(&ENCRYPT_KEY.to_le_bytes());
        std::fs::write(dir.join("m.cmap"), buffer_bytes(&mut empty)).unwrap();
        assert!(!load_document(&missing, true, &mut doc));
        assert_eq!(doc.text.as_deref(), Some(&b""[..]));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
