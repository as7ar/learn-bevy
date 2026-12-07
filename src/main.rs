use std::ops::Mul;
use bevy::DefaultPlugins;
use bevy::prelude::{App, ButtonInput, Commands, Component, Entity, KeyCode, Query, Res, Startup, Time, Transform, Update, Vec3, With};

#[derive(Component)]
pub struct Player;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, player_movement)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Player,
        Transform::from_xyz(0_f32, 0_f32, 0_f32)
    ));
}

fn player_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<(Entity, &mut Transform), With<Player>>,
    time: Res<Time>
) {
    for (entity, mut transform) in &mut query {
        let mut direction = Vec3::ZERO;

        if keyboard.pressed(KeyCode::ArrowUp) {
            direction.y += 1.0;
        }
        if keyboard.pressed(KeyCode::ArrowDown) {
            direction.y -= 1.0;
        }
        if keyboard.pressed(KeyCode::ArrowLeft) {
            direction.x -= 1.0;
        }
        if keyboard.pressed(KeyCode::ArrowRight) {
            direction.x += 1.0;
        }

        if direction != Vec3::ZERO {
            transform.translation += direction.normalize()
                * if keyboard.pressed(KeyCode::ShiftLeft) { 400.0 } else { 200.0 }
                * time.delta_secs();
        }

        if keyboard.just_pressed(KeyCode::KeyQ) {
            transform.rotate_z(90_f32.to_radians())
        }

        if keyboard.just_pressed(KeyCode::KeyR) {
            transform.scale = Vec3::ONE;
        }
        if keyboard.just_pressed(KeyCode::KeyE) {
            transform.scale *= 2.0;
        }
        if keyboard.just_pressed(KeyCode::Space) {
            transform.translation = Vec3::ZERO;
        }

        println!("{}'s on {}", entity, transform.translation)
    }
}
