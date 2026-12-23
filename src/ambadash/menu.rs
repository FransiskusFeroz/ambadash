use raylib::prelude::*;
use std::io::BufRead;
use std::path::PathBuf;
use std::{fs, io};

use crate::ambadash::core::{AmbadashAssets, AmbadashState, Transition};
use crate::{ambadash, key_map};

#[derive(Debug)]
pub enum Error {
    InvalidIndexDefect
}

#[derive(Debug, Default)]
pub struct MenuInstance {
    levels: Vec<PathBuf>,
    selected: usize,
}

impl MenuInstance {
    pub fn new() -> Self {
        let mut new = Self::default();
        new.find_levels();
        new
    }

    pub fn update(
        &mut self,
        rl: &mut RaylibHandle,
        assets: &AmbadashAssets,
    ) -> Result<Transition, ambadash::AmbadashError> {
        use key_map::*;
        let shift = (is_action_pressed(rl, Action::Down) as isize)
            - (is_action_pressed(rl, Action::Up) as isize);
        if shift != 0 {
            assets.sfx_blip.play();
        }
        if shift == -1 && self.selected == 0 {
            self.selected = self.levels.len() - 1;
        } else if shift == 1 && self.selected == self.levels.len() - 1 {
            self.selected = 0;
        } else {
            self.selected = (self.selected as isize + shift) as usize;
        }

        if is_action_pressed(rl, Action::Accept) {
            assets.sfx_accept.play();
            let mut new_instance = ambadash::game::GameInstance::new();
            let ok = new_instance.load_map(self.levels.get(self.selected)
            .ok_or(Error::InvalidIndexDefect)?.clone());
            return Ok(Transition::Switch(AmbadashState::Game(new_instance)));
        }
        if is_action_pressed(rl, Action::Select) || is_action_pressed(rl, Action::Cancel) {
            assets.sfx_cancel.play();
            let new_instance = ambadash::title::TitleInstance::new();
            return Ok(Transition::Switch(AmbadashState::Title(new_instance)));
        }

        Ok(Transition::None)
    }

    pub fn draw<D: RaylibDraw>(&self, d: &mut D, assets: &AmbadashAssets) {
        d.clear_background(Color::BLACK);

        d.draw_text_ex(
            &assets.font,
            "SELECT A LEVEL",
            Vector2::new(8.0, 8.0),
            8.0,
            0.0,
            Color::WHITE,
        );

        let levels_iter = self.levels.iter()
            .skip(if self.selected <= 11 {0} else {self.selected - 11})
            .take(if self.selected >= 11 {26} else {15 + self.selected} )
            .enumerate()
            .map(|(n, path)| (if self.selected <= 11 {n} else {n + self.selected - 11}, path));
        for (n, path) in levels_iter {
            let offset = (8.0 * n as f32 - 8.0 * self.selected as f32); 
            let path_str: &str = &path.to_string_lossy();
            d.draw_text_codepoints(
                &assets.font,
                &path_str[5..(path_str.len() - 4)],
                Vector2::new(16.0, 112.0 + offset),
                8.0,
                0.0,
                Color::WHITE,
            );
        }
        d.draw_text_codepoint(
            &assets.font,
            '>' as i32,
            Vector2::new(8.0, 112.0),
            8.0,
            Color::WHITE,
        );
    }

    fn find_levels(&mut self) {
        self.levels = fs::read_dir("data/")
            .expect("[FATAL] Failed to open data/ folder")
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| path.is_file())
            .filter(|path| {
                if let Ok(file) = fs::File::open(path) {
                    let reader = io::BufReader::new(file);
                    if let Some(Ok(header)) = reader.lines().next() {
                        return header == "----AMBADASH----";
                    }
                };
                return false;
            })
            .map(|path| {println!("{}", path.to_string_lossy()); path})
            .collect::<Vec<PathBuf>>();
        self.levels.sort();
        self.selected = 0;
    }
}
