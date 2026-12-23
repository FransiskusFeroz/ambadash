use raylib::prelude::*;
use crate::vector2i::*;

#[derive(Clone, Copy, Debug)]
pub enum AnimationKind {
    Explosion,
    ExitEntered,
    //...
}

#[derive(Debug, Default)]
pub struct AnimationPool(Vec<GameAnimation>);

#[derive(Debug)]
pub struct GameAnimation {
    pub kind: AnimationKind,
    pub pos: Vector2i,
    pub progress: u8,
}

impl GameAnimation {
    pub fn new(kind: AnimationKind, pos: Vector2i) -> Self {
        Self {
            kind: kind,
            pos: pos,
            progress: 0
        }
    }

    pub fn update(&mut self) {
        self.progress += 1;
    }

    pub fn draw<D: RaylibDraw>(&self, d: &mut D, offset: Vector2) {
        match self.kind {
            AnimationKind::Explosion => self.draw_explosion(d, offset),
            AnimationKind::ExitEntered => self.draw_exit_enter(d, offset),
        }
    }

    pub fn is_expired(&self) -> bool {
        match self.kind {
            AnimationKind::Explosion | AnimationKind::ExitEntered => self.progress > 60
        }
    }

    fn draw_explosion<D: RaylibDraw>(&self, d: &mut D, offset: Vector2) {
        debug_assert!(matches!(self.kind, AnimationKind::Explosion));
        let growth = self.progress as f32 / 60.0 * 8.0;
        let x = (self.pos.x*16) as f32 - growth + 16.0*offset.x;
        let y = (self.pos.y*16) as f32 - growth + 16.0*offset.y;
        let width = 16.0 + 2.0*growth;
        let height = width;
        let green: u8 = self.progress % 3 * 85;
        let alpha: u8 = 255u8 - (growth / 8.0 * 255.0) as u8;
        let color = Color::new(255, green, 0, alpha);
        d.draw_rectangle(x as i32, y as i32, width as i32, height as i32, color);
    }

    fn draw_exit_enter<D: RaylibDraw>(&self, d: &mut D, offset: Vector2) {
        let alpha: u8 = 255u8 - (self.progress * 4);
        let color = Color::new(255, 255, 255, alpha);
        d.draw_rectangle(
            self.pos.x * 16 + (16.0*offset.x) as i32, 
            self.pos.y * 16 + (16.0*offset.y) as i32, 
            16, 
            16, 
            color
        );
    }
}

impl AnimationPool {
    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn push(&mut self, kind: AnimationKind, pos: Vector2i) {
        self.0.push(GameAnimation::new(kind, pos));
    }

    pub fn update(&mut self) {
        let mut i: usize = 0;
        while i < self.0.len() {
            let expired = { 
                let anim = self.0.get_mut(i)
                    .expect("[FATAL][BUG] bad while loop");
                anim.update();
                anim.is_expired() 
            };
            if expired {
                self.0.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    pub fn draw<D: RaylibDraw>(&self, d: &mut D, offset: Vector2) {
        for anim in self.0.iter() {
            anim.draw(d, offset);
        }
    }
}