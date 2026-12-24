/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 파일과 폴더를 고르는 창
 *
 * Windows 기본 창은 닫은 뒤에도 메모리를 7MB쯤 남긴다. 그래서 잠깐 실행되고 끝나는
 * 별도 프로세스(`pawmill.exe --pick`)에서 띄우고 고른 경로만 돌려받는다.
 */

use crate::system::{self, wide};
use pawmill::day;
use std::{
    ffi::{c_void, OsString},
    io::{Read, Write},
    mem::zeroed,
    os::windows::{ffi::OsStringExt, io::AsRawHandle},
    path::PathBuf,
    process::{Command, Stdio},
    ptr::null_mut,
};
use windows_sys::{
    core::{GUID, HRESULT},
    Win32::{
        Foundation::*,
        System::{Com::*, Threading::INFINITE},
        UI::WindowsAndMessaging::*,
        UI::{Input::KeyboardAndMouse::EnableWindow, Shell::Common::COMDLG_FILTERSPEC, Shell::*},
    },
};

/// 폴더를 고른다. 취소하면 `None`이다. 세 함수 모두 `with_app` 바깥에서 불러야 한다.
pub fn folder(owner: HWND, title: &str) -> Option<PathBuf> {
    ask(owner, "folder", title, "", ("", ""))
}

/// 열 파일을 고른다. `filter`는 설명과 확장자다. 예: `("PawMill 백업", "txt")`
pub fn open(owner: HWND, title: &str, filter: (&str, &str)) -> Option<PathBuf> {
    ask(owner, "open", title, "", filter)
}

/*
 * Fixed: 24DEC2026
 * Purpose: 통계 창과 설정 창이 따로 만들던 파일 이름을 한곳에서 만듦
 * Expected Effect: CSV files and backups always get the same kind of name
 */
/// 저장할 곳을 고른다. 파일 이름에는 오늘 날짜를 넣고, 이미 있는 파일이면 Windows가 덮어쓸지 묻는다.
pub fn save(owner: HWND, title: &str, filter: (&str, &str)) -> Option<PathBuf> {
    let (y, m, d) = day::date(system::now(), system::utc_offset());
    ask(owner, "save", title, &format!("PawMill-{y}-{m:02}-{d:02}.{}", filter.1), filter)
}

fn ask(owner: HWND, kind: &str, title: &str, name: &str, filter: (&str, &str)) -> Option<PathBuf> {
    let handle = (owner as usize).to_string();
    let mut child = Command::new(std::env::current_exe().ok()?)
        .args(["--pick", kind, &handle, title, name, filter.0, filter.1])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let finished = unsafe {
        AllowSetForegroundWindow(child.id());
        EnableWindow(owner, 0);
        let finished = wait(child.as_raw_handle());
        EnableWindow(owner, 1);
        finished
    };
    if !finished {
        let _ = child.kill();
        return None;
    }
    unsafe { SetForegroundWindow(owner) };
    let mut bytes = Vec::new();
    child.stdout.take()?.read_to_end(&mut bytes).ok()?;
    let _ = child.wait();
    let path: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|&b| u16::from_le_bytes(b)).collect();
    (!path.is_empty()).then(|| OsString::from_wide(&path).into())
}

