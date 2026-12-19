use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    ffi::c_void,
    fmt,
    mem::{size_of, zeroed},
    ptr,
};

use windows_sys::Win32::{
    Foundation::{GetLastError, HWND, LPARAM, LRESULT, RECT, WPARAM},
    Graphics::{
        Dwm::DwmFlush,
        Gdi::{BeginPaint, EndPaint, GetStockObject, HBRUSH, PAINTSTRUCT, WHITE_BRUSH},
    },
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::{
        AdjustWindowRectEx, CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, CreateWindowExW,
        DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA, GetWindowLongPtrW,
        IDC_ARROW, IDI_APPLICATION, LoadCursorW, LoadIconW, MINMAXINFO, MSG, PM_REMOVE,
        PeekMessageW, PostQuitMessage, RegisterClassExW, SW_SHOW, SetWindowLongPtrW, ShowWindow,
        TranslateMessage, WM_DESTROY, WM_ERASEBKGND, WM_GETMINMAXINFO, WM_KEYDOWN, WM_KEYUP,
        WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEMOVE, WM_NCCREATE,
        WM_PAINT, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SIZE, WM_SYSKEYDOWN, WM_SYSKEYUP,
        WNDCLASSEXW, WS_OVERLAPPEDWINDOW,
    },
};

use super::renderer::Renderer;

const CLASS_NAME: &str = "TinyGameCore";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Default)]
pub struct Input {
    keys_down: HashSet<u32>,
    keys_pressed: HashSet<u32>,
    keys_released: HashSet<u32>,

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
    pub fn key_down(&self, vk: u32) -> bool {
        self.keys_down.contains(&vk)
    }

    pub fn key_pressed(&self, vk: u32) -> bool {
        self.keys_pressed.contains(&vk)
    }

    pub fn key_released(&self, vk: u32) -> bool {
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

    fn begin_frame(&mut self) {
        self.keys_pressed.clear();
        self.keys_released.clear();
        self.mouse_pressed.clear();
        self.mouse_released.clear();
        self.resized = false;
    }

    fn on_key_down(&mut self, vk: u32) {
        if self.keys_down.insert(vk) {
            self.keys_pressed.insert(vk);
        }
    }

    fn on_key_up(&mut self, vk: u32) {
        if self.keys_down.remove(&vk) {
            self.keys_released.insert(vk);
        }
    }

    fn on_mouse_move(&mut self, x: i32, y: i32) {
        self.mouse_x = x;
        self.mouse_y = y;
    }

    fn on_mouse_down(&mut self, button: MouseButton) {
        if self.mouse_down.insert(button) {
            self.mouse_pressed.insert(button);
        }
    }

    fn on_mouse_up(&mut self, button: MouseButton) {
        if self.mouse_down.remove(&button) {
            self.mouse_released.insert(button);
        }
    }

    fn on_resize(&mut self, width: i32, height: i32) {
        self.resized = true;
        self.client_width = width;
        self.client_height = height;
    }
}

pub struct WindowConfig {
    pub title: &'static str,
    pub client_width: i32,
    pub client_height: i32,
    pub min_client_width: i32,
    pub min_client_height: i32,
    pub render_scale: usize,
}

impl WindowConfig {
    pub fn new(title: &'static str, width: i32, height: i32, render_scale: usize) -> Self {
        Self {
            title,
            client_width: width,
            client_height: height,
            min_client_width: width,
            min_client_height: height,
            render_scale: render_scale,
        }
    }
}

#[derive(Debug)]
pub enum WindowError {
    ModuleHandle,
    RegisterClass(u32),
    CreateWindow(u32),
}

impl fmt::Display for WindowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ModuleHandle => write!(f, "GetModuleHandleW 실패"),
            Self::RegisterClass(code) => write!(f, "RegisterClassExW 실패 (code {code})"),
            Self::CreateWindow(code) => write!(f, "CreateWindowExW 실패 (code {code})"),
        }
    }
}

impl std::error::Error for WindowError {}

struct WindowState {
    input: RefCell<Input>,
    min_client_width: i32,
    min_client_height: i32,
    renderer: Cell<Option<*mut Renderer>>,
}

pub struct Window {
    hwnd: HWND,
    state: Box<WindowState>,
}

