use super::sprite::Sprite;

pub struct GameObject {
    pub x: f64,
    pub y: f64,

    pub x_velocity: f64,
    pub y_velocity: f64,

    pub sprite: Sprite,
}
