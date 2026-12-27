/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 도감, 통계, 설정, 알림 창이 함께 쓰는 틀
 *
 * 창은 열 때 만들고 닫으면 모두 해제한다.
 */

use crate::{system::wide, with_app};
use pawmill::{
    lang,
    skin::{Color, Colors},
};
use std::{
    cell::Cell,
    mem::{transmute, zeroed},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::*,
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

// 창에서는 색이 맡은 일만 적는다. 실제 색은 그릴 때 지금 스킨에서 고른다.
pub const BACK: Color = Color::Back;
pub const INK: Color = Color::Ink;
pub const FAINT: Color = Color::Faint;
pub const ACCENT: Color = Color::Accent;
/// 카드의 바탕과 테두리
pub const PAPER: Color = Color::Paper;
pub const LINE: Color = Color::Line;

thread_local! {
    /// 지금 스킨의 색
    static COLORS: Cell<Colors> = const { Cell::new(Colors::PAPER) };
    /// 버튼과 입력 칸을 Windows가 그리게 둘지. 기본 스킨과 고대비 모드에서 참이다.
    static NATIVE: Cell<bool> = const { Cell::new(true) };
    /// `reopen`이 닫은 창의 자리
    static PLACE: Cell<Option<WINDOWPLACEMENT>> = const { Cell::new(None) };
}

/// 96 DPI 기준 (왼쪽, 위, 너비, 높이)
pub type Area = (i32, i32, i32, i32);

/// 앞으로 그릴 색을 정한다. 바뀌었으면 참. 이미 열린 창은 `reopen`으로 다시 열어야 한다.
pub fn set_colors(colors: Colors, high_contrast: bool) -> bool {
    let native = high_contrast || colors == Colors::PAPER;
    let was = (COLORS.replace(colors), NATIVE.replace(native));
    was != (colors, native)
}

/// 지금 스킨에서 이 일을 맡은 색(0xRRGGBB)
pub fn rgb(color: Color) -> u32 {
    COLORS.get().get(color)
}

/// `rgb`를 Windows에 넘기는 순서로 바꾼 것
pub fn native(color: Color) -> COLORREF {
    rgb(color).swap_bytes() >> 8
}

/// `WM_CTLCOLOR*`에 답할 바탕. 지우지 않아도 된다.
pub fn brush(dc: HDC, color: Color) -> LRESULT {
    unsafe {
        SetBkColor(dc, native(color));
        SetDCBrushColor(dc, native(color));
        GetStockObject(DC_BRUSH) as LRESULT
    }
}

/*
 * Fixed: 24DEC2026
 * Purpose: 따로 실행한 다른 총총(그림 미리보기 등)의 같은 창이 앞에 있어도 건너뛰고 찾음
 * Expected Effect: A window can always be found even while a preview shows the same one
 */
/// 이 프로세스가 띄운 창
pub fn find(class: &str) -> Option<HWND> {
    let class = wide(class);
    let mut window = null_mut();
    loop {
        let mut pid = 0;
        unsafe {
            window = FindWindowExW(null_mut(), window, class.as_ptr(), null());
            GetWindowThreadProcessId(window, &mut pid);
        }
        if window.is_null() || pid == std::process::id() {
            return (!window.is_null()).then_some(window);
        }
    }
}

/// 열려 있으면 앞으로 가져온다.
pub fn front(class: &str) {
    if let Some(window) = find(class) {
        unsafe { SetForegroundWindow(window) };
    }
}

/// 언어나 스킨이 바뀌었을 때 창을 닫고 같은 자리에 다시 연다. 다른 앱을 쓰는 중이면 앞으로 나오지 않는다.
pub fn reopen(class: &str, open: fn()) {
    let Some(window) = find(class) else { return };
    unsafe {
        let mut place: WINDOWPLACEMENT = zeroed();
        place.length = size_of::<WINDOWPLACEMENT>() as u32;
        GetWindowPlacement(window, &mut place);
        let front = GetForegroundWindow() == window;
        place.showCmd = match place.showCmd as SHOW_WINDOW_CMD {
            SW_SHOWMINIMIZED => SW_SHOWMINNOACTIVE,
            _ if front => SW_SHOWNORMAL,
            _ => SW_SHOWNOACTIVATE,
        } as u32;
        DestroyWindow(window);
        PLACE.set(Some(place));
        open();
        PLACE.set(None);
    }
}

/*
 * Fixed: 24DEC2026
 * Purpose: 창을 만드는 일과 크기를 맞추는 일을 나눠 알림 창도 함께 쓰고, 스킨을 바꿔 다시 열 때는 있던 자리에 둠
 * Expected Effect: Dialogs share the same look and scaling as every other window, and changing the skin never moves a window or steals focus
 */
/// 창을 연다. 이미 열려 있으면 앞으로 가져온다. 크기는 96 DPI 기준 안쪽 크기다.
/// `with_app` 안에서 부르면 안 된다. 창을 만드는 동안 `proc`이 불리기 때문이다.
pub fn open(class: &str, title: &str, width: i32, height: i32, proc: WNDPROC) -> HWND {
    let old = find(class);
    unsafe {
        if let Some(old) = old {
            ShowWindow(old, SW_RESTORE);
            SetForegroundWindow(old);
            return old;
        }
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
        let window = create(class, title, style, null_mut(), proc);
        if !window.is_null() {
            fit(window, style, width, height, null_mut());
            if let Some(place) = PLACE.take() {
                SetWindowPlacement(window, &place);
                return window;
            }
            ShowWindow(window, SW_SHOW);
            SetForegroundWindow(window);
        }
        window
    }
}

/// 보이지 않는 창을 만든다. `owner`가 없으면 마우스가 있는 모니터에 둔다.
pub fn create(class: &str, title: &str, style: u32, owner: HWND, proc: WNDPROC) -> HWND {
    let (class, title) = (wide(class), wide(title));
    unsafe {
        let instance = GetModuleHandleW(null());
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = proc;
        wc.hInstance = instance;
        wc.lpszClassName = class.as_ptr();
        wc.hIcon = LoadIconW(instance, 1 as _);
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        wc.hbrBackground = CreateSolidBrush(native(BACK));
        // 두 번째로 열 때는 이미 등록되어 있으므로 그사이 바뀌었을 바탕색만 갈아 끼운다
        let again = RegisterClassW(&wc) == 0;
        let (mut r, mut p): (RECT, POINT) = (zeroed(), zeroed());
        GetCursorPos(&mut p);
        let mut monitor = MonitorFromPoint(p, MONITOR_DEFAULTTOPRIMARY);
        if !owner.is_null() {
            monitor = MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST);
        }
        r = work_area(monitor).unwrap_or(r);
        let (ex, none) = (WS_EX_CONTROLPARENT, null_mut());
        let window = CreateWindowExW(
            ex,
            class.as_ptr(),
            title.as_ptr(),
            style,
            r.left,
            r.top,
            1,
            1,
            owner,
            none,
            instance,
            null(),
        );
        if again {
            let new = wc.hbrBackground;
            let old = if window.is_null() {
                new
            } else {
                SetClassLongPtrW(window, GCLP_HBRBACKGROUND, new as isize) as _
            };
            DeleteObject(old);
        }
        if !window.is_null() && !NATIVE.get() {
            paint_title(window);
        }
        window
    }
}

