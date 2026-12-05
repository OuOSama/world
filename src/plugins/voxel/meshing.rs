use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::chunk::{Chunk, SIZE};

// (ทิศของหน้า, มุมทั้ง 4 เรียงทวนเข็ม)
const FACES: [([i32; 3], [[i32; 3]; 4]); 6] = [
    ([1, 0, 0], [[1, 0, 0], [1, 1, 0], [1, 1, 1], [1, 0, 1]]),
    ([-1, 0, 0], [[0, 0, 1], [0, 1, 1], [0, 1, 0], [0, 0, 0]]),
    ([0, 1, 0], [[0, 1, 0], [0, 1, 1], [1, 1, 1], [1, 1, 0]]),
    ([0, -1, 0], [[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]]),
    ([0, 0, 1], [[0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]]),
    ([0, 0, -1], [[0, 1, 0], [1, 1, 0], [1, 0, 0], [0, 0, 0]]),
];

pub fn build_mesh(chunk: &Chunk) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for x in 0..SIZE {
        for y in 0..SIZE {
            for z in 0..SIZE {
                if chunk.get([x, y, z]) == 0 {
                    continue;
                }
                for (dir, corners) in FACES {
                    // มีบล็อกบังอยู่ ไม่ต้องสร้างหน้านี้
                    if chunk.get([x + dir[0], y + dir[1], z + dir[2]]) != 0 {
                        continue;
                    }
                    let start = positions.len() as u32;
                    for c in corners {
                        positions.push([(x + c[0]) as f32, (y + c[1]) as f32, (z + c[2]) as f32]);
                        normals.push(dir.map(|v| v as f32));
                    }
                    indices.extend([0, 1, 2, 0, 2, 3].map(|i| start + i));
                }
            }
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(Indices::U32(indices))
}
