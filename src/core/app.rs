use std::{fmt, time::Instant};

use super::{
    input::Input,
    renderer::{Renderer, RendererError},
    scene::Scene,
    window::{Window, WindowConfig, WindowError},
};

pub struct App {
    scene: Scene,
    renderer: Renderer,
    config: WindowConfig,
}

impl App {
    pub fn new(scene: Scene, config: WindowConfig) -> Result<Self, AppError> {
        let scale = config.render_scale;
        let renderer = Renderer::new(
            (config.client_width / scale as i32) as usize,
            (config.client_height / scale as i32) as usize,
        )?;

        Ok(Self {
            scene,
            renderer,
            config,
        })
    }

    pub fn run(mut self) -> Result<(), AppError> {
        let window = Window::new(&self.config)?;
        window.set_renderer(&mut self.renderer);

        self.scene.start();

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
        self.scene.update(dt, input);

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

    fn get_scene(&mut self) -> &mut Scene {
        &mut self.scene
    }

    fn change_scene(&mut self, scene: Scene) {
        self.scene = scene;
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
