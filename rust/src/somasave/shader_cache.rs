use std::ffi::OsString;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

const FNV_BASIS: u64 = 14695981039346656037;

fn fnv(data: &[u8], hash: u64) -> u64 {
    data.iter()
        .fold(hash, |h, b| (h ^ u64::from(*b)).wrapping_mul(1099511628211))
}

pub fn stamp(size: i64, sec: i64, nsec: i64) -> Vec<u8> {
    let mtim = [sec.to_ne_bytes(), nsec.to_ne_bytes()].concat();
    format!("{}\n", fnv(&size.to_ne_bytes(), fnv(&mtim, FNV_BASIS))).into_bytes()
}

pub fn exe_stamp() -> Vec<u8> {
    std::fs::metadata("/proc/self/exe").map_or_else(
        |_| stamp(0, 0, 0),
        |m| stamp(m.size().cast_signed(), m.mtime(), m.mtime_nsec()),
    )
}

pub fn key(hpsl: &[u8], ty: i32) -> String {
    format!("{:016x}", fnv(hpsl, fnv(&ty.to_ne_bytes(), FNV_BASIS)))
}

pub fn cached(
    path: &Path,
    stamp: &[u8],
    transpile: impl FnOnce() -> Result<Vec<u8>, Vec<u8>>,
) -> Result<Vec<u8>, Vec<u8>> {
    if let Some(glsl) = std::fs::read(path)
        .ok()
        .and_then(|d| d.strip_prefix(stamp).map(<[u8]>::to_vec))
    {
        return Ok(glsl);
    }
    let glsl = transpile()?;
    let mut tmp = OsString::from(path);
    tmp.push(format!(".{}", std::process::id()));
    if std::fs::write(&tmp, [stamp, &glsl].concat()).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
    Ok(glsl)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_and_stamp_match_the_cpp() {
        for l in include_str!("../../tests/golden/S6/cache_key.txt").lines() {
            let (input, want) = l.rsplit_once('|').unwrap();
            match input.split_once(' ').unwrap() {
                ("K", rest) => {
                    let (ty, src) = rest.split_once('|').unwrap();
                    let src = src.replace("\\n", "\n");
                    assert_eq!(key(src.as_bytes(), ty.parse().unwrap()), want, "{l}");
                }
                (_, rest) => {
                    let v: Vec<i64> = rest.split(' ').map(|n| n.parse().unwrap()).collect();
                    assert_eq!(
                        stamp(v[0], v[1], v[2]),
                        format!("{want}\n").into_bytes(),
                        "{l}"
                    );
                }
            }
        }
    }

    #[test]
    fn cached_reuses_a_stamped_file_and_rewrites_a_stale_one() {
        let dir = std::env::temp_dir().join(format!("ohpl-s6-shaders-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("k.glsl");
        assert_eq!(
            cached(&path, b"1\n", || Ok(b"a".to_vec())),
            Ok(b"a".to_vec())
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"1\na");
        assert_eq!(
            cached(&path, b"1\n", || Ok(b"b".to_vec())),
            Ok(b"a".to_vec())
        );
        assert_eq!(
            cached(&path, b"2\n", || Ok(b"c".to_vec())),
            Ok(b"c".to_vec())
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"2\nc");
        assert_eq!(
            cached(&path, b"3\n", || Err(b"e".to_vec())),
            Err(b"e".to_vec())
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"2\nc");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
