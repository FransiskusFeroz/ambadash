use raylib::prelude::*;
use crate::ambadash::{game, menu, title};


#[derive(Debug)]
pub enum AmbadashState {
    Title(title::TitleInstance),
    Menu(menu::MenuInstance),
    Game(game::GameInstance),
}

pub enum Transition {
    None,
    Switch(AmbadashState),
    Quit
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ObjectKind {
    None,
    Player,
    Rock,
    Key,
    Gem,
    Dirt,
    Wall,
    Barrier,
    Exit,
    Explosion
}


#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SoundKind {
    Accept,
    Blip,
    Cancel,
    Dig,
    Explosion,
    Fail,
    Pickup,
    Push,
    Success
}

#[derive(Debug)]
pub struct AmbadashAssets<'aud> {
    pub font: Font,

    pub player: Texture2D,
    pub rock: Texture2D,
    pub key: Texture2D,
    pub gem: Texture2D,
    pub dirt: Texture2D,
    pub wall: Texture2D,
    pub barrier: Texture2D,
    pub exit: Texture2D,
    pub explosion: Texture2D,

    pub overlay_win: Texture2D,

    pub sfx_accept: Sound<'aud>,
    pub sfx_blip: Sound<'aud>,
    pub sfx_cancel: Sound<'aud>,
    pub sfx_dig: Sound<'aud>,
    pub sfx_explosion: Sound<'aud>,
    pub sfx_fail: Sound<'aud>,
    pub sfx_pickup: Sound<'aud>,
    pub sfx_push: Sound<'aud>,
    pub sfx_start: Sound<'aud>,
    pub sfx_success: Sound<'aud>,
}

impl<'aud> AmbadashAssets<'aud> {
    pub fn for_object(&self, kind: ObjectKind) -> Option<&Texture2D> {
        Some(match kind {
            ObjectKind::None => return None,
            ObjectKind::Player => &self.player,
            ObjectKind::Rock => &self.rock,
            ObjectKind::Key => &self.key,
            ObjectKind::Gem => &self.gem,
            ObjectKind::Dirt => &self.dirt,
            ObjectKind::Wall => &self.wall,
            ObjectKind::Barrier => &self.barrier,
            ObjectKind::Exit => &self.exit,
            ObjectKind::Explosion{..} => &self.explosion
        })
    }

    pub fn for_sound_kind(&self, sound_kind: SoundKind) -> &'aud Sound<'_> {
        match sound_kind {
            SoundKind::Accept => &self.sfx_accept,
            SoundKind::Blip => &self.sfx_blip,
            SoundKind::Cancel => &self.sfx_cancel,
            SoundKind::Dig => &&self.sfx_dig,
            SoundKind::Explosion => &self.sfx_explosion,
            SoundKind::Fail => &self.sfx_fail,
            SoundKind::Pickup => &self.sfx_pickup,
            SoundKind::Push => &self.sfx_push,
            SoundKind::Success => &self.sfx_success,
        }
    }
}

impl AmbadashState {
    pub fn update(&mut self, rl: &mut RaylibHandle, assets: &AmbadashAssets) -> Result<Transition, String> {
        use AmbadashState::*;
        match self {
            Title(instance) => instance.update(rl, assets),
            Game(instance) => instance.update(rl, assets),
            Menu(instance) => instance.update(rl, assets),
        }
    }

    pub fn draw<D: RaylibDraw>(&self, d: &mut D, assets: &AmbadashAssets) {
        use AmbadashState::*;
        match self {
            Title(instance) => instance.draw(d, assets),
            Game(instance) => instance.draw(d, assets),
            Menu(instance) => instance.draw(d, assets),
        }
    }
}