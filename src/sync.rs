/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 여러 PC의 기록 연동
 *
 * 사용자가 고른 폴더에 PC마다 파일 하나(`pc-번호.txt`)를 둔다.
 * 원본은 언제나 내 PC의 기록이고 폴더에는 사본을 올린다. 다른 PC의 파일은 읽기만 하며,
 * 읽은 내용은 내 PC의 `peers` 폴더에 남겨 폴더가 사라져도 합계가 줄지 않게 한다.
 */

use crate::records::{read_lines, replace, span_line, span_parse, union, Record, Span};
use std::{
    collections::hash_map::RandomState,
    fs,
    hash::{BuildHasher, Hasher},
    io,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

const HEADER: &str = "PawMill 1";
/// 기록 파일로 보기에 지나치게 큰 파일은 읽지 않는다.
pub(crate) const MAX_SIZE: u64 = 64 << 20;

/// 기록과 제외 구간을 한 파일에 담는 형식. 연동 파일과 백업이 함께 쓴다.
/// 첫 줄은 `PawMill 1`, 마지막 줄은 `end 줄수`, 제외 구간은 `시작 끝 x`다.
#[derive(Default)]
pub struct Log {
    pub records: Vec<Record>,
    pub erased: Vec<Span>,
}

impl Log {
    /// 읽을 수 있는 줄을 모두 읽는다. 두 번째 값은 빠지거나 깨진 줄이 없는지다.
    pub fn parse(text: &str) -> (Log, bool) {
        let mut log = Log::default();
        let mut lines = text.trim_start_matches('\u{feff}').lines().peekable();
        let mut whole = lines.next_if(|l| *l == HEADER).is_some();
        let (mut count, mut end) = (0, None);
        for line in lines {
            // `end` 줄 뒤에는 아무것도 없어야 한다
            let last = end.is_some();
            if let Some(r) = Record::parse(line) {
                log.records.push(r);
            } else if let Some(s) = line.trim().strip_suffix(" x").and_then(span_parse) {
                log.erased.push(s);
            } else if line.trim().is_empty() {
                continue;
            } else if let Some(n) = line.strip_prefix("end ") {
                end = n.trim().parse::<usize>().ok();
                whole &= !last;
                continue;
            } else {
                whole = false;
            }
            whole &= !last;
            count += 1;
        }
        (log, whole && end == Some(count))
    }

    pub fn to_text(&self) -> String {
        let mut text = format!("{HEADER}\n");
        self.records.iter().for_each(|r| text += &r.line());
        self.erased.iter().for_each(|&s| text += &format!("{} x\n", span_line(s)));
        text + &format!("end {}\n", self.records.len() + self.erased.len())
    }

    pub fn merge(&mut self, other: Log) {
        self.records.extend(other.records);
        self.records.sort_unstable();
        self.records.dedup();
        self.erased.extend(other.erased);
        self.erased = union(std::mem::take(&mut self.erased));
    }

    /// 이 PC의 기록, 진행 중인 기록, 제외 구간
    pub fn local(dir: &Path) -> io::Result<Log> {
        // 화면 스레드가 쓰는 도중에 읽어도 빠지는 것이 없도록 쓰는 순서와 반대로 읽는다.
        // 진행 중인 기록은 records에 옮긴 뒤 지우고, 전체 삭제는 제외 구간을 쓴 뒤 기록을 비운다.
        let mut records = read_lines(&dir.join("live.txt"), Record::parse)?.0;
        records.extend(read_lines(&dir.join("records.txt"), Record::parse)?.0);
        Ok(Log { records, erased: read_lines(&dir.join("erased.txt"), span_parse)?.0 })
    }
}

/// 설정 창에 보여줄 연동 상태
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Off,
    /// 켰지만 첫 연동이 아직 끝나지 않음
    Starting,
    /// 마지막으로 성공한 시각(UTC 초)과 그때 폴더에 보인 다른 PC 수
    Ok { at: i64, peers: usize },
    /// 폴더를 찾거나 쓸 수 없는 이유와, 그 전에 마지막으로 성공한 시각
    Failed { reason: String, last: Option<i64> },
}

/// 이미 읽었거나 올린 파일을 다시 읽지 않기 위한 기억
#[derive(Default)]
pub struct Seen {
    files: Vec<(String, SystemTime, u64)>,
    sent_hash: u64,
    sent_at: Option<Instant>,
}

