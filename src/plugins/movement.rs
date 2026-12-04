use bevy::prelude::*;

const TURN_SPEED: f32 = 12.0;
const JUMP_VELOCITY: f32 = 7.0;
const GRAVITY: f32 = 20.0;
const GROUND_Y: f32 = 0.5; // ครึ่งความสูงของลูกบาศก์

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
    mut velocity_y: Local<f32>,
) {
    let (mut transform, player) = player.into_inner();
    let dt = time.delta_secs();

    // ทิศของกล้อง แบนลงบนพื้น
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

    // เดิน
    transform.translation += direction * player.speed * dt;

    // หันหน้าตามทิศที่เดิน
    if direction != Vec3::ZERO {
        let wanted = Transform::default().looking_to(direction, Vec3::Y).rotation;
        let t = 1.0 - (-TURN_SPEED * dt).exp();
        transform.rotation = transform.rotation.slerp(wanted, t);
    }

    // กระโดดได้เฉพาะตอนอยู่บนพื้น
    let grounded = transform.translation.y <= GROUND_Y;
    if grounded && keys.just_pressed(KeyCode::Space) {
        *velocity_y = JUMP_VELOCITY;
    }

    // แรงโน้มถ่วง
    *velocity_y -= GRAVITY * dt;
    transform.translation.y += *velocity_y * dt;

    // ถึงพื้นแล้วหยุด
    if transform.translation.y <= GROUND_Y {
        transform.translation.y = GROUND_Y;
        *velocity_y = 0.0;
    }
}
