/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 앱의 시작점과 러닝머신 창
 *
 * 작업시간을 재는 동안 러닝머신 위에서 동물이 달린다.
 */
#![windows_subsystem = "windows"]

#[cfg(not(windows))]
compile_error!("Windows에서만 실행됩니다");

mod card;
mod crypto;
mod dex;
mod dialog;
mod http;
mod look;
mod packaged;
mod pick;
mod settings;
mod stats;
mod system;
mod tray;
mod ui;
mod update;

use pawmill::{
    day,
    friends::FRIENDS,
    hotkey::Hotkey,
    lang,
    memory::{grow_stack, Patient},
    prize::Prize,
    records::{self, History, Rules, Store},
    render::{self, Paint, Scene, Sheet},
    rules::{default_config, Class, Config},
    shape::{self, Drag, Shape},
    skin,
    state::State,
    sync, tr,
    tracker::{Mood, Tracker},
    trf,
    workout::Workout,
};
use std::{
    cell::{Cell, RefCell},
    fs, io,
    mem::{replace, size_of, take, zeroed},
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    time::{Duration, SystemTime},
};
use system::{wide, Foreground};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::GetModuleHandleW, RemoteDesktop::*, Threading::CreateMutexW},
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

/// 다른 앱이 PC의 메모리를 다 썼을 때 꺼지지 않게 한다
#[global_allocator]
static HEAP: Patient = Patient;

const ANIMATE: usize = 1;
const TICK: usize = 2;
const QUIT: usize = 3;
/// 연동 간격(틱, 약 1초)
const SYNC_EVERY: u32 = 300;
/// 두 번째로 실행된 앱이 먼저 실행된 앱에 보내는 신호
const WM_SHOW_AGAIN: u32 = WM_APP + 1;
/// 화면 언어나 스킨이 바뀌었다는 신호. `tray::WM_TRAY` 다음 번호다.
const WM_LANGUAGE: u32 = WM_APP + 3;
/// 스킨을 다시 확인하라는 신호
const WM_SKIN: u32 = WM_APP + 4;
/// 해금 말풍선을 보여주는 시간(틱)
const GREETING: u32 = 15;
/// 핫키를 등록하지 못했다는 말풍선을 보여주는 시간(틱)
const HOTKEY_NOTICE: u32 = 6;
const CLASS: &str = if update::TEST { "PawMillUpdateTestWindow" } else { "PawMillWindow" };

/// 화면에 올릴 그림이 담긴 비트맵
struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    width: usize,
    height: usize,
    /// 원래 그림에 대한 퍼센트
    size: usize,
    font: HFONT,
}

impl Surface {
    /*
     * Fixed: 24DEC2026
     * Purpose: 1~3배로만 만들던 그림판을 25% 간격의 크기로 만들도록 바꿈
     * Expected Effect: The window fits any screen size, and memory use stays proportional to what is shown
     */
    fn new(shape: Shape) -> Option<Surface> {
        let (width, height) = shape.pixels();
        unsafe {
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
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
            let (bits, width, height) = (bits as *mut u32, width as usize, height as usize);
            Some(Surface {
                dc,
                bitmap,
                old,
                bits,
                width,
                height,
                size: shape.size as usize,
                font: null_mut(),
            })
        }
    }

