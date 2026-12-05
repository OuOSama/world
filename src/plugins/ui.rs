use bevy::prelude::*;

use crate::plugins::movement::Player;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_hud)
            .add_systems(Update, update_position);
    }
}

#[derive(Component)]
struct PositionText;

fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(12.0),
            padding: UiRect::all(Val::Px(10.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        children![
            Text::new("WASD: move | Space: jump | LMB: dig"),
            (Text::new(""), PositionText),
        ],
    ));
}

fn update_position(
    player: Single<&Transform, With<Player>>,
    mut text: Single<&mut Text, With<PositionText>>,
) {
    let p = player.translation;
    text.0 = format!("X {:.1}  Y {:.1}  Z {:.1}", p.x, p.y, p.z);
}