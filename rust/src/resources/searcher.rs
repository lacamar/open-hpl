use super::FileSearcher;
use crate::backend::sdl::fs;
use crate::physics::cxx::CxxStr;
use crate::string;

type Wide = Vec<u32>;

#[repr(C)]
struct StdWide {
    ptr: *const u32,
    len: usize,
    capacity: [usize; 2],
    units: Wide,
}

impl StdWide {
    fn new(mut units: Wide) -> Self {
        let len = units.len();
        units.push(0);
        Self {
            ptr: units.as_ptr(),
            len,
            capacity: [len, 0],
            units,
        }
    }

    fn as_units(&self) -> &[u32] {
        self.units.get(..self.len).unwrap_or_default()
    }
}

impl Default for StdWide {
    fn default() -> Self {
        Self::new(Wide::new())
    }
}

#[derive(Default)]
pub struct Searcher {
    reg: FileSearcher,
    #[allow(clippy::vec_box)]
    paths: Vec<Box<StdWide>>,
    not_found: StdWide,
}

const BACKSLASH: [u32; 1] = [b'\\' as u32];
const SLASH: [u32; 1] = [b'/' as u32];

impl Searcher {
    pub fn add_directory(&mut self, search_path: &[u32], mask: &[u8], sub_dirs: bool) {
        let path = string::replace_char_to(search_path, &BACKSLASH, &SLASH);
        let path8 = string::wide_to_utf8(&path);
        let full8 = fs::full_path(&path8).unwrap_or_default();
        let full = string::replace_char_to(&fs::to_wide(&full8), &BACKSLASH, &SLASH);
        for file in fs::find_files(&path8, &fs::to_wide(mask)) {
            let low = string::to_lower(&string::wide_to_utf8(&file));
            let file_path = string::set_file_path(&file, &full);
            let paths = &self.paths;
            let added = self.reg.add(&low, &file_path, |id| {
                paths
                    .get(id as usize)
                    .is_some_and(|p| p.as_units() == file_path)
            });
            if added.is_some() {
                self.paths.push(Box::new(StdWide::new(file_path)));
            }
        }
        if sub_dirs {
            for dir in fs::find_folders(&path8, false, false) {
                let sub = string::set_file_path(&dir, &path);
                self.add_directory(&sub, mask, true);
            }
        }
    }

    pub fn clear(&mut self) {
        self.reg.clear();
        self.paths.clear();
    }

    pub fn get(&self, name: &[u8], want_count: bool) -> Option<(u32, Option<i32>)> {
        self.reg
            .get(name, want_count)
            .map(|f| (f.id, f.equal_count))
    }

    pub fn path(&self, id: u32) -> &[u32] {
        self.paths.get(id as usize).map_or(&[], |p| p.as_units())
    }

    pub fn file_path(&self, name: &[u8], equal_count: Option<&mut i32>) -> *const CxxStr {
        let found = self.get(name, equal_count.is_some());
        let count = found.map_or(Some(0), |(_, count)| count);
        if let (Some(out), Some(count)) = (equal_count, count) {
            *out = count;
        }
        let path = found
            .and_then(|(id, _)| self.paths.get(id as usize))
            .map_or(&self.not_found, |p| p);
        std::ptr::from_ref(path).cast()
    }
}