    fn pixels(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, self.width * self.height) }
    }

    /// 글꼴을 버린다. 다음에 글자를 쓸 때 그때의 언어에 맞춰 다시 만든다.
    fn drop_font(&mut self) {
        unsafe { DeleteObject(self.font) };
        self.font = null_mut();
    }

    /*
     * Fixed: 24DEC2026
     * Purpose: 정수배가 아닌 크기에서도 말풍선 안쪽만 불투명하게 만들고, 화면 언어에 맞는 글꼴과 스킨에 맞는 글자색을 씀
     * Expected Effect: Text stays readable in every language and the bubble outline stays clean at every size
     */
    /// 말풍선 글자. GDI는 알파를 지우므로 쓴 뒤에 다시 불투명하게 만든다.
    fn text(&mut self, text: &str, ink: u32) {
        let at = |n: usize| n * self.size / 100;
        let (x0, y0, x1, y1) = render::BUBBLE;
        unsafe {
            if self.font.is_null() {
                let (height, face) = (-(at(11) as i32), wide(lang::now().font()));
                let (weight, quality) = (FW_NORMAL as i32, ANTIALIASED_QUALITY as u32);
                self.font = CreateFontW(height, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, quality, 0, face.as_ptr());
            }
            SetTextColor(self.dc, ink.swap_bytes() >> 8);
            let old = SelectObject(self.dc, self.font);
            for (i, line) in text.lines().enumerate() {
                let mut r = RECT {
                    left: at(x0) as i32,
                    top: at(y0 + 2 + i * 15) as i32,
                    right: at(x1) as i32,
                    bottom: at(y0 + 17 + i * 15) as i32,
                };
                let line = wide(line);
                DrawTextW(self.dc, line.as_ptr(), -1, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            }
            SelectObject(self.dc, old);
            GdiFlush();
        }
        // 크기가 정수배가 아닐 때 테두리까지 불투명해지지 않도록 안쪽으로 한 칸 더 들어간다
        let (left, right, top, bottom) = (at(x0 + 1) + 1, at(x1 - 1), at(y0 + 1) + 1, at(y1 - 1));
        let w = self.width;
        for row in self.pixels().chunks_exact_mut(w).take(bottom).skip(top) {
            row[left..right].iter_mut().for_each(|p| *p |= 0xFF00_0000);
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
    /// 실제로 등록된 핫키. 다른 앱이 먼저 쓰고 있으면 설정과 다를 수 있다.
    hotkey: Option<Hotkey>,
    state: State,
    store: Store,
    tracker: Tracker,
    foreground: Foreground,
    /// 돌려줄 메모리가 있는지. 앱을 시작했거나 이 앱의 창이나 메뉴를 쓴 뒤에 참이다.
    used: bool,
    /// 지금 보이는 동물의 그림과 하고 있는 운동
    sheet: Sheet,
    workout: Workout,
    surface: Surface,
    /// 지금 스킨의 운동 기구 색
    paint: Paint,
    shown: Option<(Scene, String)>,
    step: usize,
    ticks: u32,
    mood: Mood,
    today: i64,
    week: i64,
    total: i64,
    locked: bool,
    paused: bool,
    /// 제작자가 확인하고 있는 그림 파일의 내용. 시간을 재지 않고 동작을 차례로 보여준다.
    preview: Option<Vec<u8>>,
    /// 잠시 보여줄 말풍선과 사라질 시각(틱)
    notice: Option<(String, u32)>,
    tray_tip: String,
    /// 사용자가 감췄는지
    hidden: bool,
    /// 전체 화면 앱 때문에 잠시 숨었는지
    covered: bool,
    shape: Shape,
    /// 마우스로 옮기거나 크기를 바꿀 수 있는 상태인지
    movable: bool,
    /// 트레이 메뉴에서 위치·크기 바꾸기를 골랐을 때, 취소하면 돌아갈 자리
    editing: Option<Shape>,
    drag: Option<Drag>,
    /// 아직 한 칸이 안 된 휠 움직임
    wheel: i32,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}

/// 창 함수가 다시 불렸을 때는 건너뛴다. 이미 바깥에서 처리하고 있기 때문이다.
fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok()?.as_mut().map(f))
}

impl App {
    /*
     * Fixed: 24DEC2026
     * Purpose: 창이나 메뉴를 쓴 뒤 남는 메모리를 돌려줌
     * Expected Effect: Memory drops back to about 2 MB once a window or menu is closed
     */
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
        let away = self.locked || self.paused || self.foreground.is_lock_screen();
        let done = self.tracker.tick(now, system::idle_seconds(), class, away);
        let live = self.tracker.live(now);
        self.store.add(done);
        if self.ticks.is_multiple_of(60) || live.is_empty() {
            // 실패해도 다음 분에 다시 쓴다
            let _ = self.store.save_live(&live);
        }
        self.store.poll(now);
        if self.ticks % SYNC_EVERY == 1 {
            self.store.sync(false, now);
        }
        self.mood = self.tracker.mood(now, &self.config.limits);
        self.next_preview();
        self.count(now);
        update::tick(self.ticks, self.config.auto_update);
        // 걷는 동안의 시간은 되돌려질 수 있으므로 확정된 뒤에 연다
        if self.mood != Mood::Walk && self.state.unlock(self.total) {
            self.save_state();
        }
        self.tray_update();

        let covered = !self.movable && system::fullscreen(self.window);
        if covered != self.covered {
            self.covered = covered;
            self.apply_visibility();
        }
        self.update_notice();

