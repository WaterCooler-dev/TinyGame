use std::fmt;
use std::ptr::null_mut;
use std::{ffi::c_void, mem::zeroed};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows_sys::Win32::{Foundation::HWND, Graphics::Gdi::*};

use crate::core::sprite::{Sprite, TileRect, TilemapSprite};

#[derive(Debug)]
pub enum RendererError {
    CreateDc,
    CreateDibSection,
}

impl fmt::Display for RendererError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::CreateDc => write!(f, "CreateCompatibleDC 실패"),
            Self::CreateDibSection => write!(f, "CreateDIBSection 실패"),
        }
    }
}

impl std::error::Error for RendererError {}

pub struct DrawProperties {
    pub x: i32,
    pub y: i32,
    pub scale_x: i32,
    pub scale_y: i32,
    pub pivot_x: i32,
    pub pivot_y: i32,
}

pub struct Renderer {
    mem_dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    width: usize,
    height: usize,

    // 창 크기의 최종 합성 버퍼 (레터박스 바 + 스케일된 게임 화면)
    screen_dc: HDC,
    screen_bmp: HBITMAP,
    screen_old: HGDIOBJ,
    screen_w: i32,
    screen_h: i32,
}

impl Renderer {
    pub fn new(width: usize, height: usize) -> Result<Self, RendererError> {
        // BITMAPINFO는 안전한 코드로 만들 수 있다 (zeroed만 unsafe)
        let mut bmi: BITMAPINFO = unsafe { zeroed() };
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = width as i32;
        bmi.bmiHeader.biHeight = -(height as i32); // top-down
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB as u32;

        // 1. DC 생성
        let mem_dc = unsafe { CreateCompatibleDC(null_mut()) };
        if mem_dc.is_null() {
            return Err(RendererError::CreateDc);
        }

        // 2. DIB Section 생성 (bits에 픽셀 메모리 포인터가 채워짐)
        let mut bits: *mut c_void = null_mut();
        let bmp =
            unsafe { CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0) };
        if bmp.is_null() || bits.is_null() {
            unsafe { DeleteDC(mem_dc) }; // 실패 시 이미 만든 DC 정리
            return Err(RendererError::CreateDibSection);
        }

        // 3. DC에 비트맵 선택 (기존 비트맵은 Drop에서 복구하려고 보관)
        let old = unsafe { SelectObject(mem_dc, bmp) };

