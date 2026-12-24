//! 도감 창

use crate::ui;
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

pub fn open() {
    ui::open("PawMillDex", "PawMill 도감", 560, 420, Some(proc));
}

unsafe extern "system" fn proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            ui::paint(window, |p| p.text("함께 달린 친구들", (24, 20, 512, 32), 20, true, ui::INK, DT_LEFT));
            0
        }
        _ => ui::default(window, msg, wp, lp),
    }
}
