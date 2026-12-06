use bevy::DefaultPlugins;
use bevy::prelude::{App, Commands, Component, Entity, IntoScheduleConfigs, Query, Startup, Update, With, Without};

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Health {
    pub value: i32
}

#[derive(Component)]
pub struct Dead;

fn main() {
    let mut app = App::new();

    app
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (damage_player, print_health).chain())
    ;

    app.run();
}

fn setup(mut commands: Commands) {
    commands.spawn((Player, Health { value: 100 }));
}

fn damage_player(
    mut commands: Commands,
    mut query: Query<(Entity, &mut Health), (With<Player>, Without<Dead>)>
) {
    for (entity, mut health) in &mut query {
        health.value = (health.value - 20).max(0);

        if health.value <= 0  {
            commands.entity(entity).insert(Dead);
        }
    }
}

fn print_health(
    query: Query<&Health, (With<Player>, Without<Dead>)>
) {
    for health in &query {
        println!("{}", health.value);
    }
}
