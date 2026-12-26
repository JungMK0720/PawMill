/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 강아지가 나오는 알림 창과 묻는 창
 *
 * 창은 필요할 때만 만들고 닫으면 모두 해제한다. `with_app` 안에서 부르면 안 된다.
 */

use crate::{
    ui::{self, ACCENT, BACK, INK, LINE, PAPER},
    with_app,
};
use pawmill::{friends::FRIENDS, lang, skin, tr, workout::Workout};
use std::{cell::Cell, mem::zeroed, ptr::null_mut};
use windows_sys::{
    w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::Diagnostics::Debug::MessageBeep,
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

const CLASS: &str = "PawMillDialog";
const STYLE: u32 = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN;
const SS_OWNERDRAW: u32 = 0xD;

const HEAD: i32 = 100;
const BODY: i32 = 101;

const WIDTH: i32 = 480;
const MARGIN: i32 = 24;
/// 강아지가 놓이는 너비와 높이
const PICTURE: i32 = 136;
/// 그림의 한 변. 칸보다 조금 커도 되어 104픽셀 그림까지 150% 배율에서 두 배로 보인다.
const PICTURE_MAX: i32 = 139;
const TEXT_X: i32 = MARGIN + PICTURE + 20;
const TEXT_W: i32 = WIDTH - MARGIN - TEXT_X;
const HEAD_SIZE: i32 = 16;
const BODY_SIZE: i32 = 13;
const BUTTON_H: i32 = 32;

struct Dialog {
    owner: HWND,
    /// 스킨의 그림이나 앉은 강아지와 그 너비
    dog: (Vec<u32>, usize),
    /// 글과 그림이 놓이는 높이
    height: i32,
    /// 처음에 초점이 있고 색을 채워 그리는 버튼
    main: i32,
    yes: Cell<bool>,
}

/// 알릴 일이 있을 때. 첫 줄은 제목처럼 크게 보인다.
pub fn alert(owner: HWND, text: &str) {
    unsafe { MessageBeep(MB_ICONWARNING) };
    show(owner, text, &[(IDNO, tr!("확인", "OK"))], IDNO);
}

/// 되돌리기 어려운 일을 하기 전에 묻는다. `action`은 그 일을 하는 버튼의 이름이다.
/// 실수로 Enter를 눌러도 괜찮도록 "취소"가 기본이다.
pub fn confirm(owner: HWND, text: &str, action: &str) -> bool {
    unsafe { MessageBeep(MB_ICONWARNING) };
    show(owner, text, &[(IDYES, action), (IDNO, tr!("취소", "Cancel"))], IDNO)
}

/// 처음 실행했을 때의 인사. Windows와 함께 시작하겠다고 하면 참이다.
pub fn welcome() -> bool {
    let text = tr!(
        "안녕하세요, 총총이에요\n\n켜 두기만 하면 작업시간을 재 드려요.\nWindows를 켤 때 저도 함께 시작할까요?\n\n나중에 트레이 메뉴에서 바꿀 수 있어요.",
        "Hi, I'm PawMill\n\nJust leave me running and I'll track your work time.\nShould I start when Windows starts?\n\nYou can change this later from the tray menu."
    );
    let buttons = [(IDYES, tr!("함께 시작", "Start with Windows")), (IDNO, tr!("나중에", "Not now"))];
    show(null_mut(), text, &buttons, IDYES)
}

/// 스토어판이 GitHub판의 기록을 가져온 뒤의 인사. Windows와 함께 시작하겠다고 하면 참이다.
pub fn moved() -> bool {
    let text = tr!(
        "쓰던 기록을 모두 가져왔어요\n\n이제 시간은 이 앱에 쌓여요. 전에 내려받은 pawmill.exe는 지워 주세요.\nWindows를 켤 때 저도 함께 시작할까요?",
        "I brought your records with me\n\nNew hours are saved in this app from now on, so please delete the pawmill.exe you downloaded before.\nShould I start when Windows starts?"
    );
    let buttons = [(IDYES, tr!("함께 시작", "Start with Windows")), (IDNO, tr!("나중에", "Not now"))];
    show(null_mut(), text, &buttons, IDYES)
}

/// 답할 때까지 기다린다. 그동안에도 측정은 계속된다. 닫거나 앱을 끝내면 거짓이다.
fn show(owner: HWND, text: &str, buttons: &[(i32, &str)], main: i32) -> bool {
    let (head, body) = text.split_once('\n').unwrap_or(("", text));
    let body = body.trim_start();
    unsafe {
        let window = ui::create(CLASS, lang::name(), STYLE, owner, Some(proc));
        if window.is_null() {
            return false;
        }
        let mut y = MARGIN;
        for (id, text, size, bold) in [(HEAD, head, HEAD_SIZE, true), (BODY, body, BODY_SIZE, false)] {
            if !text.is_empty() {
                let h = ui::text_size(window, text, TEXT_W, size, bold).1;
                ui::child(window, "STATIC", text, SS_OWNERDRAW, id, (TEXT_X, y, TEXT_W, h));
                y += h + 10;
            }
        }
        let height = (y - 10 - MARGIN).max(PICTURE);
        let top = MARGIN + height + 20;
        let mut right = WIDTH - MARGIN;
        let mut places = vec![];
        for &(id, name) in buttons.iter().rev() {
            let w = (ui::text_size(window, name, TEXT_W, BODY_SIZE, true).0 + 36).max(96);
            places.push((id, name, (right - w, top, w, BUTTON_H)));
            right -= w + 10;
        }
        // 만든 순서가 Tab 순서이므로 왼쪽부터 만든다
        for (id, name, area) in places.into_iter().rev() {
            ui::child(window, "BUTTON", name, WS_TABSTOP | BS_OWNERDRAW as u32, id, area);
        }
        let picture = with_app(|a| a.skin_picture()).flatten();
        let picture = picture.map(|p| skin::shrink(p, ui::px(window, PICTURE_MAX) as usize));
        let dog = || FRIENDS[0].sheet(Workout::default()).map(|s| s.sitting()).unwrap_or_default();
        let dialog = Dialog { owner, dog: picture.unwrap_or_else(dog), height, main, yes: Cell::new(false) };
        SetPropW(window, w!("dialog"), &dialog as *const Dialog as HANDLE);
        if !owner.is_null() {
            EnableWindow(owner, 0);
        }
        ui::fit(window, STYLE, WIDTH, top + BUTTON_H + 20, owner);
        ShowWindow(window, SW_SHOW);
        SetForegroundWindow(window);
        SetFocus(GetDlgItem(window, main));

        let mut msg: MSG = zeroed();
        while IsWindow(window) != 0 {
            if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
                // 앱을 끝내는 중이다. 바깥의 메시지 반복도 끝나도록 다시 알린다.
                close(window);
                PostQuitMessage(msg.wParam as i32);
                return false;
            }
            ui::dispatch(&msg);
        }
        dialog.yes.get()
    }
}

