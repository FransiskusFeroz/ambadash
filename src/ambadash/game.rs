mod animation;
mod game_object;
mod core;

use game_object::*;
use std::collections::HashMap;
use std::path::{PathBuf};
use slotmap::DenseSlotMap;
use raylib::prelude::*;
use self::{core::*};
use crate::ambadash::{self, map_loader};
use crate::ambadash::core::{*};
use crate::key_map;
use crate::vector2i::Vector2i;

#[cfg(feature="troubleshooting")]
use memory_stats::memory_stats;

#[derive(Debug, Default, PartialEq, Eq)]
pub enum GameState {
    #[default]
    Standby,
    Running,
    FinishedSuccess,
    FinishedFailure,
}

#[derive(Debug)]
pub enum GameError {
    InvalidIndexDefect // bug
}

#[derive(Debug, Default)]
pub struct GameInstance {
    pub title: String,
    pub state: GameState,
    pub world: DenseSlotMap<ObjectID, GameObject>,
    path: PathBuf,
    runtime: u64,
    col_map: HashMap<Vector2i, ObjectID>,
    command_buffer: Vec<(ObjectID, ObjectCommand)>,
    countdown: i32, // range: 0 <= this var < 180 
    system_buffer: Vec<SysCommand>,
    animation_pool: AnimationPool,
    info: GameInstanceInfo,
    player_id: ObjectID,
    camera_pos: Vector2,
    camera_dest: Vector2,
}

impl GameInstance {

    pub fn clear(&mut self) {
        self.title.clear();
        self.state = GameState::Standby;
        self.world.clear();
        self.col_map.clear();
        self.command_buffer.clear();
        self.countdown = 0;
        self.system_buffer.clear();
        self.animation_pool.clear();
        self.info = GameInstanceInfo::default();
        self.camera_pos = Vector2::zero();
        self.camera_dest = Vector2::zero();
    }

    fn create_object(&mut self, kind: ObjectKind, pos: Vector2i) {
        let id = self.world.insert_with_key(|id|{
            let mut obj = GameObject::new(kind);
            obj.pos = pos;
            obj.id = id;

            if kind == ObjectKind::Player {
                self.player_id = id;
            }
            obj
        });
        self.col_map.insert(pos, id);
    }

    fn init(&mut self) -> Result<(), AmbadashError> {
        debug_assert!(!self.path.is_empty());
        self.clear();
        let map = map_loader::load_map(self.path.as_path())?;
        self.title = map.title;
        self.info.keys = map.keys;
        for (pos, kind) in map.data {
            self.create_object(kind, pos);
            
        }
        Ok(())
    }

    pub fn load_map(&mut self, path: PathBuf) -> Result<(), AmbadashError> {
        self.path = path;
        self.init()?;
        Ok(())
    }


    pub fn new() -> Self {
        let mut new_instance = Self::default();
        new_instance.title = String::from("NO MAP LOADED");
        new_instance
    }

    pub fn update(&mut self, rl: &mut RaylibHandle, assets: &AmbadashAssets) -> Result<Transition, AmbadashError> {
        self.runtime += 1;

        if self.state == GameState::Standby {
            self.countdown += 1;
            if self.countdown >= 180 {
                assets.sfx_accept.play();
                assets.sfx_start.play();
                self.state = GameState::Running
            }
            if self.countdown % 60 == 0 {
                assets.sfx_blip.play();
            }
        } else {
            if key_map::is_action_pressed(rl, key_map::Action::Start) {
                self.init()?;
            }
        }

        if matches!(self.state, GameState::Running | GameState::FinishedFailure | GameState::FinishedSuccess) {
            self.command_buffer.clear();
            self.system_buffer.clear();
            
            for object in self.world.values() {
                object.poll(rl, &self.world, &mut self.col_map, &mut self.command_buffer, &mut self.system_buffer, &self.info);
            }
            for (id, cmd) in self.command_buffer.iter_mut() {
                self.world.get_mut(*id)
                    .ok_or(GameError::InvalidIndexDefect)?
                    .apply(cmd, &mut self.col_map, &mut self.system_buffer);
            }

            for i in 0..self.system_buffer.len() {
                use SysCommand::*;
                let cmd = &self.system_buffer[i];
                match cmd {
                    ChangeKeys(diff) => {self.info.keys += diff;},
                    Create { kind, pos } => self.create_object(*kind, *pos),
                    Delete{id} => {self.world.remove(*id);},
                    Fail => {self.state = GameState::FinishedFailure},
                    PushAnimation(kind, pos) => self.animation_pool.push(*kind, *pos),
                    PushSfx(kind) => assets.for_sound_kind(*kind).play(),
                    Win => self.state = GameState::FinishedSuccess,
                }
            }

            self.animation_pool.update();
        }
        if matches!(self.state, GameState::FinishedFailure | GameState::FinishedSuccess) {
            if key_map::is_action_pressed(rl, key_map::Action::Accept) {
                self.init()?;
            }
        }
        
        if key_map::is_action_pressed(rl, key_map::Action::Select) {
            if self.state == GameState::FinishedSuccess {
                assets.sfx_accept.play();
            } else {
                assets.sfx_cancel.play();
            }
            return Ok(Transition::Switch(AmbadashState::Menu(ambadash::menu::MenuInstance::new())))
        }

        // camera
        if let Some(player) = self.world.get(self.player_id) {
            self.camera_dest = player.pos.as_vector2() + Vector2::new(-7.0, -7.0);
        }
        self.camera_pos = self.camera_pos.lerp(self.camera_dest, 0.01);

        Ok(Transition::None)
    }