/// 이름으로 찾은 DLL 함수. 창을 그리느라 Windows가 이미 올려 둔 DLL이라 메모리가 늘지 않는다.
unsafe fn function(dll: *const u16, name: &std::ffi::CStr) -> FARPROC {
    GetProcAddress(LoadLibraryW(dll), name.as_ptr() as _)
}

/// 제목 표시줄을 스킨에 맞춘다. 색은 Windows 11부터, 어두운 모양은 Windows 10부터 바뀐다.
unsafe fn paint_title(window: HWND) {
    type Set = unsafe extern "system" fn(HWND, u32, *const u32, u32) -> i32;
    let Some(set) = function(windows_sys::w!("dwmapi.dll"), c"DwmSetWindowAttribute") else { return };
    let set = transmute::<unsafe extern "system" fn() -> isize, Set>(set);
    // 어두운 모양, 테두리, 바탕, 글자
    let values =
        [(20, COLORS.get().dark() as u32), (34, native(LINE)), (35, native(BACK)), (36, native(INK))];
    for (key, value) in values {
        set(window, key, &value, 4);
    }
}

/// 스크롤 막대를 어둡게 한다.
unsafe fn darken(control: HWND) {
    type Set = unsafe extern "system" fn(HWND, *const u16, *const u16) -> i32;
    let Some(set) = function(windows_sys::w!("uxtheme.dll"), c"SetWindowTheme") else { return };
    let set = transmute::<unsafe extern "system" fn() -> isize, Set>(set);
    set(control, windows_sys::w!("DarkMode_Explorer"), null());
}

fn work_area(monitor: HMONITOR) -> Option<RECT> {
    unsafe {
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        (GetMonitorInfoW(monitor, &mut info) != 0).then_some(info.rcWork)
    }
}

/// 안쪽 크기를 맞추고 `owner`의 가운데에, 없으면 모니터 가운데에 둔다.
/// 만든 뒤에야 그 모니터의 배율을 알 수 있어 따로 한다.
pub fn fit(window: HWND, style: u32, width: i32, height: i32, owner: HWND) {
    unsafe {
        let mut r = RECT { left: 0, top: 0, right: px(window, width), bottom: px(window, height) };
        AdjustWindowRectExForDpi(&mut r, style, 0, WS_EX_CONTROLPARENT, GetDpiForWindow(window));
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let Some(work) = work_area(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST)) else { return };
        let mut around = work;
        // 최소화한 창은 화면 밖에 있다
        if !owner.is_null() && IsIconic(owner) == 0 {
            GetWindowRect(owner, &mut around);
        }
        let x = around.left + (around.right - around.left - w) / 2;
        let y = around.top + (around.bottom - around.top - h) / 2;
        let x = x.min(work.right - w).max(work.left);
        let y = y.min(work.bottom - h).max(work.top);
        SetWindowPos(window, null_mut(), x, y, w, h, SWP_NOZORDER);
    }
}

