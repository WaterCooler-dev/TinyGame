use crate::core::{game_object::GameObject, renderer::Renderer};

#[derive(Default)]
pub struct Scene {
    game_objects: Vec<GameObject>,
    pub background_color: u32,
}

impl Scene {
    pub fn add_object(&mut self, object: GameObject) {
        self.game_objects.push(object);
    }

    pub fn get_object(&mut self, index: usize) -> Option<&mut GameObject> {
        self.game_objects.get_mut(index)
    }

    pub fn render(&self, renderer: &mut Renderer) {
        // 매 프레임 백버퍼를 배경색으로 지운 뒤 오브젝트를 그린다.
        renderer.clear(self.background_color);

        for object in self.game_objects.iter().rev() {
            renderer.draw_sprite(&object.sprite, object.x as i32, object.y as i32);
        }
    }
}
