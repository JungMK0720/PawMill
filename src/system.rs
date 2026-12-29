/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 측정에 필요한 Windows 상태 읽기
 *
 * 읽은 앱 경로와 창 제목은 저장하지 않는다.
 */

use crate::{packaged, update};
use pawmill::{lang::Lang, tr};
use std::{
    mem::{size_of, zeroed},
    time::{SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::{
    Foundation::*,
    Globalization::GetUserDefaultUILanguage,
    Graphics::Gdi::*,
    System::{
        Recovery::*, Registry::*, SystemInformation::*, Threading::*, Time::SystemTimeToTzSpecificLocalTime,
    },
    UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};

/// Windows 표시 언어에 맞는 화면 언어
pub fn language() -> Lang {
    Lang::from_windows(unsafe { GetUserDefaultUILanguage() })
}

/// 지금 쓰지 않는 메모리를 Windows에 돌려준다. 다시 쓰는 부분만 필요할 때 돌아온다.
pub fn give_back_memory() {
    unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };
}

/// 앱이 오류로 꺼지면 Windows가 같은 옵션으로 다시 켜게 한다.
/// 켠 지 1분이 지난 뒤에 꺼졌을 때만 켜 주므로 켜지고 꺼지기를 되풀이하지 않는다. PC를 다시 켤 때는 자동 시작이 하는 일이라 뺀다.
pub fn restart_after_crash() {
    let line: String = update::args().map(|a| format!("\"{}\" ", a.to_string_lossy())).collect();
    unsafe { RegisterApplicationRestart(wide(line.trim_end()).as_ptr(), RESTART_NO_REBOOT) };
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

/*
 * Fixed: 24DEC2026
 * Purpose: Windows의 전체 화면 상태는 주 모니터만 알려주므로 러닝머신이 있는 모니터를 직접 확인
 * Expected Effect: The treadmill hides on any monitor, and stays visible when another monitor is full screen
 */
/// `window`가 있는 모니터를 전체 화면 앱이나 발표가 덮고 있는지
pub fn fullscreen(window: HWND) -> bool {
    unsafe {
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..zeroed() };
        if GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
            return false;
        }
        let mut s = 0;
        if SHQueryUserNotificationState(&mut s) == S_OK {
            let primary = info.dwFlags & MONITORINFOF_PRIMARY != 0;
            if s == QUNS_PRESENTATION_MODE || primary && matches!(s, QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN)
            {
                return true;
            }
        }
        // 러닝머신은 클릭이 통과하는 창이라 그 아래 창이 나온다.
        // 다른 모니터에서 일하는 동안에도 알 수 있도록 활성 창은 보지 않는다.
        let mut r: RECT = zeroed();
        GetWindowRect(window, &mut r);
        let center = POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 };
        let below = GetAncestor(WindowFromPoint(center), GA_ROOT);
        if below.is_null() || below == window || GetWindowRect(below, &mut r) == 0 {
            return false;
        }
        let m = info.rcMonitor;
        let covers = r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom;
        // 최대화한 창에는 제목 표시줄이 있다. 바탕 화면도 모니터 전체를 덮는다.
        let titled = GetWindowLongW(below, GWL_STYLE) as u32 & WS_CAPTION == WS_CAPTION;
        covers && !titled && !is_desktop(below)
    }
}

fn is_desktop(window: HWND) -> bool {
    let mut name = [0u16; 16];
    let n = unsafe { GetClassNameW(window, name.as_mut_ptr(), name.len() as i32) } as usize;
    ["Progman", "WorkerW"].iter().any(|d| d.encode_utf16().eq(name[..n].iter().copied()))
}

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

fn autostart_command() -> Vec<u16> {
    wide(&format!("\"{}\"", std::env::current_exe().unwrap_or_default().display()))
}

/*
 * Fixed: 26DEC2026
 * Purpose: 스토어판은 Windows의 시작 작업을 봄
 * Expected Effect: The menu shows the real startup setting in the Store edition
 */
/// Windows를 켤 때 지금 이 실행 파일이 시작되도록 되어 있는지
pub fn autostart() -> bool {
    packaged::autostart()
        .unwrap_or_else(|| read_value(RUN_KEY, "PawMill").is_some_and(|v| v == autostart_command()))
}

/*
 * Fixed: 26DEC2026
 * Purpose: 스토어판은 레지스트리 대신 Windows의 시작 작업으로 켜고 끔
 * Expected Effect: Start with Windows works in the Store edition
 */