/// 창이 열려 있는 동안 `show`가 들고 있는 값
unsafe fn state<'a>(window: HWND) -> Option<&'a Dialog> {
    (GetPropW(window, w!("dialog")) as *const Dialog).as_ref()
}

unsafe fn close(window: HWND) {
    // 먼저 켜 두어야 닫은 뒤 다른 앱이 아니라 원래 창으로 돌아간다
    if let Some(d) = state(window).filter(|d| !d.owner.is_null()) {
        EnableWindow(d.owner, 1);
        if GetActiveWindow() == window {
            SetActiveWindow(d.owner);
        }
    }
    DestroyWindow(window);
}

unsafe extern "system" fn proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => ui::paint(window, |p| {
            let Some(d) = state(window) else { return };
            let (pixels, width) = &d.dog;
            if *width > 0 {
                let side = (*width).max(pixels.len() / width) as i32;
                let zoom = ((ui::px(window, 96) + 48) / 96).min(ui::px(window, PICTURE_MAX) / side).max(1);
                let units = |n: usize| n as i32 * zoom * 96 / ui::px(window, 96);
                let x = MARGIN + (PICTURE - units(*width)) / 2;
                let y = MARGIN + (d.height - units(pixels.len() / width)) / 2;
                p.image(pixels, *width, x, y, zoom);
            }
        }),
        WM_DRAWITEM => {
            let main = state(window).map(|d| d.main);
            ui::paint_item(window, lp, |p, item| {
                let text = ui::text(item.control);
                let area = item.area(window);
                match item.id as i32 {
                    id @ (HEAD | BODY) => {
                        let size = if id == HEAD { HEAD_SIZE } else { BODY_SIZE };
                        p.fill(area, BACK);
                        p.lines(&text, area, size, id == HEAD, INK);
                    }
                    id => {
                        let filled = main == Some(id);
                        let (line, fill, ink) =
                            if filled { (ACCENT, ACCENT, PAPER) } else { (LINE, PAPER, INK) };
                        p.fill(area, BACK);
                        p.frame(area, 0, ui::px(window, 1), line, if item.selected() { LINE } else { fill });
                        p.text(
                            &text,
                            area,
                            BODY_SIZE,
                            true,
                            if item.selected() { INK } else { ink },
                            DT_CENTER,
                        );
                    }
                }
            });
            return 1;
        }
        WM_COMMAND => match (wp & 0xFFFF) as i32 {
            // Enter는 초점이 있는 버튼을 누른다
            IDOK => {
                let focus = GetFocus();
                if IsChild(window, focus) != 0 {
                    SendMessageW(window, WM_COMMAND, GetDlgCtrlID(focus) as usize, focus as isize);
                }
            }
            id @ (IDYES | IDNO | IDCANCEL) => {
                if let Some(d) = state(window) {
                    d.yes.set(id == IDYES);
                }
                close(window);
            }
            _ => {}
        },
        WM_CLOSE => close(window),
        WM_NCDESTROY => {
            RemovePropW(window, w!("dialog"));
            return ui::default(window, msg, wp, lp);
        }
        _ => return ui::default(window, msg, wp, lp),
    }
    0
}
