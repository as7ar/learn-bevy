use bevy::prelude::{App, IntoScheduleConfigs, Res, ResMut, Resource, Update};

#[derive(Resource)]
struct GameScore {
    value: u32,
}

#[derive(Resource)]
struct GameLevel {
    value: u32,
}

fn main() {
    let mut app = App::new();

    app
        .insert_resource(GameScore { value: 0 })
        .insert_resource(GameLevel { value: 1 })
        .add_systems(
            Update,
            (add_score, print_game_status, level_up).chain()
        );

    app.run();
}

fn add_score(mut score: ResMut<GameScore>, mut level: ResMut<GameLevel>) {
    score.value += 100;
}

fn level_up(
    score: Res<GameScore>,
    mut level: ResMut<GameLevel>,
) {
    if score.value >= level.value * 100 {
        level.value += 1;
    }
}

fn print_game_status(score: Res<GameScore>, level: Res<GameLevel>) {
    println!("Score: {} | Level: {}", score.value, level.value);
}
