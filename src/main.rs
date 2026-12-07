use bevy::DefaultPlugins;
use bevy::prelude::{App, ButtonInput, Camera2d, Color, Commands, Component, KeyCode, Query, Res, Sprite, Startup, Time, Transform, Update, Vec2, Vec3, With};

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct Collider {
    size: Vec2,
}

fn check_collision(
    a: &Transform,
    a_size: Vec2,
    b: &Transform,
    b_size: Vec2,
) -> bool {
    let a_min = a.translation.truncate() - a_size / 2.0;
    let a_max = a.translation.truncate() + a_size / 2.0;

    let b_min = b.translation.truncate() - b_size / 2.0;
    let b_max = b.translation.truncate() + b_size / 2.0;

    a_min.x < b_max.x
        && a_max.x > b_min.x
        && a_min.y < b_max.y
        && a_max.y > b_min.y
}

fn main() {
    let mut app = App::new();

    app
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (player_movement, collision_check));

    app.run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands.spawn((
        Player,
        Collider { size: Vec2::new(80., 80.) },
        Sprite::from_color(
            Color::srgb(0., 0., 10.),
            Vec2::new(80., 80.)
        ),
        Transform::from_xyz(0., 0., 0.)
    ));

    commands.spawn((
        Enemy,
        Collider { size: Vec2::new(60., 60.) },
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

fn collision_check(
    players: Query<(&Transform, &Collider), With<Player>>,
    enemies: Query<(&Transform, &Collider), With<Enemy>>,
) {
    for (player_transform, player_collider) in &players {
        for (enemy_transform, enemy_collider) in &enemies {
            if check_collision(
                player_transform,
                player_collider.size,
                enemy_transform,
                enemy_collider.size,
            ) {
                println!("Collision detected!");
            }
        }
    }
}
