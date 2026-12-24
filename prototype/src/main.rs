//! 메모리와 창 동작을 확인하는 시제품. 시간 기록은 하지 않는다.
//! 사용법: prototype.exe [배율 1~3] [자동 종료 초, 0이면 계속]
#![windows_subsystem = "windows"]

use std::{cell::RefCell, mem::{size_of, zeroed}, ptr::{null, null_mut}};
use windows_sys::Win32::{
    Foundation::*, Graphics::Gdi::*, System::{LibraryLoader::GetModuleHandleW, SystemInformation::GetTickCount},
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

const N: usize = 128;
const FRAMES: usize = 8;
static SHEET: &[u8] = include_bytes!("../../art/characters/dog/sprites.png");

struct App {
    sheet: Vec<u8>,
    palette: Vec<u32>,
    dc: HDC,
    bits: *mut u32,
    scale: usize,
    tick: usize,
    last_frame: usize,
    visible: bool,
    hover: bool,
}

thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });

/// PNG를 픽셀당 1바이트 색 번호와 팔레트로 바꿔 메모리를 1/4로 줄인다.
fn load() -> (Vec<u8>, Vec<u32>) {
    let mut r = png::Decoder::new(SHEET).read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size()];
    r.next_frame(&mut buf).unwrap();
    let mut palette = vec![0u32];
    let sheet = buf.chunks_exact(4).map(|p| {
        let c = if p[3] == 0 { 0 } else { u32::from_be_bytes([255, p[0], p[1], p[2]]) };
        palette.iter().position(|&x| x == c).unwrap_or_else(|| { palette.push(c); palette.len() - 1 }) as u8
    }).collect();
    (sheet, palette)
}

fn idle_ms() -> u32 {
    unsafe {
        let mut l = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        GetLastInputInfo(&mut l);
        GetTickCount().wrapping_sub(l.dwTime)
    }
}

unsafe fn draw(hwnd: HWND, a: &mut App) {
    // 60초 이상 입력이 없으면 걷기, 5분이 넘으면 잠자기
    let frame = match idle_ms() {
        0..=59_999 => a.tick % 4,
        60_000..=299_999 => 4 + (a.tick / 3) % 2,
        _ => 7,
    };
    let mut r: RECT = zeroed();
    let mut p: POINT = zeroed();
    GetWindowRect(hwnd, &mut r);
    GetCursorPos(&mut p);
    let hover = PtInRect(&r, p) != 0;
    if frame == a.last_frame && hover == a.hover { return; }
    a.last_frame = frame;
    a.hover = hover;
    let w = N * a.scale;
    let out = std::slice::from_raw_parts_mut(a.bits, w * w);
    for y in 0..w {
        for x in 0..w {
            let i = a.sheet[(y / a.scale) * N * FRAMES + frame * N + x / a.scale];
            out[y * w + x] = a.palette[i as usize];
        }
    }
    let size = SIZE { cx: w as i32, cy: w as i32 };
    let src = POINT { x: 0, y: 0 };
    // 마우스를 올리면 반투명해진다: 클릭 통과 상태에서도 감지되는지 확인용
    let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: if hover { 110 } else { 255 }, AlphaFormat: AC_SRC_ALPHA as u8 };
    UpdateLayeredWindow(hwnd, null_mut(), null(), &size, a.dc, &src, 0, &blend, ULW_ALPHA);
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER if wp == 1 => APP.with_borrow_mut(|a| if let Some(a) = a { a.tick += 1; draw(hwnd, a) }),
        WM_TIMER => { DestroyWindow(hwnd); }
        WM_HOTKEY => APP.with_borrow_mut(|a| if let Some(a) = a {
            a.visible = !a.visible;
            if a.visible { SetTimer(hwnd, 1, 125, None); } else { KillTimer(hwnd, 1); }
            ShowWindow(hwnd, if a.visible { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }),
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

fn main() {
    let mut args = std::env::args().skip(1).map(|s| s.parse::<u32>().unwrap_or(0));
    let scale = args.next().unwrap_or(1).clamp(1, 3) as usize;
    let secs = args.next().unwrap_or(0);
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let inst = GetModuleHandleW(null());
        let class: Vec<u16> = "wt-prototype\0".encode_utf16().collect();
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(proc);
        wc.hInstance = inst;
        wc.lpszClassName = class.as_ptr();
        RegisterClassW(&wc);
        let w = (N * scale) as i32;
        let mut area: RECT = zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut _ as _, 0);
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class.as_ptr(), class.as_ptr(), WS_POPUP, area.right - w - 24, area.bottom - w, w, w,
            null_mut(), null_mut(), inst, null(),
        );
        if hwnd.is_null() { std::process::exit(2); }
        let mut bi: BITMAPINFO = zeroed();
        bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -w, biPlanes: 1, biBitCount: 32, ..zeroed() };
        let mut bits = null_mut();
        let dc = CreateCompatibleDC(null_mut());
        SelectObject(dc, CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0));
        if bits.is_null() { std::process::exit(3); }
        let (sheet, palette) = load();
        let mut app = App { sheet, palette, dc, bits: bits as _, scale, tick: 0, last_frame: usize::MAX, visible: true, hover: false };
        draw(hwnd, &mut app);
        APP.set(Some(app));
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetTimer(hwnd, 1, 125, None);
        if secs > 0 { SetTimer(hwnd, 2, secs * 1000, None); }
        // 핫키를 다른 앱이 쓰고 있으면 그냥 없이 동작한다
        RegisterHotKey(hwnd, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, b'D' as u32);
        let mut m: MSG = zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 { DispatchMessageW(&m); }
    }
}
