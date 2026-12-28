/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: GitHub 배포본의 자동 업데이트
 *
 * 앱 본체는 하루 한 번 자기 자신을 `--update`로 실행할 뿐이고, 그 짧은 프로세스가 새 버전을 받아
 * `pawmill.exe.update` 폴더에 둔다. 다음 실행 때 본체가 자신을 `old.exe`로 복사해 `--apply`로 실행하고
 * 끝나면, 그 도우미가 실행 파일을 바꾸고 새 버전이 잘 시작하는지 지켜본다.
 * 실행 파일은 언제나 이름 바꾸기 한 번으로 바뀌므로 도중에 전원이 꺼져도 옛것이나 새것 중 하나가 남는다.
 *
 * 도우미는 이전 버전이고 지켜보는 앱은 새 버전이다. `--probe`, `--updated`와 폴더 안 파일의 뜻을
 * 바꾸면 이미 설치된 버전에서 업데이트할 수 없다.
 */

use crate::{
    crypto,
    http::Server,
    system::{now, wide},
};
use pawmill::{
    release::{public_key, Manifest, Version},
    rules::Config,
};
use std::{
    ffi::{OsStr, OsString},
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    process::{exit, Child, Command},
    ptr::{null, null_mut},
    sync::atomic::{AtomicBool, Ordering::Relaxed},
    thread::{sleep, spawn},
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::*,
    Storage::Packaging::Appx::GetCurrentPackageFullName,
    System::{Diagnostics::Debug::*, Threading::CreateMutexW},
    UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN},
};

/// 시험용 빌드인지. `--data`로 실행해도 업데이트하고, 켜져 있는 실제 앱과 섞이지 않는다.
pub const TEST: bool = cfg!(feature = "update-test");
/// 앱이 하나만 실행되게 하는 이름
pub const APP_LOCK: &str = if TEST { "Local\\PawMillUpdateTest" } else { "Local\\PawMill" };
const FILES_LOCK: &str = if TEST { "Local\\PawMillUpdateTestFiles" } else { "Local\\PawMillUpdate" };

const DAY: i64 = 86_400;
/// 시작하고 첫 확인까지의 초
const FIRST_CHECK: u32 = if TEST { 15 } else { 300 };
/// 이만큼 동작하면 정상으로 본다(초)
const HEALTHY: u32 = 11;
/// 확인하지 못하고 끝난 실행이 이만큼 쌓이면 되돌린다. 전원이 꺼진 것일 수도 있어 한 번은 봐준다.
const FAILED: u32 = 2;
/// `--update`가 끝나면서 알리는 결과. 그 밖의 값은 확인하지 못했다는 뜻이다.
const READY: i32 = 10;
const LATEST: i32 = 11;

static ACTIVE: AtomicBool = AtomicBool::new(false);

/*
 * Fixed: 28DEC2026
 * Purpose: 설정 창의 버튼이 결과를 알 수 있도록 확인한 결과를 종료 코드로 알림
 * Expected Effect: The settings window can tell a finished download from an up-to-date app or a failed check
 */
/// 업데이트용으로 실행됐으면 그 일을 하고 참을 돌려준다. 이때 앱은 띄우지 않는다.
pub fn command() -> bool {
    let first = std::env::args_os().nth(1).unwrap_or_default();
    match first.to_str() {
        Some("--probe") => exit(Version::current().probe_code()),
        Some("--update") => {
            if let (Some(u), Some(server)) = (Updater::here(), Server::release()) {
                // 어떤 이유로 멈춰도 프로세스가 남지 않게 한다
                spawn(|| {
                    sleep(Duration::from_secs(900));
                    exit(1)
                });
                // 자동 확인과 겹치면 끝나기를 기다린다
                let wait = if std::env::args_os().nth(2).is_some_and(|a| a == "now") { 600 } else { 0 };
                match u.fetch(wait, |name, limit, out| server.get(name, limit, out), probe) {
                    Some(true) => exit(READY),
                    Some(false) => exit(LATEST),
                    None => {}
                }
            }
        }
        Some("--apply") => {
            if let Some(u) = Updater::helper() {
                u.apply(&std::env::args_os().skip(2).collect::<Vec<_>>());
            }
        }
        _ => return false,
    }
    true
}

