use raylib::consts::{GamepadButton, KeyboardKey};
use raylib::prelude::*;

enum GameInput {
    Key(KeyboardKey),
    Button(GamepadButton),
}

#[derive(Debug, Hash)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Accept,
    Cancel,
    Start,
    Select,
}

fn keybinds_for(action: Action) -> Vec<GameInput> {
    use Action::*;
    use GameInput::*;
    match action {
        Up => vec![
            Key(KeyboardKey::KEY_W),
            Key(KeyboardKey::KEY_UP),
            Button(GamepadButton::GAMEPAD_BUTTON_LEFT_FACE_UP),
        ],
        Down => vec![
            Key(KeyboardKey::KEY_S),
            Key(KeyboardKey::KEY_DOWN),
            Button(GamepadButton::GAMEPAD_BUTTON_LEFT_FACE_DOWN),
        ],
        Left => vec![
            Key(KeyboardKey::KEY_A),
            Key(KeyboardKey::KEY_LEFT),
            Button(GamepadButton::GAMEPAD_BUTTON_LEFT_FACE_LEFT),
        ],
        Right => vec![
            Key(KeyboardKey::KEY_D),
            Key(KeyboardKey::KEY_RIGHT),
            Button(GamepadButton::GAMEPAD_BUTTON_LEFT_FACE_RIGHT),
        ],
        Accept => vec![
            Key(KeyboardKey::KEY_SPACE),
            Button(GamepadButton::GAMEPAD_BUTTON_RIGHT_FACE_DOWN),
        ],
        Cancel => vec![
            Key(KeyboardKey::KEY_LEFT_SHIFT),
            Key(KeyboardKey::KEY_RIGHT_SHIFT),
            Button(GamepadButton::GAMEPAD_BUTTON_RIGHT_FACE_RIGHT),
        ],
        Start => vec![
            Key(KeyboardKey::KEY_ENTER),
            Button(GamepadButton::GAMEPAD_BUTTON_MIDDLE_RIGHT),
        ],
        Select => vec![
            Key(KeyboardKey::KEY_BACKSPACE),
            Button(GamepadButton::GAMEPAD_BUTTON_MIDDLE_LEFT),
        ],
    }
}

pub fn is_action_pressed(rl: &RaylibHandle, action: Action) -> bool {
    use GameInput::*;
    for input in keybinds_for(action) {
        if match input {
            Key(key) => rl.is_key_pressed(key),
            Button(button) => rl.is_gamepad_button_pressed(0, button),
        } {
            return true;
        }
    }
    return false;
}

pub fn is_action_down(rl: &RaylibHandle, action: Action) -> bool {
    use GameInput::*;
    for input in keybinds_for(action) {
        if match input {
            Key(key) => rl.is_key_down(key),
            Button(button) => rl.is_gamepad_button_down(0, button),
        } {
            return true;
        }
    }
    return false;
}
