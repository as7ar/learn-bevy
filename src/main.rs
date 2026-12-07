use bevy::DefaultPlugins;
use bevy::prelude::{App, ButtonInput, Camera2d, Color, Commands, Component, KeyCode, Query, Res, Sprite, Startup, Time, Transform, Update, Vec2, Vec3, With};

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Enemy;

fn main() {
    let mut app = App::new();

    app
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, player_movement);

    app.run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands.spawn((
        Player,
        Sprite::from_color(
            Color::srgb(0., 0., 10.),
            Vec2::new(80., 80.)
        ),
        Transform::from_xyz(0., 0., 0.)
    ));

    commands.spawn((
        Enemy,
        Sprite::from_color(
            Color::srgb(10., 0., 0.),
            Vec2::new(60., 60.)
        ),
        Transform::from_xyz(200., 100., 0.)
    ));
}

fn player_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    query: Query<&mut Transform, With<Player>>,
    time: Res<Time>
) {
    for mut transform in query {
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
            transform.translation += direction.normalize() * 200. * time.delta_secs();
        }
    }
}
