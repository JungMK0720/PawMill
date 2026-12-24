/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 트레이 아이콘과 메뉴
 */

use crate::{
    dex, settings, stats,
    system::{self, wide},
    with_app, App,
};
use pawmill::{day, lang, render, tr, trf};
use std::{
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::Shell::*, UI::WindowsAndMessaging::*};

pub const WM_TRAY: u32 = WM_APP + 2;

const SHOW: usize = 1;
const PAUSE: usize = 2;
const DEX: usize = 3;
const STATS: usize = 4;
const SETTINGS: usize = 5;
const AUTOSTART: usize = 6;
const EXIT: usize = 7;
const EDIT: usize = 8;
const HOME: usize = 9;
/// 뒤에 퍼센트를 더한다
const SIZE: usize = 1000;
const SIZES: [usize; 9] = [75, 100, 125, 150, 175, 200, 250, 300, 400];

fn data(window: HWND) -> NOTIFYICONDATAW {
    let mut d: NOTIFYICONDATAW = unsafe { zeroed() };
    d.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    d.hWnd = window;
    d.uID = 1;
    d
}

/*
 * Fixed: 24DEC2026
 * Purpose: Windows가 줄이지 않도록 화면에 필요한 크기로 직접 만듦
 * Expected Effect: The outline of the tray icon stays sharp at every display scale
 */
/// 앉아 있는 동물의 얼굴로 아이콘을 만든다.
fn icon(app: &App) -> HICON {
    unsafe {
        let n = GetSystemMetrics(SM_CXSMICON).clamp(16, 64);
        let pixels = render::face(&app.sheet, n as usize);
        let mask = vec![0u8; (n * n) as usize];
        let color = CreateBitmap(n, n, 1, 32, pixels.as_ptr() as _);
        let mask = CreateBitmap(n, n, 1, 1, mask.as_ptr() as _);
        let info = ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let icon = CreateIconIndirect(&info);
        DeleteObject(color);
        DeleteObject(mask);
        icon
    }
}

impl App {
    fn tip(&self) -> String {
        let paused = if self.paused { tr!(" (일시정지)", " (paused)") } else { "" };
        trf!("총총 오늘 {}{paused}", "PawMill today {}{paused}", day::hm(self.today))
    }

    /// 아이콘을 만들거나 동물이 바뀌었을 때 다시 만든다.
    pub fn tray_icon(&mut self) {
        let mut d = data(self.window);
        d.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        d.uCallbackMessage = WM_TRAY;
        d.hIcon = icon(self);
        self.tray_tip = self.tip();
        copy(&mut d.szTip, &self.tray_tip);
        unsafe {
            if Shell_NotifyIconW(NIM_MODIFY, &d) == 0 {
                Shell_NotifyIconW(NIM_ADD, &d);
            }
            DestroyIcon(d.hIcon);
        }
    }

    /// 시간이 바뀌었을 때만 풍선 도움말을 고친다.
    pub fn tray_update(&mut self) {
        let tip = self.tip();
        if tip != self.tray_tip {
            let mut d = data(self.window);
            d.uFlags = NIF_TIP;
            copy(&mut d.szTip, &tip);
            unsafe { Shell_NotifyIconW(NIM_MODIFY, &d) };
            self.tray_tip = tip;
        }
    }

    pub fn tray_remove(&self) {
        unsafe { Shell_NotifyIconW(NIM_DELETE, &data(self.window)) };
    }
}

fn copy(to: &mut [u16], text: &str) {
    let max = to.len() - 1;
    for (a, b) in to[..max].iter_mut().zip(text.encode_utf16()) {
        *a = b;
    }
}

/*
 * Fixed: 24DEC2026
 * Purpose: 크기를 배율 3단계에서 퍼센트로 바꾸고 화면에서 바꾸기, 처음 위치로, 영어 문구를 추가
 * Expected Effect: Users can pick a comfortable size and recover a misplaced window in their own language
 */
/// 메뉴를 띄우고 고른 일을 한다. 메뉴가 떠 있는 동안에도 측정은 계속되어야 하므로
/// `with_app` 바깥에서 기다린다.
pub fn menu(window: HWND) {
    let Some((head, hidden, paused, size)) = with_app(|a| {
        let head =
            trf!("오늘 {}  ·  이번 주 {}", "Today {}  ·  This week {}", day::hm(a.today), day::hm(a.week));
        (head, a.hidden, a.paused, a.shape.size as usize)
    }) else {
        return;
    };
    let autostart = system::autostart();
    let chosen = unsafe {
        let menu = CreatePopupMenu();
        let sizes = CreatePopupMenu();
        let add = |m: HMENU, id: usize, text: &str, checked: bool| {
            let flags = MF_STRING | if checked { MF_CHECKED } else { 0 };
            AppendMenuW(m, flags, id, wide(text).as_ptr());
        };
        let line = || AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, wide(&head).as_ptr());
        line();
        let show = if hidden { tr!("보이기", "Show") } else { tr!("감추기", "Hide") };
        add(menu, SHOW, &format!("{show}\tCtrl+Alt+D"), false);
        add(menu, PAUSE, tr!("일시정지", "Pause"), paused);
        line();
        add(menu, DEX, tr!("도감", "Friends"), false);
        add(menu, STATS, tr!("통계", "Statistics"), false);
        add(menu, SETTINGS, tr!("설정", "Settings"), false);
        add(sizes, EDIT, tr!("화면에서 바꾸기", "Adjust on screen"), false);
        add(sizes, HOME, tr!("처음 위치로", "Reset position"), false);
        AppendMenuW(sizes, MF_SEPARATOR, 0, null());
        for n in SIZES {
            add(sizes, SIZE + n, &format!("{n}%"), n == size);
        }
        AppendMenuW(menu, MF_POPUP, sizes as usize, wide(tr!("위치와 크기", "Position and size")).as_ptr());
        add(menu, AUTOSTART, tr!("Windows 시작 시 실행", "Start with Windows"), autostart);
        line();
        add(menu, EXIT, tr!("종료", "Quit"), false);

        let mut p: POINT = zeroed();
        GetCursorPos(&mut p);
        // 이렇게 해야 메뉴 바깥을 눌렀을 때 닫힌다
        SetForegroundWindow(window);
        let id = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY, p.x, p.y, 0, window, null());
        PostMessageW(window, WM_NULL, 0, 0);
        DestroyMenu(menu);
        id as usize
    };
    match chosen {
        SHOW => {
            with_app(|a| {
                a.hidden = !hidden;
                a.apply_visibility();
            });
        }
        PAUSE => {
            with_app(|a| {
                a.paused = !paused;
                a.tick();
            });
        }
        DEX => dex::open(),
        STATS => stats::open(),
        SETTINGS => settings::open(),
        AUTOSTART => {
            if !system::set_autostart(!autostart) {
                let text =
                    tr!("자동 실행 설정을 바꾸지 못했습니다.", "Could not change the startup setting.");
                let (text, title) = (wide(text), wide(lang::name()));
                unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONWARNING) };
            }
        }
        EXIT => {
            unsafe { DestroyWindow(window) };
        }
        EDIT => {
            with_app(App::edit);
            // Enter, Esc, 화살표를 받는다
            unsafe { SetForegroundWindow(window) };
        }
        HOME => {
            with_app(|a| {
                a.state.position = None;
                a.place();
                a.save_shape();
            });
        }
        n if n > SIZE => {
            with_app(|a| a.resize((n - SIZE) as i32));
        }
        _ => {}
    }
}
