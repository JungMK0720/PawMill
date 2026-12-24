/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 통계 창
 */

use crate::ui;
use pawmill::tr;
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

pub const CLASS: &str = "PawMillStats";

pub fn open() {
    ui::open(CLASS, tr!("총총 통계", "PawMill Statistics"), 560, 420, Some(proc));
}

unsafe extern "system" fn proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            ui::paint(window, |p| {
                p.text(tr!("작업시간 기록", "Work time"), (24, 20, 512, 32), 20, true, ui::INK, DT_LEFT)
            });
            0
        }
        _ => ui::default(window, msg, wp, lp),
    }
}