impl Seen {
    fn has(&self, name: &str, stamp: (SystemTime, u64)) -> bool {
        self.files.iter().any(|(n, t, len)| n == name && (*t, *len) == stamp)
    }

    fn set(&mut self, name: &str, stamp: (SystemTime, u64)) {
        self.files.retain(|f| f.0 != name);
        self.files.push((name.into(), stamp.0, stamp.1));
    }

    fn sent(&mut self, id: &str, path: &Path, text: &str) -> io::Result<()> {
        self.set(id, stamp(&fs::metadata(path)?)?);
        self.sent_hash = hash(text);
        self.sent_at = Some(Instant::now());
        Ok(())
    }
}

fn stamp(m: &fs::Metadata) -> io::Result<(SystemTime, u64)> {
    Ok((m.modified()?, m.len()))
}

fn hash(text: &str) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    h.write(text.as_bytes());
    h.finish()
}

/// 한 번이라도 연동한 PC인지
pub fn joined(dir: &Path) -> bool {
    dir.join("pc.txt").exists()
}

/// 이 PC를 구분하는 무작위 번호. 컴퓨터 이름은 개인정보일 수 있어 쓰지 않는다.
fn pc_id(dir: &Path, renew: bool) -> io::Result<String> {
    let path = dir.join("pc.txt");
    if !renew {
        match fs::read_to_string(&path) {
            Ok(id) if id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit()) => return Ok(id),
            Err(e) if !matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::InvalidData) => {
                return Err(e)
            }
            _ => {}
        }
    }
    let id = format!("{:016x}", RandomState::new().build_hasher().finish());
    replace(&path, &id)?;
    Ok(id)
}

/// `pc-번호.txt`와 충돌 사본(`pc-번호 (1).txt` 등)에서 번호를 꺼낸다.
fn file_id(name: &str) -> Option<&str> {
    let id = name.strip_prefix("pc-")?.strip_suffix(".txt")?.get(..16)?;
    id.bytes().all(|b| b.is_ascii_hexdigit()).then_some(id)
}

fn folder_mark(dir: &Path) -> PathBuf {
    dir.join("peers").join("folder.txt")
}

/// 마지막으로 읽은 다른 PC들의 기록. 다른 폴더에서 읽은 것은 쓰지 않는다.
pub fn peers(dir: &Path, folder: &str) -> Log {
    let mut log = Log::default();
    if folder.is_empty() || fs::read_to_string(folder_mark(dir)).ok().as_deref() != Some(folder) {
        return log;
    }
    for entry in fs::read_dir(dir.join("peers")).into_iter().flatten().flatten() {
        if file_id(&entry.file_name().to_string_lossy()).is_some() {
            if let Ok(raw) = fs::read(entry.path()) {
                let one = Log::parse(&String::from_utf8_lossy(&raw)).0;
                log.records.extend(one.records);
                log.erased.extend(one.erased);
            }
        }
    }
    log
}

/// 내 기록을 올리고 다른 PC의 기록을 받는다. 느릴 수 있으므로 별도 스레드에서 부른다.
/// 받은 내용이 달라졌는지와, 폴더에 보인 다른 PC 수를 돌려준다.
pub fn run(dir: &Path, folder: &str, seen: &mut Seen, force: bool) -> (bool, io::Result<usize>) {
    let root = Path::new(folder);
    // 다른 PC에서 만들어진 PawMill 폴더를 직접 골라도 같은 곳을 쓴다
    let inside = root.file_name().is_some_and(|n| n.eq_ignore_ascii_case("PawMill"));
    let shared = if inside { root.to_path_buf() } else { root.join("PawMill") };
    let mut changed = false;
    let ready = || -> io::Result<bool> {
        // 빠진 드라이브 자리에 새 폴더를 만들지 않도록 고른 폴더가 있을 때만 진행한다
        fs::read_dir(root)?;
        if !shared.is_dir() {
            fs::create_dir(&shared)?;
        }
        let mark = folder_mark(dir);
        if fs::read_to_string(&mark).ok().as_deref() == Some(folder) {
            return Ok(false);
        }
        match fs::remove_dir_all(dir.join("peers")) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        fs::create_dir_all(dir.join("peers"))?;
        replace(&mark, folder)?;
        Ok(true)
    }();
    match ready {
        Ok(new) => changed |= new,
        Err(e) => return (false, Err(e)),
    }
    let sent = send(dir, &shared, seen, force);
    let received = pc_id(dir, false).and_then(|id| receive(dir, &shared, &id, seen, &mut changed));
    // 올리지 못해도 받을 수 있는 것은 받는다
    (changed, sent.and(received))
}