/// 메시지 하나를 처리한다. 이 틀로 만든 창에서는 Tab과 Enter로 움직일 수 있게 한다.
pub fn dispatch(msg: &MSG) {
    unsafe {
        let root = GetAncestor(msg.hwnd, GA_ROOT);
        let ours = !root.is_null() && GetWindowLongPtrW(root, GWL_EXSTYLE) as u32 & WS_EX_CONTROLPARENT != 0;
        if ours && IsDialogMessageW(root, msg) != 0 {
            return;
        }
        TranslateMessage(msg);
        DispatchMessageW(msg);
    }
}

/// 96 DPI 기준 길이를 이 창의 픽셀로 바꾼다.
pub fn px(window: HWND, n: i32) -> i32 {
    unsafe { n * GetDpiForWindow(window).max(96) as i32 / 96 }
}

/// `px`의 반대. 글이 잘리지 않게 올림한다.
fn units(window: HWND, pixels: i32) -> i32 {
    let scale = px(window, 96);
    (pixels * 96 + scale - 1) / scale
}

fn rect(window: HWND, (x, y, w, h): Area) -> RECT {
    let p = |n| px(window, n);
    RECT { left: p(x), top: p(y), right: p(x + w), bottom: p(y + h) }
}

/*
 * Fixed: 24DEC2026
 * Purpose: 기본이 아닌 스킨에서는 버튼, 입력 칸, 목록, 스크롤 막대도 스킨의 색으로 그림
 * Expected Effect: Controls match the skin in every window, while keyboard use and screen readers work as before
 */
/// 표준 컨트롤을 만든다. 자리와 글꼴은 배율이 바뀌면 `default`가 맞추고, 창을 닫으면 모두 사라진다.
/// 입력 칸이나 목록 바로 앞에 `STATIC`을 만들면 화면 읽기 프로그램이 그 글을 이름으로 읽는다.
pub fn child(window: HWND, class: &str, text: &str, style: u32, id: i32, area: Area) -> HWND {
    let edge = if matches!(class, "EDIT" | "LISTBOX") { WS_EX_CLIENTEDGE } else { 0 };
    let skinned = !NATIVE.get();
    let own = match class {
        "COMBOBOX" if skinned => CBS_OWNERDRAWFIXED | CBS_HASSTRINGS,
        "LISTBOX" if skinned => LBS_OWNERDRAWFIXED | LBS_HASSTRINGS,
        _ => 0,
    };
    let (kind, style) = (class, style | own as u32);
    let (class, text) = (wide(class), wide(text));
    let (style, id) = (WS_CHILD | WS_VISIBLE | style, id as isize as _);
    unsafe {
        let none = null_mut();
        let c =
            CreateWindowExW(edge, class.as_ptr(), text.as_ptr(), style, 0, 0, 0, 0, window, id, none, null());
        if skinned && matches!(kind, "EDIT" | "LISTBOX" | "COMBOBOX") {
            SetWindowLongPtrW(c, GWLP_WNDPROC, control_proc as *const () as isize);
        }
        if skinned && COLORS.get().dark() {
            match kind {
                "LISTBOX" | "SCROLLBAR" => darken(c),
                "COMBOBOX" => darken(combo(c).list),
                _ => {}
            }
        }
        place(c, area);
        dress(window, c);
        c
    }
}

/// 글꼴과, 글꼴을 따라가지 않는 줄 높이를 정한다. 배율이 바뀌면 다시 부른다.
unsafe fn dress(window: HWND, control: HWND) {
    SendMessageW(control, WM_SETFONT, base_font(window) as usize, 1);
    if GetWindowLongPtrW(control, GWL_STYLE) as u32 & CBS_OWNERDRAWFIXED as u32 != 0 && is_combo(control) {
        SendMessageW(control, CB_SETITEMHEIGHT, 0, px(window, 20) as isize);
    }
}

unsafe fn is_combo(control: HWND) -> bool {
    let mut class = [0u16; 9];
    let n = GetClassNameW(control, class.as_mut_ptr(), 9) as usize;
    String::from_utf16_lossy(&class[..n]).eq_ignore_ascii_case("ComboBox")
}

