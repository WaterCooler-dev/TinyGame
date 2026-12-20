use crate::core::{game_object::GameObject, input::Input};

pub trait Script {
    fn start(&mut self, _obj: &mut GameObject) {} // 생성 직후 한 번
    fn update(&mut self, obj: &mut GameObject, ctx: UpdateContext) {} // 매 프레임
}

pub struct UpdateContext<'a> {
    pub input: &'a Input,
    pub dt: f32,
}

impl<'a> UpdateContext<'a> {
    pub fn new(input: &'a Input, dt: f32) -> Self {
        Self { input, dt }
    }
}
