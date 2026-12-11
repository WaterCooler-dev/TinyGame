use super::sprite::Sprite;

pub struct GameObject {
    x: f64,
    y: f64,

    x_velocity: f64,
    y_velocity: f64,

    sprite: Sprite
}