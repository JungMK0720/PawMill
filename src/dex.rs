/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 해금한 동물을 보고 함께 달릴 동물을 고르는 도감 창
 */

use crate::{ui, with_app};
use pawmill::{day, friends::FRIENDS, tr, trf};
use std::{cell::RefCell, ptr::null};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

pub const CLASS: &str = "PawMillDex";

type Area = (i32, i32, i32, i32);

const COLUMNS: usize = 3;
const CARD: (i32, i32) = (176, 200);
/// 카드 안에서 그림이 놓이는 크기
const PICTURE: (i32, i32) = (160, 138);

const PAPER: COLORREF = ui::rgb(0xFF, 0xFF, 0xFF);
const LOCKED: COLORREF = ui::rgb(0xF7, 0xF0, 0xE4);
const LINE: COLORREF = ui::rgb(0xE4, 0xD8, 0xC8);
const SHADOW: u32 = 0xFFCF_C2B4;

/// 화면에 보이는 값
#[derive(Clone, Copy, Default)]
struct Shown {
    total: i64,
    /// 앞에서부터 이만큼 열렸다
    open: usize,
    /// 지금 달리는 동물
    running: &'static str,
}

struct Dex {
    /// 앉은 모습과 그 너비
    pictures: Vec<(Vec<u32>, usize)>,
    /// 키보드로 고르는 중인 칸. 키를 누르기 전에는 표시하지 않는다.
    focus: Option<usize>,
    shown: Shown,
}

thread_local! {
    /// 창이 열려 있는 동안에만 있다
    static DEX: RefCell<Option<Dex>> = const { RefCell::new(None) };
}

pub fn open() {
    ui::open(CLASS, tr!("총총 도감", "PawMill Friends"), 600, 536, Some(proc));
}

fn now() -> Shown {
    with_app(|a| Shown { total: a.total, open: a.state.open_friends, running: a.state.friend().id })
        .unwrap_or_default()
}

fn card(i: usize) -> Area {
    let (column, row) = ((i % COLUMNS) as i32, (i / COLUMNS) as i32);
    (24 + column * (CARD.0 + 12), 56 + row * (CARD.1 + 12), CARD.0, CARD.1)
}

/// 이 자리에 있는 열린 동물
fn hit(window: HWND, x: i32, y: i32) -> Option<usize> {
    let inside = |i: &usize| {
        let (cx, cy, w, h) = card(*i);
        let p = |n| ui::px(window, n);
        (p(cx)..p(cx + w)).contains(&x) && (p(cy)..p(cy + h)).contains(&y)
    };
    (0..now().open).find(inside)
}

fn choose(window: HWND, i: usize) {
    with_app(|a| a.choose(i));
    unsafe { InvalidateRect(window, null(), 0) };
}

/// 모서리를 깎은 상자. 두께가 고르도록 실제 픽셀로 계산한다.
fn frame(p: &ui::Painter, area: Area, grow: i32, t: i32, line: COLORREF, fill: COLORREF) {
    let r = p.rect(area);
    let paint = |dx: i32, dy: i32, color| unsafe {
        let r = RECT {
            left: r.left - grow + dx,
            top: r.top - grow + dy,
            right: r.right + grow - dx,
            bottom: r.bottom + grow - dy,
        };
        let brush = CreateSolidBrush(color);
        FillRect(p.dc, &r, brush);
        DeleteObject(brush);
    };
    paint(t, 0, line);
    paint(0, t, line);
    paint(t, t, fill);
}

impl Dex {
    fn new() -> Dex {
        let pictures = FRIENDS.iter().map(|f| f.sheet().map(|s| s.sitting()).unwrap_or_default());
        Dex { pictures: pictures.collect(), focus: None, shown: now() }
    }

