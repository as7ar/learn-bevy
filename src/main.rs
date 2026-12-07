use bevy::DefaultPlugins;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseMotion, MouseWheel};
use bevy::prelude::{App, ButtonInput, Camera, Component, CursorEntered, CursorLeft, CursorMoved, Entity, Gamepad, GlobalTransform, KeyCode, MessageReader, MouseButton, OrthographicProjection, Query, Res, Single, Transform, Update, Vec2, Window, With};

fn main() {
    let mut app = App::new();

    app
        .add_plugins(DefaultPlugins)
        .add_systems(Update, (
            keyboard_input,
            mouse_input,
            cursor_moved,
            cursor_window,
            mouse_wheel,
            mouse_motion
        ));

    app.run();
}

// Keyboard

fn keyboard_input(keyboard: Res<ButtonInput<KeyCode>>) {
    let mut direction = Vec2::ZERO;

    if keyboard.pressed(KeyCode::KeyW) {
        direction.y += 1.0;
    }

    if keyboard.pressed(KeyCode::KeyS) {
        direction.y -= 1.0;
    }

    if keyboard.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }

    if keyboard.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }

    if direction != Vec2::ZERO {
        direction = direction.normalize();
    }

    println!("{direction:?}");
}

// Mouse

fn mouse_input(
    mouse: Res<ButtonInput<MouseButton>>,
) {
    if mouse.just_pressed(MouseButton::Left) {
        println!("Left Click");
    }

    if mouse.pressed(MouseButton::Right) {
        println!("Right Hold");
    }

    if mouse.just_released(MouseButton::Middle) {
        println!("Middle Released");
    }
}

fn cursor_moved(
    mut messages: MessageReader<CursorMoved>,
) {
    for event in messages.read() {
        println!("Position: {:?}", event.position);
    }
}

fn cursor_window(
    mut entered: MessageReader<CursorEntered>,
    mut left: MessageReader<CursorLeft>,
) {
    for _ in entered.read() {
        println!("Cursor Entered");
    }

    for _ in left.read() {
        println!("Cursor Left");
    }
}

fn mouse_wheel(
    mut messages: MessageReader<MouseWheel>,
) {
    for event in messages.read() {
        println!("Scroll: {}", event.y);
    }
}

fn mouse_motion(
    mut messages: MessageReader<MouseMotion>,
) {
    for event in messages.read() {
        println!("Delta: {:?}", event.delta);
    }
}

// Gamepad

/*fn gamepad_input(
    gamepads: Query<Entity, With<Gamepad>>,
) {
    for gamepad in &gamepads {
        println!("Connected: {:?}", gamepad);
    }
}*/

// Accumulated
fn accumulated_mouse_motion(
    motion: Res<AccumulatedMouseMotion>,
) {
    println!("{:?}", motion.delta);
}
fn accumulated_mouse_scroll(
    scroll: Res<AccumulatedMouseScroll>,
) {
    println!("{:?}", scroll.delta);
}


fn cursor_world_position(
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
) {
    let (camera, camera_transform) = *camera;

    let Some(cursor_position) = window.cursor_position() else {
        return;
    };

    let Ok(world_position) = camera.viewport_to_world_2d(
        camera_transform,
        cursor_position,
    ) else {
        return;
    };

    println!("World Position: {world_position:?}");
}

#[derive(Component)]
struct Selectable;

fn select_object(
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
    objects: Query<(Entity, &Transform), With<Selectable>>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    let (camera, camera_transform) = *camera;

    let Some(cursor_position) = window.cursor_position() else {
        return;
    };

    let Ok(world_position) = camera.viewport_to_world_2d(
        camera_transform,
        cursor_position,
    ) else {
        return;
    };

    for (entity, transform) in &objects {
        let distance = transform.translation.truncate().distance(world_position);

        if distance < 30.0 {
            println!("Selected: {entity:?}");
        }
    }
}