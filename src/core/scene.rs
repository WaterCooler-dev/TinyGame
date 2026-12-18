use crate::core::{
    game_object::GameObject, renderer::{DrawProperties, Renderer}, sprite::TileLayer,
};

#[derive(Default)]
pub struct Scene {
    game_objects: Vec<GameObject>,
    tile_layers: Vec<TileLayer>,
    pub background_color: u32,
}

impl Scene {
    pub fn add_object(&mut self, object: GameObject) {
        self.game_objects.push(object);
    }

    pub fn get_object(&mut self, index: usize) -> Option<&mut GameObject> {
        self.game_objects.get_mut(index)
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
                    let Some(rect) = tilemap.tileset.tile_rect(tilemap.tiles[index] as usize) else {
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

        for object in self.game_objects.iter().rev() {
            renderer.draw_sprite(
                &object.sprite,
                DrawProperties {
                    x: object.x as i32,
                    y: object.y as i32,
                    scale_x: object.scale_x as i32,
                    scale_y: object.scale_y as i32,
                    pivot_x: object.pivot_x,
                    pivot_y: object.pivot_y,
                },
            );
        }
    }

    pub fn update(&mut self, delta_time: f64) {
        for object in self.game_objects.iter_mut() {
            Self::calculate_velocity(object, delta_time);
        }
    }

    fn calculate_velocity(object: &mut GameObject, delta_time: f64) {
        // self가 impl 함수에 없으면 다른곳에서 못 쓴다!
        object.x += object.x_velocity * delta_time;
        object.y += object.y_velocity * delta_time;
    }
}