/// 도우미가 다시 실행한 것인지. 이때는 또 교체하지 않는다.
fn updated() -> bool {
    std::env::args_os().nth(1).is_some_and(|a| a == "--updated")
}

/// 앱이 받은 실행 옵션
pub fn args() -> impl Iterator<Item = OsString> {
    std::env::args_os().skip(if updated() { 2 } else { 1 })
}

/// 앱을 시작할 때 부른다. 참이면 도우미가 교체하고 다시 실행할 수 있도록 바로 끝나야 한다.
pub fn begin(data: &Path) -> bool {
    let Some(u) = Updater::here() else { return false };
    ACTIVE.store(true, Relaxed);
    if updated() || !u.dir.is_dir() {
        return false;
    }
    let Some(_files) = Lock::take(FILES_LOCK, 0) else { return false };
    let wanted =
        || fs::read_to_string(data.join("config.txt")).map_or(true, |text| Config::parse(&text).auto_update);
    u.prepare(wanted) && Command::new(u.file("old.exe")).arg("--apply").args(args()).spawn().is_ok()
}

/// 1초마다 부른다. `ticks`는 시작한 뒤 지난 초다.
pub fn tick(ticks: u32, wanted: bool) {
    if !ACTIVE.load(Relaxed) || (ticks != HEALTHY && ticks % 3600 != FIRST_CHECK) {
        return;
    }
    let Some(u) = Updater::here() else { return };
    if ticks == HEALTHY {
        u.confirm();
    } else if wanted && u.start_check(now()) {
        let _ = Command::new(&u.exe).arg("--update").spawn();
    }
}

/// 사용자가 버튼을 눌러 시작한 확인
pub struct Checking(Child);

pub enum Found {
    /// 받아 두었으므로 `restart`로 바로 바꿀 수 있다
    Ready,
    Latest,
    Failed,
}

/// 하루 한 번 하는 확인과 따로 지금 확인한다. 앱이 멈추지 않도록 다른 프로세스가 한다.
pub fn check_now() -> Option<Checking> {
    let u = Updater::here()?;
    Command::new(&u.exe).args(["--update", "now"]).spawn().ok().map(Checking)
}

impl Checking {
    /// 아직 확인하는 중이면 `None`이다.
    pub fn found(&mut self) -> Option<Found> {
        match self.0.try_wait() {
            Ok(None) => None,
            Ok(Some(status)) => Some(match status.code() {
                Some(READY) => Found::Ready,
                Some(LATEST) => Found::Latest,
                _ => Found::Failed,
            }),
            Err(_) => Some(Found::Failed),
        }
    }
}

/// 받아 둔 새 버전으로 바꿀 도우미를 실행한다. 참이면 도우미가 기다리고 있으므로 앱을 바로 끝내야 한다.
pub fn restart() -> bool {
    let Some(u) = Updater::here() else { return false };
    let Some(_files) = Lock::take(FILES_LOCK, 0) else { return false };
    u.prepare_now() && Command::new(u.file("old.exe")).arg("--apply").args(args()).spawn().is_ok()
}

/// 앱이 정상으로 끝날 때 부른다. 켜자마자 컴퓨터를 꺼도 실패로 보지 않는다.
pub fn end() {
    if ACTIVE.load(Relaxed) {
        if let Some(u) = Updater::here() {
            u.ended();
        }
    }
}

/// 앱이 스스로 업데이트하지 않는 까닭
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// Microsoft Store가 대신 업데이트한다
    Store,
    /// 서명을 확인할 키 없이 빌드했다
    NoKey,
}

/// 자동 업데이트를 쓸 수 없는 빌드면 그 까닭을 돌려준다.
pub fn blocked() -> Option<Blocked> {
    let mut length = 0;
    if unsafe { GetCurrentPackageFullName(&mut length, null_mut()) } != APPMODEL_ERROR_NO_PACKAGE {
        return Some(Blocked::Store);
    }
    key().is_none().then_some(Blocked::NoKey)
}

struct Updater {
    /// 항상 같은 자리에 있어야 하는 실행 파일
    exe: PathBuf,
    dir: PathBuf,
    key: [u8; 64],
    version: Version,
}