/// 선택 창이 떠 있는 동안에도 측정과 그림이 멈추지 않게 메시지를 처리한다.
/// 기다리는 사이 앱이 종료되면 `false`다.
unsafe fn wait(process: HANDLE) -> bool {
    let mut msg: MSG = zeroed();
    while MsgWaitForMultipleObjects(1, &process, 0, INFINITE, QS_ALLINPUT) == WAIT_OBJECT_0 + 1 {
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if msg.message == WM_QUIT {
                PostQuitMessage(msg.wParam as i32);
                return false;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    true
}

/// `--pick`으로 실행된 프로세스가 하는 일. 고른 경로를 UTF-16으로 내보낸다.
pub fn run(args: &[String]) {
    let [kind, owner, title, name, about, extension] = args else { return };
    let owner = owner.parse::<usize>().unwrap_or(0) as HWND;
    if let Some(path) = unsafe { dialog(kind, owner, title, name, about, extension) } {
        let bytes: Vec<u8> = path.iter().flat_map(|c| c.to_le_bytes()).collect();
        let _ = std::io::stdout().write_all(&bytes);
    }
}

type This = *mut *const Table;

/// `IFileDialog`의 함수표. 쓰지 않는 칸은 자리만 맞춘다.
#[repr(C)]
struct Table {
    _unknown: [usize; 3],
    show: unsafe extern "system" fn(This, HWND) -> HRESULT,
    set_file_types: unsafe extern "system" fn(This, u32, *const COMDLG_FILTERSPEC) -> HRESULT,
    _events: [usize; 4],
    set_options: unsafe extern "system" fn(This, u32) -> HRESULT,
    get_options: unsafe extern "system" fn(This, *mut u32) -> HRESULT,
    _folders: [usize; 4],
    set_file_name: unsafe extern "system" fn(This, *const u16) -> HRESULT,
    _get_file_name: usize,
    set_title: unsafe extern "system" fn(This, *const u16) -> HRESULT,
    _labels: [usize; 2],
    get_result: unsafe extern "system" fn(This, *mut Item) -> HRESULT,
    _add_place: usize,
    set_default_extension: unsafe extern "system" fn(This, *const u16) -> HRESULT,
}

type Item = *mut *const ItemTable;

/// `IShellItem`의 함수표
#[repr(C)]
struct ItemTable {
    _before: [usize; 5],
    get_display_name: unsafe extern "system" fn(Item, SIGDN, *mut *mut u16) -> HRESULT,
}

const IID_FILE_DIALOG: GUID = GUID::from_u128(0x42f85136_db7e_439c_85f1_e4075d135fc8);

/// 곧 끝나는 프로세스에서만 부르므로 받은 개체를 해제하지 않는다.
unsafe fn dialog(
    kind: &str,
    owner: HWND,
    title: &str,
    name: &str,
    about: &str,
    extension: &str,
) -> Option<Vec<u16>> {
    let ok = |r: HRESULT| (r >= 0).then_some(());
    ok(CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED as u32))?;
    let class = if kind == "save" { FileSaveDialog } else { FileOpenDialog };
    let mut object: *mut c_void = null_mut();
    ok(CoCreateInstance(&class, null_mut(), CLSCTX_INPROC_SERVER, &IID_FILE_DIALOG, &mut object))?;
    let this = object as This;
    let table = &**this;

    let mut options = 0;
    ok((table.get_options)(this, &mut options))?;
    let folder = if kind == "folder" { FOS_PICKFOLDERS } else { 0 };
    ok((table.set_options)(this, options | FOS_FORCEFILESYSTEM | folder))?;
    ok((table.set_title)(this, wide(title).as_ptr()))?;
    if !extension.is_empty() {
        let (about, pattern) = (wide(about), wide(&format!("*.{extension}")));
        let filter = COMDLG_FILTERSPEC { pszName: about.as_ptr(), pszSpec: pattern.as_ptr() };
        ok((table.set_file_types)(this, 1, &filter))?;
        ok((table.set_default_extension)(this, wide(extension).as_ptr()))?;
    }
    if !name.is_empty() {
        ok((table.set_file_name)(this, wide(name).as_ptr()))?;
    }
    // 취소하면 실패 값이 돌아온다
    ok((table.show)(this, owner))?;
    let (mut item, mut path): (Item, *mut u16) = (null_mut(), null_mut());
    ok((table.get_result)(this, &mut item))?;
    ok(((**item).get_display_name)(item, SIGDN_FILESYSPATH, &mut path))?;
    let length = (0..).take_while(|&i| *path.add(i) != 0).count();
    Some(std::slice::from_raw_parts(path, length).to_vec())
}
