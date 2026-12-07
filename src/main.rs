use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
enum GameState {
    #[default]
    MainMenu,
    Playing,
    Paused,
    GameOver,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_state::<GameState>()
        .add_systems(Update, start_game)
        .add_systems(
            Update,
            player_movement.run_if(in_state(GameState::Playing))
        )
        .add_systems(
            OnEnter(GameState::Playing),
            game_started
        )
        .add_systems(
            OnEnter(GameState::Paused),
            game_paused
        )
        .add_systems(OnEnter(GameState::GameOver), game_over)
        .run();
}

fn start_game(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
    state: Res<State<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Enter)
        && *state.get() == GameState::MainMenu
    {
        next_state.set(GameState::Playing);
    }

    if keyboard.just_pressed(KeyCode::Enter)
        && *state.get() == GameState::Playing
    {
        next_state.set(GameState::GameOver);
    }

    if keyboard.just_pressed(KeyCode::Escape)
        && *state.get() == GameState::Playing
    {
        next_state.set(GameState::Paused);
    }
}

fn player_movement() {
    println!("Player moving...");
}

fn game_started() {
    println!("Game Started!");
}

fn game_paused() {
    println!("Game Paused!");
}

fn game_over() {
    println!("Game Over!")
}
