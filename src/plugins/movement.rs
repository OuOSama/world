use bevy::prelude::*;

const TURN_SPEED: f32 = 12.0;

#[derive(Component)]
pub struct Player {
    pub speed: f32,
}

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, move_player);
    }
}

fn move_player(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    camera: Single<&Transform, (With<Camera3d>, Without<Player>)>,
    player: Single<(&mut Transform, &Player)>,
) {
    let (mut transform, player) = player.into_inner();
    let dt = time.delta_secs();

    let forward = camera.forward();
    let forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
    let right = camera.right();
    let right = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();

    let mut direction = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        direction += forward;
    }
    if keys.pressed(KeyCode::KeyS) {
        direction -= forward;
    }
    if keys.pressed(KeyCode::KeyD) {
        direction += right;
    }
    if keys.pressed(KeyCode::KeyA) {
        direction -= right;
    }
    let direction = direction.normalize_or_zero();

    transform.translation += direction * player.speed * dt;

    if direction != Vec3::ZERO {
        let wanted = Transform::default().looking_to(direction, Vec3::Y).rotation;
        let t = 1.0 - (-TURN_SPEED * dt).exp();
        transform.rotation = transform.rotation.slerp(wanted, t);
    }
}
