use bevy::prelude::*;

use super::{ORIGIN, SIZE, VoxelWorld};
use crate::plugins::movement::Player;

const HALF: Vec3 = Vec3::new(0.45, 0.5, 0.45);
const GRAVITY: f32 = 20.0;
const JUMP_VELOCITY: f32 = 7.0;

#[derive(Component)]
pub struct Body {
    prev: Vec3,
    fall_speed: f32,
    grounded: bool,
}

fn solid(world: &VoxelWorld, block: IVec3) -> bool {
    let coord = block.div_euclid(IVec3::splat(SIZE));
    let local = block.rem_euclid(IVec3::splat(SIZE)).to_array();
    world.chunks.get(&coord).is_some_and(|(c, _)| c.get(local) != 0)
}

fn blocked(world: &VoxelWorld, pos: Vec3) -> bool {
    let min = (pos - HALF - ORIGIN).floor().as_ivec3();
    let max = (pos + HALF - ORIGIN - Vec3::splat(0.001)).floor().as_ivec3();
    (min.x..=max.x).any(|x| {
        (min.y..=max.y).any(|y| (min.z..=max.z).any(|z| solid(world, IVec3::new(x, y, z))))
    })
}

pub fn add_body(
    mut commands: Commands,
    players: Query<(Entity, &Transform), (With<Player>, Without<Body>)>,
) {
    for (entity, transform) in &players {
        commands.entity(entity).insert(Body {
            prev: transform.translation,
            fall_speed: 0.0,
            grounded: false,
        });
    }
}

pub fn collide(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    world: Res<VoxelWorld>,
    mut players: Query<(&mut Transform, &mut Body)>,
) {
    let dt = time.delta_secs().min(0.05);

    for (mut transform, mut body) in &mut players {
        let target = transform.translation;
        let mut pos = body.prev;

        // เดินชนกำแพง เช็กทีละแกน
        for delta in [Vec3::X * (target.x - pos.x), Vec3::Z * (target.z - pos.z)] {
            if !blocked(&world, pos + delta) {
                pos += delta;
            }
        }

        // กระโดด
        if body.grounded && keys.just_pressed(KeyCode::Space) {
            body.fall_speed = -JUMP_VELOCITY; // ติดลบ = พุ่งขึ้น
        }

        // แรงโน้มถ่วง
        body.fall_speed += GRAVITY * dt;
        let next = pos - Vec3::Y * body.fall_speed * dt;
        body.grounded = false;

        if !blocked(&world, next) {
            pos = next;
        } else {
            if body.fall_speed > 0.0 {
                // ลงถึงพื้น
                pos.y = (next.y - HALF.y).floor() + 1.0 + HALF.y;
                body.grounded = true;
            }
            body.fall_speed = 0.0; // รวมกรณีหัวชนเพดาน
        }

        transform.translation = pos;
        body.prev = pos;
    }
}