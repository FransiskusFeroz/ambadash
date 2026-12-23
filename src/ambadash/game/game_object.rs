use std::collections::HashMap;

use crate::{
    ambadash::core::{AmbadashAssets, ObjectKind, SoundKind},
    vector2i::*,
};
use raylib::prelude::*;
use slotmap::DenseSlotMap;

use super::core::*;

enum KindProperty {
    CanFall,
    IsInteractable,
    IsSlippery,
    CanBeDamaged,
    CanBePushed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum KindData {
    #[default]
    None,
    Player {
        push_progress: u8,
    },
    Explosion {
        lifetime: u8,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct GameObject {
    pub id: ObjectID,
    pub kind: ObjectKind,
    pub pos: Vector2i,
    pub moving: bool,
    pub move_dir: Vector2i,
    // range: 0 <= n < 10
    pub move_progress: u8,
    kind_data: KindData,
}

impl GameObject {
    pub fn draw<D: RaylibDraw>(&self, d: &mut D, assets: &AmbadashAssets, info: &GameInstanceInfo, offset: Vector2) {
        if self.kind == ObjectKind::None {
            return;
        }
        let pos = if self.moving {
            let t = self.move_progress as f32 / 10.0;
            let start = (self.pos - self.move_dir).as_vector2();
            let end = self.pos.as_vector2();

            start.lerp(end, t).scale_by(16.0)
        } else {
            self.pos.scale_by(16).as_vector2()
        } + offset.scale_by(16.0);

        let texture = if self.kind == ObjectKind::Exit && info.keys > 0 {
            &assets.barrier
        } else {
            let Some(texture) = assets.for_object(self.kind) else {return};
            texture
        };

        let color = {
            let alpha = if (self.kind == ObjectKind::Explosion) {
                if let KindData::Explosion { lifetime } = self.kind_data {
                    ((50 - lifetime) as f32 * 255.0 / 50.0) as u8
                } else {
                    panic!();
                    255
                }
            } else {
                255
            };
            Color::new(255, 255, 255, alpha)
        };

        d.draw_texture_ex(texture, pos, 0.0, 1.0, color);
    }

    pub fn new(kind: ObjectKind) -> Self {
        Self {
            id: ObjectID::default(),
            kind: kind,
            pos: Vector2i::zero(),
            moving: false,
            move_dir: Vector2i::zero(),
            move_progress: 0,
            kind_data: match kind {
                ObjectKind::Player => KindData::Player { push_progress: 0 },
                ObjectKind::Explosion => KindData::Explosion { lifetime: 0 },
                _ => KindData::None,
            },
        }
    }

    pub fn poll(
        &self,
        rl: &mut RaylibHandle,
        world: &DenseSlotMap<ObjectID, GameObject>,
        col_map: &HashMap<Vector2i, ObjectID>,
        buffer: &mut Vec<(ObjectID, ObjectCommand)>,
        sys_buf: &mut Vec<SysCommand>,
        info: &GameInstanceInfo,
    ) {
        use ObjectKind::*;

        if self.moving {
            self.poll_continue_moving(rl, buffer, col_map, world);
            return;
        } else {
            if self.kind == Player {
                self.poll_move_player(rl, buffer, col_map, world, info, sys_buf);
            };
            if kind_has_property(self.kind, KindProperty::CanFall) {
                self.poll_gravitate(buffer, world, col_map);
            }
            if self.kind == Explosion {
                buffer.push((self.id, ObjectCommand::UpdateExplosion));
            }
        }
    }

    pub fn apply(
        &mut self,
        cmd: &ObjectCommand,
        col_map: &mut HashMap<Vector2i, ObjectID>,
        sys_buf: &mut Vec<SysCommand>,
    ) {
        use ObjectCommand::*;

        match cmd {
            StartMove { dir } => self.try_move(&dir, col_map),
            ContinueMove => self.update_move(col_map),
            Erase => self.begin_destroy(col_map, sys_buf),
            Interact => self.interact(col_map, sys_buf),
            Damage => self.damage(col_map, sys_buf),
            UpdateExplosion => self.update_explosion(col_map, sys_buf),
            PlayerPush => {
                self.change_push_progress(1);
            }
            StopPlayerPush => {
                if let KindData::Player { push_progress } = &mut self.kind_data {
                    *push_progress = 0;
                }
            }
        }
    }

    pub fn begin_destroy(
        &mut self,
        col_map: &mut HashMap<Vector2i, ObjectID>,
        sys_buf: &mut Vec<SysCommand>,
    ) {
        self.kind = ObjectKind::None;
        if let Some(id) = col_map.get(&self.pos)
            && *id == self.id
        {
            col_map.remove(&self.pos);
        }
        if self.moving
            && let Some(id) = col_map.get(&(self.pos - self.move_dir))
            && *id == self.id
        {
            col_map.remove(&(self.pos - self.move_dir));
        }
        sys_buf.push(SysCommand::Delete { id: self.id });
    }

    pub fn try_move(&mut self, dir: &Vector2i, col_map: &mut HashMap<Vector2i, ObjectID>) {
        if self.kind == ObjectKind::None {
            return;
        };
        if col_map.contains_key(&(self.pos + *dir)) {
            return;
        };
        self.begin_move(dir, col_map);
    }

    pub fn begin_move(&mut self, dir: &Vector2i, col_map: &mut HashMap<Vector2i, ObjectID>) {
        self.move_progress = 0;
        self.move_dir = *dir;
        self.pos = self.pos + *dir;
        col_map.insert(self.pos, self.id);
        self.moving = true;
        self.update_move(col_map);
    }

    pub fn update_move(&mut self, col_map: &mut HashMap<Vector2i, ObjectID>) {
        self.move_progress += 1;
        if self.move_progress >= 10 {
            if let Some(id) = col_map.get(&(self.pos - self.move_dir))
                && *id == self.id
            {
                col_map.remove(&(self.pos - self.move_dir));
            }

            self.move_progress = 0;
            self.moving = false;
        }
    }

    fn damage(&mut self, col_map: &mut HashMap<Vector2i, ObjectID>, sys_buf: &mut Vec<SysCommand>) {
        if kind_has_property(self.kind, KindProperty::CanBeDamaged) {
            if self.kind == ObjectKind::Player {
                sys_buf.push(SysCommand::Fail);
                sys_buf.push(SysCommand::PushSfx(SoundKind::Fail));
            }
            sys_buf.push(SysCommand::PushSfx(SoundKind::Explosion));
            self.replace(ObjectKind::Explosion, col_map, sys_buf);
        }
    }

    fn update_explosion(
        &mut self,
        col_map: &mut HashMap<Vector2i, ObjectID>,
        sys_buf: &mut Vec<SysCommand>,
    ) {
        debug_assert!(self.kind == ObjectKind::Explosion);

        if let KindData::Explosion { lifetime } = &mut self.kind_data {
            if *lifetime == 0 {
                sys_buf.push(SysCommand::PushAnimation(
                    AnimationKind::Explosion,
                    self.pos,
                ));
            }
            *lifetime += 1u8;
            if *lifetime >= 50u8 {
                self.begin_destroy(col_map, sys_buf);
            }
        }
    }

    fn interact(
        &mut self,
        col_map: &mut HashMap<Vector2i, ObjectID>,
        sys_buf: &mut Vec<SysCommand>,
    ) {
        if self.moving {
            return;
        }
        if self.kind == ObjectKind::Exit {
            sys_buf.push(SysCommand::Win);
            sys_buf.push(SysCommand::PushAnimation(
                AnimationKind::ExitEntered,
                self.pos,
            ));
            sys_buf.push(SysCommand::PushSfx(SoundKind::Success));
            self.replace(ObjectKind::Barrier, col_map, sys_buf);
            return;
        }
        if self.kind == ObjectKind::Key {
            sys_buf.push(SysCommand::ChangeKeys(-1));
        }
        if matches!(self.kind, ObjectKind::Key | ObjectKind::Gem) {
            sys_buf.push(SysCommand::PushSfx(SoundKind::Pickup));
        }
        if self.kind == ObjectKind::Dirt {
            sys_buf.push(SysCommand::PushSfx(SoundKind::Dig));
        }
        self.begin_destroy(col_map, sys_buf);
    }

    fn change_push_progress(&mut self, offset: i8) {
        if let KindData::Player { push_progress } = &mut self.kind_data {
            let progress: i8 = *push_progress as i8 + offset;
            if progress < 0 {
                *push_progress = 0;
            } else {
                *push_progress = progress as u8
            }
        };
    }

    fn replace(
        &mut self,
        kind: ObjectKind,
        col_map: &mut HashMap<Vector2i, ObjectID>,
        sys_buf: &mut Vec<SysCommand>,
    ) {
        self.begin_destroy(col_map, sys_buf);
        sys_buf.push(SysCommand::Create {
            kind: kind,
            pos: self.pos,
        });
    }

    // functions for pub fn poll()
    fn poll_continue_moving(
        &self,
        rl: &RaylibHandle,
        buffer: &mut Vec<(ObjectID, ObjectCommand)>,
        col_map: &HashMap<Vector2i, ObjectID>,
        world: &DenseSlotMap<ObjectID, GameObject>,
    ) {
        use ObjectCommand::*;
        buffer.push((self.id, ContinueMove));
        let will_finish = self.move_progress == 9;
        if will_finish
            && kind_has_property(self.kind, KindProperty::CanFall)
            && self.move_dir == Vector2i::new(0, 1)
        {
            let below = self.pos + Vector2i::new(0, 1);
            if let Some(id) = col_map.get(&below)
                && let Some(object) = world.get(*id)
                && (!object.moving || object.move_progress != 9)
            {
                debug_assert!(world.get(*id).is_some());
                buffer.push((*id, Damage));
            }
        }
    }

    fn poll_move_player(
        &self,
        rl: &RaylibHandle,
        buffer: &mut Vec<(ObjectID, ObjectCommand)>,
        col_map: &HashMap<Vector2i, ObjectID>,
        world: &DenseSlotMap<ObjectID, GameObject>,
        info: &GameInstanceInfo,
        sys_buf: &mut Vec<SysCommand>,
    ) {
        use crate::key_map::{Action::*, *};
        use ObjectCommand::*;
        let offset: Vector2i = {
            let h_offset = (is_action_down(rl, Right) as i32) - (is_action_down(rl, Left) as i32);
            if h_offset != 0 {
                Vector2i::new(h_offset, 0)
            } else {
                let v_offset = (is_action_down(rl, Down) as i32) - (is_action_down(rl, Up) as i32);
                Vector2i::new(0, v_offset)
            }
        };
        if offset.is_zero() {
            if let KindData::Player { push_progress } = self.kind_data
                && push_progress != 0
            {
                buffer.push((self.id, ObjectCommand::StopPlayerPush));
            }
            return;
        };
        if let Some(id) = col_map.get(&(self.pos + offset)) {
            let obstacle = world.get(*id).unwrap();
            if kind_has_property(obstacle.kind, KindProperty::IsInteractable) {
                obstacle.poll_interact(buffer, info);
                if obstacle.kind == ObjectKind::Exit && info.keys == 0 {
                    buffer.push((self.id, ObjectCommand::Erase));
                }
            } else if kind_has_property(obstacle.kind, KindProperty::CanBePushed) {
                self.poll_player_push_object(obstacle, &offset, buffer, col_map, sys_buf);
            }
        };
        if !is_action_down(rl, Accept) {
            buffer.push((self.id, StartMove { dir: offset }));
        }
    }

    fn poll_player_push_object(
        &self,
        candidate: &GameObject,
        dir: &Vector2i,
        buffer: &mut Vec<(ObjectID, ObjectCommand)>,
        col_map: &HashMap<Vector2i, ObjectID>,
        sys_buf: &mut Vec<SysCommand>,
    ) {
        if candidate.moving {
            return;
        }
        if let KindData::Player { push_progress } = self.kind_data {
            if push_progress != 14 {
                buffer.push((self.id, ObjectCommand::PlayerPush));
                return;
            }
            buffer.push((self.id, ObjectCommand::StopPlayerPush));
            buffer.push((candidate.id, ObjectCommand::StartMove { dir: *dir }));
            if col_map.get(&(self.pos + dir.scale_by(2))).is_none() {
                sys_buf.push(SysCommand::PushSfx(SoundKind::Push));
            }
        }
    }

    fn poll_gravitate(
        &self,
        buffer: &mut Vec<(ObjectID, ObjectCommand)>,
        world: &DenseSlotMap<ObjectID, GameObject>,
        col_map: &HashMap<Vector2i, ObjectID>,
    ) {
        use ObjectCommand::*;
        let below_id = col_map.get(&(self.pos + Vector2i::new(0, 1)));
        if below_id == None {
            buffer.push((
                self.id,
                StartMove {
                    dir: Vector2i::new(0, 1),
                },
            ));
            return;
        }

        let below = world.get(*below_id.unwrap()).unwrap();
        if !kind_has_property(below.kind, KindProperty::IsSlippery) {
            return;
        }

        let mut try_slip = |dir: Vector2i| {
            let obstructed = col_map.contains_key(&(self.pos + dir))
                || col_map.contains_key(&(self.pos + dir + Vector2i::new(0, 1)));
            if !obstructed {
                buffer.push((self.id, StartMove { dir: dir }));
                return true;
            }
            false
        };

        if !try_slip(Vector2i::new(1, 0)) {
            try_slip(Vector2i::new(-1, 0));
        }
    }

    fn poll_interact(&self, buffer: &mut Vec<(ObjectID, ObjectCommand)>, info: &GameInstanceInfo) {
        use ObjectCommand::*;
        if self.moving {
            return;
        }
        if self.kind == ObjectKind::Exit && info.keys != 0 {
            return;
        }
        buffer.push((self.id, Interact));
    }
}

fn kind_has_property(kind: ObjectKind, property: KindProperty) -> bool {
    use KindProperty::*;
    use ObjectKind::*;
    match property {
        IsInteractable => matches!(kind, Dirt | Key | Gem | Exit),
        CanFall => matches!(kind, Rock | Key | Gem),
        IsSlippery => matches!(kind, Rock | Key | Gem | Wall),
        CanBeDamaged => matches!(kind, Player),
        CanBePushed => matches!(kind, Rock),
    }
}
