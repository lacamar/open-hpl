use std::cmp::Reverse;

pub struct Key {
    pub z: f32,
    pub clip: usize,
    pub material: usize,
    pub texture: usize,
}

#[derive(Default)]
pub struct Sorter {
    order: Vec<usize>,
}

fn z_key(z: f32) -> u32 {
    let bits = (z + 0.0).to_bits();
    if bits >> 31 == 1 {
        !bits
    } else {
        bits | 1 << 31
    }
}

impl Sorter {
    pub fn order(&mut self, keys: &[Key]) -> impl Iterator<Item = usize> {
        self.order.clear();
        self.order.extend(0..keys.len());
        self.order.sort_by_key(|&i| {
            keys.get(i)
                .map(|k| (z_key(k.z), Reverse((k.clip, k.material, k.texture))))
        });
        self.order.iter().copied()
    }
}