        // 창이나 메뉴를 열면 Windows 입력기 등이 메모리에 올라와 닫은 뒤에도 남는다
        if self.foreground.is_own() {
            self.used = true;
        } else if take(&mut self.used) {
            system::give_back_memory();
        }
    }

    /*
     * Fixed: 24DEC2026
     * Purpose: 동물뿐 아니라 새로 열린 운동도 알림
     * Expected Effect: Users hear about every unlock, one at a time and in order
     */
    /// 말풍선을 시간이 되면 지우고, 새로 열린 것이 있으면 하나씩 알린다.
    fn update_notice(&mut self) {
        let visible = self.visible();
        if let Some((_, until)) = &mut self.notice {
            if !visible {
                // 보이지 않는 동안은 시간이 흐르지 않는다
                *until += 1;
            } else if self.ticks >= *until {
                self.notice = None;
            }
            return;
        }
        // 쉬는 동안은 보는 사람이 없을 수 있으므로 달릴 때 알린다
        if visible && self.mood == Mood::Run {
            if let Some(prize) = self.state.greet() {
                self.notice = Some((prize.greeting(), self.ticks + GREETING));
                dex::show_next(prize);
                self.save_state();
            }
        }
    }

    /// 미리보기에서 4초마다 다음 동작으로 넘어간다.
    fn next_preview(&mut self) {
        let Some(png) = &self.preview else { return };
        let turn = self.ticks as usize / 4;
        self.mood = [Mood::Run, Mood::Walk, Mood::Sit, Mood::Sleep][turn % 4];
        // 운동 그림이면 운동도 차례로 바꾼다
        if self.workout != Workout::Treadmill {
            let drawn = |w: &Workout| w.row().is_some_and(|row| row < render::rows(png));
            let count = Workout::ALL.iter().filter(|w| drawn(w)).count().max(1);
            let workout = Workout::ALL.into_iter().filter(drawn).nth(turn / 4 % count);
            if let Some(workout) = workout.filter(|&w| w != self.workout) {
                if let Ok(sheet) = FRIENDS[0].try_on(png, workout) {
                    (self.sheet, self.workout) = (sheet, workout);
                }
            }
        }
    }

    /*
     * Fixed: 24DEC2026
     * Purpose: 동물뿐 아니라 운동과 스킨도 도감에서 고르게 함
     * Expected Effect: Every kind of unlock is picked and saved the same way
     */
    /// 도감에서 고른 것으로 바꾼다. 잠긴 것은 고를 수 없다.
    fn choose(&mut self, prize: Prize) {
        if !self.state.opened(prize) {
            return;
        }
        let chosen = match prize {
            Prize::Friend(_) => &mut self.state.character,
            Prize::Workout(_) => &mut self.state.workout,
            Prize::Skin(s) => {
                self.choose_skin(s.id);
                return;
            }
        };
        *chosen = Some(prize.id().into());
        self.save_state();
        self.dress();
        self.tray_icon();
    }

    /// 고른 스킨을 입히고, 고른 동물과 운동의 그림을 읽는다. 그 운동을 하는 그림이 없는 동물은 러닝머신에서 달린다.
    fn dress(&mut self) {
        self.apply_skin();
        let (friend, workout) = (self.state.friend(), self.state.workout());
        let workout = if friend.can(workout) { workout } else { Workout::Treadmill };
        let Ok(sheet) = friend.sheet(workout) else { return };
        (self.sheet, self.workout) = (sheet, workout);
        self.shown = None;
        self.draw();
    }

    /*
     * Fixed: 24DEC2026
     * Purpose: 합계를 저장소가 계산하게 해 다른 PC의 기록과 지운 시간까지 반영
     * Expected Effect: Totals are the same on every PC, and overlapping time is never counted twice
     */
    fn count(&mut self, now: i64) {
        let (offset, hour) = (system::utc_offset(), self.config.day_start_hour);
        let (today, week) = (day::day_start(now, offset, hour), day::week_start(now, offset, hour));
        (self.today, self.week, self.total) = self.store.count(&self.tracker.live(now), today, week, now);
    }

    /*
     * Fixed: 24DEC2026
     * Purpose: 저장소를 새로 열지 않고 바뀐 기준만 넘기고, 화면 언어와 핫키, 모두 열기도 바로 바꿈
     * Expected Effect: Changing settings can no longer lose the session in progress, and no restart is needed
     */
    /// 설정 파일이 바뀌었으면 다시 읽고, 바뀐 기준으로 지난 기록을 다시 계산한다.
    fn reload_config(&mut self, now: i64) {
        let path = self.dir.join("config.txt");
        let time = fs::metadata(&path).and_then(|m| m.modified()).ok();
        if time.is_none() || time == self.config_time {
            return;
        }
        let Ok(text) = fs::read_to_string(&path) else { return };
        self.config_time = time;
        let hotkey = self.config.hotkey;
        self.config = Config::parse(&text);
        self.store.set_rules(rules(&self.config), now);
        if !self.set_hotkey(self.config.hotkey) && self.config.hotkey != hotkey {
            self.hotkey_notice();
        }
        if replace(&mut self.state.all, self.config.unlock_all) != self.config.unlock_all {
            self.dress();
            self.tray_icon();
        }
        if lang::set(self.config.language.resolve(system::language())) {
            self.surface.drop_font();
            self.reopen_windows();
        }
    }

    /// 열려 있는 창은 `with_app` 바깥에서 다시 연다.
    fn reopen_windows(&self) {
        unsafe { PostMessageW(self.window, WM_LANGUAGE, 0, 0) };
    }

    /// 설정 파일을 고치고 바로 반영한다. 밖에서 고친 내용을 덮어쓰지 않도록 늘 새로 읽어서 고친다.
    fn edit_config(&mut self, change: impl FnOnce(&str) -> String) -> io::Result<()> {
        let path = self.dir.join("config.txt");
        let text = match fs::read_to_string(&path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => default_config(),
            text => text?,
        };
        records::replace(&path, &change(&text))?;
        // 파일 시각이 그대로일 만큼 빨리 여러 번 고쳐도 다시 읽게 한다
        self.config_time = None;
        self.reload_config(system::now());
        Ok(())
    }

    /// 핫키를 바꾼다. 다른 앱이 쓰는 핫키면 쓰던 것을 그대로 두고 거짓을 돌려준다.
    fn set_hotkey(&mut self, new: Option<Hotkey>) -> bool {
        if new == self.hotkey {
            return true;
        }
        // 핫키마다 번호가 달라야 새것을 등록한 뒤에 쓰던 것을 풀 수 있다
        let id = |h: Hotkey| (h.modifiers << 8 | h.key as u32) as i32;
        unsafe {
            if let Some(h) = new {
                if RegisterHotKey(self.window, id(h), h.modifiers | MOD_NOREPEAT, h.key as u32) == 0 {
                    return false;
                }
            }
            if let Some(h) = self.hotkey {
                UnregisterHotKey(self.window, id(h));
            }
        }
        self.hotkey = new;
        true
    }

    fn hotkey_notice(&mut self) {
        let text =
            tr!("핫키가 겹쳤어요\n설정에서 바꿔 주세요", "Hotkey already in use\nChange it in Settings");
        self.notice = Some((text.into(), self.ticks + HOTKEY_NOTICE));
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

    /*
     * Fixed: 24DEC2026
     * Purpose: Ctrl+Alt를 누르지 않아도 트레이 메뉴에서 위치와 크기를 바꿀 수 있게 함
     * Expected Effect: The window can be moved and resized with the mouse, the wheel, or the keyboard alone
     */
    fn animate(&mut self) {
        self.step = self.step.wrapping_add(1);
        let movable = self.editing.is_some()
            || self.drag.is_some()
            || (system::key_down(VK_CONTROL)
                && system::key_down(VK_MENU)
                && (self.movable || self.hovered()));
        if movable != self.movable {
            self.movable = movable;
            self.wheel = 0;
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
        let mut p: POINT = unsafe { zeroed() };
        unsafe { GetCursorPos(&mut p) };
        let ((x, y), (w, h)) = ((p.x - self.shape.x, p.y - self.shape.y), self.shape.pixels());
        let top = render::BUBBLE.3 as i32 * self.shape.size / 100;
        (0..w).contains(&x) && (top..h).contains(&y)
    }

    /*
     * Fixed: 24DEC2026
     * Purpose: 다음에 열릴 것을 동물과 운동 가운데서 함께 고름
     * Expected Effect: The bubble always shows the closest unlock
     */
    fn summary(&self) -> String {
        let next = match self.state.next() {
            Some(p) => {
                trf!("{}까지 {}", "{} in {}", p.name(), day::hm(p.seconds() - self.total + 59))
            }
            None => tr!("모두 열었어요!", "Everything unlocked!").into(),
        };
        trf!("이번 주 {}\n{}", "This week {}\n{}", day::hm(self.week), next)
    }

    /*
     * Fixed: 24DEC2026
     * Purpose: 해금 알림과 크기 안내도 말풍선에 보여줌
     * Expected Effect: Users notice new friends and see the current size without opening another window
     */
    fn draw(&mut self) {
        let hovered = self.hovered();
        let bubble = hovered || self.movable || self.notice.is_some();
        let scene = Scene::new(self.workout, self.mood, self.step, day::hm(self.today), bubble);
        let scene = Scene { edit: self.movable, ..scene };
        let text = match &self.notice {
            _ if self.editing.is_some() => tr!(
                "끌어 옮기고 휠로 크기\nEnter 완료 · Esc 취소",
                "Drag: move · Wheel: size\nEnter: done · Esc: cancel"
            )
            .into(),
            _ if self.movable => {
                trf!("끌어 옮기고 휠로 크기\n크기 {}%", "Drag: move · Wheel: size\nSize {}%", self.shape.size)
            }
            Some((text, _)) => text.clone(),
            None if hovered => self.summary(),
            None => String::new(),
        };
        if self.shown.as_ref().is_some_and(|(s, t)| *s == scene && *t == text) {
            return;
        }
        let size = (self.surface.width, self.surface.height);
        render::draw(&self.sheet, &scene, &self.paint, size, self.surface.pixels());
        if bubble {
            self.surface.text(&text, skin::ink_on(self.paint.bubble));
        }
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let (to, from) = (POINT { x: self.shape.x, y: self.shape.y }, POINT { x: 0, y: 0 });
        let size = SIZE { cx: size.0 as i32, cy: size.1 as i32 };
        let ok = unsafe {
            let dc = self.surface.dc;
            UpdateLayeredWindow(self.window, null_mut(), &to, &size, dc, &from, 0, &blend, ULW_ALPHA)
        };
        self.shown = (ok != 0).then_some((scene, text));
    }

    /*
     * Fixed: 24DEC2026
     * Purpose: 위치를 position.txt가 아니라 state.txt에서 읽고 크기와 함께 되돌림
     * Expected Effect: The window comes back with the same place and size after a restart
     */
    /// 저장된 위치로 옮긴다. 정해 둔 곳이 없거나 그 모니터가 없으면 주 모니터 오른쪽 아래로 간다.
    fn place(&mut self) {
        let saved = self.state.position.map(|(x, y)| Shape { x, y, ..self.shape });
        let shape = saved.filter(on_screen).unwrap_or_else(|| unsafe {
            let mut area: RECT = zeroed();
            SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut RECT as _, 0);
            let (w, h) = self.shape.pixels();
            Shape { x: area.right - w - 24, y: area.bottom - h, ..self.shape }
        });
        self.reshape(shape);
        let keep = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        unsafe { SetWindowPos(self.window, HWND_TOPMOST, 0, 0, 0, 0, keep) };
    }

    /// 처음 실행했을 때의 자리로 돌아간다.
    fn home(&mut self) {
        self.state.position = None;
        self.place();
        self.save_shape();
    }

    /// 위치나 크기를 바꾼다. 저장은 하지 않는다.
    fn reshape(&mut self, shape: Shape) {
        if shape.size as usize != self.surface.size {
            let Some(surface) = Surface::new(shape) else { return };
            self.surface = surface;
            self.shown = None;
        }
        self.shape = shape;
        if self.shown.is_some() {
            let keep = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
            unsafe { SetWindowPos(self.window, null_mut(), shape.x, shape.y, 0, 0, keep) };
        } else {
            self.draw();
        }
    }

    /// 러닝머신이 놓인 자리를 두고 크기만 바꾼다. 화면을 벗어나면 안으로 옮긴다.
    fn resize(&mut self, percent: i32) {
        let shape = self.shape.resized(percent);
        self.reshape(shape.inside(monitor(&shape)));
        if self.editing.is_none() {
            self.save_shape();
        }
    }

    fn save_shape(&mut self) {
        self.state.position = Some((self.shape.x, self.shape.y));
        self.state.size = Some(self.shape.size);
        self.save_state();
    }

    /// 화면에서 직접 옮기고 크기를 바꿀 수 있게 한다.
    fn edit(&mut self) {
        self.editing = Some(self.shape);
        self.hidden = false;
        self.covered = false;
        self.apply_visibility();
        self.animate();
    }

    /// 바꾸기를 끝낸다. `keep`이 거짓이면 처음 자리와 크기로 돌아간다.
    fn end_edit(&mut self, keep: bool) {
        let Some(before) = self.editing.take() else { return };
        self.drag = None;
        if !keep {
            self.reshape(before);
        }
        self.save_shape();
        self.animate();
    }

    /// 바꾸는 동안 누른 키. 화살표는 10픽셀, Shift와 함께 누르면 1픽셀씩 옮긴다.
    fn edit_key(&mut self, key: u16) {
        let step = if system::key_down(VK_SHIFT) { 1 } else { 10 };
        let (dx, dy) = match key {
            VK_RETURN => return self.end_edit(true),
            VK_ESCAPE => return self.end_edit(false),
            VK_OEM_PLUS | VK_ADD => return self.resize(self.shape.size + shape::STEP),
            VK_OEM_MINUS | VK_SUBTRACT => return self.resize(self.shape.size - shape::STEP),
            VK_LEFT => (-step, 0),
            VK_RIGHT => (step, 0),
            VK_UP => (0, -step),
            VK_DOWN => (0, step),
            _ => return,
        };
        let moved = Shape { x: self.shape.x + dx, y: self.shape.y + dy, ..self.shape };
        if on_screen(&moved) {
            self.reshape(moved);
        }
    }

    fn turn_wheel(&mut self, delta: i32) {
        self.wheel += delta;
        let steps = self.wheel / WHEEL_DELTA as i32;
        if steps != 0 {
            self.wheel -= steps * WHEEL_DELTA as i32;
            self.resize(self.shape.size + steps * shape::STEP);
        }
    }

    /// 마우스 버튼을 놓았거나 다른 창이 마우스를 가져갔을 때
    fn drop_drag(&mut self) {
        if self.drag.take().is_some() && self.editing.is_none() {
            self.save_shape();
        }
    }

    fn save_state(&self) {
        let _ = records::replace(&self.dir.join("state.txt"), &self.state.to_text());
    }

    /*
     * Fixed: 24DEC2026
     * Purpose: 끝내기 전에 마지막 기록을 연동 폴더에 올림
     * Expected Effect: Other PCs see the latest time soon after this one is turned off
     */
    /// 진행 중인 기록을 마무리한다.
    fn finish(&mut self) {
        let now = system::now();
        self.store.add(self.tracker.stop(now));
        let _ = self.store.save_live(&[]);
        update::end();
        self.store.finish_sync(Duration::from_millis(1500), now);
    }
}

