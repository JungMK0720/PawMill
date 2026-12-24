/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 설정 창
 */

use crate::ui;
use pawmill::tr;
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

pub const CLASS: &str = "PawMillSettings";

pub fn open() {
    ui::open(CLASS, tr!("총총 설정", "PawMill Settings"), 560, 420, Some(proc));
}

unsafe extern "system" fn proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            ui::paint(window, |p| {
                p.text(tr!("설정", "Settings"), (24, 20, 512, 32), 20, true, ui::INK, DT_LEFT)
            });
            0
        }
        _ => ui::default(window, msg, wp, lp),
    }
}