    fn paint(&self, window: HWND, p: &ui::Painter) {
        let Shown { total, open, running } = self.shown;
        let unit = ui::px(window, 1);
        // 모든 동물을 같은 배율로 그린다
        let fit = |(pixels, width): &(Vec<u32>, usize)| {
            let height = pixels.len() / (*width).max(1);
            (ui::px(window, PICTURE.0) / (*width).max(1) as i32)
                .min(ui::px(window, PICTURE.1) / height.max(1) as i32)
        };
        let zoom = self.pictures.iter().map(fit).min().unwrap_or(1).max(1);

        p.text(
            tr!("함께 달리는 친구들", "Your running friends"),
            (24, 14, 552, 30),
            20,
            true,
            ui::INK,
            DT_LEFT,
        );
        for (i, friend) in FRIENDS.iter().enumerate() {
            let area @ (x, y, w, _) = card(i);
            let (open, current) = (i < open, friend.id == running);
            if self.focus == Some(i) {
                frame(p, area, 4 * unit, 2 * unit, ui::INK, ui::BACK);
            }
            let (t, line) = if current { (2 * unit, ui::ACCENT) } else { (unit, LINE) };
            frame(p, area, 0, t, line, if open { PAPER } else { LOCKED });

            let (pixels, width) = &self.pictures[i];
            if !pixels.is_empty() {
                let units = |n: usize| n as i32 * zoom * 96 / ui::px(window, 96);
                let px = x + (w - units(*width)) / 2;
                let py = y + 8 + PICTURE.1 - units(pixels.len() / width);
                if open {
                    p.image(pixels, *width, px, py, zoom);
                } else {
                    let dark: Vec<u32> = pixels.iter().map(|&c| if c == 0 { 0 } else { SHADOW }).collect();
                    p.image(&dark, *width, px, py, zoom);
                }
            }
            let (name, color) = match (open, current) {
                (true, true) => (trf!("{} · 달리는 중", "{} · running", friend.name()), ui::ACCENT),
                (true, false) => (friend.name().into(), ui::INK),
                _ => (friend.name().into(), ui::FAINT),
            };
            let note = if open {
                trf!("제작 {}", "Art by {}", friend.author)
            } else {
                trf!("앞으로 {}", "{} to go", day::hm(friend.left(total) + 59))
            };
            p.text(&name, (x + 6, y + 150, w - 12, 22), 14, true, color, DT_CENTER);
            p.text(&note, (x + 6, y + 172, w - 12, 18), 12, false, ui::FAINT, DT_CENTER);
        }

        let area @ (x, y, w, _) = card(FRIENDS.len());
        frame(p, area, 0, unit, LINE, ui::BACK);
        p.text("?", (x, y + 40, w, 80), 56, true, LINE, DT_CENTER);
        p.text("To Be Opened", (x, y + 150, w, 22), 14, true, ui::FAINT, DT_CENTER);

        let sum = trf!("누적 작업시간 {}", "Total work time {}", day::hm(total));
        p.text(&sum, (24, 480, 552, 22), 14, true, ui::INK, DT_LEFT);
        let license =
            tr!("그림은 생성형 AI로 만들었습니다 · CC BY 4.0", "Artwork made with generative AI · CC BY 4.0");
        p.text(license, (24, 502, 552, 20), 12, false, ui::FAINT, DT_LEFT);
    }

    /// 초점을 옮긴다. 옮기는 키가 아니면 거짓.
    fn move_focus(&mut self, key: u16, back: bool) -> bool {
        let n = FRIENDS.len();
        let running = FRIENDS.iter().position(|f| f.id == self.shown.running).unwrap_or(0);
        let Some(at) = self.focus else {
            // 처음 누른 키는 지금 달리는 동물에 초점을 보여주기만 한다
            let moves = matches!(key, VK_TAB | VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN);
            self.focus = moves.then_some(running);
            return moves;
        };
        let to = match key {
            VK_TAB if back => (at + n - 1) % n,
            VK_TAB => (at + 1) % n,
            VK_LEFT => at.saturating_sub(1),
            VK_RIGHT => at + 1,
            VK_UP => at.checked_sub(COLUMNS).unwrap_or(at),
            VK_DOWN => at + COLUMNS,
            _ => return false,
        };
        self.focus = Some(if to < n { to } else { at });
        true
    }
}

fn with_dex<R>(f: impl FnOnce(&mut Dex) -> R) -> Option<R> {
    DEX.with(|d| d.try_borrow_mut().ok()?.as_mut().map(f))
}

unsafe extern "system" fn proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            DEX.set(Some(Dex::new()));
            SetTimer(window, 1, 1000, None);
        }
        WM_DESTROY => DEX.set(None),
        WM_PAINT => {
            let now = now();
            ui::paint(window, |p| {
                with_dex(|d| {
                    d.shown = now;
                    d.paint(window, p);
                });
            });
        }
        // 화면에 보이는 분이나 동물이 바뀌었을 때만 다시 그린다
        WM_TIMER => {
            let key = |s: Shown| (s.total / 60, s.open, s.running);
            if with_dex(|d| key(d.shown) != key(now())) == Some(true) {
                InvalidateRect(window, null(), 0);
            }
        }
        // Tab, 화살표, Enter를 직접 받는다
        WM_GETDLGCODE => return DLGC_WANTALLKEYS as LRESULT,
        WM_KEYDOWN => {
            let key = wp as u16;
            if matches!(key, VK_RETURN | VK_SPACE) {
                if let Some(i) = with_dex(|d| d.focus).flatten() {
                    choose(window, i);
                }
            } else if with_dex(|d| d.move_focus(key, GetKeyState(VK_SHIFT as i32) < 0)) == Some(true) {
                InvalidateRect(window, null(), 0);
            } else {
                return ui::default(window, msg, wp, lp);
            }
        }
        WM_LBUTTONUP => {
            if let Some(i) = hit(window, lp as i16 as i32, (lp >> 16) as i16 as i32) {
                with_dex(|d| d.focus = None);
                choose(window, i);
            }
        }
        WM_SETCURSOR if lp as u16 as u32 == HTCLIENT => {
            let mut p = POINT { x: 0, y: 0 };
            GetCursorPos(&mut p);
            ScreenToClient(window, &mut p);
            let shape = if hit(window, p.x, p.y).is_some() { IDC_HAND } else { IDC_ARROW };
            SetCursor(LoadCursorW(std::ptr::null_mut(), shape));
            return 1;
        }
        _ => return ui::default(window, msg, wp, lp),
    }
    0
}