impl Window {
    pub fn new(config: &WindowConfig) -> Result<Self, WindowError> {
        unsafe {
            let instance = GetModuleHandleW(ptr::null());
            if instance.is_null() {
                return Err(WindowError::ModuleHandle);
            }

            let class_name = wide_null(CLASS_NAME);
            let title = wide_null(config.title);

            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(window_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: instance,
                hIcon: LoadIconW(ptr::null_mut(), IDI_APPLICATION),
                hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
                hbrBackground: GetStockObject(WHITE_BRUSH) as HBRUSH,
                lpszMenuName: ptr::null(),
                lpszClassName: class_name.as_ptr(),
                hIconSm: LoadIconW(ptr::null_mut(), IDI_APPLICATION),
            };

            if RegisterClassExW(&wc) == 0 {
                return Err(WindowError::RegisterClass(GetLastError()));
            }

            let mut window_rect = RECT {
                left: 0,
                top: 0,
                right: config.client_width,
                bottom: config.client_height,
            };
            AdjustWindowRectEx(&mut window_rect, WS_OVERLAPPEDWINDOW, 0, 0);

            let state = Box::new(WindowState {
                input: RefCell::new(Input {
                    client_width: config.client_width,
                    client_height: config.client_height,
                    ..Input::default()
                }),
                min_client_width: config.min_client_width,
                min_client_height: config.min_client_height,
                renderer: Cell::new(None),
            });

            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                window_rect.right - window_rect.left,
                window_rect.bottom - window_rect.top,
                ptr::null_mut(),
                ptr::null_mut(),
                instance,
                &*state as *const WindowState as *const c_void,
            );

            if hwnd.is_null() {
                return Err(WindowError::CreateWindow(GetLastError()));
            }

            ShowWindow(hwnd, SW_SHOW);

            Ok(Self { hwnd, state })
        }
    }

    pub fn input(&self) -> std::cell::Ref<'_, Input> {
        self.state.input.borrow()
    }

    pub fn set_renderer(&self, renderer: &mut Renderer) {
        self.state.renderer.set(Some(renderer as *mut Renderer));
    }

    pub fn present(&self, renderer: &mut Renderer) {
        renderer.present(self.hwnd);
    }

    pub fn pump_events(&self) -> bool {
        self.state.input.borrow_mut().begin_frame();

        let mut msg: MSG = unsafe { zeroed() };
        let mut running = true;

        unsafe {
            while PeekMessageW(&mut msg, ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    running = false;
                    break;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        running
    }

    pub fn wait_for_vsync(&self) {
        unsafe { DwmFlush() };
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
            DestroyWindow(self.hwnd);
        }
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    unsafe {
        match message {
            WM_NCCREATE => {
                let create_struct = l_param as *const CREATESTRUCTW;
                if !create_struct.is_null() {
                    let state = (*create_struct).lpCreateParams as *const WindowState;
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, state as isize);
                }
                1
            }
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                BeginPaint(hwnd, &mut ps);

                if let Some(state) = window_state(hwnd) {
                    if let Some(renderer) = state.renderer.get() {
                        (*renderer).present(hwnd);
                    }
                }

                EndPaint(hwnd, &ps);
                0
            }
            WM_GETMINMAXINFO => {
                if let Some(state) = window_state(hwnd) {
                    let mmi = l_param as *mut MINMAXINFO;
                    if !mmi.is_null() {
                        let mut rect = RECT {
                            left: 0,
                            top: 0,
                            right: state.min_client_width,
                            bottom: state.min_client_height,
                        };
                        AdjustWindowRectEx(&mut rect, WS_OVERLAPPEDWINDOW, 0, 0);
                        (*mmi).ptMinTrackSize.x = rect.right - rect.left;
                        (*mmi).ptMinTrackSize.y = rect.bottom - rect.top;
                    }
                }
                0
            }
            WM_SIZE => {
                if let Some(state) = window_state(hwnd) {
                    state
                        .input
                        .borrow_mut()
                        .on_resize(loword(l_param), hiword(l_param));
                }
                0
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                if let Some(state) = window_state(hwnd) {
                    state.input.borrow_mut().on_key_down(w_param as u32);
                }
                0
            }
            WM_KEYUP | WM_SYSKEYUP => {
                if let Some(state) = window_state(hwnd) {
                    state.input.borrow_mut().on_key_up(w_param as u32);
                }
                0
            }
            WM_MOUSEMOVE => {
                if let Some(state) = window_state(hwnd) {
                    state
                        .input
                        .borrow_mut()
                        .on_mouse_move(loword(l_param), hiword(l_param));
                }
                0
            }
            WM_LBUTTONDOWN => {
                if let Some(state) = window_state(hwnd) {
                    let mut input = state.input.borrow_mut();
                    input.on_mouse_move(loword(l_param), hiword(l_param));
                    input.on_mouse_down(MouseButton::Left);
                }
                0
            }
            WM_LBUTTONUP => {
                if let Some(state) = window_state(hwnd) {
                    let mut input = state.input.borrow_mut();
                    input.on_mouse_move(loword(l_param), hiword(l_param));
                    input.on_mouse_up(MouseButton::Left);
                }
                0
            }
            WM_RBUTTONDOWN => {
                if let Some(state) = window_state(hwnd) {
                    let mut input = state.input.borrow_mut();
                    input.on_mouse_move(loword(l_param), hiword(l_param));
                    input.on_mouse_down(MouseButton::Right);
                }
                0
            }
            WM_RBUTTONUP => {
                if let Some(state) = window_state(hwnd) {
                    let mut input = state.input.borrow_mut();
                    input.on_mouse_move(loword(l_param), hiword(l_param));
                    input.on_mouse_up(MouseButton::Right);
                }
                0
            }
            WM_MBUTTONDOWN => {
                if let Some(state) = window_state(hwnd) {
                    let mut input = state.input.borrow_mut();
                    input.on_mouse_move(loword(l_param), hiword(l_param));
                    input.on_mouse_down(MouseButton::Middle);
                }
                0
            }
            WM_MBUTTONUP => {
                if let Some(state) = window_state(hwnd) {
                    let mut input = state.input.borrow_mut();
                    input.on_mouse_move(loword(l_param), hiword(l_param));
                    input.on_mouse_up(MouseButton::Middle);
                }
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, message, w_param, l_param),
        }
    }
}

unsafe fn window_state(hwnd: HWND) -> Option<&'static WindowState> {
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const WindowState;
        if ptr.is_null() { None } else { Some(&*ptr) }
    }
}

fn loword(value: LPARAM) -> i32 {
    (value & 0xFFFF) as u16 as i16 as i32
}

fn hiword(value: LPARAM) -> i32 {
    ((value >> 16) & 0xFFFF) as u16 as i16 as i32
}

fn wide_null(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}
