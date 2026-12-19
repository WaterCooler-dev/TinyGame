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

    pub sprite: Sprite,
}
