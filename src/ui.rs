/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 도감, 통계, 설정 창이 함께 쓰는 틀
 *
 * 창은 열 때 만들고 닫으면 모두 해제한다.
 */

// 도감, 통계, 설정 창이 완성되면 지운다
#![allow(dead_code)]

use crate::system::wide;
use std::{
    mem::zeroed,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{HiDpi::*, WindowsAndMessaging::*},
};

pub const BACK: COLORREF = rgb(0xFF, 0xFB, 0xF0);
pub const INK: COLORREF = rgb(0x3A, 0x24, 0x30);
pub const FAINT: COLORREF = rgb(0x8A, 0x7C, 0x80);
pub const ACCENT: COLORREF = rgb(0x1F, 0x8A, 0x84);

pub const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

/// 이 앱이 띄운 창
fn find(class: &str) -> Option<HWND> {
    unsafe {
        let window = FindWindowW(wide(class).as_ptr(), null());
        let mut pid = 0;
        GetWindowThreadProcessId(window, &mut pid);
        (!window.is_null() && pid == std::process::id()).then_some(window)
    }
}

/// 창을 닫는다. 열려 있었으면 참.
pub fn close(class: &str) -> bool {
    find(class).is_some_and(|w| unsafe { DestroyWindow(w) != 0 })
}

/// 창을 연다. 이미 열려 있으면 앞으로 가져온다. 크기는 96 DPI 기준 안쪽 크기다.
/// `with_app` 안에서 부르면 안 된다. 창을 만드는 동안 `proc`이 불리기 때문이다.
pub fn open(class: &str, title: &str, width: i32, height: i32, proc: WNDPROC) -> HWND {
    let old = find(class);
    let (class, title) = (wide(class), wide(title));
    unsafe {
        if let Some(old) = old {
            ShowWindow(old, SW_RESTORE);
            SetForegroundWindow(old);
            return old;
        }
        let instance = GetModuleHandleW(null());
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = proc;
        wc.hInstance = instance;
        wc.lpszClassName = class.as_ptr();
        wc.hIcon = LoadIconW(instance, 1 as _);
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        wc.hbrBackground = CreateSolidBrush(BACK);
        if RegisterClassW(&wc) == 0 {
            // 두 번째로 열 때는 이미 등록되어 있다
            DeleteObject(wc.hbrBackground);
        }
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
        let (mut area, mut p): (MONITORINFO, POINT) = (zeroed(), zeroed());
        GetCursorPos(&mut p);
        area.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(MonitorFromPoint(p, MONITOR_DEFAULTTOPRIMARY), &mut area);
        let work = area.rcWork;
        let (x, y) = (work.left, work.top);
        let window = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            class.as_ptr(),
            title.as_ptr(),
            style,
            x,
            y,
            1,
            1,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if window.is_null() {
            return window;
        }
        // 만든 뒤에야 그 모니터의 배율을 알 수 있다
        let mut r = RECT { left: 0, top: 0, right: px(window, width), bottom: px(window, height) };
        AdjustWindowRectExForDpi(&mut r, style, 0, WS_EX_CONTROLPARENT, GetDpiForWindow(window));
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let x = x + (work.right - work.left - w) / 2;
        let y = y + ((work.bottom - work.top - h) / 2).max(0);
        SetWindowPos(window, null_mut(), x, y, w, h, SWP_NOZORDER);
        ShowWindow(window, SW_SHOW);
        SetForegroundWindow(window);
        window
    }
}

/// 96 DPI 기준 길이를 이 창의 픽셀로 바꾼다.
pub fn px(window: HWND, n: i32) -> i32 {
    unsafe { n * GetDpiForWindow(window).max(96) as i32 / 96 }
}

/// 다 쓰면 `DeleteObject`로 지워야 한다.
pub fn font(window: HWND, size: i32, bold: bool) -> HFONT {
    let weight = if bold { FW_BOLD } else { FW_NORMAL } as i32;
    let (face, quality) = (wide("맑은 고딕"), CLEARTYPE_QUALITY as u32);
    unsafe { CreateFontW(-px(window, size), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, quality, 0, face.as_ptr()) }
}