impl Updater {
    /*
     * Fixed: 24DEC2026
     * Purpose: 업데이트할 수 있는지 판단하는 코드를 설정 창과 함께 씀
     * Expected Effect: The settings window always gives the real reason why updates are off
     */
    /// 키가 없거나 Microsoft Store로 설치했으면 `None`이고, 아무 일도 하지 않는다.
    fn here() -> Option<Updater> {
        if blocked().is_some() {
            return None;
        }
        let exe = std::env::current_exe().ok()?;
        // 업데이트 폴더 안의 파일을 직접 실행한 경우
        if exe.parent()?.extension() == Some(OsStr::new("update")) {
            return None;
        }
        Some(Updater::new(exe, key()?, Version::current()))
    }

    /// `old.exe`로 실행됐을 때. 바꿀 파일은 폴더 이름에서만 알아내므로 다른 파일을 바꿀 수 없다.
    fn helper() -> Option<Updater> {
        let me = std::env::current_exe().ok()?;
        let dir = me.parent()?;
        (me.file_name()? == "old.exe" && dir.extension()? == "update").then_some(Updater::new(
            dir.with_extension(""),
            key()?,
            Version::current(),
        ))
    }

    fn new(exe: PathBuf, key: [u8; 64], version: Version) -> Updater {
        let mut dir = exe.clone().into_os_string();
        dir.push(".update");
        Updater { exe, dir: dir.into(), key, version }
    }

