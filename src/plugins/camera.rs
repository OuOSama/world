use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::picking::mesh_picking::ray_cast::{MeshRayCast, MeshRayCastSettings, RayCastVisibility};
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use bevy::window::{CursorGrabMode, CursorOptions};

const SENSITIVITY: f32 = 0.005;
const DEFAULT_DISTANCE: f32 = 7.0;
const MIN_DISTANCE: f32 = 3.0;
const MAX_DISTANCE: f32 = 12.0;
const ZOOM_STEP: f32 = 0.5;
const WALL_MARGIN: f32 = 0.3;
const ZOOM_IN_SPEED: f32 = 15.0;
const ZOOM_OUT_SPEED: f32 = 6.0;
const OFFSET_X: f32 = 0.0; // บวก = กล้องเยื้องขวา, ลบ = เยื้องซ้าย
const OFFSET_Y: f32 = 0.0   ; // ความสูงจุดโฟกัสเหนือกลางตัว

#[derive(Component)]
pub struct ThirdPersonCameraTarget;

pub struct ThirdPersonCameraPlugin;

impl Plugin for ThirdPersonCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, toggle_cursor)
            .add_systems(PostUpdate, orbit_camera.before(TransformSystems::Propagate));
    }
}

struct CameraState {
    wanted: f32,
    current: f32,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            wanted: DEFAULT_DISTANCE,
            current: DEFAULT_DISTANCE,
        }
    }
}

fn toggle_cursor(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut cursor: Single<&mut CursorOptions>,
) {
    if buttons.just_pressed(MouseButton::Left) {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }

    if keys.just_pressed(KeyCode::Escape) {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    }
}

fn orbit_camera(
    time: Res<Time>,
    cursor: Single<&CursorOptions>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mut ray_cast: MeshRayCast,
    mut state: Local<CameraState>,
    target: Single<(Entity, &Transform), With<ThirdPersonCameraTarget>>,
    mut camera: Single<&mut Transform, (With<Camera3d>, Without<ThirdPersonCameraTarget>)>,
) {
    let (target_entity, target_transform) = *target;
    let (mut yaw, mut pitch, _) = camera.rotation.to_euler(EulerRot::YXZ);

    if cursor.grab_mode != CursorGrabMode::None {
        yaw -= motion.delta.x * SENSITIVITY;
        pitch -= motion.delta.y * SENSITIVITY;
        state.wanted -= scroll.delta.y.clamp(-1.0, 1.0) * ZOOM_STEP;
        state.wanted = state.wanted.clamp(MIN_DISTANCE, MAX_DISTANCE);
    }

    // ให้เงยได้ด้วย กล้องจะชนพื้นแล้วซูมเข้าเอง
    pitch = pitch.clamp(-1.4, 0.6);
    camera.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);

    // จุดที่กล้องมอง อยู่เหนือกลางตัวเล็กน้อย
    let right = camera.right();
    let back = camera.back();
    let focus = target_transform.translation + Vec3::Y * OFFSET_Y + right * OFFSET_X;

    // ยิง ray ถอยหลังจากตัวละคร โดยไม่นับตัวเอง
    let filter = |entity: Entity| entity != target_entity;
    let settings = MeshRayCastSettings::default()
        .with_filter(&filter)
        .with_visibility(RayCastVisibility::Visible);

    let allowed = ray_cast
        .cast_ray(Ray3d::new(focus, back), &settings)
        .first()
        .map(|(_, hit)| (hit.distance - WALL_MARGIN).max(0.2))
        .unwrap_or(state.wanted)
        .min(state.wanted);

    let speed = if allowed < state.current {
        ZOOM_IN_SPEED
    } else {
        ZOOM_OUT_SPEED
    };

    let t = 1.0 - (-speed * time.delta_secs()).exp();
    state.current = state.current.lerp(allowed, t);

    camera.translation = focus + back * state.current;
}