/// 깜빡이지 않게 메모리에 그린 뒤 한 번에 옮긴다. 좌표는 모두 96 DPI 기준이다.
pub struct Painter {
    window: HWND,
    pub dc: HDC,
}

/// `WM_PAINT`에서 부른다.
pub fn paint(window: HWND, draw: impl FnOnce(&Painter)) {
    unsafe {
        let (mut ps, mut r): (PAINTSTRUCT, RECT) = (zeroed(), zeroed());
        let screen = BeginPaint(window, &mut ps);
        GetClientRect(window, &mut r);
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, r.right, r.bottom);
        let old = SelectObject(dc, bitmap);
        let back = CreateSolidBrush(BACK);
        FillRect(dc, &r, back);
        DeleteObject(back);
        SetBkMode(dc, TRANSPARENT as i32);
        draw(&Painter { window, dc });
        BitBlt(screen, 0, 0, r.right, r.bottom, dc, 0, 0, SRCCOPY);
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        EndPaint(window, &ps);
    }
}

impl Painter {
    pub fn rect(&self, (x, y, w, h): (i32, i32, i32, i32)) -> RECT {
        let p = |n| px(self.window, n);
        RECT { left: p(x), top: p(y), right: p(x + w), bottom: p(y + h) }
    }

    pub fn fill(&self, area: (i32, i32, i32, i32), color: COLORREF) {
        unsafe {
            let brush = CreateSolidBrush(color);
            FillRect(self.dc, &self.rect(area), brush);
            DeleteObject(brush);
        }
    }

    /// `align`은 `DT_LEFT`, `DT_CENTER`, `DT_RIGHT` 중 하나다. 세로로는 가운데에 놓는다.
    pub fn text(
        &self,
        text: &str,
        area: (i32, i32, i32, i32),
        size: i32,
        bold: bool,
        color: COLORREF,
        align: DRAW_TEXT_FORMAT,
    ) {
        unsafe {
            let font = font(self.window, size, bold);
            let old = SelectObject(self.dc, font);
            SetTextColor(self.dc, color);
            let format = align | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS;
            DrawTextW(self.dc, wide(text).as_ptr(), -1, &mut self.rect(area), format);
            SelectObject(self.dc, old);
            DeleteObject(font);
        }
    }

    /// 0xAARRGGBB 그림을 그린다. 알파가 0인 픽셀은 건너뛴다. `zoom`은 실제 픽셀 배율이다.
    pub fn image(&self, pixels: &[u32], width: usize, x: i32, y: i32, zoom: i32) {
        unsafe {
            let (w, h) = (width as i32, (pixels.len() / width) as i32);
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                ..zeroed()
            };
            let dc = CreateCompatibleDC(self.dc);
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if !bits.is_null() {
                std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u32, pixels.len());
                let old = SelectObject(dc, bitmap);
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: 255,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                let (x, y) = (px(self.window, x), px(self.window, y));
                GdiAlphaBlend(self.dc, x, y, w * zoom, h * zoom, dc, 0, 0, w, h, blend);
                SelectObject(dc, old);
                DeleteObject(bitmap);
            }
            DeleteDC(dc);
        }
    }
}

/*
 * Fixed: 24DEC2026
 * Purpose: 배율이 다른 모니터로 옮기면 창 크기를 맞춤
 * Expected Effect: Windows look the same size on every monitor
 */
/// 창마다 같은 처리. 직접 처리하지 않은 메시지를 넘긴다.
pub fn default(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        // Esc로 닫기
        if (msg == WM_KEYDOWN && wp == 0x1B) || (msg == WM_COMMAND && wp == IDCANCEL as usize) {
            DestroyWindow(window);
            return 0;
        }
        // 배율이 다른 모니터로 옮기면 크기를 맞춘다
        if msg == WM_DPICHANGED {
            let r = &*(lp as *const RECT);
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            SetWindowPos(window, null_mut(), r.left, r.top, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
            InvalidateRect(window, null(), 1);
            return 0;
        }
        DefWindowProcW(window, msg, wp, lp)
    }
}