/// 창의 가운데가 켜져 있는 모니터 안에 있는지
fn on_screen(shape: &Shape) -> bool {
    let (w, h) = shape.pixels();
    let center = POINT { x: shape.x.saturating_add(w / 2), y: shape.y.saturating_add(h / 2) };
    unsafe { !MonitorFromPoint(center, MONITOR_DEFAULTTONULL).is_null() }
}

/// 창에서 가장 가까운 모니터의 범위
fn monitor(shape: &Shape) -> (i32, i32, i32, i32) {
    let (w, h) = shape.pixels();
    let r = RECT { left: shape.x, top: shape.y, right: shape.x + w, bottom: shape.y + h };
    unsafe {
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST), &mut info);
        (info.rcMonitor.left, info.rcMonitor.top, info.rcMonitor.right, info.rcMonitor.bottom)
    }
}

/// 통계 창과 설정 창에서 부르는 기록 기능. 파일을 고르는 창과 안내 창은 `with_app` 바깥에서 띄운다.
impl App {
    /// 전체 기간의 기록을 읽는다. 한 번 읽어 `spans(&기준)`을 여러 번 부를 수 있다.
    /// 창을 열 때만 부르고 계산이 끝나면 버린다.
    pub(crate) fn history(&self) -> io::Result<History> {
        let now = system::now();
        self.store.history(&self.tracker.live(now), now)
    }