/// `child`로 만든 컨트롤을 옮긴다.
pub fn place(child: HWND, area: Area) {
    unsafe {
        let r = rect(child, area);
        SetWindowPos(
            child,
            null_mut(),
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        // 배율이 바뀌면 다시 계산할 수 있게 원래 자리를 적어 둔다
        let (x, y, w, h) = area;
        let packed = [x, y, w, h].iter().rev().fold(0u64, |n, &v| n << 16 | v as u16 as u64);
        SetWindowLongPtrW(child, GWLP_USERDATA, packed as isize);
    }
}

/// 컨트롤이 함께 쓰는 글꼴. 창에 적어 두고 창이 사라질 때 지운다.
fn base_font(window: HWND) -> HFONT {
    unsafe {
        let old = GetWindowLongPtrW(window, GWLP_USERDATA) as HFONT;
        if !old.is_null() {
            return old;
        }
        let new = font(window, 13, false);
        SetWindowLongPtrW(window, GWLP_USERDATA, new as isize);
        new
    }
}

fn drop_font(window: HWND) {
    unsafe { DeleteObject(SetWindowLongPtrW(window, GWLP_USERDATA, 0) as HFONT) };
}

pub fn text(control: HWND) -> String {
    unsafe {
        let mut buf = vec![0; GetWindowTextLengthW(control) as usize + 1];
        let n = GetWindowTextW(control, buf.as_mut_ptr(), buf.len() as i32);
        String::from_utf16_lossy(&buf[..n as usize])
    }
}

pub fn set_text(control: HWND, text: &str) {
    unsafe { SetWindowTextW(control, wide(text).as_ptr()) };
}

/// 컨트롤을 켜거나 끈다. 초점이 있는 채로 끄면 키보드로 나올 수 없으므로 `next`로 먼저 옮긴다.
pub fn enable(window: HWND, id: i32, on: bool, next: i32) {
    unsafe {
        let control = GetDlgItem(window, id);
        if !on && GetFocus() == control {
            SetFocus(GetDlgItem(window, next));
        }
        EnableWindow(control, on as i32);
    }
}

/*
 * Fixed: 24DEC2026
 * Purpose: 화면 언어에 맞는 글꼴을 씀
 * Expected Effect: Every language is drawn with its own Windows font
 */
/*
 * Fixed: 27DEC2026
 * Purpose: 창 없이 그림 파일에 쓸 때는 색이 번지지 않는 글자를 씀
 * Expected Effect: Text in saved pictures has no colored edges on any screen
 */
/// 다 쓰면 `DeleteObject`로 지워야 한다.
pub fn font(window: HWND, size: i32, bold: bool) -> HFONT {
    let weight = if bold { FW_BOLD } else { FW_NORMAL } as i32;
    let face = wide(lang::now().font());
    let quality = if window.is_null() { ANTIALIASED_QUALITY } else { CLEARTYPE_QUALITY } as u32;
    unsafe { CreateFontW(-px(window, size), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, quality, 0, face.as_ptr()) }
}

/// 줄을 바꿔 가며 쓸 때의 규칙. 한글도 낱말 사이에서만 줄을 바꾸고, 긴 경로는 칸에 맞춰 자른다.
const LINES: DRAW_TEXT_FORMAT = DT_WORDBREAK | DT_EDITCONTROL | DT_NOFULLWIDTHCHARBREAK | DT_NOPREFIX;

/// 너비를 `width`로 제한했을 때 글이 차지하는 크기. 모두 96 DPI 기준이다.
pub fn text_size(window: HWND, text: &str, width: i32, size: i32, bold: bool) -> (i32, i32) {
    unsafe {
        let dc = GetDC(window);
        let font = font(window, size, bold);
        let old = SelectObject(dc, font);
        let mut r = rect(window, (0, 0, width, 0));
        DrawTextW(dc, wide(text).as_ptr(), -1, &mut r, LINES | DT_CALCRECT);
        SelectObject(dc, old);
        DeleteObject(font);
        ReleaseDC(window, dc);
        (units(window, r.right), units(window, r.bottom))
    }
}

/*
 * Fixed: 24DEC2026
 * Purpose: 색을 바로 받지 않고 역할로 받아 지금 스킨의 색으로 그림
 * Expected Effect: Every window follows the chosen skin without changing how it draws
 */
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
        let back = CreateSolidBrush(native(BACK));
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

/// 창 없이 `w`x`h` 픽셀 그림에 그린다. 픽셀은 0x??RRGGBB이고, 만들지 못하면 `None`이다.
pub fn picture(w: i32, h: i32, draw: impl FnOnce(&Painter)) -> Option<Vec<u32>> {
    unsafe {
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            ..zeroed()
        };
        let dc = CreateCompatibleDC(null_mut());
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        let pixels = (!bits.is_null()).then(|| {
            let old = SelectObject(dc, bitmap);
            SetBkMode(dc, TRANSPARENT as i32);
            // 창이 없으면 `px`는 길이를 그대로 돌려준다
            let painter = Painter { window: null_mut(), dc };
            painter.fill((0, 0, w, h), BACK);
            draw(&painter);
            GdiFlush();
            let pixels = std::slice::from_raw_parts(bits as *const u32, (w * h) as usize).to_vec();
            SelectObject(dc, old);
            DeleteObject(bitmap);
            pixels
        });
        DeleteDC(dc);
        pixels
    }
}

/// 펼치는 칸의 구조(`COMBOBOXINFO`)
#[repr(C)]
struct Combo {
    size: u32,
    text: RECT,
    button: RECT,
    state: u32,
    _control: HWND,
    _item: HWND,
    list: HWND,
}