    fn file(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    fn remove(&self, names: &[&str]) {
        for name in names {
            let _ = fs::remove_file(self.file(name));
        }
    }

    fn save(&self, name: &str, data: &[u8]) -> io::Result<()> {
        let tmp = self.file("save.tmp");
        let mut f = File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        fs::rename(tmp, self.file(name))
    }

    /// 확인 중인 새 버전과, 정상인지 알 수 없는 실행 횟수
    fn trial(&self) -> Option<(Version, u32)> {
        let text = fs::read_to_string(self.file("trial.txt")).ok()?;
        let (version, runs) = text.split_once(' ')?;
        Some((Version::parse(version)?, runs.parse().ok()?))
    }

    fn set_trial(&self, version: Version, runs: u32) -> io::Result<()> {
        self.save("trial.txt", format!("{version} {runs}").as_bytes())
    }

    fn set_bad(&self, version: Version) {
        let _ = self.save("bad.txt", version.to_string().as_bytes());
    }

    /// 서명이 맞을 때만 돌려준다.
    fn signed(&self, text: &[u8], signature: &[u8]) -> Option<Manifest> {
        if !crypto::verify(&self.key, text, signature) {
            return None;
        }
        Manifest::parse(std::str::from_utf8(text).ok()?)
    }

    /*
     * Fixed: 28DEC2026
     * Purpose: 서명을 확인하는 부분을 나눔
     * Expected Effect: An up-to-date app is no longer mistaken for a failed check
     */
    /// 서명이 맞고 지금보다 새 버전일 때만 돌려준다.
    fn check(&self, text: &[u8], signature: &[u8]) -> Option<Manifest> {
        let m = self.signed(text, signature)?;
        let bad = fs::read_to_string(self.file("bad.txt")).ok().and_then(|t| Version::parse(&t));
        (m.version > self.version && bad != Some(m.version)).then_some(m)
    }

    fn matches(&self, name: &str, m: &Manifest) -> bool {
        let path = self.file(name);
        fs::metadata(&path).is_ok_and(|f| f.len() == m.size) && crypto::sha256_file(&path) == Some(m.sha256)
    }

    /// 받아 둔 새 버전. 서명과 해시를 모두 다시 확인한다.
    fn pending(&self) -> Option<Manifest> {
        let m =
            self.check(&fs::read(self.file("update.txt")).ok()?, &fs::read(self.file("update.sig")).ok()?)?;
        self.matches("new.exe", &m).then_some(m)
    }

    fn clear_pending(&self) {
        self.remove(&["new.exe", "update.txt", "update.sig"]);
    }

    /// 확인할 때가 됐으면 시각을 적고 참을 돌려준다. 적을 수 없는 폴더면 확인하지 않는다.
    fn start_check(&self, now: i64) -> bool {
        let last = fs::read_to_string(self.file("checked.txt")).ok().and_then(|t| t.parse::<i64>().ok());
        if last.is_some_and(|t| (t..t + DAY).contains(&now)) {
            return false;
        }
        let _ = fs::create_dir(&self.dir);
        self.save("checked.txt", now.to_string().as_bytes()).is_ok()
    }

    /*
     * Fixed: 28DEC2026
     * Purpose: 이미 최신인 것과 실패를 구별하고, 다른 확인이 끝나기를 기다릴 수 있게 함
     * Expected Effect: People who check by hand get a clear answer
     */
    /// 새 버전을 받아 두면 참, 이미 최신이면 거짓, 실패하면 `None`이다.
    /// `probe`는 실행되는 파일인지 알려주고, 알 수 없으면 `None`이다.
    fn fetch(
        &self,
        wait: u64,
        get: impl Fn(&str, u64, &mut dyn Write) -> Option<()>,
        probe: impl Fn(&Path, Version) -> Option<bool>,
    ) -> Option<bool> {
        let _files = Lock::take(FILES_LOCK, wait)?;
        let (mut text, mut signature) = (vec![], vec![]);
        get("update.txt", 1000, &mut text)?;
        get("update.sig", 64, &mut signature)?;
        if self.signed(&text, &signature)?.version <= self.version {
            return Some(false);
        }
        let m = self.check(&text, &signature)?;
        if self.pending().as_ref() == Some(&m) {
            return Some(true);
        }
        let _ = fs::create_dir(&self.dir);
        self.clear_pending();
        let tmp = self.file("tmp.exe");
        let done = (|| {
            let mut f = File::create(&tmp).ok()?;
            get("pawmill.exe", m.size, &mut f)?;
            f.sync_all().ok()?;
            drop(f);
            if !self.matches("tmp.exe", &m) {
                return None;
            }
            if !probe(&tmp, m.version)? {
                self.set_bad(m.version);
                return None;
            }
            self.save("update.txt", &text).ok()?;
            self.save("update.sig", &signature).ok()?;
            fs::rename(&tmp, self.file("new.exe")).ok()
        })();
        if done.is_none() {
            self.remove(&["tmp.exe"]);
        }
        done.map(|_| true)
    }

    /// 참이면 도우미가 할 일이 있고 `old.exe`가 준비된 것이다.
    fn prepare(&self, wanted: impl FnOnce() -> bool) -> bool {
        match self.trial() {
            Some((version, runs)) if version == self.version => {
                if runs >= FAILED && self.file("old.exe").is_file() {
                    return true;
                }
                let _ = self.set_trial(version, runs + 1);
                return false;
            }
            // 교체하기 전에 멈췄거나 이미 되돌린 경우
            _ => self.remove(&["trial.txt"]),
        }
        if self.file("new.exe").is_file() && wanted() {
            return copy(&self.exe, &self.file("old.exe")).is_ok();
        }
        self.remove(&["old.exe"]);
        false
    }

    /// 켜져 있는 앱에서 바로 바꿀 때. 방금 바뀐 버전이 아직 확인되지 않았으면 하지 않는다.
    fn prepare_now(&self) -> bool {
        self.trial().is_none_or(|(version, _)| version != self.version) && self.prepare(|| true)
    }

    fn confirm(&self) {
        if self.trial().is_some_and(|(version, _)| version == self.version) {
            // 도우미가 아직 끝나지 않아 old.exe가 남으면 다음 실행 때 지운다
            self.remove(&["trial.txt", "update.txt", "update.sig", "old.exe"]);
        }
    }

    fn ended(&self) {
        if self.trial().is_some_and(|(version, _)| version == self.version) {
            let _ = self.set_trial(self.version, 0);
        }
    }

    /// 실행 파일을 새 버전으로 바꾼다. 안 되면 받아 둔 파일을 버리고 나중에 다시 받는다.
    fn swap(&self) -> bool {
        let done = (|| {
            let m = self.pending()?;
            // 되돌릴 사본이 온전할 때만 바꾼다
            if crypto::sha256_file(&self.file("old.exe"))? != crypto::sha256_file(&self.exe)? {
                return None;
            }
            self.set_trial(m.version, 1).ok()?;
            replace(&self.file("new.exe"), &self.exe).ok()
        })();
        if done.is_none() {
            self.remove(&["trial.txt"]);
            self.clear_pending();
        }
        done.is_some()
    }

    /// 이전 버전으로 되돌린다. 어디서 멈춰도 다음 실행 때 이어서 되돌린다.
    fn restore(&self) {
        let Some((version, _)) = self.trial() else { return };
        self.set_bad(version);
        let _ = self.set_trial(version, FAILED);
        let tmp = self.file("tmp.exe");
        if copy(&self.file("old.exe"), &tmp).and_then(|_| replace(&tmp, &self.exe)).is_ok() {
            self.remove(&["trial.txt"]);
            self.clear_pending();
        }
    }

    fn launch(&self, args: &[OsString]) -> io::Result<Child> {
        Command::new(&self.exe).arg("--updated").args(args).spawn()
    }

    /// 도우미가 하는 일. 앱이 끝나기를 기다렸다가 바꾸고 다시 실행한다.
    fn apply(&self, args: &[OsString]) {
        // 그 사이 사용자가 앱을 또 실행하면 바로 끝나도록 앱의 이름을 대신 잡고 있는다
        let Some(app) = Lock::take(APP_LOCK, 15) else { return };
        let files = Lock::take(FILES_LOCK, 5);
        let mut swapped = false;
        if files.is_some() {
            match self.trial() {
                Some((_, runs)) if runs >= FAILED => self.restore(),
                _ => swapped = self.swap(),
            }
        }
        drop((app, files));
        let child = self.launch(args);
        if swapped && child.map_or(true, |c| self.failed(c)) {
            let Some(app) = Lock::take(APP_LOCK, 5) else { return };
            self.restore();
            drop(app);
            let _ = self.launch(args);
        }
    }

    /// 새 버전이 정상으로 확인되기 전에 오류로 끝났는지
    fn failed(&self, mut child: Child) -> bool {
        for _ in 0..120 {
            let Some((_, runs)) = self.trial() else { return false };
            if let Ok(Some(status)) = child.try_wait() {
                let shutdown = unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) } != 0;
                return !status.success() && runs > 0 && !shutdown;
            }
            sleep(Duration::from_millis(500));
        }
        // 켜져 있지만 멈춘 상태다. 억지로 끄지 않고 다음 실행 때 되돌린다
        if let Some((version, _)) = self.trial() {
            let _ = self.set_trial(version, FAILED);
        }
        false
    }
}

