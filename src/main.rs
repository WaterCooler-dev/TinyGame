use std::{
    time::{Duration, Instant},
    *,
};
use windows_sys::Win32::{
    Foundation::RECT,
    Graphics::Gdi::{BeginPaint, EndPaint, GetStockObject, HBRUSH, PAINTSTRUCT, WHITE_BRUSH},
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::{
        AdjustWindowRectEx, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW,
        DispatchMessageW, GWLP_USERDATA, GetWindowLongPtrW, IDC_ARROW, IDI_APPLICATION,
        LoadCursorW, LoadIconW, MINMAXINFO, MSG, PM_REMOVE, PeekMessageW, PostQuitMessage,
        RegisterClassExW, SW_SHOW, SetWindowLongPtrW, ShowWindow, TranslateMessage, WM_CREATE,
        WM_DESTROY, WM_ERASEBKGND, WM_GETMINMAXINFO, WM_PAINT, WM_QUIT, WNDCLASSEXW,
        WS_OVERLAPPEDWINDOW,
    },
};

use crate::core::{game_object::GameObject, renderer::Renderer, scene::Scene, sprite::Sprite};
use std::f64::consts::PI;

mod core;

/// 창 프로시저(WM_PAINT)와 메인 루프가 함께 접근하는 게임 상태.
struct AppState {
    scene: Scene,
    renderer: Renderer,
}

#[rustfmt::skip]
static TEST_DATA: [u32; 8 * 8] = [
    0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000,
    0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040,
    0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040,
    0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040,
    0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040,
    0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040,
    0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040,
    0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000
];

unsafe extern "system" fn window_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    message: u32,
    w_param: windows_sys::Win32::Foundation::WPARAM,
    l_param: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::Win32::Foundation::LRESULT {
    match message {
        WM_CREATE => {
            println!("TinyGame Debug Console Initialized!\n");
            0
        }
        WM_ERASEBKGND => 1, // 배경 지우기 생략 (흰색으로 덮여 깜빡이는 것을 방지)
        WM_PAINT => {
            // 메인 루프가 멈춰 있는 리사이즈 중에도 매 크기 변경마다 다시 그린다.
            unsafe {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                BeginPaint(hwnd, &mut ps);

                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
                if !ptr.is_null() {
                    let app = &mut *ptr;
                    app.scene.render(&mut app.renderer);
                    app.renderer.present(hwnd);
                }

                EndPaint(hwnd, &ps);
            }
            0
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        WM_GETMINMAXINFO => {
            let mmi = l_param as *mut MINMAXINFO;
            if !mmi.is_null() {
                unsafe {
                    // 클라이언트 영역이 정확히 800x600이 되도록 창 최소 크기를 보정
                    let mut rect = RECT {
                        left: 0,
                        top: 0,
                        right: 800,
                        bottom: 600,
                    };
                    AdjustWindowRectEx(&mut rect, WS_OVERLAPPEDWINDOW, 0, 0);
                    (*mmi).ptMinTrackSize.x = rect.right - rect.left;
                    (*mmi).ptMinTrackSize.y = rect.bottom - rect.top;
                }
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, message, w_param, l_param) },
    }
}

fn main() {
    unsafe {
        let instance = GetModuleHandleW(ptr::null());
        if instance.is_null() {
            eprintln!("GetModuleHandleW failed");
            return;
        }

        let window_class: Vec<u16> = wide_null("TinyGame");
        let window_title: Vec<u16> = wide_null("쿨러의 게임");

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: LoadIconW(ptr::null_mut(), IDI_APPLICATION),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: GetStockObject(WHITE_BRUSH) as HBRUSH,
            lpszMenuName: ptr::null(),
            lpszClassName: window_class.as_ptr(),
            hIconSm: LoadIconW(ptr::null_mut(), IDI_APPLICATION),
        };

        if RegisterClassExW(&wc) == 0 {
            eprintln!("RegisterClassW failed");
            return;
        }

        // 클라이언트 영역이 800x600이 되는 창 크기 계산
        let mut window_rect = RECT {
            left: 0,
            top: 0,
            right: 800,
            bottom: 600,
        };
        AdjustWindowRectEx(&mut window_rect, WS_OVERLAPPEDWINDOW, 0, 0);
        let window_w = window_rect.right - window_rect.left;
        let window_h = window_rect.bottom - window_rect.top;

        let hwnd = CreateWindowExW(
            0,
            window_class.as_ptr(),
            window_title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            window_w,
            window_h,
            ptr::null_mut(),
            ptr::null_mut(),
            instance,
            ptr::null(),
        );

        if hwnd.is_null() {
            eprintln!("CreateWindowExW failed");
            return;
        }

        let test_sprite: Sprite = Sprite {
            w: 8,
            h: 8,
            pivot_x: 4,
            pivot_y: 4,
            pixels: &TEST_DATA,
        };

        let test_gameobject: GameObject = GameObject {
            x: 20.0,
            y: 30.0,
            x_velocity: 0.0,
            y_velocity: 0.0,
            sprite: test_sprite,
        };

        let scale = 3;
        let (w, h) = (800 / scale, 600 / scale);
        let test_renderer: Renderer =
            Renderer::new(w, h).expect("렌더러를 생성하는 과정에서 문제가 발생했습니다.");

        let mut test_scene: Scene = Scene::default();
        test_scene.background_color = 0xFFFFFFFF;

        test_scene.add_object(test_gameobject);

        let mut app = AppState {
            scene: test_scene,
            renderer: test_renderer,
        };

        // 창 프로시저(WM_PAINT)가 렌더링할 수 있도록 상태 포인터를 user data에 저장
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, &mut app as *mut AppState as isize);

        ShowWindow(hwnd, SW_SHOW);

        let mut message = MSG::default();
        let mut last = Instant::now();

        'main: loop {
            // 1. 쌓인 메시지를 전부 처리 (메시지가 없으면 바로 빠져나옴)
            while PeekMessageW(&mut message, ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                if message.message == WM_QUIT {
                    break 'main;
                }
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }

            // 2. delta time
            let now = Instant::now();
            let dt = (now - last).as_secs_f32().min(0.25);
            last = now;

            app.scene.render(&mut app.renderer);
            app.renderer.present(hwnd);
            app.scene.get_object(0).unwrap().x += 0.01;
            app.scene.get_object(0).unwrap().y += 0.01;

            let _ = dt;

            // 4. 임시: CPU 100% 방지 (렌더링을 붙이면 DwmFlush 등으로 교체)
            thread::sleep(Duration::from_millis(1));
        }
    }
}

fn wide_null(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}
