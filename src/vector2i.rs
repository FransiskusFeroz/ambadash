use std::ops;
use raylib::prelude::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Vector2i {
    pub x: i32,
    pub y: i32
}

impl Vector2i {
    pub fn new(x: i32, y: i32) -> Self {
        Self {
            x: x,
            y: y
        }
    }

    pub fn zero() -> Self {
        Self::new(0, 0)
    }

    pub fn scale_by(&self, scalar: i32) -> Self {
        Self::new(self.x * scalar, self.y * scalar)
    }

    pub fn as_vector2(&self) -> Vector2 {
        Vector2::new(self.x as f32, self.y as f32)
    }

    pub fn is_zero(&self) -> bool {
        self.x == 0 && self.y == 0
    }
}

impl ops::Add for Vector2i {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl ops::Sub for Vector2i {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl ops::AddAssign for Vector2i {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl ops::SubAssign for Vector2i {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

impl Into<Vector2> for Vector2i {
    fn into(self) -> Vector2 {
        self.as_vector2()
    }
}

impl Into<raylib::ffi::Vector2> for Vector2i {
    fn into(self) -> raylib::ffi::Vector2{
        raylib::ffi::Vector2{
            x: self.x as f32,
            y: self.y as f32
        }
    }
}