//! PawMill (총총): 작업시간을 재는 동안 러닝머신 위에서 동물이 달린다.
#![windows_subsystem = "windows"]

#[cfg(not(windows))]
compile_error!("Windows에서만 실행됩니다");

mod system;

use pawmill::{
    day, friends,
    records::Store,
    render::{self, Scene, Sheet},
    rules::{Class, Config, DEFAULT_CONFIG},
    tracker::{Mood, Tracker},
};
use std::{
    cell::RefCell,
    fs,
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr::{null, null_mut},
    time::SystemTime,
};
use system::{wide, Foreground};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::GetModuleHandleW, RemoteDesktop::*, Threading::CreateMutexW},
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

const ANIMATE: usize = 1;
const TICK: usize = 2;
const QUIT: usize = 3;
const HOTKEY: i32 = 1;
/// 두 번째로 실행된 앱이 먼저 실행된 앱에 보내는 신호
const WM_SHOW_AGAIN: u32 = WM_APP + 1;
const CLASS: &str = "PawMillWindow";

/// 화면에 올릴 그림이 담긴 비트맵
struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    scale: usize,
    font: HFONT,
}

impl Surface {
    fn new(scale: usize) -> Option<Surface> {
        unsafe {
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: (render::W * scale) as i32,
                biHeight: -((render::H * scale) as i32),
                biPlanes: 1,
                biBitCount: 32,
                ..zeroed()
            };
            let dc = CreateCompatibleDC(null_mut());
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, bitmap);
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, 0x0030_243A);
            Some(Surface { dc, bitmap, old, bits: bits as *mut u32, scale, font: null_mut() })
        }
    }

    fn size(&self) -> (i32, i32) {
        ((render::W * self.scale) as i32, (render::H * self.scale) as i32)
    }

    fn pixels(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, render::W * render::H * self.scale * self.scale) }
    }

    /// 말풍선 글자. GDI는 알파를 지우므로 쓴 뒤에 다시 불투명하게 만든다.
    fn text(&mut self, text: &str) {
        let s = self.scale;
        let (x0, y0, x1, y1) = render::BUBBLE;
        unsafe {
            if self.font.is_null() {
                let (height, face) = (-(11 * s as i32), wide("맑은 고딕"));
                let (weight, quality) = (FW_NORMAL as i32, ANTIALIASED_QUALITY as u32);
                self.font = CreateFontW(height, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, quality, 0, face.as_ptr());
            }
            let old = SelectObject(self.dc, self.font);
            for (i, line) in text.lines().enumerate() {
                let top = (y0 + 2 + i * 15) * s;
                let mut r = RECT {
                    left: (x0 * s) as i32,
                    top: top as i32,
                    right: (x1 * s) as i32,
                    bottom: (top + 15 * s) as i32,
                };
                let line = wide(line);
                DrawTextW(self.dc, line.as_ptr(), -1, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            }
            SelectObject(self.dc, old);
            GdiFlush();
        }
        let w = render::W * s;
        for row in self.pixels().chunks_exact_mut(w).take(y1 * s).skip((y0 + 1) * s) {
            row[(x0 + 1) * s..(x1 - 1) * s].iter_mut().for_each(|p| *p |= 0xFF00_0000);
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteObject(self.font);
            DeleteDC(self.dc);
        }
    }
}

struct App {
    window: HWND,
    dir: PathBuf,
    config: Config,
    config_time: Option<SystemTime>,
    store: Store,
    tracker: Tracker,
    foreground: Foreground,
    sheet: Sheet,
    surface: Surface,
    shown: Option<(Scene, String)>,
    step: usize,
    ticks: u32,
    mood: Mood,
    today: i64,
    week: i64,
    total: i64,
    locked: bool,
    /// 사용자가 감췄는지
    hidden: bool,
    /// 전체 화면 앱 때문에 잠시 숨었는지
    covered: bool,
    /// 옮길 수 있는 상태인지 (Ctrl+Alt)
    movable: bool,
    moving: bool,
}

thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });

/// 창 함수가 다시 불렸을 때는 건너뛴다. 이미 바깥에서 처리하고 있기 때문이다.
fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok()?.as_mut().map(f))
}

