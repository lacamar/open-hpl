use std::fmt::Write;

#[derive(Default)]
pub struct Ids(Vec<usize>);

impl Ids {
    pub fn id(&mut self, raw: usize) -> usize {
        if raw == 0 {
            return 0;
        }
        match self.0.iter().position(|&x| x == raw) {
            Some(p) => p + 1,
            None => {
                self.0.push(raw);
                self.0.len()
            }
        }
    }
}

pub fn hex(s: &[u32]) -> String {
    let mut o = String::new();
    for (i, c) in s.iter().enumerate() {
        if i != 0 {
            o.push(',');
        }
        let _ = write!(o, "{c:x}");
    }
    o
}

pub use crate::ffi::slice as units;
