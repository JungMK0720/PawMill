//! 측정에 필요한 Windows 상태를 읽는다. 읽은 앱 경로와 창 제목은 저장하지 않는다.

use std::{
    mem::{size_of, zeroed},
    time::{SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{SystemInformation::*, Threading::*, Time::SystemTimeToTzSpecificLocalTime},
    UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// UTC 초
pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// 현지 시각과 UTC의 차이(초)
pub fn utc_offset() -> i64 {
    unsafe {
        let (mut utc, mut local): (SYSTEMTIME, SYSTEMTIME) = (zeroed(), zeroed());
        GetSystemTime(&mut utc);
        if SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut local) == 0 {
            return 0;
        }
        let minutes = |t: &SYSTEMTIME| t.wHour as i64 * 60 + t.wMinute as i64;
        let day = match (local.wDay as i64 - utc.wDay as i64, local.wMonth == utc.wMonth) {
            (d, true) => d,
            // 달이 다르면 큰 날짜가 이전 달의 마지막 날이다
            (d, false) => -d.signum(),
        };
        (day * 1440 + minutes(&local) - minutes(&utc)) * 60
    }
}

/// 마지막 키보드·마우스 입력 후 지난 초
pub fn idle_seconds() -> i64 {
    unsafe {
        let mut l = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        if GetLastInputInfo(&mut l) == 0 {
            return 0;
        }
        (GetTickCount().wrapping_sub(l.dwTime) / 1000) as i64
    }
}

pub fn key_down(key: u16) -> bool {
    unsafe { GetAsyncKeyState(key as i32) < 0 }
}

/// 전체 화면 앱이나 발표가 떠 있는지
pub fn fullscreen() -> bool {
    unsafe {
        let mut s = 0;
        SHQueryUserNotificationState(&mut s) == S_OK
            && matches!(s, QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE)
    }
}

/// 맨 앞 창의 앱 경로. 같은 창이면 다시 묻지 않는다.
#[derive(Default)]
pub struct Foreground {
    window: usize,
    pid: u32,
    pub path: String,
}

impl Foreground {
    pub fn update(&mut self) {
        unsafe {
            let window = GetForegroundWindow();
            let mut pid = 0;
            GetWindowThreadProcessId(window, &mut pid);
            if (window as usize, pid) == (self.window, self.pid) {
                return;
            }
            self.window = window as usize;
            self.pid = pid;
            self.path.clear();
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if !process.is_null() {
                let mut buf = [0u16; 1024];
                let mut len = buf.len() as u32;
                if QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len) != 0 {
                    self.path = String::from_utf16_lossy(&buf[..len as usize]);
                }
                CloseHandle(process);
            }
        }
    }

    pub fn title(&self) -> String {
        let mut buf = [0u16; 512];
        let len = unsafe { GetWindowTextW(self.window as HWND, buf.as_mut_ptr(), buf.len() as i32) };
        String::from_utf16_lossy(&buf[..len.max(0) as usize])
    }

    pub fn is_lock_screen(&self) -> bool {
        self.path.to_lowercase().ends_with("\\lockapp.exe")
    }
}