    /// `start`부터 `end`까지(UTC 초)를 지운다. 되돌릴 수 없다.
    pub(crate) fn clear_range(&mut self, start: i64, end: i64) -> io::Result<()> {
        let now = system::now();
        self.store.erase(start, end, now)?;
        self.count(now);
        Ok(())
    }

    pub(crate) fn clear_all(&mut self) -> io::Result<()> {
        let now = system::now();
        self.store.erase_all(now)?;
        self.tracker.stop(now);
        self.count(now);
        Ok(())
    }

    pub(crate) fn export_backup(&self, path: &Path) -> io::Result<()> {
        self.store.export(path, &self.tracker.live(system::now()))
    }

    /// 새로 더한 기록 수를 돌려준다. 이미 지운 시간의 기록은 더해도 세지 않는다.
    pub(crate) fn import_backup(&mut self, path: &Path) -> io::Result<usize> {
        let now = system::now();
        let added = self.store.import(path, now)?;
        self.count(now);
        Ok(added)
    }

    pub(crate) fn export_csv(&self, path: &Path) -> io::Result<()> {
        let spans = self.history()?.spans(&self.config.limits);
        records::replace(path, &day::csv(&spans, system::utc_offset()))
    }

    /// 이번 주 작업시간과 지금 고른 동물을 PNG 한 장으로 저장한다.
    pub(crate) fn export_card(&mut self, path: &Path) -> io::Result<()> {
        let now = system::now();
        self.count(now);
        let (offset, hour) = (system::utc_offset(), self.config.day_start_hour);
        let (week, today) = (day::week_start(now, offset, hour), day::day_start(now, offset, hour));
        let spans = self.history()?.spans(&self.config.limits);
        let begin = |i: usize| week + i as i64 * 86_400;
        let card = card::Card {
            sheet: &self.sheet,
            workout: self.workout,
            paint: &self.paint,
            days: std::array::from_fn(|i| records::total_in(&spans, begin(i), begin(i + 1))),
            today: ((today - week) / 86_400) as usize,
        };
        records::replace(path, &card.png().map_err(io::Error::other)?)
    }