unsafe fn combo(control: HWND) -> Combo {
    let mut info: Combo = zeroed();
    info.size = size_of::<Combo>() as u32;
    SendMessageW(control, CB_GETCOMBOBOXINFO, 0, &mut info as *mut Combo as LPARAM);
    info
}

unsafe fn fill(dc: HDC, r: &RECT, color: Color) {
    let brush = CreateSolidBrush(native(color));
    FillRect(dc, r, brush);
    DeleteObject(brush);
}

/// 입력 칸처럼 아래쪽만 진한 테두리. 초점이 있으면 강조색으로 두껍게 그린다.
unsafe fn border(dc: HDC, r: &RECT, focused: bool, unit: i32) {
    let (line, under) = if focused { (ACCENT, ACCENT) } else { (LINE, FAINT) };
    let t = if focused { 2 * unit } else { unit };
    fill(dc, &RECT { bottom: r.top + unit, ..*r }, line);
    fill(dc, &RECT { right: r.left + unit, ..*r }, line);
    fill(dc, &RECT { left: r.right - unit, ..*r }, line);
    fill(dc, &RECT { top: r.bottom - t, ..*r }, under);
}

/// 스킨을 입힌 입력 칸, 목록, 펼치는 칸. 하는 일은 그대로 두고 보이는 것만 바꾼다.
/// 창 함수를 따로 바꾼 컨트롤도 나머지 메시지를 여기로 넘긴다.
pub unsafe extern "system" fn control_proc(control: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let original = transmute::<usize, WNDPROC>(GetClassLongPtrW(control, GCLP_WNDPROC));
    let call = || CallWindowProcW(original, control, msg, wp, lp);
    if NATIVE.get() {
        return call();
    }
    let edged = GetWindowLongPtrW(control, GWL_EXSTYLE) as u32 & WS_EX_CLIENTEDGE != 0;
    if !edged {
        // 테두리가 없으면 펼치는 칸이거나 창이 직접 그리는 목록이다
        if !is_combo(control) {
            return call();
        }
        return match msg {
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                paint_combo(control, BeginPaint(control, &mut ps));
                EndPaint(control, &ps);
                0
            }
            WM_PRINTCLIENT => {
                paint_combo(control, wp as HDC);
                0
            }
            WM_ERASEBKGND => 1,
            // Windows가 `WM_PAINT` 없이 바로 그리는 때가 있다
            WM_SETFOCUS | WM_KILLFOCUS | WM_ENABLE | CB_SETCURSEL | CB_SHOWDROPDOWN => {
                let result = call();
                InvalidateRect(control, null(), 0);
                result
            }
            _ => call(),
        };
    }
    const WM_MOUSELEAVE: u32 = 0x2A3;
    let result = call();
    // 초점이나 마우스가 오가면 Windows가 자기 테두리를 다시 그린다
    if matches!(msg, WM_NCPAINT | WM_SETFOCUS | WM_KILLFOCUS | WM_ENABLE | WM_MOUSEMOVE | WM_MOUSELEAVE) {
        let dc = GetWindowDC(control);
        let mut r: RECT = zeroed();
        GetWindowRect(control, &mut r);
        let r = RECT { left: 0, top: 0, right: r.right - r.left, bottom: r.bottom - r.top };
        let (parent, unit) = (GetParent(control), px(control, 1));
        let edge = GetSystemMetricsForDpi(SM_CXEDGE, GetDpiForWindow(control)).max(2);
        // 테두리 안쪽은 칸의 바탕색으로 메운다
        let still = GetWindowLongPtrW(control, GWL_STYLE) as u32 & (WS_DISABLED | ES_READONLY as u32) != 0;
        let kind = if still { WM_CTLCOLORSTATIC } else { WM_CTLCOLOREDIT };
        let brush = SendMessageW(parent, kind, dc as usize, control as isize);
        ExcludeClipRect(dc, edge, edge, r.right - edge, r.bottom - edge);
        FillRect(dc, &r, brush as HBRUSH);
        border(dc, &r, GetFocus() == control, unit);
        ReleaseDC(control, dc);
    }
    result
}

unsafe fn paint_combo(control: HWND, screen: HDC) {
    let (info, unit) = (combo(control), px(control, 1));
    let mut r: RECT = zeroed();
    GetClientRect(control, &mut r);
    let dc = CreateCompatibleDC(screen);
    let bitmap = CreateCompatibleBitmap(screen, r.right, r.bottom);
    let old = SelectObject(dc, bitmap);
    SetBkMode(dc, TRANSPARENT as i32);
    let on = IsWindowEnabled(control) != 0;
    fill(dc, &r, if on { PAPER } else { BACK });
    border(dc, &r, GetFocus() == control, unit);

    let font = SelectObject(dc, SendMessageW(control, WM_GETFONT, 0, 0) as HFONT);
    SetTextColor(dc, native(if on { INK } else { FAINT }));
    let mut at = info.text;
    at.left += ROW_INDENT * unit;
    let format = DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS;
    DrawTextW(dc, wide(&text(control)).as_ptr(), -1, &mut at, format);
    SelectObject(dc, font);

    let (x, y) = ((info.button.left + info.button.right) / 2, (r.top + r.bottom) / 2);
    let n = px(control, 4);
    stroke(dc, FAINT, unit, &[(x - n, y - n / 2), (x, y + n / 2), (x + n + 1, y - n / 2 - 1)]);
    BitBlt(screen, 0, 0, r.right, r.bottom, dc, 0, 0, SRCCOPY);
    SelectObject(dc, old);
    DeleteObject(bitmap);
    DeleteDC(dc);
}

