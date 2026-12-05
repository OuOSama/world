pub const SIZE: i32 = 16;

pub struct Chunk {
    blocks: [u8; (SIZE * SIZE * SIZE) as usize], // 0 = อากาศ
}

impl Chunk {
    fn index(p: [i32; 3]) -> Option<usize> {
        if p.iter().any(|&v| v < 0 || v >= SIZE) {
            return None;
        }
        Some((p[0] + SIZE * (p[1] + SIZE * p[2])) as usize)
    }

    pub fn get(&self, p: [i32; 3]) -> u8 {
        Self::index(p).map_or(0, |i| self.blocks[i])
    }

    pub fn set(&mut self, p: [i32; 3], block: u8) {
        if let Some(i) = Self::index(p) {
            self.blocks[i] = block;
        }
    }

    // สร้างพื้นจากฟังก์ชันความสูง (เสียบ noise ตรงนี้ได้)
    pub fn generate(height: impl Fn(i32, i32) -> i32) -> Self {
        let mut chunk = Self {
            blocks: [0; (SIZE * SIZE * SIZE) as usize],
        };
        for x in 0..SIZE {
            for z in 0..SIZE {
                for y in 0..height(x, z).clamp(0, SIZE) {
                    chunk.set([x, y, z], 1);
                }
            }
        }
        chunk
    }
}