impl App {
    fn tick(&mut self) {
        let now = system::now();
        self.ticks = self.ticks.wrapping_add(1);
        if self.ticks.is_multiple_of(5) {
            self.reload_config(now);
        }
        self.foreground.update();
        let title =
            if Config::is_browser(&self.foreground.path) { self.foreground.title() } else { String::new() };
        let class: Class = self.config.classify(&self.foreground.path, &title);
        let away = self.locked || self.foreground.is_lock_screen();
        let done = self.tracker.tick(now, system::idle_seconds(), class, away);
        let live = self.tracker.live(now);
        if !done.is_empty() {
            self.store.add(done);
        }
        if self.ticks.is_multiple_of(60) || live.is_empty() {
            // 실패해도 다음 분에 다시 쓴다
            let _ = self.store.save_live(&live);
        }
        self.mood = self.tracker.mood(now, &self.config.limits);
        self.count(now);

        let covered = system::fullscreen() && !self.moving;
        if covered != self.covered {
            self.covered = covered;
            self.apply_visibility();
        }
    }

    fn count(&mut self, now: i64) {
        let (offset, hour) = (system::utc_offset(), self.config.day_start_hour);
        let spans = self.store.spans(&self.tracker.live(now), &self.config.limits);
        let sum = |from| pawmill::records::total_in(&spans, from, i64::MAX);
        self.today = sum(day::day_start(now, offset, hour));
        self.week = sum(day::week_start(now, offset, hour));
        self.total = self.store.older_total() + sum(i64::MIN);
    }

    /// 설정 파일이 바뀌었으면 다시 읽고, 바뀐 기준으로 지난 기록을 다시 계산한다.
    fn reload_config(&mut self, now: i64) {
        let path = self.dir.join("config.txt");
        let time = fs::metadata(&path).and_then(|m| m.modified()).ok();
        if time.is_none() || time == self.config_time {
            return;
        }
        let Ok(text) = fs::read_to_string(&path) else { return };
        self.config_time = time;
        self.config = Config::parse(&text);
        let live = self.tracker.live(now);
        if self.store.save_live(&live).is_ok() {
            if let Ok(store) = Store::open(&self.dir, &self.config.limits, keep_from(now, &self.config)) {
                // 진행 중이던 구간은 기록으로 옮겨졌고, 겹치는 부분은 한 번만 센다
                self.store = store;
            }
        }
    }

    fn visible(&self) -> bool {
        !self.hidden && !self.covered
    }

    fn apply_visibility(&mut self) {
        unsafe {
            if self.visible() {
                self.draw();
                SetTimer(self.window, ANIMATE, 125, None);
                ShowWindow(self.window, SW_SHOWNOACTIVATE);
            } else {
                KillTimer(self.window, ANIMATE);
                ShowWindow(self.window, SW_HIDE);
            }
        }
    }

    fn animate(&mut self) {
        self.step = self.step.wrapping_add(1);
        let movable = self.moving
            || (system::key_down(VK_CONTROL)
                && system::key_down(VK_MENU)
                && (self.movable || self.hovered()));
        if movable != self.movable {
            self.movable = movable;
            unsafe {
                let style = GetWindowLongPtrW(self.window, GWL_EXSTYLE);
                let through = WS_EX_TRANSPARENT as isize;
                let style = if movable { style & !through } else { style | through };
                SetWindowLongPtrW(self.window, GWL_EXSTYLE, style);
            }
        }
        self.draw();
    }

    /// 마우스가 동물이나 러닝머신 위에 있는지. 클릭은 통과해도 위치는 알 수 있다.
    fn hovered(&self) -> bool {
        unsafe {
            let (mut r, mut p): (RECT, POINT) = (zeroed(), zeroed());
            GetWindowRect(self.window, &mut r);
            GetCursorPos(&mut p);
            r.top += (render::BUBBLE.3 * self.surface.scale) as i32;
            PtInRect(&r, p) != 0
        }
    }

    fn summary(&self) -> String {
        let next = match friends::next(self.total) {
            Some((name, left)) => format!("{name}까지 {}", day::hm(left + 59)),
            None => "모두 열었어요!".into(),
        };
        format!("이번 주 {}\n{next}", day::hm(self.week))
    }