unsafe fn stroke(dc: HDC, color: Color, width: i32, points: &[(i32, i32)]) {
    let pen = CreatePen(PS_SOLID, width, native(color));
    let old = SelectObject(dc, pen);
    let points: Vec<_> = points.iter().map(|&(x, y)| POINT { x, y }).collect();
    Polyline(dc, points.as_ptr(), points.len() as i32);
    SelectObject(dc, old);
    DeleteObject(pen);
}

/// 버튼이 그리기 전에 보내는 `NMCUSTOMDRAW`
#[repr(C)]
struct Draw {
    control: HWND,
    _id: usize,
    code: u32,
    /// 머리말의 크기를 8의 배수로 맞추는 빈자리
    _gap: u32,
    _stage: u32,
    dc: HDC,
    rect: RECT,
    _item: usize,
    state: u32,
    _data: LPARAM,
}

/// 버튼, 체크 상자, 라디오를 스킨의 색으로 그린다. 종류는 그대로라서 화면 읽기 프로그램은 전처럼 읽는다.
unsafe fn paint_button(window: HWND, d: &Draw) {
    let has = |bit: u32| d.state & bit != 0;
    let (pressed, off, hot) = (has(1), has(2 | 4), has(0x40));
    let hidden = SendMessageW(d.control, WM_QUERYUISTATE, 0, 0) as u32;
    let focused = GetFocus() == d.control;
    let style = GetWindowLongPtrW(d.control, GWL_STYLE) as i32 & BS_TYPEMASK;
    let ink = if off { FAINT } else { INK };
    let keys = if hidden & UISF_HIDEACCEL != 0 { DT_HIDEPREFIX } else { 0 };
    let format = DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | keys;
    let (r, unit, text) = (d.rect, px(window, 1), wide(&text(d.control)));
    let p = Painter { window, dc: d.dc };
    SetBkMode(d.dc, TRANSPARENT as i32);
    let font = SelectObject(d.dc, base_font(window));
    SetTextColor(d.dc, native(ink));
    fill(d.dc, &r, BACK);
    if !matches!(style, BS_AUTOCHECKBOX | BS_AUTORADIOBUTTON) {
        let area = (0, 0, units(window, r.right - r.left), units(window, r.bottom - r.top));
        let (t, line) = match focused {
            true if hidden & UISF_HIDEFOCUS == 0 => (2 * unit, ACCENT),
            true => (unit, ACCENT),
            false if hot && !off => (unit, FAINT),
            false => (unit, LINE),
        };
        let back = if off {
            BACK
        } else if pressed {
            LINE
        } else {
            PAPER
        };
        p.frame(area, 0, t, line, back);
        DrawTextW(d.dc, text.as_ptr(), -1, &mut { r }, format | DT_CENTER);
    } else {
        let on = SendMessageW(d.control, BM_GETCHECK, 0, 0) != 0;
        let n = px(window, 13);
        let (x, y) = (r.left, (r.top + r.bottom - n) / 2);
        let back = if on && !off {
            ACCENT
        } else if pressed {
            LINE
        } else {
            PAPER
        };
        let line = if on && !off || hot && !off { ACCENT } else { FAINT };
        let pen = SelectObject(d.dc, CreatePen(PS_SOLID, unit, native(line)));
        let brush = SelectObject(d.dc, CreateSolidBrush(native(back)));
        let mark = if off { FAINT } else { PAPER };
        if style == BS_AUTORADIOBUTTON {
            Ellipse(d.dc, x, y, x + n, y + n);
            if on {
                let k = n * 3 / 10;
                let dot = CreateSolidBrush(native(mark));
                DeleteObject(SelectObject(d.dc, dot));
                DeleteObject(SelectObject(d.dc, CreatePen(PS_SOLID, unit, native(mark))));
                Ellipse(d.dc, x + k, y + k, x + n - k, y + n - k);
            }
        } else {
            RoundRect(d.dc, x, y, x + n, y + n, n / 4, n / 4);
            if on {
                let at = |a: i32, b: i32| (x + n * a / 26, y + n * b / 26);
                stroke(d.dc, mark, (n / 9).max(1), &[at(6, 13), at(11, 18), at(20, 8)]);
            }
        }
        DeleteObject(SelectObject(d.dc, brush));
        DeleteObject(SelectObject(d.dc, pen));
        let mut at = RECT { left: x + n + px(window, 4), ..r };
        DrawTextW(d.dc, text.as_ptr(), -1, &mut at, format);
        if focused && hidden & UISF_HIDEFOCUS == 0 {
            DrawTextW(d.dc, text.as_ptr(), -1, &mut at, DT_SINGLELINE | DT_CALCRECT);
            let h = at.bottom - at.top;
            let top = (r.top + r.bottom - h) / 2;
            let ring = RECT {
                left: at.left - unit,
                top,
                right: (at.right + 2 * unit).min(r.right),
                bottom: top + h,
            };
            SetTextColor(d.dc, native(INK));
            SetBkColor(d.dc, native(BACK));
            DrawFocusRect(d.dc, &ring);
        }
    }
    SelectObject(d.dc, font);
}

