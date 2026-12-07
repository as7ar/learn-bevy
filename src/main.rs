use bevy::DefaultPlugins;
use bevy::prelude::{App, ButtonInput, Camera2d, Color, Commands, Component, IntoScheduleConfigs, KeyCode, Query, Res, Sprite, Startup, Time, Timer, TimerMode, Transform, Update, Vec2, With, Without};

#[derive(Component)]
pub struct Player;

#[derive(Component)]
struct Velocity {
    value: Vec2,
}

#[derive(Component)]
struct KnockbackTimer {
    timer: Timer,
}

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct Collider {
    size: Vec2,
}

#[derive(Component)]
pub struct CollisionState {
    is_colliding: bool,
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
        .add_systems(
            Update,
            (
                player_movement,
                collision_check,
                apply_velocity,
                update_knockback,
            ).chain()
        );

    app.run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands.spawn((
        Player,
        Collider {
            size: Vec2::new(80.0, 80.0),
        },
        CollisionState {
            is_colliding: false,
        },
        Velocity {
            value: Vec2::ZERO,
        },
        KnockbackTimer {
            timer: Timer::from_seconds(0.2, TimerMode::Once),
        },
        Sprite::from_color(
            Color::srgb(0.0, 0.0, 1.0),
            Vec2::new(80.0, 80.0),
        ),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    commands.spawn((
        Enemy,
        Collider {
            size: Vec2::new(60.0, 60.0),
        },
        Sprite::from_color(
            Color::srgb(1.0, 0.0, 0.0),
            Vec2::new(60.0, 60.0),
        ),
        Transform::from_xyz(200.0, 100.0, 0.0),
    ));

    commands.spawn((
        Enemy,
        Collider {
            size: Vec2::new(60.0, 60.0),
        },
        Sprite::from_color(
            Color::srgb(1.0, 0.0, 0.0),
            Vec2::new(60.0, 60.0),
        ),
        Transform::from_xyz(-200.0, -100.0, 0.0),
    ));
}

fn player_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut players: Query<
        (&mut Transform, &Velocity),
        (With<Player>, Without<Enemy>),
    >,
    time: Res<Time>,
) {
    for (mut transform, velocity) in &mut players {
        if velocity.value != Vec2::ZERO {
            continue;
        }

        let mut direction = Vec2::ZERO;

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

        if direction == Vec2::ZERO {
            continue;
        }

        let movement =
            direction.normalize() * 200.0 * time.delta_secs();

        transform.translation.x += movement.x;
        transform.translation.y += movement.y;
    }
}

fn collision_check(
    mut players: Query<
        (
            &Transform,
            &Collider,
            &mut CollisionState,
            &mut Velocity,
            &mut KnockbackTimer,
        ),
        (With<Player>, Without<Enemy>),
    >,
    enemies: Query<
        (&Transform, &Collider),
        (With<Enemy>, Without<Player>),
    >,
) {
    for (
        player_transform,
        player_collider,
        mut state,
        mut velocity,
        mut knockback_timer,
    ) in &mut players {
        let mut collided_enemy_position = None;

        for (enemy_transform, enemy_collider) in &enemies {
            if check_collision(
                player_transform,
                player_collider.size,
                enemy_transform,
                enemy_collider.size,
            ) {
                collided_enemy_position =
                    Some(enemy_transform.translation.truncate());
                break;
            }
        }

        let currently_colliding = collided_enemy_position.is_some();

        if !state.is_colliding && currently_colliding {
            println!("Collision Started!");

            let enemy_position = collided_enemy_position.unwrap();
            let player_position =
                player_transform.translation.truncate();

            let mut direction = (player_position - enemy_position).normalize_or_zero();

            if direction == Vec2::ZERO {
                direction = Vec2::X;
            }

            velocity.value = direction * 250.0;
            knockback_timer.timer.reset();
        }

        if state.is_colliding && !currently_colliding {
            println!("Collision Ended!");
        }

        state.is_colliding = currently_colliding;
    }
}

fn apply_velocity(
    mut players: Query<
        (&mut Transform, &Velocity),
        (With<Player>, Without<Enemy>),
    >,
    time: Res<Time>,
) {
    for (mut transform, velocity) in &mut players {
        transform.translation += velocity.value.extend(0.0) * time.delta_secs();
    }
}

fn update_knockback(
    mut players: Query<
        (&mut Velocity, &mut KnockbackTimer),
        With<Player>,
    >,
    time: Res<Time>,
) {
    for (mut velocity, mut knockback_timer) in &mut players {
        if velocity.value == Vec2::ZERO {
            continue;
        }

        knockback_timer.timer.tick(time.delta());

        if knockback_timer.timer.is_finished() {
            velocity.value = Vec2::ZERO;
            println!("Knockback Ended!");
        }
    }
}
