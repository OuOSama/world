mod chunk;
mod collision;
mod meshing;

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use chunk::{Chunk, SIZE};
use noise::{NoiseFn, Perlin};

const RADIUS: i32 = 16; // 16 = 32x32 chunk = 512x512 บล็อก
const ORIGIN: Vec3 = Vec3::new(0.0, -8.0, 0.0);
const REACH: f32 = 50.0; // ระยะขุดวัดจากกล้อง

pub struct VoxelPlugin;

impl Plugin for VoxelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, generate_world)
            .add_systems(Update, (dig, collision::add_body))
            .add_systems(
                PostUpdate,
                collision::collide.before(TransformSystems::Propagate),
            );
    }
}

#[derive(Resource)]
struct VoxelWorld {
    chunks: HashMap<IVec3, (Chunk, Entity)>,
}

fn generate_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let noise = Perlin::new(42);
    let material = materials.add(Color::srgb(0.6, 0.4, 0.25));
    let mut chunks = HashMap::new();

    for cx in -RADIUS..RADIUS {
        for cz in -RADIUS..RADIUS {
            let chunk = Chunk::generate(|x, z| {
                let wx = (cx * SIZE + x) as f64;
                let wz = (cz * SIZE + z) as f64;
                let n = noise.get([wx * 0.03, wz * 0.03]);
                (SIZE / 2 + (n * 6.0).round() as i32).clamp(1, SIZE)
            });
            let coord = IVec3::new(cx, 0, cz);

            let entity = commands
                .spawn((
                    Mesh3d(meshes.add(meshing::build_mesh(&chunk))),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(ORIGIN + (coord * SIZE).as_vec3()),
                ))
                .id();

            chunks.insert(coord, (chunk, entity));
        }
    }

    commands.insert_resource(VoxelWorld { chunks });
}

fn dig(
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut world: ResMut<VoxelWorld>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    // ไม่มีตำแหน่งเมาส์ก็เล็งกลางจอ
    let cursor = window.cursor_position().unwrap_or(window.size() / 2.0);
    let (camera, camera_transform) = *camera;
    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor) else {
        return;
    };

    // เดินตาม ray ทีละนิดจนชนบล็อกทึบ
    let mut t = 0.0;
    while t < REACH {
        let block = (ray.origin + *ray.direction * t - ORIGIN)
            .floor()
            .as_ivec3();
        let coord = block.div_euclid(IVec3::splat(SIZE));
        let local = block.rem_euclid(IVec3::splat(SIZE)).to_array();

        if let Some((chunk, entity)) = world.chunks.get_mut(&coord) {
            if chunk.get(local) != 0 {
                chunk.set(local, 0);
                let mesh = meshes.add(meshing::build_mesh(chunk));
                commands.entity(*entity).insert(Mesh3d(mesh));
                return;
            }
        }
        t += 0.05;
    }
}