/// 목록에서 글이 시작되는 자리와, 탭 다음 글이 놓이는 자리
const ROW_INDENT: i32 = 3;
const ROW_TAB: i32 = 183;

/// Windows가 그리던 목록의 한 줄
fn paint_row(p: &Painter, item: &Item) {
    let area @ (_, _, w, h) = item.area(p.window);
    p.fill(area, if item.selected() { Color::Picked } else { PAPER });
    let (get, size) = match item.kind {
        COMBO => (CB_GETLBTEXT, CB_GETLBTEXTLEN),
        _ => (LB_GETTEXT, LB_GETTEXTLEN),
    };
    let text = unsafe {
        let n = SendMessageW(item.control, size, item.row as usize, 0).max(0) as usize;
        let mut buf = vec![0u16; n + 1];
        SendMessageW(item.control, get, item.row as usize, buf.as_mut_ptr() as isize);
        String::from_utf16_lossy(&buf[..n])
    };
    let (first, second) = text.split_once('\t').unwrap_or((&text, ""));
    p.text(first, (ROW_INDENT, 0, w - ROW_INDENT, h), 13, false, INK, DT_LEFT);
    p.text(second, (ROW_TAB, 0, w - ROW_TAB, h), 13, false, INK, DT_LEFT);
}

/// `Item`의 종류에서 펼치는 칸
const COMBO: u32 = 3;

/// 컨트롤이 그려 달라고 보내는 `DRAWITEMSTRUCT`. 이것만 쓰려고 windows-sys를 더 켜지 않는다.
#[repr(C)]
pub struct Item {
    kind: u32,
    pub id: u32,
    /// 목록에서 몇 번째 줄인지
    pub row: u32,
    _action: u32,
    state: u32,
    pub control: HWND,
    dc: HDC,
    rect: RECT,
    _data: usize,
}

impl Item {
    pub fn selected(&self) -> bool {
        self.state & 1 != 0
    }

    /// 그릴 범위. 왼쪽 위가 (0, 0)이다.
    pub fn area(&self, window: HWND) -> Area {
        (
            0,
            0,
            units(window, self.rect.right - self.rect.left),
            units(window, self.rect.bottom - self.rect.top),
        )
    }
}

/// `WM_DRAWITEM`에서 부른다. 펼치는 칸은 여기서 알아서 그리므로 `draw`가 불리지 않는다. 좌표는 그릴 줄이나 컨트롤의 왼쪽 위가 기준이다. 초점 표시는 알아서 그린다.
pub fn paint_item(window: HWND, lp: LPARAM, draw: impl FnOnce(&Painter, &Item)) {
    const FOCUS: u32 = 0x10;
    const HIDE_FOCUS: u32 = 0x200;
    unsafe {
        let item = &*(lp as *const Item);
        let old = SaveDC(item.dc);
        SetBkMode(item.dc, TRANSPARENT as i32);
        OffsetViewportOrgEx(item.dc, item.rect.left, item.rect.top, null_mut());
        let painter = Painter { window, dc: item.dc };
        match item.kind {
            COMBO => paint_row(&painter, item),
            _ => draw(&painter, item),
        }
        RestoreDC(item.dc, old);
        if item.state & (FOCUS | HIDE_FOCUS) == FOCUS {
            DrawFocusRect(item.dc, &item.rect);
        }
    }
}

impl Painter {
    pub fn rect(&self, area: Area) -> RECT {
        rect(self.window, area)
    }

    pub fn fill(&self, area: Area, color: Color) {
        unsafe {
            let brush = CreateSolidBrush(native(color));
            FillRect(self.dc, &self.rect(area), brush);
            DeleteObject(brush);
        }
    }

    /// `area` 밖으로 나가는 것은 그리지 않는다.
    pub fn clip(&self, area: Area, draw: impl FnOnce()) {
        let r = self.rect(area);
        unsafe {
            let old = SaveDC(self.dc);
            IntersectClipRect(self.dc, r.left, r.top, r.right, r.bottom);
            draw();
            RestoreDC(self.dc, old);
        }
    }

    /// 모서리를 깎은 상자. 두께가 고르도록 실제 픽셀로 계산한다. `grow`는 바깥으로 키울 길이, `t`는 두께다.
    pub fn frame(&self, area: Area, grow: i32, t: i32, line: Color, fill: Color) {
        self.frame_rgb(area, grow, t, rgb(line), rgb(fill));
    }

