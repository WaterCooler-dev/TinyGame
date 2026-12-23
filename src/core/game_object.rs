use crate::core::collider::{Aabb, Collider};

use super::sprite::Sprite;

pub struct GameObject {
    pub x: f32,
    pub y: f32,

    pub pivot_x: i32,
    pub pivot_y: i32,

    pub scale_x: f32,
    pub scale_y: f32,

    pub x_velocity: f32,
    pub y_velocity: f32,

    pub gravity_scale: f32,

    pub collider: Option<Collider>,

    pub sprite: Sprite,
}

impl GameObject {
    pub fn aabb(&self) -> Option<Aabb> {
        let c = self.collider.as_ref()?;
        Some(Aabb {
            x: self.x + c.offset_x,
            y: self.y + c.offset_y,
            w: c.w,
            h: c.h,
        })
    }
}