    /// 연동 상태. 메모리에 있는 값이라 폴더가 느려도 바로 읽힌다.
    pub(crate) fn sync_status(&self) -> sync::Status {
        self.store.sync_status().clone()
    }
}

fn rules(config: &Config) -> Rules {
    Rules { limits: config.limits, folder: config.sync_folder.clone() }
}

/// 이번 주와 오늘을 계산하는 데 필요한 기록만 메모리에 둔다.
fn keep_from(now: i64, config: &Config) -> i64 {
    day::week_start(now, system::utc_offset(), config.day_start_hour)
}

/*
 * Fixed: 24DEC2026
 * Purpose: 제목 표시줄처럼 끌게 하던 방식을 버리고 마우스를 직접 처리하고, 바꾸기를 마치면 설정 창으로 돌아감. Windows의 어두운 모드와 고대비 모드를 따라감
 * Expected Effect: Dragging a corner resizes the window, dragging elsewhere moves it, and keyboard users return to where they were
 */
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
        // 아래 마우스 메시지는 옮길 수 있는 상태에서만 온다. 평소에는 클릭이 뒤로 통과한다.
        WM_LBUTTONDOWN => {
            let cursor = screen_point(window, lp);
            with_app(|a| {
                if a.movable {
                    a.drag = Some(Drag::start(a.shape, cursor));
                    SetCapture(window);
                }
            });
        }
        WM_MOUSEMOVE => {
            let cursor = screen_point(window, lp);
            with_app(|a| {
                if let Some(drag) = a.drag {
                    let shape = drag.to(cursor);
                    if shape != a.shape {
                        a.reshape(shape);
                    }
                }
            });
        }
        WM_LBUTTONUP => {
            with_app(App::drop_drag);
            ReleaseCapture();
        }
        WM_CAPTURECHANGED => {
            with_app(App::drop_drag);
        }
        WM_MOUSEWHEEL => {
            with_app(|a| {
                if a.movable && a.drag.is_none() {
                    a.turn_wheel((wp >> 16) as i16 as i32);
                }
            });
        }
        WM_SETCURSOR => {
            let mut p: POINT = zeroed();
            GetCursorPos(&mut p);
            let corner = with_app(|a| a.shape.corner((p.x, p.y))).flatten();
            let shape = match corner {
                Some(c) if c.right == c.bottom => IDC_SIZENWSE,
                Some(_) => IDC_SIZENESW,
                None => IDC_SIZEALL,
            };
            SetCursor(LoadCursorW(null_mut(), shape));
            return 1;
        }
        WM_KEYDOWN => {
            let done = with_app(|a| {
                let editing = a.editing.is_some();
                if editing {
                    a.edit_key(wp as u16);
                }
                editing && a.editing.is_none()
            });
            // 설정 창에서 시작했으면 그 창으로 돌아간다
            if done == Some(true) {
                ui::front(settings::CLASS);
            }
        }
        // 다른 곳을 누르면 바꾸기를 마친다
        WM_ACTIVATE if wp as u32 & 0xFFFF == WA_INACTIVE => {
            with_app(|a| a.end_edit(true));
        }
        // 메뉴를 열었다. 1초 안에 닫으면 `tick`이 알아채지 못하므로 여기서 적어 둔다.
        WM_ACTIVATE => {
            with_app(|a| a.used = true);
            // 키보드 초점은 Windows가 맡긴다
            return DefWindowProcW(window, msg, wp, lp);
        }
        WM_DISPLAYCHANGE => {
            with_app(|a| a.place());
        }
        tray::WM_TRAY => {
            if matches!(lp as u32, WM_LBUTTONUP | WM_RBUTTONUP) {
                tray::menu(window);
            }
        }
        WM_LANGUAGE => {
            // 다른 창을 여닫는 동안에도 초점이 옮겨 간다
            settings::keep_focus();
            // 뒤에 여는 창이 앞에 놓인다. 바꾸는 곳인 설정 창이 가려지지 않게 한다.
            ui::reopen(dex::CLASS, dex::open);
            ui::reopen(stats::CLASS, stats::open);
            ui::reopen(settings::CLASS, settings::open);
        }
        // 어두운 모드나 고대비 모드가 바뀌었을 수 있다. 다른 일을 하는 도중에도 오므로 끝난 뒤에 본다.
        WM_SETTINGCHANGE | WM_SYSCOLORCHANGE => {
            PostMessageW(window, WM_SKIN, 0, 0);
        }
        WM_SKIN => {
            with_app(App::apply_skin);
        }
        // 탐색기가 다시 시작되면 아이콘을 다시 만들어야 한다
        _ if msg != 0 && msg == TASKBAR_CREATED.get() => {
            with_app(App::tray_icon);
        }
        WM_ENDSESSION if wp != 0 => {
            with_app(App::finish);
        }
        WM_DESTROY => {
            with_app(|a| {
                a.finish();
                a.tray_remove();
            });
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(window, msg, wp, lp),
    }
    0
}