    fn draw(&mut self) {
        let bubble = self.hovered();
        let scene = Scene::new(self.mood, self.step, day::hm(self.today), bubble);
        let text = if bubble { self.summary() } else { String::new() };
        if self.shown.as_ref().is_some_and(|(s, t)| *s == scene && *t == text) {
            return;
        }
        let scale = self.surface.scale;
        render::draw(&self.sheet, &scene, scale, self.surface.pixels());
        if bubble {
            self.surface.text(&text);
        }
        let (cx, cy) = self.surface.size();
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let (size, src) = (SIZE { cx, cy }, POINT { x: 0, y: 0 });
        let ok = unsafe {
            let dc = self.surface.dc;
            UpdateLayeredWindow(self.window, null_mut(), null(), &size, dc, &src, 0, &blend, ULW_ALPHA)
        };
        self.shown = (ok != 0).then_some((scene, text));
    }

    /// 저장된 위치로 옮긴다. 그 모니터가 없으면 주 모니터 오른쪽 아래로 간다.
    fn place(&self) {
        let (w, h) = self.surface.size();
        let saved = fs::read_to_string(self.dir.join("position.txt")).ok().and_then(|s| {
            let mut n = s.split_whitespace().map(|v| v.parse::<i32>());
            Some((n.next()?.ok()?, n.next()?.ok()?))
        });
        unsafe {
            let on_screen = |&(x, y): &(i32, i32)| {
                let center = POINT { x: x.saturating_add(w / 2), y: y.saturating_add(h / 2) };
                !MonitorFromPoint(center, MONITOR_DEFAULTTONULL).is_null()
            };
            let (x, y) = saved.filter(on_screen).unwrap_or_else(|| {
                let mut area: RECT = zeroed();
                SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut RECT as _, 0);
                (area.right - w - 24, area.bottom - h)
            });
            SetWindowPos(self.window, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE);
        }
    }

    fn save_position(&self) {
        unsafe {
            let mut r: RECT = zeroed();
            GetWindowRect(self.window, &mut r);
            let _ = fs::write(self.dir.join("position.txt"), format!("{} {}", r.left, r.top));
        }
    }

    /// 진행 중인 기록을 마무리한다.
    fn finish(&mut self) {
        let done = self.tracker.stop(system::now());
        if !done.is_empty() {
            self.store.add(done);
        }
        let _ = self.store.save_live(&[]);
    }
}

/// 이번 주와 오늘을 계산하는 데 필요한 기록만 메모리에 둔다.
fn keep_from(now: i64, config: &Config) -> i64 {
    day::week_start(now, system::utc_offset(), config.day_start_hour)
}

unsafe extern "system" fn window_proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => {
            match wp {
                ANIMATE => with_app(App::animate),
                TICK => with_app(App::tick),
                _ => {
                    DestroyWindow(window);
                    None
                }
            };
        }
        WM_HOTKEY => {
            with_app(|a| {
                a.hidden = !a.hidden;
                a.apply_visibility();
            });
        }
        WM_SHOW_AGAIN => {
            with_app(|a| {
                a.hidden = false;
                a.apply_visibility();
            });
        }
        WM_WTSSESSION_CHANGE => {
            with_app(|a| {
                match wp as u32 {
                    WTS_SESSION_LOCK => a.locked = true,
                    WTS_SESSION_UNLOCK => a.locked = false,
                    _ => return,
                }
                a.tick();
            });
        }
        // Ctrl+Alt를 누른 동안에는 어디를 잡아도 옮길 수 있다
        WM_NCHITTEST => return HTCAPTION as LRESULT,
        WM_ENTERSIZEMOVE => {
            with_app(|a| a.moving = true);
        }
        WM_EXITSIZEMOVE => {
            with_app(|a| {
                a.moving = false;
                a.save_position();
            });
        }
        WM_DISPLAYCHANGE => {
            with_app(|a| a.place());
        }
        WM_ENDSESSION if wp != 0 => {
            with_app(App::finish);
        }
        WM_DESTROY => {
            with_app(App::finish);
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(window, msg, wp, lp),
    }
    0
}