    /// 견본처럼 다른 스킨의 색(0xRRGGBB)으로 그리는 `frame`
    pub fn frame_rgb(&self, area: Area, grow: i32, t: i32, line: u32, fill: u32) {
        let r = self.rect(area);
        let paint = |dx: i32, dy: i32, color: u32| unsafe {
            let r = RECT {
                left: r.left - grow + dx,
                top: r.top - grow + dy,
                right: r.right + grow - dx,
                bottom: r.bottom + grow - dy,
            };
            let brush = CreateSolidBrush(color.swap_bytes() >> 8);
            FillRect(self.dc, &r, brush);
            DeleteObject(brush);
        };
        paint(t, 0, line);
        paint(0, t, line);
        paint(t, t, fill);
    }

    /// `align`은 `DT_LEFT`, `DT_CENTER`, `DT_RIGHT` 중 하나다. 세로로는 가운데에 놓는다.
    pub fn text(&self, text: &str, area: Area, size: i32, bold: bool, color: Color, align: DRAW_TEXT_FORMAT) {
        unsafe {
            let font = font(self.window, size, bold);
            let old = SelectObject(self.dc, font);
            SetTextColor(self.dc, native(color));
            let format = align | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS;
            DrawTextW(self.dc, wide(text).as_ptr(), -1, &mut self.rect(area), format);
            SelectObject(self.dc, old);
            DeleteObject(font);
        }
    }

    /// 여러 줄로 쓴다. 높이는 `text_size`로 잰다.
    pub fn lines(&self, text: &str, area: Area, size: i32, bold: bool, color: Color) {
        unsafe {
            let font = font(self.window, size, bold);
            let old = SelectObject(self.dc, font);
            SetTextColor(self.dc, native(color));
            DrawTextW(self.dc, wide(text).as_ptr(), -1, &mut self.rect(area), LINES);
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
 * Purpose: 배율이 다른 모니터로 옮기면 창과 컨트롤 크기를 맞추고, 다른 앱에 다녀오거나 최소화했다 되돌려도 초점을 되돌리고, 닫으면 메모리를 돌려줌. 글과 바탕은 지금 스킨의 색을 씀
 * Expected Effect: Windows look the same on every monitor, keyboard users never lose their place, closed windows leave no memory behind, and backgrounds follow the skin
 */
/// 창마다 같은 처리. 직접 처리하지 않은 메시지를 넘긴다.
pub fn default(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let focus = windows_sys::w!("focus");
    let remember = || unsafe {
        let now = GetFocus();
        if IsChild(window, now) != 0 {
            SetPropW(window, focus, now);
        }
    };
    unsafe {
        match msg {
            // Esc로 닫기
            WM_KEYDOWN if wp == VK_ESCAPE as usize => {
                DestroyWindow(window);
                return 0;
            }
            WM_COMMAND if wp == IDCANCEL as usize => {
                DestroyWindow(window);
                return 0;
            }
            WM_DPICHANGED => {
                let r = &*(lp as *const RECT);
                let (w, h) = (r.right - r.left, r.bottom - r.top);
                SetWindowPos(window, null_mut(), r.left, r.top, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
                drop_font(window);
                let mut child = GetWindow(window, GW_CHILD);
                while !child.is_null() {
                    let at = GetWindowLongPtrW(child, GWLP_USERDATA);
                    let n = |i: isize| (at >> (16 * i)) as i16 as i32;
                    place(child, (n(0), n(1), n(2), n(3)));
                    dress(window, child);
                    child = GetWindow(child, GW_HWNDNEXT);
                }
                InvalidateRect(window, null(), 1);
                return 0;
            }
            // 체크 상자와 글의 배경을 창과 같게 한다
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                SetTextColor(wp as HDC, native(INK));
                SetBkColor(wp as HDC, native(BACK));
                return GetClassLongPtrW(window, GCLP_HBRBACKGROUND) as LRESULT;
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX if !NATIVE.get() => {
                SetTextColor(wp as HDC, native(INK));
                return brush(wp as HDC, PAPER);
            }
            WM_DRAWITEM => {
                paint_item(window, lp, paint_row);
                return 1;
            }
            WM_NOTIFY if !NATIVE.get() => {
                // `NM_CUSTOMDRAW`에 `CDRF_SKIPDEFAULT`로 답하면 Windows는 더 그리지 않는다
                let draw = &*(lp as *const Draw);
                if draw.code == -12i32 as u32 {
                    paint_button(window, draw);
                    return 4;
                }
            }
            WM_ACTIVATE if wp as u32 & 0xFFFF == WA_INACTIVE => remember(),
            // 최소화하면 초점이 먼저 사라진다
            WM_SYSCOMMAND if wp as u32 & 0xFFF0 == SC_MINIMIZE => remember(),
            WM_ACTIVATE if wp >> 16 == 0 && !GetPropW(window, focus).is_null() => {
                SetFocus(GetPropW(window, focus));
                return 0;
            }
            WM_NCDESTROY => {
                RemovePropW(window, focus);
                drop_font(window);
                with_app(|a| a.used = true);
            }
            _ => {}
        }
        DefWindowProcW(window, msg, wp, lp)
    }
}