        Ok(Self {
            mem_dc,
            bmp,
            old,
            bits: bits as *mut u32,
            width,
            height,
            screen_dc: null_mut(),
            screen_bmp: null_mut(),
            screen_old: null_mut(),
            screen_w: 0,
            screen_h: 0,
        })
    }

    fn pixels(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, self.width * self.height) }
    }

    pub fn clear(&mut self, color: u32) {
        self.pixels().fill(color);
    }

    pub fn draw_sprite(&mut self, sprite: &Sprite, config: DrawProperties) {
        // 0 이하의 배율은 그릴 게 없거나 정의되지 않으므로 건너뜀
        if config.scale_x <= 0 || config.scale_y <= 0 {
            return;
        }

        // 기준점도 확대된 크기만큼 빼야 확대해도 기준점이 (x, y)에 고정된다
        let left = config.x - config.pivot_x * config.scale_x;
        let top = config.y - config.pivot_y * config.scale_y;

        // 확대된 스프라이트가 화면에서 차지하는 크기
        let dw = sprite.w as i32 * config.scale_x;
        let dh = sprite.h as i32 * config.scale_y;

        // 화면 좌표계에서 직접 클리핑 (화면 안에 들어오는 구간만 남김)
        let x0 = left.max(0);
        let y0 = top.max(0);
        let x1 = (left + dw).min(self.width as i32);
        let y1 = (top + dh).min(self.height as i32);

        // 완전히 화면 밖이면 바로 종료
        if x0 >= x1 || y0 >= y1 {
            return;
        }

        // self.pixels()가 self를 가변으로 빌리므로, 필요한 값은 먼저 꺼내 둔다
        let stride = self.width;
        let pixels = self.pixels();

        for dy in y0..y1 {
            // 대상 행 → 소스 행. dy >= top이 보장되므로 음수가 되지 않는다
            let sy = ((dy - top) / config.scale_y) as usize;

            for dx in x0..x1 {
                // 대상 열 → 소스 열
                let sx = ((dx - left) / config.scale_x) as usize;

                let pixel = sprite.get_pixel(sx, sy);
                if pixel >> 24 == 0 {
                    continue; // 알파 0 = 투명
                }

                // 위에서 범위를 잘라 뒀으니 dx, dy는 항상 화면 안이라 as usize가 안전
                pixels[dy as usize * stride + dx as usize] = pixel;
            }
        }
    }

    pub fn draw_tile(
        &mut self,
        sprite_sheet: &TilemapSprite,
        tile: TileRect,
        config: DrawProperties,
    ) {
        // 0 이하의 배율은 그릴 게 없거나 정의되지 않으므로 건너뜀
        if config.scale_x <= 0 || config.scale_y <= 0 {
            return;
        }

        // 기준점도 확대된 크기만큼 빼야 확대해도 기준점이 (x, y)에 고정된다
        let left = config.x - config.pivot_x * config.scale_x;
        let top = config.y - config.pivot_y * config.scale_y;

        // 확대된 스프라이트가 화면에서 차지하는 크기
        let dw = tile.w as i32 * config.scale_x;
        let dh = tile.h as i32 * config.scale_y;

        // 화면 좌표계에서 직접 클리핑 (화면 안에 들어오는 구간만 남김)
        let x0 = left.max(0);
        let y0 = top.max(0);
        let x1 = (left + dw).min(self.width as i32);
        let y1 = (top + dh).min(self.height as i32);

        // 완전히 화면 밖이면 바로 종료
        if x0 >= x1 || y0 >= y1 {
            return;
        }

        // self.pixels()가 self를 가변으로 빌리므로, 필요한 값은 먼저 꺼내 둔다
        let stride = self.width;
        let pixels = self.pixels();

        for dy in y0..y1 {
            // 대상 행 → 소스 행. dy >= top이 보장되므로 음수가 되지 않는다
            let sy = tile.y + ((dy - top) / config.scale_y) as usize;

            for dx in x0..x1 {
                // 대상 열 → 소스 열
                let sx = tile.x + ((dx - left) / config.scale_x) as usize;

                let pixel = sprite_sheet.sprite.get_pixel(sx, sy);
                if pixel >> 24 == 0 {
                    continue; // 알파 0 = 투명
                }

                // 위에서 범위를 잘라 뒀으니 dx, dy는 항상 화면 안이라 as usize가 안전
                pixels[dy as usize * stride + dx as usize] = pixel;
            }
        }
    }

    /// 창 크기가 바뀔 때만 합성 버퍼를 (재)생성한다.
    fn ensure_screen_buffer(&mut self, hdc: HDC, w: i32, h: i32) {
        unsafe {
            if self.screen_dc.is_null() {
                self.screen_dc = CreateCompatibleDC(hdc);
            }

            if self.screen_bmp.is_null() || self.screen_w != w || self.screen_h != h {
                if !self.screen_bmp.is_null() {
                    SelectObject(self.screen_dc, self.screen_old);
                    DeleteObject(self.screen_bmp);
                }
                self.screen_bmp = CreateCompatibleBitmap(hdc, w, h);
                self.screen_old = SelectObject(self.screen_dc, self.screen_bmp);
                self.screen_w = w;
                self.screen_h = h;
            }
        }
    }

    pub fn present(&mut self, hwnd: HWND) {
        unsafe {
            let hdc = GetDC(hwnd);

            // 출력 크기 = 창의 클라이언트 영역 크기
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            let dst_w = rc.right - rc.left;
            let dst_h = rc.bottom - rc.top;

            // 최소화 등으로 크기가 0이면 StretchBlt가 실패하므로 건너뜀
            if dst_w > 0 && dst_h > 0 {
                // 1. 창 크기의 합성 버퍼 확보 (크기가 바뀔 때만 재생성)
                self.ensure_screen_buffer(hdc, dst_w, dst_h);

                // 2. 합성 버퍼 전체를 검은색으로 (레터박스 바)
                FillRect(self.screen_dc, &rc, GetStockObject(BLACK_BRUSH) as HBRUSH);

                // 3. 백버퍼(가상 해상도)의 비율을 유지하는 최대 배율과, 중앙에 놓일 뷰포트 계산
                let scale =
                    (dst_w as f32 / self.width as f32).min(dst_h as f32 / self.height as f32);
                let view_w = (self.width as f32 * scale).round() as i32;
                let view_h = (self.height as f32 * scale).round() as i32;
                let view_x = (dst_w - view_w) / 2;
                let view_y = (dst_h - view_h) / 2;

                // 4. 게임 화면을 뷰포트에 스케일해서 합성 버퍼에 올린다
                // 보간 없이 픽셀을 그대로 키워서 도트가 선명하게 보이게 함
                SetStretchBltMode(self.screen_dc, COLORONCOLOR as i32);
                GdiFlush();
                StretchBlt(
                    self.screen_dc,
                    view_x,
                    view_y,
                    view_w,
                    view_h, // 대상: 중앙 뷰포트
                    self.mem_dc,
                    0,
                    0,
                    self.width as i32,
                    self.height as i32, // 소스: 백버퍼 크기
                    SRCCOPY,
                );

                // 5. 완성된 프레임을 창에 한 번에 복사 (중간 상태가 보이지 않아 깜빡임 없음)
                BitBlt(hdc, 0, 0, dst_w, dst_h, self.screen_dc, 0, 0, SRCCOPY);
            }

            ReleaseDC(hwnd, hdc);
        }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            if !self.screen_bmp.is_null() {
                SelectObject(self.screen_dc, self.screen_old);
                DeleteObject(self.screen_bmp);
            }
            if !self.screen_dc.is_null() {
                DeleteDC(self.screen_dc);
            }
            SelectObject(self.mem_dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.mem_dc);
        }
    }
}

