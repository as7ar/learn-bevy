use bevy::DefaultPlugins;
use bevy::input::ButtonInput;
use bevy::prelude::{App, IntoScheduleConfigs, KeyCode, Message, MessageReader, MessageWriter, Res, ResMut, Resource, Update};

#[derive(Resource)]
pub struct GameScore {
    value: i32
}

#[derive(Message)]
pub struct MonsterKilled {
    score: i32
}

fn main() {
    let mut app = App::new();

    app
        .add_plugins(DefaultPlugins)
        .add_message::<MonsterKilled>()
        .insert_resource(GameScore { value: 0 })
        .add_systems(Update, (kill_monster, (read_score, print_score).chain()));

    app.run();
}

fn kill_monster(keyboard: Res<ButtonInput<KeyCode>>, mut writer: MessageWriter<MonsterKilled>) {
    if keyboard.just_pressed(KeyCode::Space) {
        writer.write(MonsterKilled { score: 100 });
    }
}

fn read_score(mut score: ResMut<GameScore>, mut reader: MessageReader<MonsterKilled>) {
    for message in reader.read() {
        score.value += message.score;
    }
}

fn print_score(score: Res<GameScore>) {
    println!("score: {}", score.value)
}
