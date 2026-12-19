
use raylib::prelude::*;
use raylib::consts::{KeyboardKey, GamepadButton};


enum GameInput {
    Key(KeyboardKey),
    Button(GamepadButton)
}

macro_rules! inputs_pressed {
    ($rl:expr, $( $input:expr ),+ $(,)? ) => {
        {
            let mut pressed = false;
            $(
                pressed |= match $input {
                    GameInput::Key(key) => $rl.is_key_pressed(key),
                    GameInput::Button(btn) => $rl.is_gamepad_button_pressed(0, btn)
                };
            )+
            pressed
        }
    };
}

macro_rules! inputs_down {
    ($rl:expr, $( $input:expr ),+ $(,)? ) => {
        {
            let mut pressed = false;
            $(
                pressed |= match $input {
                    GameInput::Key(key) => $rl.is_key_down(key),
                    GameInput::Button(btn) => $rl.is_gamepad_button_down(0, btn)
                };
            )+
            pressed
        }
    };
}

pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Accept,
    Cancel,
    Start,
    Back
}

pub fn is_action_pressed(rl: &RaylibHandle, action: Action) -> bool {
    use Action;
    use GameInput::*;
    match action {
        Action::Up => inputs_pressed!(
            &rl, 
            Key(KeyboardKey::KEY_W), 
            Key(KeyboardKey::KEY_UP),
            Button(GamepadButton::GAMEPAD_BUTTON_LEFT_FACE_UP),
        ),
        Action::Down => inputs_pressed!(
            &rl, 
            Key(KeyboardKey::KEY_S), 
            Key(KeyboardKey::KEY_DOWN),
            Button(GamepadButton::GAMEPAD_BUTTON_LEFT_FACE_DOWN),
        ),
        Action::Left => inputs_pressed!(
            &rl, 
            Key(KeyboardKey::KEY_A), 
            Key(KeyboardKey::KEY_LEFT),
            Button(GamepadButton::GAMEPAD_BUTTON_LEFT_FACE_LEFT),
        ),
        Action::Right => inputs_pressed!(
            &rl, 
            Key(KeyboardKey::KEY_D), 
            Key(KeyboardKey::KEY_RIGHT),
            Button(GamepadButton::GAMEPAD_BUTTON_LEFT_FACE_RIGHT),
        ),
        Action::Accept => inputs_pressed!(
            &rl, 
            Key(KeyboardKey::KEY_SPACE), 
            Button(GamepadButton::GAMEPAD_BUTTON_RIGHT_FACE_DOWN),
        ),
        Action::Cancel => inputs_pressed!(
            &rl, 
            Key(KeyboardKey::KEY_LEFT_SHIFT), 
            Key(KeyboardKey::KEY_RIGHT_SHIFT), 
            Button(GamepadButton::GAMEPAD_BUTTON_RIGHT_FACE_RIGHT),
        ),
        Action::Start => inputs_pressed!(
            &rl, 
            Key(KeyboardKey::KEY_ENTER), 
            Button(GamepadButton::GAMEPAD_BUTTON_MIDDLE_RIGHT),
        ),
        Action::Back => inputs_pressed!(
            &rl, 
            Key(KeyboardKey::KEY_BACKSPACE),
            Button(GamepadButton::GAMEPAD_BUTTON_MIDDLE_LEFT),
        ),
        _ => false
    }
}

pub fn is_action_down(rl: &RaylibHandle, action: Action) -> bool {
    use Action;
    use GameInput::*;
    match action {
        Action::Up => inputs_down!(
            &rl, 
            Key(KeyboardKey::KEY_W), 
            Key(KeyboardKey::KEY_UP),
            Button(GamepadButton::GAMEPAD_BUTTON_LEFT_FACE_UP),
        ),
        Action::Down => inputs_down!(
            &rl, 
            Key(KeyboardKey::KEY_S), 
            Key(KeyboardKey::KEY_DOWN),
            Button(GamepadButton::GAMEPAD_BUTTON_LEFT_FACE_DOWN),
        ),
        Action::Left => inputs_down!(
            &rl, 
            Key(KeyboardKey::KEY_A), 
            Key(KeyboardKey::KEY_LEFT),
            Button(GamepadButton::GAMEPAD_BUTTON_LEFT_FACE_LEFT),
        ),
        Action::Right => inputs_down!(
            &rl, 
            Key(KeyboardKey::KEY_D), 
            Key(KeyboardKey::KEY_RIGHT),
            Button(GamepadButton::GAMEPAD_BUTTON_LEFT_FACE_RIGHT),
        ),
        Action::Accept => inputs_down!(
            &rl, 
            Key(KeyboardKey::KEY_SPACE), 
            Button(GamepadButton::GAMEPAD_BUTTON_RIGHT_FACE_DOWN),
        ),
        Action::Cancel => inputs_down!(
            &rl, 
            Key(KeyboardKey::KEY_BACKSPACE), 
            Button(GamepadButton::GAMEPAD_BUTTON_RIGHT_FACE_RIGHT),
        ),
        Action::Start => inputs_down!(
            &rl, 
            Key(KeyboardKey::KEY_ENTER), 
            Button(GamepadButton::GAMEPAD_BUTTON_MIDDLE_RIGHT),
        ),
        Action::Back => inputs_down!(
            &rl, 
            Key(KeyboardKey::KEY_ESCAPE), 
            Button(GamepadButton::GAMEPAD_BUTTON_MIDDLE_LEFT),
        ),
        _ => false
    }
}