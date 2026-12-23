use raylib::prelude::*;
use crate::{ambadash::{core::{AmbadashState, *}, menu::MenuInstance}, key_map};

#[derive(Debug, Default)]
pub struct TitleInstance {
    runtime: f32
}

impl TitleInstance {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, rl: &mut RaylibHandle, assets: &AmbadashAssets) -> Result<Transition, AmbadashError> {
        self.runtime = rl.get_time() as f32;
        if key_map::is_action_pressed(rl, key_map::Action::Accept) {
            assets.sfx_accept.play();
            let new_instance = MenuInstance::new();
            return Ok(Transition::Switch(AmbadashState::Menu(new_instance)));
        }
        if key_map::is_action_pressed(rl, key_map::Action::Cancel) {
            return Ok(Transition::Quit)
        }
        return Ok(Transition::None);
    }

    pub fn draw<D: RaylibDraw>(&self, d: &mut D, assets: &AmbadashAssets) {
        d.clear_background(Color::BLACK);
        let hue = self.runtime % (1.0);
        let color = Color::color_from_hsv(hue * 360.0, 1.0, 1.0);
        d.draw_text_ex(
            &assets.font, 
            "Welcome to AMBADASH",
            Vector2::new(10.0, 10.0),
            8.0,
            0.0,
            color
        );
        d.draw_text_ex(
            &assets.font, 
            "press SPACE(Accept)\nto start!",
            Vector2::new(10.0, 20.0),
            8.0,
            0.0,
            color
        );
    }

    fn exit(&mut self) {
        
    }
}