// pub fn render(&self, hwnd: HWND) {
//     unsafe {
//         let hdc: HDC = GetDC(hwnd);

//         // [추가] 창의 클라이언트 영역(테두리와 제목 표시줄을 뺀, 실제로 그려지는 영역) 크기.
//         // 창 크기가 바뀔 수 있으니 매 프레임 다시 읽는다.
//         let mut rc: RECT = zeroed();
//         GetClientRect(hwnd, &mut rc);
//         let cw = rc.right - rc.left;
//         let ch = rc.bottom - rc.top;

//         // [추가] 백버퍼: 화면(창)에 바로 그리지 않고, 메모리 위의 가짜 화면(mem_dc)에
//         // 먼저 전부 그린 뒤 마지막에 한 번만 창으로 복사한다.
//         // 창 DC에 직접 그리면 이전 프레임의 픽셀이 그대로 남아 잔상이 생기고,
//         // 지우고 그리는 과정이 화면에 보여서 깜빡이기도 한다.
//         let mem_dc = CreateCompatibleDC(hdc);
//         let bmp = CreateCompatibleBitmap(hdc, cw, ch);
//         // [추가] mem_dc는 비트맵을 선택해야 그릴 수 있다. 원래 선택돼 있던 기본 비트맵(old)은
//         // 정리할 때 되돌려 놓아야 하므로 반환값을 저장해 둔다.
//         let old = SelectObject(mem_dc, bmp);

//         // [추가] 배경 지우기: 이게 잔상을 없애는 핵심이다.
//         // 백버퍼는 한 번 그린 내용을 계속 들고 있으므로, 매 프레임 그리기 전에 먼저 칠해야 한다.
//         FillRect(mem_dc, &rc, GetStockObject(WHITE_BRUSH) as HBRUSH);

//         for object in self.game_objects.iter().rev() {
//             // StretchDIBits는 그리려는 비트맵의 가로 세로 크기를 필요로 한다. 즉 화면의 전체 사이즈가 아니다.
//             // 이로 인해 나는 64비트의 데이터만 넣었는데 800x600정도의 크기를 배열 범위 밖에 읽어서
//             // 쓰레기 픽셀이 섞이는 문제가 일어난다.
//             // 즉, 스프라이트의 가로 세로 크기를 사용하자

//             // 또한 BITMAPINFO 헤더는 "원본 픽셀 버퍼"의 실제 크기를 알려줘야 한다.
//             // 여기서 800x600처럼 화면 크기를 넣으면 GDI가 행 간격(stride)을 잘못 계산해서
//             // 배열 범위 밖을 읽어 쓰레기 픽셀이 섞인다.
//             let w = object.sprite.w as i32;
//             let h = object.sprite.h as i32;

//             let mut bmi: BITMAPINFO = zeroed();
//             bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
//             bmi.bmiHeader.biWidth = w;
//             // [추가] 음수 높이 = top-down. 배열의 첫 행이 화면의 맨 위가 된다.
//             // 양수로 두면 bottom-up이라 스프라이트가 위아래로 뒤집혀 보인다.
//             bmi.bmiHeader.biHeight = -h;
//             bmi.bmiHeader.biPlanes = 1;
//             // [추가] 32비트: 픽셀 하나가 u32 하나(메모리상 B,G,R,X 순서)
//             bmi.bmiHeader.biBitCount = 32;
//             bmi.bmiHeader.biCompression = BI_RGB as u32;

//             StretchDIBits(
//                 // [추가] 대상은 창 DC(hdc)가 아니라 백버퍼(mem_dc)
//                 mem_dc,
//                 // [추가] 화면에 그려질 위치(x, y)와 크기. w*10, h*10이므로 10배 확대되어 출력된다.
//                 object.x as i32,
//                 object.y as i32,
//                 w * 10,
//                 h * 10,
//                 // [추가] 원본 비트맵에서 가져올 영역(스프라이트 전체)
//                 0,
//                 0,
//                 w,
//                 h,
//                 object.sprite.pixels.as_ptr() as *const c_void,
//                 &bmi,
//                 DIB_RGB_COLORS,
//                 SRCCOPY,
//             );
//         }

//         // [추가] 완성된 화면을 창에 한 번에 복사. 사용자에게는 완성된 프레임만 보인다.
//         BitBlt(hdc, 0, 0, cw, ch, mem_dc, 0, 0, SRCCOPY);

//         // [추가] 정리: 만든 것의 역순으로 해제한다. GDI 핸들은 자동 해제되지 않으므로
//         // 빠뜨리면 프레임마다 핸들이 새서 결국 그리기가 실패한다.
//         SelectObject(mem_dc, old); // 비트맵을 선택 해제한 뒤에야 삭제할 수 있다
//         DeleteObject(bmp); // CreateCompatibleBitmap으로 만든 것 → DeleteObject
//         DeleteDC(mem_dc); // CreateCompatibleDC로 만든 것 → DeleteDC
//         ReleaseDC(hwnd, hdc); // GetDC로 얻은 것 → ReleaseDC
//     }
// }
