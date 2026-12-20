use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// 윈도우 메시지로부터 갱신되는 입력 상태.
///
/// `Window::pump_events()`가 끝난 뒤 `window.input()`으로 읽는다.
/// `pressed`/`released`/`resized`는 프레임 시작 시 초기화되고,
/// `down`/마우스 위치/클라이언트 크기는 프레임을 넘어 유지된다.
///
/// # 사용 예
///
/// ```text
/// const VK_LEFT: u16 = 0x25;
/// const VK_RIGHT: u16 = 0x27;
/// const VK_SPACE: u16 = 0x20;
///
/// fn update(&mut self, dt: f32, input: &Input) {
///     // 누르고 있는 동안 계속 true
///     if input.key_down(VK_RIGHT) {
///         // 오른쪽으로 이동
///     }
///
///     // 누른 그 프레임만 true
///     if input.key_pressed(VK_SPACE) {
///         // 점프
///     }
///
///     // 뗀 그 프레임만 true
///     if input.key_released(VK_SPACE) {
///         // 점프 키 해제 처리
///     }
///
///     if input.mouse_pressed(MouseButton::Left) {
///         let (x, y) = input.mouse_position();
///         // 클릭 처리
///     }
///
///     if input.resized() {
///         let (w, h) = input.client_size();
///         // 리사이즈 처리
///     }
/// }
/// ```
#[derive(Default)]
pub struct Input {
    keys_down: HashSet<u16>,
    keys_pressed: HashSet<u16>,
    keys_released: HashSet<u16>,

    mouse_x: i32,
    mouse_y: i32,
    mouse_down: HashSet<MouseButton>,
    mouse_pressed: HashSet<MouseButton>,
    mouse_released: HashSet<MouseButton>,

    resized: bool,
    client_width: i32,
    client_height: i32,
}

impl Input {
    pub(super) fn new(client_width: i32, client_height: i32) -> Self {
        Self {
            client_width,
            client_height,
            ..Self::default()
        }
    }

    pub fn key_down(&self, vk: u16) -> bool {
        self.keys_down.contains(&vk)
    }

    pub fn key_pressed(&self, vk: u16) -> bool {
        self.keys_pressed.contains(&vk)
    }

    pub fn key_released(&self, vk: u16) -> bool {
        self.keys_released.contains(&vk)
    }

    pub fn mouse_position(&self) -> (i32, i32) {
        (self.mouse_x, self.mouse_y)
    }

    pub fn mouse_down(&self, button: MouseButton) -> bool {
        self.mouse_down.contains(&button)
    }

    pub fn mouse_pressed(&self, button: MouseButton) -> bool {
        self.mouse_pressed.contains(&button)
    }

    pub fn mouse_released(&self, button: MouseButton) -> bool {
        self.mouse_released.contains(&button)
    }

    pub fn resized(&self) -> bool {
        self.resized
    }

    pub fn client_size(&self) -> (i32, i32) {
        (self.client_width, self.client_height)
    }

    pub(super) fn begin_frame(&mut self) {
        self.keys_pressed.clear();
        self.keys_released.clear();
        self.mouse_pressed.clear();
        self.mouse_released.clear();
        self.resized = false;
    }

    pub(super) fn on_key_down(&mut self, vk: u16) {
        if self.keys_down.insert(vk) {
            self.keys_pressed.insert(vk);
        }
    }

    pub(super) fn on_key_up(&mut self, vk: u16) {
        if self.keys_down.remove(&vk) {
            self.keys_released.insert(vk);
        }
    }

    pub(super) fn on_mouse_move(&mut self, x: i32, y: i32) {
        self.mouse_x = x;
        self.mouse_y = y;
    }

    pub(super) fn on_mouse_down(&mut self, button: MouseButton) {
        if self.mouse_down.insert(button) {
            self.mouse_pressed.insert(button);
        }
    }

    pub(super) fn on_mouse_up(&mut self, button: MouseButton) {
        if self.mouse_down.remove(&button) {
            self.mouse_released.insert(button);
        }
    }

    pub(super) fn on_resize(&mut self, width: i32, height: i32) {
        self.resized = true;
        self.client_width = width;
        self.client_height = height;
    }
}
