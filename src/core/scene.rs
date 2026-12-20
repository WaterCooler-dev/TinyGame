use crate::core::{
    game_object::GameObject,
    input::Input,
    renderer::{DrawProperties, Renderer},
    script::{Script, UpdateContext},
    sprite::TileLayer,
};

const GRAVITY: f32 = 98.0;

#[derive(Default)]
pub struct Scene {
    game_objects: Vec<GameObjectSlot>,
    tile_layers: Vec<TileLayer>,
    pub background_color: u32,
    next_id: u32,
}

struct GameObjectSlot {
    id: u32,
    object: GameObject,
    script: Option<Box<dyn Script>>,
}

impl Scene {
    /// GameObject를 Scene에 추가하고 GameObject의 Id를 리턴합니다.
    pub fn add_scripted_object(
        &mut self,
        object: GameObject,
        script: impl Script + 'static,
    ) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.game_objects.push(GameObjectSlot {
            id: id,
            object: object,
            script: Some(Box::new(script)),
        });
        id
    }

    pub fn add_object(&mut self, object: GameObject) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.game_objects.push(GameObjectSlot {
            id: id,
            object: object,
            script: None,
        });
        id
    }

    pub fn find(&mut self, id: u32) -> Option<&GameObject> {
        self.game_objects
            .iter()
            .find(|e| e.id == id)
            .map(|e| &e.object)
    }

    pub fn find_mut(&mut self, id: u32) -> Option<&mut GameObject> {
        self.game_objects
            .iter_mut()
            .find(|e| e.id == id)
            .map(|e| &mut e.object)
    }

    pub fn add_tilemap(&mut self, tilemap: TileLayer) {
        self.tile_layers.push(tilemap);
    }

    pub fn get_tilemap(&mut self, index: usize) -> Option<&mut TileLayer> {
        self.tile_layers.get_mut(index)
    }

    pub fn render(&self, renderer: &mut Renderer) {
        // 매 프레임 백버퍼를 배경색으로 지운 뒤 오브젝트를 그린다.
        renderer.clear(self.background_color);

        for tilemap in self.tile_layers.iter().rev() {
            let mut index = 0;

            for v in 0..tilemap.rows {
                for h in 0..tilemap.cols {
                    let Some(rect) = tilemap.tileset.tile_rect(tilemap.tiles[index] as usize)
                    else {
                        continue;
                    };

                    renderer.draw_tile(
                        tilemap.tileset,
                        rect,
                        DrawProperties {
                            x: (tilemap.tileset.tile_scale_x * h) as i32,
                            y: (tilemap.tileset.tile_scale_y * v) as i32,
                            scale_x: 1,
                            scale_y: 1,
                            pivot_x: 0,
                            pivot_y: 0,
                        },
                    );
                    index += 1;
                }
            }
        }

        for slot in self.game_objects.iter().rev() {
            renderer.draw_sprite(
                &slot.object.sprite,
                DrawProperties {
                    x: slot.object.x as i32,
                    y: slot.object.y as i32,
                    scale_x: slot.object.scale_x as i32,
                    scale_y: slot.object.scale_y as i32,
                    pivot_x: slot.object.pivot_x,
                    pivot_y: slot.object.pivot_y,
                },
            );
        }
    }

    /// 씬이 시작될 때 각 오브젝트의 스크립트 `start`를 한 번 실행한다.
    pub fn start(&mut self) {
        for slot in self.game_objects.iter_mut() {
            let GameObjectSlot { object, script, .. } = slot;
            if let Some(script) = script.as_mut() {
                script.start(object);
            }
        }
    }

    pub fn update(&mut self, delta_time: f32, input: &Input) {
        for slot in self.game_objects.iter_mut() {
            let GameObjectSlot { object, script, .. } = slot;

            // 1. 스크립트 갱신 (입력 처리, 속도 설정 등)
            if let Some(script) = script.as_mut() {
                script.update(object, UpdateContext::new(input, delta_time));
            }

            // 2. 속도 갱신
            object.y_velocity += GRAVITY * object.gravity_scale * delta_time;

            // 3. 위치 갱신
            object.x += object.x_velocity * delta_time;
            object.y += object.y_velocity * delta_time;
        }
    }
}