#[cfg(not(feature = "update-test"))]
fn key() -> Option<[u8; 64]> {
    public_key(include_str!("../update.pub"))
}

#[cfg(feature = "update-test")]
fn key() -> Option<[u8; 64]> {
    public_key(&std::env::var("PAWMILL_TEST_KEY").ok()?)
}

/// 받은 파일이 이 PC에서 실제로 실행되고 버전도 맞는지. 시간이 너무 걸리면 `None`이다.
fn probe(exe: &Path, version: Version) -> Option<bool> {
    // 실행되지 않는 파일이어도 오류 창을 띄우지 않는다
    unsafe { SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX) };
    let Ok(mut child) = Command::new(exe).arg("--probe").spawn() else { return Some(false) };
    for _ in 0..300 {
        if let Ok(Some(status)) = child.try_wait() {
            return Some(status.code() == Some(version.probe_code()));
        }
        sleep(Duration::from_millis(100));
    }
    let _ = child.kill();
    let _ = child.wait();
    None
}

fn copy(from: &Path, to: &Path) -> io::Result<()> {
    fs::copy(from, to)?;
    File::options().write(true).open(to)?.sync_all()
}

/// 방금 끝난 프로세스나 백신이 파일을 잠시 잡고 있을 수 있어 몇 번 다시 해 본다.
fn replace(from: &Path, to: &Path) -> io::Result<()> {
    let mut result = fs::rename(from, to);
    for _ in 0..20 {
        if result.is_ok() {
            break;
        }
        sleep(Duration::from_millis(250));
        result = fs::rename(from, to);
    }
    result
}

/// 다른 프로세스와 겹치지 않게 하는 이름
struct Lock(HANDLE);

impl Lock {
    fn take(name: &str, seconds: u64) -> Option<Lock> {
        let name = wide(name);
        for i in 0..=seconds * 10 {
            if i > 0 {
                sleep(Duration::from_millis(100));
            }
            unsafe {
                let h = CreateMutexW(null(), 0, name.as_ptr());
                if !h.is_null() && GetLastError() != ERROR_ALREADY_EXISTS {
                    return Some(Lock(h));
                }
                CloseHandle(h);
            }
        }
        None
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

#[cfg(test)]
#[path = "../examples/sign/key.rs"]
mod signer;

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, MutexGuard};

