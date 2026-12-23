use crate::core::{
    collider::Aabb,
    game_object::GameObject,
    input::Input,
    renderer::{DrawProperties, Renderer},
    script::{Script, UpdateContext},
    tilemap::{SOLID, TileLayer},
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

    fn find_slot(&mut self, id: u32) -> Option<&GameObjectSlot> {
        self.game_objects.iter().find(|e| e.id == id)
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
                    let tile = tilemap.tiles[index];
                    index += 1;
                    let Some(rect) = tilemap.tileset.tile_rect(tile as usize) else {
                        continue;
                    };

                    let scale = tilemap.scale;

                    renderer.draw_tile(
                        tilemap.tileset,
                        rect,
                        DrawProperties {
                            x: (tilemap.tileset.tile_scale_x * h) as f32 * scale,
                            y: (tilemap.tileset.tile_scale_y * v) as f32 * scale,
                            scale_x: scale,
                            scale_y: scale,
                            pivot_x: 0,
                            pivot_y: 0,
                        },
                    );
                }
            }
        }

        for slot in self.game_objects.iter().rev() {
            renderer.draw_sprite(
                &slot.object.sprite,
                DrawProperties {
                    x: slot.object.x,
                    y: slot.object.y,
                    scale_x: slot.object.scale_x,
                    scale_y: slot.object.scale_y,
                    pivot_x: slot.object.pivot_x,
                    pivot_y: slot.object.pivot_y,
                },
            );
        }
    }

    fn notify_collision(&mut self, a: usize, b: usize) {
        self.call_collision(a, b); // a의 스크립트에 "b와 부딪혔다"
        self.call_collision(b, a); // b의 스크립트에 "a와 부딪혔다"
    }

    fn call_collision(&mut self, id: usize, other: usize) {
        if id == other {
            return;
        }

        // 한 Vec에서 &mut 하나와 & 하나를 동시에 얻으려면 둘로 쪼갠다
        let (me_slot, other_slot) = if id < other {
            let (left, right) = self.game_objects.split_at_mut(other as usize);
            (&mut left[id], &right[0])
        } else {
            let (left, right) = self.game_objects.split_at_mut(id as usize);
            (&mut right[0], &left[other])
        };

        let other_id = other_slot.id;
        let GameObjectSlot { object, script, .. } = me_slot;
        if let Some(script) = script.as_mut() {
            script.on_collision(object, &other_slot.object, other_id);
        }
    }

    fn push_out_x(layer: &TileLayer, b: &Aabb, vx: f32) -> Option<f32> {
        let tw = layer.tileset.tile_scale_x as f32 * layer.scale;
        let (c0, r0) = layer.world_to_tile(b.x, b.y);
        let (c1, r1) = layer.world_to_tile(b.x + b.w - 0.001, b.y + b.h - 0.001); // 경계에 닿기만 한 건 제외
        for r in r0..=r1 {
            for c in c0..=c1 {
                if layer.props_at(c, r) == SOLID {
                    return Some(if vx > 0.0 {
                        c as f32 * tw - (b.x + b.w) // 오른쪽으로 가다 막힘: 타일 왼쪽 면에 붙임
                    } else {
                        (c + 1) as f32 * tw - b.x // 왼쪽으로 가다 막힘: 타일 오른쪽 면에 붙임
                    });
                }
            }
        }
        None
    }

    fn push_out_y(layer: &TileLayer, b: &Aabb, vy: f32) -> Option<f32> {
        let th = layer.tileset.tile_scale_y as f32 * layer.scale;
        let (c0, r0) = layer.world_to_tile(b.x, b.y);
        let (c1, r1) = layer.world_to_tile(b.x + b.w - 0.001, b.y + b.h - 0.001); // 경계에 닿기만 한 건 제외
        for r in r0..=r1 {
            for c in c0..=c1 {
                if layer.props_at(c, r) == SOLID {
                    return Some(if vy > 0.0 {
                        r as f32 * th - (b.y + b.h)
                    } else {
                        (r + 1) as f32 * th - b.y
                    });
                }
            }
        }
        None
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
        // 1. 스크립트 갱신 + 속도 갱신 (각 오브젝트가 자기 자신만 건드림)
        for slot in self.game_objects.iter_mut() {
            let GameObjectSlot { object, script, .. } = slot;

            if let Some(script) = script.as_mut() {
                script.update(object, UpdateContext::new(input, delta_time));
            }
            object.y_velocity += GRAVITY * object.gravity_scale * delta_time;
        }

        // 2. 위치 갱신 (이후 타일 충돌 해결도 여기에 들어감)
        for slot in self.game_objects.iter_mut() {
            let object = &mut slot.object;

            object.x += object.x_velocity * delta_time;
            if let Some(b) = object.aabb() {
                if let Some(fix) = Self::push_out_x(&self.tile_layers[0], &b, object.x_velocity) {
                    object.x += fix;
                    object.x_velocity = 0.0;
                }
            }

            object.y += object.y_velocity * delta_time;
            if let Some(b) = object.aabb() {
                if let Some(fix) = Self::push_out_y(&self.tile_layers[0], &b, object.y_velocity) {
                    object.y += fix;
                    object.y_velocity = 0.0;
                }
            }
        }

        // 3. 오브젝트 간 충돌 검출 (모두 이동한 뒤, 한 번만, 읽기 전용)
        let mut contacts: Vec<(usize, usize)> = Vec::new();
        for i in 0..self.game_objects.len() {
            for j in (i + 1)..self.game_objects.len() {
                if let (Some(a), Some(b)) = (
                    self.game_objects[i].object.aabb(),
                    self.game_objects[j].object.aabb(),
                ) {
                    if a.overlaps(&b) {
                        contacts.push((i, j));
                    }
                }
            }
        }

        // 4. 충돌 통지 (검출이 끝난 뒤에 스크립트를 호출)
        for (a, b) in contacts {
            self.notify_collision(a, b);
        }
    }
}