/// 메시지에 든 창 안쪽 좌표를 화면 좌표로 바꾼다.
unsafe fn screen_point(window: HWND, lp: LPARAM) -> (i32, i32) {
    let mut p = POINT { x: lp as i16 as i32, y: (lp >> 16) as i16 as i32 };
    ClientToScreen(window, &mut p);
    (p.x, p.y)
}

fn fail(message: &str) -> ! {
    let (text, title) = (wide(message), wide(lang::name()));
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONERROR) };
    std::process::exit(1)
}

/// 실행 옵션. 시험할 때만 쓴다: `--data 폴더`, `--exit-after 초`, `--size 퍼센트`
struct Options {
    data: Option<PathBuf>,
    exit_after: u32,
    size: Option<i32>,
}

fn options() -> Options {
    let mut o = Options { data: None, exit_after: 0, size: None };
    let mut args = update::args().map(|a| a.to_string_lossy().into_owned());
    while let (Some(name), Some(value)) = (args.next(), args.next()) {
        match name.as_str() {
            "--data" => o.data = Some(value.into()),
            "--exit-after" => o.exit_after = value.parse().unwrap_or(0),
            "--size" => o.size = value.parse().ok(),
            _ => {}
        }
    }
    o
}

/// 스토어판이 아닐 때 AppData에 만드는 기록 폴더
const HOME_FOLDER: &str = "PawMill";

/*
 * Fixed: 26DEC2026
 * Purpose: 스토어판은 앱 전용 폴더를 쓰게 함
 * Expected Effect: Store edition records live in one place and leave with the app
 */
/// 실행 파일 옆에 `data` 폴더가 있으면 그곳에, 아니면 사용자 폴더에 저장한다. 스토어판은 앱 전용 폴더만 쓴다.
fn data_dir() -> PathBuf {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default());
    if let Some(dir) = packaged::data_dir(&local) {
        return dir;
    }
    let beside = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("data")));
    beside.filter(|p| p.is_dir()).unwrap_or_else(|| local.join(HOME_FOLDER))
}

/// 스토어판을 처음 켰을 때 GitHub판의 기록을 가져온다.
fn adopt(dir: &Path) -> bool {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default());
    if packaged::data_dir(&local).is_none() {
        return false;
    }
    let old = local.join(HOME_FOLDER);
    packaged::adopt(&old, dir).unwrap_or_else(|e| {
        fail(&trf!(
            "기록을 읽을 수 없습니다.\n{}\n{}",
            "Could not read your records.\n{}\n{}",
            old.display(),
            e
        ))
    })
}

/*
 * Fixed: 30DEC2026
 * Purpose: 스택을 미리 받아 두고, 오류로 꺼지면 다시 켜지도록 Windows에 등록함
 * Expected Effect: The app survives when the PC runs out of memory, and after a crash it is back in seconds without a click
 */
/*
 * Fixed: 28DEC2026
 * Purpose: 업데이트 시험용 빌드는 --data 없이 켜지지 않게 함
 * Expected Effect: A leftover test build can never run in place of the real app
 */
/*
 * Fixed: 26DEC2026
 * Purpose: 스토어판을 처음 켜면 GitHub판의 기록을 먼저 가져옴
 * Expected Effect: People who move to the Store edition keep their hours
 */
/*
 * Fixed: 24DEC2026
 * Purpose: 업데이트와 파일 선택을 창을 만들기 전에 처리하고, 첫 실행 때 자동 시작을 묻고, 그림 미리보기와 설정한 핫키 등록을 추가. 첫 실행 질문은 강아지가 인사하는 창으로 바꿈
 * Expected Effect: Helper processes stay small, new users can start the app with Windows only if they say yes, artists can check their work without installing Rust, and any hotkey works
 */