pub fn set_autostart(on: bool) -> bool {
    packaged::set_autostart(on)
        .unwrap_or_else(|| write_value(RUN_KEY, "PawMill", on.then(autostart_command).as_deref()))
}

/// 자동 시작을 바꾸지 못했을 때 보여 줄 글
pub fn autostart_problem() -> &'static str {
    if packaged::autostart().is_some() {
        tr!(
            "자동 실행 설정을 바꾸지 못했습니다.\n\nWindows 설정의 앱 > 시작프로그램에서 바꿔 주세요.",
            "Could not change the startup setting.\n\nChange it in Windows Settings under Apps > Startup."
        )
    } else {
        tr!("자동 실행 설정을 바꾸지 못했습니다.", "Could not change the startup setting.")
    }
}

/// Windows에서 앱을 어둡게 보이도록 정해 두었는지
pub fn dark_mode() -> bool {
    let key = wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let (name, mut light, mut size) = (wide("AppsUseLightTheme"), 1u32, 4);
    unsafe {
        let (kind, out) = (std::ptr::null_mut(), &mut light as *mut u32 as _);
        RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_DWORD, kind, out, &mut size);
    }
    light == 0
}

/// 고대비 모드인지. 이때는 사용자가 고른 Windows의 색을 따라야 한다.
pub fn high_contrast() -> bool {
    /// `HIGHCONTRASTW`
    #[repr(C)]
    struct Contrast {
        size: u32,
        flags: u32,
        scheme: *mut u16,
    }
    let size = size_of::<Contrast>() as u32;
    let mut c = Contrast { size, flags: 0, scheme: std::ptr::null_mut() };
    unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, size, &mut c as *mut Contrast as _, 0) };
    c.flags & 1 != 0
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

/// 이 프로세스의 실행 파일 경로. 알 수 없으면 비어 있다.
fn process_path(pid: u32) -> String {
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() || QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len) == 0 {
            len = 0;
        }
        CloseHandle(process);
    }
    String::from_utf16_lossy(&buf[..len as usize])
}

fn window_title(window: HWND) -> String {
    let mut buf = [0u16; 512];
    let len = unsafe { GetWindowTextW(window, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..len.max(0) as usize])
}

/// Store 앱의 창을 대신 띄우는 Windows 프로그램인지. 이때는 창 제목으로만 앱을 구분할 수 있다.
pub fn is_store_host(path: &str) -> bool {
    path.to_lowercase().ends_with("\\applicationframehost.exe")
}

/// 창이 떠 있는 앱의 실행 파일 경로와 창 제목. 앞에 있는 창부터, 앱마다 하나씩 준다.
/// 규칙을 추가할 때 고르는 용도이며 저장하지 않는다.
pub fn running_apps() -> Vec<(String, String)> {
    unsafe extern "system" fn each(window: HWND, out: LPARAM) -> BOOL {
        let apps = &mut *(out as *mut Vec<(String, String)>);
        let mut pid = 0;
        GetWindowThreadProcessId(window, &mut pid);
        let tool = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0;
        let owned = !GetWindow(window, GW_OWNER).is_null();
        if pid != std::process::id() && IsWindowVisible(window) != 0 && !tool && !owned {
            let (path, title) = (process_path(pid), window_title(window));
            // 입력기처럼 화면에 없는데도 보인다고 답하는 Windows 부품
            let part = path.to_lowercase().contains("\\windows\\systemapps\\");
            let seen = apps.iter().any(|a| a.0 == path && !is_store_host(&path));
            if !path.is_empty() && !title.is_empty() && !part && !seen {
                apps.push((path, title));
            }
        }
        1
    }
    let mut apps = vec![];
    unsafe { EnumWindows(Some(each), &mut apps as *mut Vec<_> as LPARAM) };
    apps
}

/// 맨 앞 창의 앱 경로. 같은 창이면 다시 묻지 않는다.
#[derive(Default)]
pub struct Foreground {
    window: usize,
    pid: u32,
    pub path: String,
}

impl Foreground {
    /*
     * Fixed: 24DEC2026
     * Purpose: 앱 경로와 창 제목을 읽는 코드를 설정 창의 앱 고르기와 함께 씀
     * Expected Effect: A rule made from the app list always matches the app it was made for
     */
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
            self.path = process_path(pid);
        }
    }

    pub fn title(&self) -> String {
        window_title(self.window as HWND)
    }

    /// 이 앱의 창이나 메뉴가 맨 앞에 있는지
    pub fn is_own(&self) -> bool {
        self.pid == std::process::id()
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
