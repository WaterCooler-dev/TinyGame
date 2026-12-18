use super::sprite::Sprite;

pub struct GameObject {
    pub x: f64,
    pub y: f64,

    pub pivot_x: i32,
    pub pivot_y: i32,

    pub scale_x: f64,
    pub scale_y: f64,

    pub x_velocity: f64,
    pub y_velocity: f64,

    pub sprite: Sprite,
}
