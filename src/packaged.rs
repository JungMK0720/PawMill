/*
 * Date: 26DEC2026
 * Author: Jung Minkyu
 * Purpose: Microsoft Store판에서만 다르게 해야 하는 일
 *
 * Windows는 스토어 앱이 쓴 자동 실행 값과 AppData의 새 파일을 그 앱만 보이는 곳으로 돌린다.
 * 그래서 자동 시작은 Windows의 시작 작업으로 켜고, 기록은 처음부터 앱 전용 폴더에 둔다.
 */

use crate::system::wide;
use std::{
    ffi::c_void,
    fs, io,
    mem::transmute_copy,
    path::{Path, PathBuf},
    ptr::null_mut,
    thread::{self, sleep},
    time::Duration,
};
use windows_sys::{
    core::{GUID, HRESULT},
    s, w,
    Win32::{
        Foundation::*,
        Storage::Packaging::Appx::GetCurrentPackageFamilyName,
        System::LibraryLoader::{GetProcAddress, LoadLibraryW},
    },
};

/// `store/AppxManifest.xml`에 적은 시작 작업의 이름
const TASK: &str = "PawMillStartup";

/// 스토어판이면 Windows가 붙인 묶음 이름
fn family() -> Option<String> {
    let mut name = [0u16; 128];
    let mut size = name.len() as u32;
    let found = unsafe { GetCurrentPackageFamilyName(&mut size, name.as_mut_ptr()) } == ERROR_SUCCESS;
    found.then(|| String::from_utf16_lossy(&name[..size as usize - 1]))
}

/// 스토어판의 기록 폴더. 앱을 지우면 Windows가 함께 지운다.
pub fn data_dir(local: &Path) -> Option<PathBuf> {
    Some(local.join("Packages").join(family()?).join("LocalState"))
}

/// GitHub판의 기록이 있고 아직 가져오지 않았으면 가져온다. 원래 기록은 그대로 둔다.
/// 가져왔으면 참이다. 도중에 실패하면 다음에 켤 때 처음부터 다시 한다.
pub fn adopt(old: &Path, new: &Path) -> io::Result<bool> {
    const LAST: &str = "config.txt";
    if new.join(LAST).exists() || !old.join(LAST).exists() {
        return Ok(false);
    }
    // 설정은 다 가져왔다는 표시이므로 마지막에 둔다. 다른 PC의 기록은 연동하면 다시 받는다.
    for name in ["records.txt", "live.txt", "erased.txt", "state.txt", "pc.txt", "skins", LAST] {
        let (from, to) = (old.join(name), new.join(name));
        if from.is_dir() {
            copy_folder(&from, &to)?;
        } else if from.exists() {
            let tmp = new.join("adopt.tmp");
            fs::copy(&from, &tmp)?;
            fs::rename(&tmp, &to)?;
        }
    }
    Ok(true)
}

fn copy_folder(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let to = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_folder(&entry.path(), &to)?;
        } else if entry.file_type()?.is_file() {
            fs::copy(entry.path(), to)?;
        }
    }
    Ok(())
}

/// 스토어판이 아니면 `None`이다.
pub fn autostart() -> Option<bool> {
    family()?;
    Some(on_thread(|task| unsafe { state(task) }).is_some_and(enabled))
}

/// 바라던 대로 되었는지. 스토어판이 아니면 `None`이다.
/// Windows 설정에서 사용자가 직접 끈 것은 앱이 다시 켤 수 없다.
pub fn set_autostart(on: bool) -> Option<bool> {
    family()?;
    let now = on_thread(move |task| unsafe {
        if on {
            let mut asked = null_mut();
            let request: Out = method(task, 6);
            if request(task, &mut asked) < 0 {
                return None;
            }
            let asked = Object(asked);
            wait(asked.0)?;
            let mut value = 0;
            let result: OutNumber = method(asked.0, 8);
            (result(asked.0, &mut value) >= 0).then_some(value)
        } else {
            let disable: Act = method(task, 7);
            disable(task);
            state(task)
        }
    });
    Some(now.is_some_and(|state| enabled(state) == on))
}

/// `StartupTaskState`의 Enabled와 EnabledByPolicy
fn enabled(state: i32) -> bool {
    matches!(state, 2 | 4)
}

type Raw = *mut c_void;
type Act = unsafe extern "system" fn(Raw) -> HRESULT;
type Out = unsafe extern "system" fn(Raw, *mut Raw) -> HRESULT;
type OutNumber = unsafe extern "system" fn(Raw, *mut i32) -> HRESULT;
type Query = unsafe extern "system" fn(Raw, *const GUID, *mut Raw) -> HRESULT;
type GetAsync = unsafe extern "system" fn(Raw, Raw, *mut Raw) -> HRESULT;

const STATICS: GUID = GUID::from_u128(0xee5b60bd_a148_41a7_b26e_e8b88a1e62f8);
const ASYNC_INFO: GUID = GUID::from_u128(0x00000036_0000_0000_c000_000000000046);

/// 다 쓰면 놓아주는 COM 개체
struct Object(Raw);

impl Drop for Object {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { method::<Act>(self.0, 2)(self.0) };
        }
    }
}

/// 개체의 `slot`번째 함수. `T`는 그 함수의 형식과 같아야 한다.
unsafe fn method<T: Copy>(object: Raw, slot: usize) -> T {
    let table = *(object as *const *const Raw);
    transmute_copy(&*table.add(slot))
}

unsafe fn state(task: Raw) -> Option<i32> {
    let mut value = 0;
    (method::<OutNumber>(task, 8)(task, &mut value) >= 0).then_some(value)
}

