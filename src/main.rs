mod plugins;

use bevy::prelude::*;
use plugins::camera::{ThirdPersonCameraPlugin, ThirdPersonCameraTarget};
use plugins::movement::{MovementPlugin, Player};
use plugins::toon::ToonMaterial;

fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut toon: ResMut<Assets<ToonMaterial>>,
) {
    // กล้อง
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-3.0, 3.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // แสง
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(4.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // พื้น
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(10.0, 10.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.3, 0.5, 0.3))),
    ));

    // ผู้เล่น
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(toon.add(ToonMaterial {
            color: LinearRgba::rgb(1.0, 0.5, 0.7),
        })),
        Transform::from_xyz(0.0, 0.5, 0.0),
        ThirdPersonCameraTarget,
        Player { speed: 5.0 },
        children![(
            Mesh3d(meshes.add(Cuboid::new(0.2, 0.2, 0.2))),
            MeshMaterial3d(materials.add(Color::srgb(1.0, 0.3, 0.5))),
            Transform::from_xyz(0.0, 0.0, -0.55), // -Z คือด้านหน้า
        )],
    ));
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MaterialPlugin::<ToonMaterial>::default()) 
        .add_plugins(ThirdPersonCameraPlugin)
        .add_plugins(MovementPlugin)
        .add_systems(Startup, setup_world)
        .run();
}