    const OLD: &[u8] = b"old program";
    const NEW: &[u8] = b"new program";
    const V1: Version = Version(0, 1, 0);
    const V2: Version = Version(0, 2, 0);

    /// 임시 폴더의 가짜 실행 파일과 시험할 때만 쓰는 키
    struct Case {
        u: Updater,
        private: Vec<u8>,
        /// `fetch`가 프로세스 사이의 이름을 쓰므로 한 번에 하나씩 시험한다
        _one: MutexGuard<'static, ()>,
    }

    impl Drop for Case {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(self.u.exe.parent().unwrap());
        }
    }

    fn case(name: &str) -> Case {
        static ONE: Mutex<()> = Mutex::new(());
        let one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("pawmill-update-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let (private, public) = signer::generate().unwrap();
        let u = Updater::new(dir.join("pawmill.exe"), public, V1);
        fs::write(&u.exe, OLD).unwrap();
        Case { u, private, _one: one }
    }

    fn manifest(version: Version, exe: &[u8]) -> Manifest {
        Manifest { version, size: exe.len() as u64, sha256: crypto::sha256(exe).unwrap() }
    }

    impl Case {
        /// 서버에 이 파일들이 있을 때 확인하고 받는다.
        fn fetch_files(&self, text: &[u8], signature: &[u8], exe: &[u8]) -> bool {
            let get = |name: &str, limit: u64, out: &mut dyn Write| {
                let data = match name {
                    "update.txt" => text,
                    "update.sig" => signature,
                    _ => exe,
                };
                (data.len() as u64 <= limit).then(|| out.write_all(data).unwrap())
            };
            self.u.fetch(0, get, |_, _| Some(true)) == Some(true)
        }

        fn fetch(&self, version: Version, exe: &[u8]) -> bool {
            let text = manifest(version, exe).to_text();
            self.fetch_files(text.as_bytes(), &signer::sign(&self.private, text.as_bytes()).unwrap(), exe)
        }

        fn program(&self) -> Vec<u8> {
            fs::read(&self.u.exe).unwrap()
        }

        /// 다음에 실행됐을 때. 실행 파일이 새것이면 버전도 새것이다.
        fn next_start(&mut self) -> bool {
            self.u.version = if self.program() == NEW { V2 } else { V1 };
            self.u.prepare(|| true)
        }

        fn swapped(name: &str) -> Case {
            let mut c = case(name);
            assert!(c.fetch(V2, NEW) && c.next_start() && c.u.swap());
            assert_eq!(c.program(), NEW);
            c
        }
    }

    #[test]
    fn accepts_only_a_valid_signature() {
        let c = case("signature");
        let text = manifest(V2, NEW).to_text();
        let signature = signer::sign(&c.private, text.as_bytes()).unwrap();
        for i in 0..text.len() {
            let mut t = text.clone().into_bytes();
            t[i] ^= 1;
            assert!(!c.fetch_files(&t, &signature, NEW), "{i}");
        }
        for i in 0..64 {
            let mut s = signature.clone();
            s[i] ^= 1;
            assert!(!c.fetch_files(text.as_bytes(), &s, NEW), "{i}");
        }
        assert!(!c.fetch_files(text.as_bytes(), &signature[..63], NEW));
        assert!(!c.fetch_files(text.as_bytes(), &[], NEW));
        assert!(!c.fetch_files(text.as_bytes(), &[0; 64], NEW));
        let (other, _) = signer::generate().unwrap();
        assert!(!c.fetch_files(text.as_bytes(), &signer::sign(&other, text.as_bytes()).unwrap(), NEW));
        assert!(!c.u.dir.exists(), "서명이 틀리면 아무것도 저장하지 않는다");
        assert!(c.fetch_files(text.as_bytes(), &signature, NEW));
        assert!(c.u.pending().is_some());
    }

    #[test]
    fn rejects_wrong_files_and_old_versions() {
        let c = case("reject");
        let signed = |text: &str| signer::sign(&c.private, text.as_bytes()).unwrap();
        let text = manifest(V2, NEW).to_text();
        assert!(!c.fetch_files(text.as_bytes(), &signed(&text), b"new prograM"), "해시");
        assert!(!c.fetch_files(text.as_bytes(), &signed(&text), b"new program!"), "큼");
        assert!(!c.fetch_files(text.as_bytes(), &signed(&text), b"new"), "작음");
        for bad in ["", "version = 0.2.0\n", &text.replace("size = 11", "size = 33554433")] {
            assert!(!c.fetch_files(bad.as_bytes(), &signed(bad), NEW), "{bad}");
        }
        assert!(!c.fetch(V1, NEW), "같은 버전");
        assert!(!c.fetch(Version(0, 0, 9), NEW), "낮은 버전");
        assert!(!c.u.file("new.exe").exists() && !c.u.file("tmp.exe").exists());
    }

    #[test]
    fn never_keeps_a_program_that_does_not_run() {
        let c = case("probe");
        let text = manifest(V2, NEW).to_text();
        let signature = signer::sign(&c.private, text.as_bytes()).unwrap();
        let get = |name: &str, _: u64, out: &mut dyn Write| {
            let data = match name {
                "update.txt" => text.as_bytes(),
                "update.sig" => &signature,
                _ => NEW,
            };
            out.write_all(data).ok()
        };
        assert!(c.u.fetch(0, get, |_, _| None).is_none());
        assert!(!c.u.file("bad.txt").exists(), "알 수 없으면 다음에 다시 해 본다");
        assert!(c.u.fetch(0, get, probe).is_none(), "실행 파일이 아니다");
        assert!(!c.u.file("new.exe").exists() && !c.u.file("tmp.exe").exists());
        assert!(!c.fetch(V2, NEW), "다시 받지 않는다");
        assert!(c.fetch(Version(0, 2, 1), NEW), "그다음 버전은 받는다");
    }

    #[test]
    fn swaps_and_confirms() {
        let mut c = Case::swapped("confirm");
        assert!(!c.next_start());
        assert_eq!(c.u.trial(), Some((V2, 2)));
        c.u.confirm();
        assert!(!c.next_start());
        assert_eq!(c.program(), NEW);
        assert_eq!(fs::read_dir(&c.u.dir).unwrap().count(), 0, "남는 파일이 없다");
    }

    #[test]
    fn checks_again_before_swapping() {
        let mut c = case("recheck");
        for name in ["new.exe", "update.txt", "update.sig", "old.exe"] {
            assert!(c.fetch(V2, NEW) && c.next_start());
            let mut data = fs::read(c.u.file(name)).unwrap();
            data[0] ^= 1;
            fs::write(c.u.file(name), data).unwrap();
            assert!(!c.u.swap(), "{name}");
            assert_eq!(c.program(), OLD);
            assert!(!c.next_start(), "받아 둔 파일을 버린다");
        }
        assert!(c.fetch(V2, NEW));
        c.u.version = V2;
        assert!(!c.u.swap(), "그 사이 직접 새 버전을 설치했다");
        c.u.version = V1;
        assert!(c.fetch(V2, NEW));
        assert!(!c.u.prepare(|| false), "설정에서 껐다");
        assert!(c.u.pending().is_some());
    }

    #[test]
    fn recovers_from_power_loss_at_every_step() {
        // 받는 도중: 임시 파일만 있다
        let mut c = case("power");
        fs::create_dir(&c.u.dir).unwrap();
        fs::write(c.u.file("tmp.exe"), b"ne").unwrap();
        assert!(!c.next_start());
        // 받은 직후, 새 파일의 이름을 바꾸기 전
        assert!(c.fetch(V2, NEW));
        fs::rename(c.u.file("new.exe"), c.u.file("tmp.exe")).unwrap();
        assert!(!c.next_start());
        assert!(c.fetch(V2, NEW), "다시 받는다");
        // 사본을 만드는 도중
        fs::write(c.u.file("old.exe"), b"ol").unwrap();
        assert!(c.next_start());
        assert_eq!(fs::read(c.u.file("old.exe")).unwrap(), OLD);
        // 시험 중이라고 적은 뒤, 바꾸기 전
        c.u.set_trial(V2, 1).unwrap();
        assert!(c.next_start());
        assert_eq!(c.u.trial(), None);
        assert!(c.u.swap());
        // 바꾼 직후: 한 번은 새 버전을 그대로 켜 본다
        assert!(!c.next_start());
        assert_eq!(c.program(), NEW);
        // 그 실행도 확인되지 않으면 되돌린다. 되돌리기 직전에 꺼져도 이어서 한다
        assert!(c.next_start());
        c.u.set_bad(V2);
        assert!(c.next_start());
        c.u.restore();
        assert_eq!(c.program(), OLD);
        // 되돌린 직후, 표시를 지우기 전
        c.u.set_trial(V2, FAILED).unwrap();
        assert!(!c.next_start());
        assert_eq!((c.u.trial(), c.program()), (None, OLD.to_vec()));
        assert!(!c.fetch(V2, NEW), "실패한 버전은 다시 받지 않는다");
        assert!(c.fetch(Version(0, 3, 0), NEW));
    }

    /// 버튼으로 확인할 때는 최신인 것과 실패를 구별해야 한다.
    #[test]
    fn tells_latest_from_failed() {
        let c = case("latest");
        let ask = |version, right: bool| {
            let text = manifest(version, NEW).to_text();
            let mut signature = signer::sign(&c.private, text.as_bytes()).unwrap();
            signature[0] ^= !right as u8;
            let get = |name: &str, _: u64, out: &mut dyn Write| {
                let data = match name {
                    "update.txt" => text.as_bytes(),
                    "update.sig" => &signature,
                    _ => NEW,
                };
                out.write_all(data).ok()
            };
            c.u.fetch(0, get, |_, _| Some(true))
        };
        assert_eq!(ask(V1, true), Some(false));
        assert_eq!(ask(Version(0, 0, 9), true), Some(false));
        assert_eq!(ask(V1, false), None, "서명이 틀리면 최신이라고 하지 않는다");
        assert_eq!(ask(V2, false), None);
        assert_eq!(c.u.fetch(0, |_, _, _| None, |_, _| Some(true)), None, "인터넷이 끊겼다");
        assert!(!c.u.prepare_now(), "받아 둔 것이 없다");
        assert_eq!(ask(V2, true), Some(true));
        assert_eq!(ask(V2, true), Some(true), "이미 받아 두었다");
        assert!(c.u.prepare_now() && c.u.swap());
        assert_eq!(c.program(), NEW);
    }

    /// 새 버전이 정상인지 확인되기 전에 버튼을 눌러도 되돌리거나 실패로 세지 않는다.
    #[test]
    fn button_never_disturbs_a_trial() {
        let mut c = Case::swapped("trial");
        c.u.version = V2;
        for runs in [0, 1, FAILED] {
            c.u.set_trial(V2, runs).unwrap();
            assert!(!c.u.prepare_now());
            assert_eq!(c.u.trial(), Some((V2, runs)));
        }
        assert_eq!(c.program(), NEW);
    }

    #[test]
    fn quick_shutdown_is_not_a_failure() {
        let mut c = Case::swapped("shutdown");
        for _ in 0..5 {
            assert!(!c.next_start());
            c.u.ended();
        }
        assert_eq!(c.program(), NEW);
        c.u.confirm();
        c.u.ended();
        assert_eq!(c.u.trial(), None);
    }

    #[test]
    fn checks_once_a_day() {
        let c = case("daily");
        assert!(c.u.start_check(1000));
        assert!(!c.u.start_check(1000 + DAY - 1));
        assert!(c.u.start_check(1000 + DAY));
        assert!(c.u.start_check(5), "시계가 뒤로 갔다");
        // 폴더를 만들 수 없는 곳
        fs::remove_dir_all(&c.u.dir).unwrap();
        fs::write(&c.u.dir, "").unwrap();
        assert!(!c.u.start_check(1000 + 9 * DAY));
        assert!(!c.fetch(V2, NEW));
        assert_eq!(c.program(), OLD);
    }

    /// 저장소에 키가 없는 동안에는 업데이트 기능 전체가 꺼져 있다.
    #[test]
    #[cfg(not(feature = "update-test"))]
    fn off_without_a_key() {
        let has_key = public_key(include_str!("../update.pub")).is_some();
        assert_eq!(Updater::here().is_some(), has_key);
        assert_eq!(blocked(), (!has_key).then_some(Blocked::NoKey));
    }
}