/// 비동기 작업이 잘 끝나기를 기다린다. Windows가 답하지 않아도 앱이 멈추지 않게 3초까지만 기다린다.
unsafe fn wait(operation: Raw) -> Option<()> {
    let mut info = null_mut();
    if method::<Query>(operation, 0)(operation, &ASYNC_INFO, &mut info) < 0 {
        return None;
    }
    let info = Object(info);
    for _ in 0..300 {
        let mut status = 0;
        if method::<OutNumber>(info.0, 7)(info.0, &mut status) < 0 {
            return None;
        }
        match status {
            0 => sleep(Duration::from_millis(10)),
            1 => return Some(()),
            _ => return None,
        }
    }
    None
}

/// `T`는 그 이름의 Windows 함수 형식과 같아야 한다.
unsafe fn find<T: Copy>(library: HMODULE, name: *const u8) -> Option<T> {
    GetProcAddress(library, name).map(|f| transmute_copy(&f))
}

/// GitHub판은 쓰지 않으므로 필요할 때만 찾는 Windows 함수
#[derive(Clone, Copy)]
struct WinRt {
    start: unsafe extern "system" fn(i32) -> HRESULT,
    end: unsafe extern "system" fn(),
    factory: unsafe extern "system" fn(Raw, *const GUID, *mut Raw) -> HRESULT,
    text: unsafe extern "system" fn(*const u16, u32, *mut Raw) -> HRESULT,
    free: unsafe extern "system" fn(Raw) -> HRESULT,
}

impl WinRt {
    unsafe fn load() -> Option<WinRt> {
        let library = LoadLibraryW(w!("combase.dll"));
        Some(WinRt {
            start: find(library, s!("RoInitialize"))?,
            end: find(library, s!("RoUninitialize"))?,
            factory: find(library, s!("RoGetActivationFactory"))?,
            text: find(library, s!("WindowsCreateString"))?,
            free: find(library, s!("WindowsDeleteString"))?,
        })
    }

    /// 문자열을 WinRT 형식으로 바꿔 `act`에 넘기고 끝나면 놓아준다.
    unsafe fn with_text<T>(self, text: &str, act: impl FnOnce(Raw) -> T) -> Option<T> {
        let (text, mut made) = (wide(text), null_mut());
        if (self.text)(text.as_ptr(), text.len() as u32 - 1, &mut made) < 0 {
            return None;
        }
        let result = act(made);
        (self.free)(made);
        Some(result)
    }
}

/*
 * Fixed: 30DEC2026
 * Purpose: PC의 메모리가 모자라 스레드를 만들지 못하면 앱을 끝내지 않고 실패로 돌려줌
 * Expected Effect: Running out of memory while reading the startup task no longer closes the app
 */
/// 시작 작업을 찾아 `act`에 넘긴다. 화면 스레드의 COM 설정과 섞이지 않게 잠깐 쓰는 스레드에서 한다.
fn on_thread(act: impl FnOnce(Raw) -> Option<i32> + Send + 'static) -> Option<i32> {
    const MULTITHREADED: i32 = 1;
    let work = move || unsafe {
        let rt = WinRt::load()?;
        if (rt.start)(MULTITHREADED) < 0 {
            return None;
        }
        let result = with_task(rt, act);
        (rt.end)();
        result
    };
    thread::Builder::new().spawn(work).ok()?.join().ok().flatten()
}

unsafe fn with_task(rt: WinRt, act: impl FnOnce(Raw) -> Option<i32>) -> Option<i32> {
    let mut statics = null_mut();
    let made = rt.with_text("Windows.ApplicationModel.StartupTask", |class| {
        (rt.factory)(class, &STATICS, &mut statics)
    })?;
    if made < 0 {
        return None;
    }
    let statics = Object(statics);
    let mut found = null_mut();
    if rt.with_text(TASK, |name| method::<GetAsync>(statics.0, 7)(statics.0, name, &mut found))? < 0 {
        return None;
    }
    let found = Object(found);
    wait(found.0)?;
    let mut task = null_mut();
    if method::<Out>(found.0, 8)(found.0, &mut task) < 0 || task.is_null() {
        return None;
    }
    let task = Object(task);
    act(task.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_over_records_once() {
        let root = std::env::temp_dir().join(format!("pawmill-adopt-{}", std::process::id()));
        let (old, new) = (root.join("old"), root.join("new"));
        fs::create_dir_all(old.join("skins/sea")).unwrap();
        fs::create_dir_all(old.join("peers")).unwrap();
        fs::create_dir_all(&new).unwrap();
        assert!(!adopt(&old, &new).unwrap(), "가져올 기록이 없음");

        for (name, text) in [("records.txt", "1 2 a\n"), ("skins/sea/skin.txt", "back"), ("peers/x", "y")] {
            fs::write(old.join(name), text).unwrap();
        }
        fs::write(old.join("config.txt"), "language = ko\n").unwrap();
        // 도중에 멈췄던 흔적은 새로 가져온 것으로 바뀐다
        fs::write(new.join("records.txt"), "broken").unwrap();
        assert!(adopt(&old, &new).unwrap());
        assert_eq!(fs::read_to_string(new.join("records.txt")).unwrap(), "1 2 a\n");
        assert_eq!(fs::read_to_string(new.join("skins/sea/skin.txt")).unwrap(), "back");
        assert!(!new.join("peers").exists() && !new.join("adopt.tmp").exists());
        assert!(old.join("records.txt").exists());

        fs::write(new.join("records.txt"), "3 4 a\n").unwrap();
        assert!(!adopt(&old, &new).unwrap(), "두 번 가져오지 않음");
        assert_eq!(fs::read_to_string(new.join("records.txt")).unwrap(), "3 4 a\n");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn github_build_is_not_packaged() {
        assert_eq!(data_dir(Path::new("x")), None);
        assert_eq!((autostart(), set_autostart(false)), (None, None));
    }
}
