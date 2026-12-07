use bevy::DefaultPlugins;
use bevy::prelude::{App, ButtonInput, Commands, Component, Entity, IntoScheduleConfigs, KeyCode, Query, Res, Startup, Update, With, Without};

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Weapon;

#[derive(Component)]
pub struct Dead;

fn main() {
    let mut app = App::new();

    app
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (player_dead, player_despawn).chain());

    app.run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Player).with_child(Weapon);
}

fn player_dead(keyboard: Res<ButtonInput<KeyCode>>, mut commands: Commands, query: Query<Entity, (With<Player>, Without<Dead>)>) {
    if keyboard.just_pressed(KeyCode::Space) {
        for entity in &query {
            commands.entity(entity).insert(Dead);
        }
    }
}

fn player_despawn(mut commands: Commands, query: Query<Entity, (With<Player>, With<Dead>)>) {
    for entity in &query {
        commands.entity(entity).despawn()
    }
}
