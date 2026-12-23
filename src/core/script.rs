use crate::core::{game_object::GameObject, input::Input};

pub trait Script {
    fn start(&mut self, _obj: &mut GameObject) {} // 생성 직후 한 번
    fn update(&mut self, _obj: &mut GameObject, _ctx: UpdateContext) {} // 매 프레임
    fn on_collision(&mut self, _obj: &mut GameObject, _other: &GameObject, _other_id: u32) {} // 콜라이더 충돌 시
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