fn send(dir: &Path, shared: &Path, seen: &mut Seen, force: bool) -> io::Result<()> {
    let log = Log::local(dir)?;
    let text = log.to_text();
    // 몇 년 쌓여 파일이 커지면 덜 자주 올려 전송량을 줄인다
    let rest = Duration::from_secs(300 * (text.len() as u64 >> 20));
    if !force && seen.sent_at.is_some_and(|t| t.elapsed() < rest) {
        return Ok(());
    }
    let mut id = pc_id(dir, false)?;
    let mut path = shared.join(format!("pc-{id}.txt"));
    match fs::metadata(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
        Ok(m) if seen.has(&id, stamp(&m)?) => {
            if seen.sent_hash == hash(&text) {
                return Ok(());
            }
        }
        Ok(_) => {
            // 폴더에만 있는 기록을 덮어쓰지 않는다. 데이터 폴더를 다른 PC로 복사해 번호가 겹쳤거나
            // 내 기록 파일이 사라진 경우다. 새 번호를 쓰면 원래 파일은 다른 PC의 기록으로 남는다.
            let raw = fs::read(&path)?;
            if raw == text.as_bytes() {
                seen.sent(&id, &path, &text)?;
                return Ok(());
            }
            let remote = Log::parse(&String::from_utf8_lossy(&raw)).0;
            let erased = union(log.erased.clone());
            let known = union(log.records.iter().map(|r| (r.start, r.end)).chain(log.erased).collect());
            if !remote.records.iter().all(|r| covered(&known, (r.start, r.end)))
                || !remote.erased.iter().all(|&s| covered(&erased, s))
            {
                id = pc_id(dir, true)?;
                path = shared.join(format!("pc-{id}.txt"));
            }
        }
    }
    replace(&path, &text)?;
    seen.sent(&id, &path, &text)
}

/// `spans`는 `union`을 거친 목록이어야 한다.
fn covered(spans: &[Span], (start, end): Span) -> bool {
    let i = spans.partition_point(|s| s.0 <= start);
    i > 0 && spans[i - 1].1 >= end
}

/// 다른 PC의 파일을 읽고 PC 수를 돌려준다. 충돌 사본도 읽지만 겹친 시간은 한 번만 세므로 괜찮다.
fn receive(dir: &Path, shared: &Path, mine: &str, seen: &mut Seen, changed: &mut bool) -> io::Result<usize> {
    let mut others = vec![];
    let mut failed = None;
    for entry in fs::read_dir(shared)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(id) = file_id(&name) else { continue };
        if entry.file_type()?.is_dir() || name == format!("pc-{mine}.txt") {
            continue;
        }
        if id != mine && !others.iter().any(|o| o == id) {
            others.push(id.to_string());
        }
        // 한 파일을 못 읽어도 나머지는 읽는다. 못 읽은 파일은 지난번 사본이 그대로 쓰인다.
        if let Err(e) = receive_one(dir, &entry.path(), &name, seen, changed) {
            failed = Some(io::Error::new(e.kind(), format!("{name}: {e}")));
        }
    }
    failed.map_or(Ok(others.len()), Err)
}

fn receive_one(dir: &Path, path: &Path, name: &str, seen: &mut Seen, changed: &mut bool) -> io::Result<()> {
    let now = stamp(&fs::metadata(path)?)?;
    let copy = dir.join("peers").join(name);
    if now.1 > MAX_SIZE || seen.has(name, now) && copy.exists() {
        return Ok(());
    }
    let (mut log, whole) = Log::parse(&String::from_utf8_lossy(&fs::read(path)?));
    let old = fs::read_to_string(&copy).unwrap_or_default();
    if !whole {
        // 덜 받았거나 깨진 파일이면 전에 읽은 것에 보태기만 한다
        log.merge(Log::parse(&old).0);
    }
    let text = log.to_text();
    if text != old {
        replace(&copy, &text)?;
        *changed = true;
    }
    if whole {
        seen.set(name, now);
    }
    Ok(())
}
