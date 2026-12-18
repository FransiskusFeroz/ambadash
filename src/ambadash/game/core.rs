use crate::{ambadash::core::{ObjectKind, SoundKind}, vector2i::*};
use slotmap::new_key_type;

pub use super::animation::*;

new_key_type! {pub struct ObjectID;}

#[derive(Debug, Default)]
pub struct GameInstanceInfo {
    pub keys: i32
}

#[derive(Debug)]
pub enum ObjectCommand {
    StartMove{dir:Vector2i},
    ContinueMove,
    Erase,
    Interact,
    Damage,
    UpdateExplosion,
}

#[derive(Debug)]
pub enum SysCommand {
    ChangeKeys(i32),
    Create{kind: ObjectKind, pos: Vector2i},
    Delete{id: ObjectID},
    Fail,
    PushAnimation(AnimationKind, Vector2i),
    PushSfx(SoundKind),
    Win,
}

impl GameInstanceInfo {
    fn new() -> Self {
        Self::default()
    }
}