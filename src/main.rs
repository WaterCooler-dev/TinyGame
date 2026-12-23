mod assets;
mod core;

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_DOWN, VK_LEFT, VK_RIGHT, VK_UP};

use crate::{
    assets::tilemaps::TEST_MAP_PROPS,
    core::{
        app::App,
        game_object::GameObject,
        scene::Scene,
        script::{Script, UpdateContext},
        sprite::Sprite,
        tilemap::TileLayer,
        window::WindowConfig,
    },
};
use crate::{
    assets::{
        image::{TEST_DATA, TILE_SHEET_DATA},
        tilemaps::{MAP_COLS, MAP_ROWS, TEST_MAP},
    },
    core::tilemap::TilemapSprite,
};

struct PlayerScript {
    pub speed: f32,
}

impl Script for PlayerScript {
    fn update(&mut self, obj: &mut GameObject, ctx: UpdateContext) {
        let mut x_dir = 0.0;
        let mut y_dir = 0.0;

        if ctx.input.key_down(VK_LEFT) {
            x_dir -= 1.0;
        }
        if ctx.input.key_down(VK_RIGHT) {
            x_dir += 1.0;
        }
        if ctx.input.key_down(VK_UP) {
            y_dir -= 1.0
        }
        if ctx.input.key_down(VK_DOWN) {
            y_dir += 1.0;
        }

        obj.x_velocity = x_dir * self.speed;
        obj.y_velocity = y_dir * self.speed;
    }
}

fn main() {
    let config = WindowConfig::new("작은 게임", 800, 600, 3);

    let test_sprite = Sprite {
        w: 8,
        h: 8,
        pixels: &TEST_DATA,
    };

    let test_gameobject = GameObject {
        x: 30.0,
        y: 30.0,
        pivot_x: 4,
        pivot_y: 4,
        scale_x: 1.0,
        scale_y: 1.0,
        x_velocity: 0.0,
        y_velocity: 0.0,
        gravity_scale: 0.0,
        sprite: test_sprite,
        collider: Some(core::collider::Collider {
            w: 8.0,
            h: 8.0,
            offset_x: -4.0,
            offset_y: -4.0,
        }),
    };

    pub static TEST_TILESET: TilemapSprite = TilemapSprite {
        sprite: Sprite {
            w: 16,
            h: 16,
            pixels: &TILE_SHEET_DATA,
        },
        tile_scale_x: 8,
        tile_scale_y: 8,
    };

    let test_tilemap = TileLayer {
        tileset: &TEST_TILESET,
        tiles: TEST_MAP.to_vec(),
        props: TEST_MAP_PROPS.to_vec(),
        cols: MAP_COLS,
        rows: MAP_ROWS,
        scale: 1.0,
    };

    let mut scene = Scene::default();
    scene.background_color = 0xFF000000;
    scene.add_scripted_object(test_gameobject, PlayerScript { speed: 100.0 });
    scene.add_tilemap(test_tilemap);

    if let Err(e) = App::new(scene, config).and_then(App::run) {
        eprintln!("{e}");
    }
}
