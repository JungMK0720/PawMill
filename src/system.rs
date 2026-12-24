/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 측정에 필요한 Windows 상태 읽기
 *
 * 읽은 앱 경로와 창 제목은 저장하지 않는다.
 */

use std::{
    mem::{size_of, zeroed},
    time::{SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::{
    Foundation::*,
    Globalization::GetUserDefaultUILanguage,
    System::{Registry::*, SystemInformation::*, Threading::*, Time::SystemTimeToTzSpecificLocalTime},
    UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};

/// Windows 표시 언어가 한국어인지
pub fn korean() -> bool {
    unsafe { GetUserDefaultUILanguage() & 0x3FF == 0x12 }
}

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

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

fn autostart_command() -> Vec<u16> {
    wide(&format!("\"{}\"", std::env::current_exe().unwrap_or_default().display()))
}

/// Windows를 켤 때 지금 이 실행 파일이 시작되도록 되어 있는지
pub fn autostart() -> bool {
    read_value(RUN_KEY, "PawMill").is_some_and(|v| v == autostart_command())
}

pub fn set_autostart(on: bool) -> bool {
    write_value(RUN_KEY, "PawMill", on.then(autostart_command).as_deref())
}

fn read_value(key: &str, name: &str) -> Option<Vec<u16>> {
    let mut buf = [0u16; 1024];
    let mut size = size_of_val(&buf) as u32;
    let (key, name) = (wide(key), wide(name));
    let r = unsafe {
        let out = buf.as_mut_ptr() as _;
        let kind = std::ptr::null_mut();
        RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, kind, out, &mut size)
    };
    (r == ERROR_SUCCESS).then(|| buf[..size as usize / 2].to_vec())
}

/// `None`이면 값을 지운다. 이미 없으면 성공으로 본다.
fn write_value(key: &str, name: &str, value: Option<&[u16]>) -> bool {
    let (key, name) = (wide(key), wide(name));
    unsafe {
        match value {
            Some(v) => {
                let size = size_of_val(v) as u32;
                let data = v.as_ptr() as _;
                RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), REG_SZ, data, size)
                    == ERROR_SUCCESS
            }
            None => matches!(
                RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()),
                ERROR_SUCCESS | ERROR_FILE_NOT_FOUND
            ),
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// 실제 자동 실행 목록은 건드리지 않고 시험용 키로 확인한다.
    #[test]
    fn registry_value_round_trip() {
        let key = format!(r"Software\PawMillTest{}", std::process::id());
        let value = wide(r#""E:\폴더\pawmill.exe""#);
        assert_eq!(read_value(&key, "PawMill"), None);
        assert!(write_value(&key, "PawMill", Some(&value)));
        assert_eq!(read_value(&key, "PawMill"), Some(value));
        assert!(write_value(&key, "PawMill", None));
        assert!(write_value(&key, "PawMill", None));
        assert_eq!(read_value(&key, "PawMill"), None);
        unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, wide(&key).as_ptr()) };
    }

    #[test]
    fn offset_is_a_real_time_zone() {
        let o = utc_offset();
        assert!((-12 * 3600..=14 * 3600).contains(&o) && o % 900 == 0, "{o}");
    }
}