fn fail(message: &str) -> ! {
    let (text, title) = (wide(message), wide("PawMill"));
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONERROR) };
    std::process::exit(1)
}

/// 실행 옵션. 시험할 때만 쓴다: `--data 폴더`, `--exit-after 초`, `--scale 배율`
struct Options {
    data: Option<PathBuf>,
    exit_after: u32,
    scale: Option<usize>,
}

fn options() -> Options {
    let mut o = Options { data: None, exit_after: 0, scale: None };
    let mut args = std::env::args().skip(1);
    while let (Some(name), Some(value)) = (args.next(), args.next()) {
        match name.as_str() {
            "--data" => o.data = Some(value.into()),
            "--exit-after" => o.exit_after = value.parse().unwrap_or(0),
            "--scale" => o.scale = value.parse().ok(),
            _ => {}
        }
    }
    o
}

/// 실행 파일 옆에 `data` 폴더가 있으면 그곳에, 아니면 사용자 폴더에 저장한다.
fn data_dir() -> PathBuf {
    let beside = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("data")));
    beside.filter(|p| p.is_dir()).unwrap_or_else(|| {
        PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("PawMill")
    })
}

fn main() {
    let options = options();
    let class = wide(CLASS);
    unsafe {
        if options.data.is_none() {
            CreateMutexW(null(), 0, wide("Local\\PawMill").as_ptr());
            if GetLastError() == ERROR_ALREADY_EXISTS {
                PostMessageW(FindWindowW(class.as_ptr(), null()), WM_SHOW_AGAIN, 0, 0);
                return;
            }
        }
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    let dir = options.data.unwrap_or_else(data_dir);
    let config_path = dir.join("config.txt");
    if let Err(e) = fs::create_dir_all(&dir) {
        fail(&format!("기록 폴더를 만들 수 없습니다.\n{}\n{e}", dir.display()));
    }
    if !config_path.exists() {
        let _ = fs::write(&config_path, DEFAULT_CONFIG);
    }
    let config = fs::read_to_string(&config_path).map_or_else(|_| Config::default(), |t| Config::parse(&t));
    let config_time = fs::metadata(&config_path).and_then(|m| m.modified()).ok();
    let store = Store::open(&dir, &config.limits, keep_from(system::now(), &config))
        .unwrap_or_else(|e| fail(&format!("기록을 읽을 수 없습니다.\n{}\n{e}", dir.display())));
    let sheet = Sheet::from_png(include_bytes!("../art/characters/dog/sprites.png"))
        .unwrap_or_else(|e| fail(&format!("캐릭터 그림을 읽을 수 없습니다.\n{e}")));

    unsafe {
        let instance = GetModuleHandleW(null());
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(window_proc);
        wc.hInstance = instance;
        wc.lpszClassName = class.as_ptr();
        RegisterClassW(&wc);
        let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let title = wide("PawMill");
        let window = CreateWindowExW(
            ex,
            class.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if window.is_null() {
            fail("창을 만들 수 없습니다.");
        }
        let scale = options.scale.unwrap_or((GetDpiForSystem() as usize + 48) / 96).clamp(1, 3);
        let surface = Surface::new(scale).unwrap_or_else(|| fail("그림을 표시할 수 없습니다."));
        let mut app = App {
            window,
            dir,
            config,
            config_time,
            store,
            tracker: Tracker::default(),
            foreground: Foreground::default(),
            sheet,
            surface,
            shown: None,
            step: 0,
            ticks: 0,
            mood: Mood::Sleep,
            today: 0,
            week: 0,
            total: 0,
            locked: false,
            hidden: false,
            covered: false,
            movable: false,
            moving: false,
        };
        app.place();
        app.tick();
        app.apply_visibility();
        APP.set(Some(app));

        SetTimer(window, TICK, 1000, None);
        if options.exit_after > 0 {
            SetTimer(window, QUIT, options.exit_after * 1000, None);
        }
        // 다른 앱이 이미 쓰는 핫키면 등록되지 않는다
        RegisterHotKey(window, HOTKEY, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, b'D' as u32);
        WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&msg);
        }
    }
}