    pub fn draw<D: RaylibDraw>(&self, d: &mut D, assets: &AmbadashAssets) {
        
        d.clear_background(Color::SADDLEBROWN);
        for y in 0..15 {
            for x in 0..15 {
                d.draw_texture(
                    &assets.background, 
                    x * 16, 
                    y * 16, 
                    Color::WHITE
                );
            }
        }

        #[cfg(feature = "troubleshooting")]
        // draw collision mask
        for pos in self.col_map.keys() {
            let pos = pos.scale_by(16) + Vector2i::new(0, 0);
            d.draw_rectangle(pos.x, pos.y, 8, 8, Color::new(0, 0, 255, 255));
        };
        

        for object in self.world.values() {
            object.draw(d, assets, &self.info, -self.camera_pos);

            #[cfg(feature = "troubleshooting")]
            d.draw_text_ex(
                &assets.font, 
                &format!("{}", object.kind as u8), 
                object.pos.scale_by(16).as_vector2(), 
                8.0, 
                0.0, 
                Color::WHITE
            );
        }

        self.animation_pool.draw(d, -self.camera_pos);

        // Draw HUD
        d.draw_rectangle(240, 0, 128, 256, Color::DARKSLATEGRAY);
        d.draw_text_pro(
            &assets.font,
            &self.title,
            Vector2::new(256.0, 0.0),
            Vector2::zero(),
            90.0,
            16.0,
            0.0,
            Color::WHITE
        );
        d.draw_texture(&assets.key, 256, 16, Color::WHITE);
        d.draw_text_pro(
            &assets.font,
            &self.info.keys.to_string(),
            Vector2::new(272.0, 16.0),
            Vector2::zero(),
            0.0,
            16.0,
            0.0,
            Color::WHITE
        );

        if self.state == GameState::Standby {
            d.draw_text_ex(
                &assets.font, 
                &format!("READY? {}", (180 - self.countdown) / 60 + 1),
                Vector2i::new(256, 48), 
                8.0, 
                0.0, 
                Color::WHITE
            );
        }
        if self.state == GameState::FinishedFailure {
            d.draw_text_ex(
                &assets.font, 
                "PRESS\nENTER\nOR\nSTART",
                Vector2i::new(256, 48), 
                8.0, 
                0.0, 
                Color::WHITE
            );
        }

        if self.state == GameState::FinishedSuccess {
            d.draw_texture(&assets.overlay_win, 0, 0, Color::WHITE);
            d.draw_text_ex(
                &assets.font, 
                "PRESS\nBKSP\nTO\nEXIT",
                Vector2i::new(256, 96), 
                8.0, 
                0.0, 
                Color::WHITE
            );
        }

        #[cfg(feature = "troubleshooting")]
        if let Some(usage) = memory_stats() {
            let gb = usage.physical_mem as f32 * 1e-9; 
            d.draw_text_ex(
                &assets.font, 
                &format!("MEM (GB)\n{:.2}", gb), 
                Vector2i::new(256, 216),
                8.0, 
                0.0, 
                Color::WHITE
            );
        }
    }
}

