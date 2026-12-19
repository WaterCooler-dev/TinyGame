use std::{fmt, time::Instant};

use crate::assets::{
    image::TEST_DATA,
    tilemaps::{MAP_COLS, MAP_ROWS, TEST_MAP, TEST_TILESET},
};

use super::{
    game_object::GameObject,
    renderer::{Renderer, RendererError},
    scene::Scene,
    sprite::{Sprite, TileLayer},
    window::{Input, Window, WindowConfig, WindowError},
};

pub struct App {
    scene: Scene,
    renderer: Renderer,
    config: WindowConfig,
}

impl App {
    pub fn new(config: WindowConfig) -> Result<Self, AppError> {
        let test_sprite = Sprite {
            w: 8,
            h: 8,
            pixels: &TEST_DATA,
        };

        let test_gameobject = GameObject {
            x: 200.0,
            y: 30.0,
            pivot_x: 4,
            pivot_y: 4,
            scale_x: 1.0,
            scale_y: 1.0,
            x_velocity: 0.0,
            y_velocity: 0.0,
            gravity_scale: 1.0,
            sprite: test_sprite,
        };

        let test_tilemap = TileLayer {
            tileset: &TEST_TILESET,
            tiles: TEST_MAP.to_vec(),
            cols: MAP_COLS,
            rows: MAP_ROWS,
        };

        //TODO: 스프라이트 타일맵 렌더러 씬 전부 main.rs로 빼서 core의 기능만 남기기

        let scale = config.render_scale;
        let renderer = Renderer::new(
            (config.client_width / scale as i32) as usize,
            (config.client_height / scale as i32) as usize,
        )?;

        let mut scene = Scene::default();
        scene.background_color = 0xFF000000;
        scene.add_object(test_gameobject);
        scene.add_tilemap(test_tilemap);

        Ok(Self {
            scene,
            renderer,
            config,
        })
    }

    pub fn run(mut self) -> Result<(), AppError> {
        let window = Window::new(&self.config)?;
        window.set_renderer(&mut self.renderer);

        let mut last = Instant::now();

        while window.pump_events() {
            let now = Instant::now();
            let dt = (now - last).as_secs_f32().min(0.25);
            last = now;

            let input = window.input();
            self.update(dt, &input);

            self.paint(&window);
            window.wait_for_vsync();
        }

        Ok(())
    }

    fn update(&mut self, dt: f32, input: &Input) {
        self.scene.update(dt);

        // 입력 API 사용 예시. 실제 게임 로직으로 교체하면 된다.
        if input.resized() {
            let (w, h) = input.client_size();
            println!("창 크기 변경: {w}x{h}");
        }
    }

    fn paint(&mut self, window: &Window) {
        self.scene.render(&mut self.renderer);
        window.present(&mut self.renderer);
    }
}

#[derive(Debug)]
pub enum AppError {
    Renderer(RendererError),
    Window(WindowError),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Renderer(e) => write!(f, "렌더러 오류: {e}"),
            Self::Window(e) => write!(f, "창 오류: {e}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<RendererError> for AppError {
    fn from(e: RendererError) -> Self {
        Self::Renderer(e)
    }
}

impl From<WindowError> for AppError {
    fn from(e: WindowError) -> Self {
        Self::Window(e)
    }
}