fn main() {
    if update::command() {
        return;
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--pick") {
        return pick::run(&args[1..]);
    }
    grow_stack();
    let options = options();
    if update::TEST && options.data.is_none() {
        return;
    }
    // 그림 파일을 실행 파일에 끌어다 놓으면 경로가 첫 인자로 온다
    let preview = args.first().filter(|a| a.to_lowercase().ends_with(".png"));
    let testing = options.data.is_some() || preview.is_some();
    let class = wide(CLASS);
    unsafe {
        if !testing || update::TEST {
            CreateMutexW(null(), 0, wide(update::APP_LOCK).as_ptr());
            if GetLastError() == ERROR_ALREADY_EXISTS {
                PostMessageW(FindWindowW(class.as_ptr(), null()), WM_SHOW_AGAIN, 0, 0);
                return;
            }
        }
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    // 설정을 읽기 전에는 Windows 표시 언어를 따른다
    lang::set(system::language());
    let dir = options.data.unwrap_or_else(|| match preview {
        Some(_) => std::env::temp_dir().join("PawMill-preview"),
        None => data_dir(),
    });
    if (!testing || update::TEST) && update::begin(&dir) {
        return;
    }
    let config_path = dir.join("config.txt");
    if let Err(e) = fs::create_dir_all(&dir) {
        fail(&trf!(
            "기록 폴더를 만들 수 없습니다.\n{}\n{}",
            "Could not create the data folder.\n{}\n{}",
            dir.display(),
            e
        ));
    }
    let adopted = !testing && adopt(&dir);
    let first_run = !config_path.exists();
    if first_run {
        let _ = fs::write(&config_path, default_config());
    }
    let config = fs::read_to_string(&config_path).map_or_else(|_| Config::default(), |t| Config::parse(&t));
    lang::set(config.language.resolve(system::language()));
    let config_time = fs::metadata(&config_path).and_then(|m| m.modified()).ok();
    let now = system::now();
    let week = keep_from(now, &config);
    let mut store = Store::open(&dir, rules(&config), week, now).unwrap_or_else(|e| {
        fail(&trf!(
            "기록을 읽을 수 없습니다.\n{}\n{}",
            "Could not read your records.\n{}\n{}",
            dir.display(),
            e
        ))
    });
    let state = fs::read(dir.join("state.txt")).unwrap_or_default();
    let mut state = State::parse(&String::from_utf8_lossy(&state));
    let unlocked = state.unlock(store.count(&[], week, week, now).2);
    state.all = config.unlock_all;
    let friend = state.friend();
    state.character = Some(friend.id.into());
    let mut workout = state.workout();
    if !friend.can(workout) {
        workout = Workout::Treadmill;
    }
    let preview = preview.map(|path| fs::read(path).map_err(|e| e.to_string())).transpose();
    let sheet = preview.as_ref().map_err(|e| e.clone()).and_then(|png| match png {
        // 운동 그림이 아니면 기본 그림으로 읽고, 그것도 아니면 규격을 알려 준다
        Some(png) => {
            let (first, base) = (Workout::ALL[1], Sheet::from_png(png));
            workout = if base.is_err() { first } else { Workout::Treadmill };
            base.or_else(|e| FRIENDS[0].try_on(png, first).map_err(|_| e))
        }
        None => friend.sheet(workout),
    });
    let sheet = sheet.unwrap_or_else(|e| {
        fail(&trf!("캐릭터 그림을 읽을 수 없습니다.\n{}", "Could not read the character image.\n{}", e))
    });
    let preview = preview.ok().flatten();

    unsafe {
        let instance = GetModuleHandleW(null());
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(window_proc);
        wc.hInstance = instance;
        wc.lpszClassName = class.as_ptr();
        RegisterClassW(&wc);
        let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let title = wide(lang::name());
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
            fail(tr!("창을 만들 수 없습니다.", "Could not create the window."));
        }
        // 처음에는 화면 배율에 가까운 정수배로 띄운다
        let size = options.size.or(state.size).unwrap_or((GetDpiForSystem() as i32 + 48) / 96 * 100);
        let shape = Shape { x: 0, y: 0, size: shape::snap(size) };
        let surface = Surface::new(shape)
            .unwrap_or_else(|| fail(tr!("그림을 표시할 수 없습니다.", "Could not display the image.")));
        let mut app = App {
            window,
            dir,
            config,
            config_time,
            hotkey: None,
            state,
            store,
            tracker: Tracker::default(),
            foreground: Foreground::default(),
            used: false,
            sheet,
            workout,
            surface,
            paint: Paint::default(),
            shown: None,
            step: 0,
            ticks: 0,
            mood: Mood::Sleep,
            today: 0,
            week: 0,
            total: 0,
            locked: false,
            paused: preview.is_some(),
            preview,
            notice: None,
            tray_tip: String::new(),
            hidden: false,
            covered: false,
            shape,
            movable: false,
            editing: None,
            drag: None,
            wheel: 0,
        };
        TASKBAR_CREATED.set(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
        if unlocked {
            app.save_state();
        }
        app.apply_skin();
        app.place();
        app.tray_icon();
        app.tick();
        app.apply_visibility();
        app.used = true;
        APP.set(Some(app));

        SetTimer(window, TICK, 1000, None);
        if options.exit_after > 0 {
            SetTimer(window, QUIT, options.exit_after * 1000, None);
        }
        with_app(|a| {
            // 미리보기는 켜져 있는 총총의 핫키와 겹친다
            if a.preview.is_none() && !a.set_hotkey(a.config.hotkey) {
                a.hotkey_notice();
            }
        });
        WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);

        if !testing || update::TEST {
            system::restart_after_crash();
        }
        if !testing && (adopted && dialog::moved() || first_run && dialog::welcome()) {
            system::set_autostart(true);
        }

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            ui::dispatch(&msg);
        }
    }
}
