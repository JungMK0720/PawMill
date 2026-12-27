/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 활동 기록의 저장과 집계
 *
 * 한 줄에 `시작 끝 종류`를 적는 텍스트 파일이다. 1분 이상 입력이 없던 구간도 종류와 함께 남긴다.
 * 그래야 자리비움 기준을 바꿨을 때 지난 기록까지 다시 계산할 수 있다.
 */

use crate::{
    sync::{self, Log, Seen, Status},
    tr,
};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

/// 시작과 끝 시각(UTC 초)
pub type Span = (i64, i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// 입력이 이어진 구간
    Active,
    /// 입력이 없던 구간. 그때 맨 앞에 있던 앱의 분류로 나눈다.
    General,
    Reading,
    Meeting,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Record {
    pub start: i64,
    pub end: i64,
    pub kind: Kind,
}

/// 입력이 없어도 인정하는 시간(초)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub general: i64,
    pub reading: i64,
    pub meeting: i64,
}

impl Limits {
    pub fn of(&self, kind: Kind) -> i64 {
        match kind {
            Kind::Active => i64::MAX,
            Kind::General => self.general,
            Kind::Reading => self.reading,
            Kind::Meeting => self.meeting,
        }
    }
}

impl Record {
    /// 작업으로 인정하는 구간. 회의는 기준까지 인정하고, 나머지는 기준을 넘으면 전부 뺀다.
    pub fn counted(&self, limits: &Limits) -> Option<Span> {
        let limit = limits.of(self.kind);
        if self.end - self.start <= limit {
            Some((self.start, self.end))
        } else if self.kind == Kind::Meeting {
            Some((self.start, self.start + limit))
        } else {
            None
        }
    }

    pub(crate) fn line(&self) -> String {
        let k = match self.kind {
            Kind::Active => 'a',
            Kind::General => 'g',
            Kind::Reading => 'r',
            Kind::Meeting => 'm',
        };
        format!("{} {} {}\n", self.start, self.end, k)
    }

    pub(crate) fn parse(line: &str) -> Option<Record> {
        let mut p = line.split_ascii_whitespace();
        let (start, end) = (p.next()?.parse().ok()?, p.next()?.parse().ok()?);
        let kind = match p.next()? {
            "a" => Kind::Active,
            "g" => Kind::General,
            "r" => Kind::Reading,
            "m" => Kind::Meeting,
            _ => return None,
        };
        (p.next().is_none() && start > 0 && end >= start).then_some(Record { start, end, kind })
    }
}

/// 겹치는 구간을 합친다. 같은 시간을 두 번 세지 않게 한다.
pub fn union(mut spans: Vec<Span>) -> Vec<Span> {
    // PC마다 이미 시간순이라 이어 붙인 목록은 안정 정렬이 훨씬 빠르다
    spans.sort();
    let mut out: Vec<Span> = Vec::with_capacity(spans.len());
    for (s, e) in spans {
        match out.last_mut() {
            Some(last) if s <= last.1 => last.1 = last.1.max(e),
            _ => out.push((s, e)),
        }
    }
    out
}

/// `from` 이상 `to` 미만에 들어가는 길이의 합
pub fn total_in(spans: &[Span], from: i64, to: i64) -> i64 {
    spans.iter().map(|&(s, e)| (e.min(to) - s.max(from)).max(0)).sum()
}

/// `from`과 `to` 사이만 남긴다.
pub fn clip(spans: &[Span], from: i64, to: i64) -> Vec<Span> {
    spans.iter().map(|&(s, e)| (s.max(from), e.min(to))).filter(|(s, e)| s < e).collect()
}

/// `spans`에서 `holes`를 뺀다. 둘 다 `union`을 거친 목록이어야 한다.
pub fn subtract(spans: &[Span], holes: &[Span]) -> Vec<Span> {
    let mut out = vec![];
    let mut i = 0;
    for &(mut start, end) in spans {
        while holes.get(i).is_some_and(|h| h.1 <= start) {
            i += 1;
        }
        for h in holes[i..].iter().take_while(|h| h.0 < end) {
            if start < h.0 {
                out.push((start, h.0));
            }
            start = start.max(h.1);
        }
        if start < end {
            out.push((start, end));
        }
    }
    out
}

fn counted(records: &[Record], limits: &Limits) -> Vec<Span> {
    union(records.iter().filter_map(|r| r.counted(limits)).collect())
}

/// 집계에 필요한 설정
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rules {
    pub limits: Limits,
    /// 연동 폴더. 비어 있으면 연동하지 않는다.
    pub folder: String,
}

/// 메모리에 두는 집계
#[derive(Default)]
struct Totals {
    /// 이 시각 앞은 합계만, 뒤는 구간으로 갖고 있다. 걸친 구간은 여기서 잘라 한 번만 센다.
    cut: i64,
    older: i64,
    recent: Vec<Span>,
    /// `cut` 뒤의 제외 구간. 진행 중인 기록에도 적용한다.
    erased: Vec<Span>,
}

impl Totals {
    fn new(history: &History, limits: &Limits, cut: i64) -> Totals {
        let spans = history.all(limits);
        Totals {
            cut,
            older: total_in(&spans, i64::MIN, cut),
            recent: clip(&spans, cut, i64::MAX),
            erased: clip(&history.erased, cut, i64::MAX),
        }
    }

    /// 이 PC와 다른 PC의 기록 전체를 읽어 계산한다. `extra`는 아직 저장하지 못한 기록이다.
    fn load(dir: &Path, rules: &Rules, extra: &[Record], cut: i64, now: i64) -> io::Result<Totals> {
        Ok(Totals::new(&History::load(dir, &rules.folder, extra, now)?, &rules.limits, cut))
    }

    fn add(&mut self, records: &[Record], limits: &Limits) {
        let new = clip(&counted(records, limits), self.cut, i64::MAX);
        self.recent = subtract(&union([&self.recent[..], &new].concat()), &self.erased);
    }

    /// 지난 구간을 합계로 바꿔 메모리를 비운다.
    fn advance(&mut self, cut: i64) {
        self.older += total_in(&self.recent, self.cut, cut);
        self.recent = clip(&self.recent, cut, i64::MAX);
        self.erased = clip(&self.erased, cut, i64::MAX);
        self.cut = cut;
    }
}

/// 전체 기간의 기록. 한 번 읽어 여러 기준으로 계산할 수 있다. 크므로 다 쓰면 바로 버린다.
pub struct History {
    records: Vec<Record>,
    erased: Vec<Span>,
    now: i64,
}

impl History {
    fn load(dir: &Path, folder: &str, extra: &[Record], now: i64) -> io::Result<History> {
        let mut records = read_lines(&dir.join("records.txt"), Record::parse)?.0;
        records.extend(extra);
        let erased = read_lines(&dir.join("erased.txt"), span_parse)?.0;
        Ok(History::new(Log { records, erased }, sync::peers(dir, folder), now))
    }

    fn new(mut own: Log, peers: Log, now: i64) -> History {
        own.records.extend(peers.records);
        own.erased.extend(peers.erased);
        // 시계가 미래로 잘못 간 채 지운 구간이 앞으로 할 작업까지 지우지 않게 한다
        own.erased.retain(|s| s.1 <= now + 86_400);
        History { records: own.records, erased: union(own.erased), now }
    }

    fn all(&self, limits: &Limits) -> Vec<Span> {
        subtract(&counted(&self.records, limits), &self.erased)
    }

    /// `limits` 기준으로 인정한 구간. 모든 PC를 합치고 지운 시간을 뺐으며, 겹치지 않고 시간순이다.
    pub fn spans(&self, limits: &Limits) -> Vec<Span> {
        clip(&self.all(limits), i64::MIN, self.now)
    }
}

/// 잠깐 살았다 사라지는 연동 스레드
struct Job {
    thread: JoinHandle<Synced>,
    version: u32,
}

struct Synced {
    folder: String,
    seen: Seen,
    changed: bool,
    totals: Option<Totals>,
    result: Result<usize, String>,
}

/*
 * Fixed: 24DEC2026
 * Purpose: 지난 기록은 합계만 메모리에 두고, 다른 PC의 기록과 지운 시간을 함께 계산
 * Expected Effect: Memory use stays flat for years of records, and synced totals stay correct
 */
pub struct Store {
    dir: PathBuf,
    rules: Rules,
    totals: Totals,
    /// 저장에 실패해 다시 시도할 기록
    unsaved: Vec<Record>,
    /// 연동 스레드가 도는 동안 더한 기록. 스레드가 읽은 파일에는 없을 수 있다.
    fresh: Vec<Record>,
    /// 지난 쓰기가 줄 중간에서 끊겼을 수 있는지
    torn: bool,
    /// 파일에서 다시 계산해야 하는지
    stale: bool,
    /// 집계를 새로 만들 때마다 바뀐다. 그 전에 시작한 연동 결과를 가려낸다.
    version: u32,
    job: Option<Job>,
    again: bool,
    seen: Seen,
    status: Status,
}

impl Store {
    /// `cut` 이후의 구간만 메모리에 남기고 나머지는 합계로 바꾼다.
    pub fn open(dir: &Path, rules: Rules, cut: i64, now: i64) -> io::Result<Store> {
        fs::create_dir_all(dir)?;
        let mut records = open_lines(dir, "records", Record::parse)?;
        let erased = open_lines(dir, "erased", span_parse)?;
        let mut store = Store {
            dir: dir.into(),
            status: first_status(&rules),
            rules,
            totals: Totals::default(),
            unsaved: vec![],
            fresh: vec![],
            torn: false,
            stale: false,
            version: 0,
            job: None,
            again: false,
            seen: Seen::default(),
        };
        // 비정상 종료 때 남은 진행 중 기록을 되살린다
        if let Ok(live) = fs::read_to_string(dir.join("live.txt")) {
            let left: Vec<_> =
                live.lines().filter_map(Record::parse).filter(|r| !records.contains(r)).collect();
            store.write(&left)?;
            fs::remove_file(dir.join("live.txt"))?;
            records.extend(left);
        }
        let history = History::new(Log { records, erased }, sync::peers(dir, &store.rules.folder), now);
        store.totals = Totals::new(&history, &store.rules.limits, cut);
        Ok(store)
    }

    fn write(&self, records: &[Record]) -> io::Result<()> {
        if records.is_empty() {
            return Ok(());
        }
        // 끊긴 줄 뒤에 붙으면 새 기록까지 깨지므로 줄을 바꾸고 쓴다
        let start = if self.torn { "\n" } else { "" };
        let text = records.iter().fold(start.to_string(), |t, r| t + &r.line());
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.dir.join("records.txt"))
            // 디스크까지 쓴 뒤에 live.txt를 지워야 정전이 나도 둘 중 하나에는 남는다
            .and_then(|mut f| f.write_all(text.as_bytes()).and_then(|_| f.sync_data()))
    }

    /*
     * Fixed: 24DEC2026
     * Purpose: 쓰기에 실패한 기록을 버리지 않고 메모리에 두었다가 다시 씀
     * Expected Effect: No work time is lost when the disk is full or the file is locked for a moment
     */
    /// 끝난 기록을 더한다. 디스크 오류가 나면 메모리에 두고 다음에 다시 쓴다.
    pub fn add(&mut self, records: Vec<Record>) {
        if !records.is_empty() {
            self.totals.add(&records, &self.rules.limits);
            // 시계가 뒤로 가서 이미 합계로 바꾼 때의 기록이 오면 파일에서 다시 계산한다
            self.stale |= records.iter().any(|r| r.start < self.totals.cut);
        }
        if self.job.is_some() {
            self.fresh.extend(&records);
        }
        self.unsaved.extend(records);
        self.torn = self.write(&self.unsaved).is_err();
        if !self.torn {
            self.unsaved.clear();
        }
    }

    /// 진행 중인 기록을 임시로 저장한다. 아직 쓰지 못한 기록도 함께 남겨 다음 실행 때 되살린다.
    pub fn save_live(&self, live: &[Record]) -> io::Result<()> {
        let path = self.dir.join("live.txt");
        if live.is_empty() && self.unsaved.is_empty() {
            return match fs::remove_file(path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        replace(&path, &self.unsaved.iter().chain(live).map(Record::line).collect::<String>())
    }

    /// 오늘, 이번 주, 전체 합계. 1초마다 부르므로 파일을 읽지 않는다.
    /// 시계가 틀렸던 때의 미래 기록은 그 시각이 될 때까지 세지 않는다.
    pub fn count(&mut self, live: &[Record], today: i64, week: i64, now: i64) -> (i64, i64, i64) {
        // 진행 중인 기록은 끝날 때까지 `cut` 앞의 합계에 넣지 않는다
        let cut = live.iter().map(|r| r.start).fold(week, i64::min);
        if self.stale || cut < self.totals.cut {
            self.reload(cut, now);
        } else if cut > self.totals.cut {
            self.totals.advance(cut);
            self.version += 1;
        }
        let t = &self.totals;
        let extra = subtract(&subtract(&counted(live, &self.rules.limits), &t.erased), &t.recent);
        let sum = |from: i64| {
            let from = from.max(t.cut);
            total_in(&t.recent, from, now) + total_in(&extra, from, now)
        };
        (sum(today), sum(week), t.older + sum(t.cut))
    }

    /// 파일에서 다시 계산한다. 실패하면 지금 값을 두고 다음 `count`에서 다시 한다.
    fn reload(&mut self, cut: i64, now: i64) {
        self.version += 1;
        let totals = Totals::load(&self.dir, &self.rules, &self.unsaved, cut, now);
        self.stale = totals.is_err();
        if let Ok(t) = totals {
            self.totals = t;
        }
    }

    /// 설정이 바뀌면 지난 기록까지 다시 계산하고 연동한다.
    pub fn set_rules(&mut self, rules: Rules, now: i64) {
        if rules.folder != self.rules.folder {
            self.seen = Seen::default();
            self.status = first_status(&rules);
        }
        self.rules = rules;
        self.reload(self.totals.cut, now);
        self.sync(true, now);
    }

    /// 파일을 모두 읽어 전체 기간의 기록을 준다. 통계처럼 필요할 때만 부른다.
    pub fn history(&self, live: &[Record], now: i64) -> io::Result<History> {
        let extra = [&self.unsaved[..], live].concat();
        History::load(&self.dir, &self.rules.folder, &extra, now)
    }

    /// 시간을 지운다. 기록은 그대로 두고 제외 구간으로 남긴다. 앞으로 올 시간은 지우지 않는다.
    /// 저장하지 못하면 집계도 그대로 두고 오류를 돌려준다.
    pub fn erase(&mut self, start: i64, end: i64, now: i64) -> io::Result<()> {
        let span = (start.max(0), end.min(now));
        if span.0 < span.1 {
            let mut all = open_lines(&self.dir, "erased", span_parse)?;
            all.push(span);
            self.write_erased(&union(all))?;
            self.reload(self.totals.cut, now);
            self.sync(true, now);
        }
        Ok(())
    }

    fn write_erased(&self, spans: &[Span]) -> io::Result<()> {
        let text: String = spans.iter().map(|&s| span_line(s) + "\n").collect();
        replace(&self.dir.join("erased.txt"), &text)
    }

    /// 기록과 제외 구간을 함께 바꾼다. 하나라도 실패하면 둘 다 원래대로 둔다.
    fn write_both(&mut self, records: &str, erased: &[Span]) -> io::Result<()> {
        let old = open_lines(&self.dir, "erased", span_parse)?;
        if old != erased {
            self.write_erased(erased)?;
        }
        if let Err(e) = replace(&self.dir.join("records.txt"), records) {
            if old != erased {
                let _ = self.write_erased(&old);
            }
            return Err(e);
        }
        self.unsaved.clear();
        self.torn = false;
        Ok(())
    }

    /// 모든 기록을 지운다. 연동한 적이 있으면 다른 PC의 지난 기록도 빠지도록 제외 구간을 남긴다.
    /// 연동한 적이 없으면 남길 것이 없으므로 예전 백업을 불러와 되돌릴 수 있다.
    /// 오류를 돌려주면 기록은 그대로다.
    pub fn erase_all(&mut self, now: i64) -> io::Result<()> {
        // 깨진 기록의 사본도 기록이므로 함께 지운다
        for entry in fs::read_dir(&self.dir)? {
            let entry = entry?;
            if entry.file_name().to_string_lossy().contains(".broken-") {
                fs::remove_file(entry.path())?;
            }
        }
        let mut erased = vec![];
        if !self.rules.folder.is_empty() || sync::joined(&self.dir) {
            erased = open_lines(&self.dir, "erased", span_parse)?;
            erased.push((0, now));
        }
        self.write_both("", &union(erased))?;
        // 실패해도 측정이 멈춰 있으면 1초 뒤에 다시 지운다
        let _ = self.save_live(&[]);
        self.reload(self.totals.cut, now);
        self.sync(true, now);
        Ok(())
    }

    /// 다른 PC의 기록까지 합쳐 파일 하나로 내보낸다.
    pub fn export(&self, path: &Path, live: &[Record]) -> io::Result<()> {
        let mut log = Log::local(&self.dir)?;
        log.records.extend(self.unsaved.iter().chain(live));
        log.merge(sync::peers(&self.dir, &self.rules.folder));
        replace(path, &log.to_text())
    }

    /// 백업을 지금 기록과 합치고 새로 더한 기록 수를 돌려준다. 온전하지 않은 파일이면 아무것도
    /// 바꾸지 않는다. 지운 구간은 언제나 우선한다. 지금이든 백업에서든 한 번 지운 시간은
    /// 백업을 불러와도 되살아나지 않는다.
    pub fn import(&mut self, path: &Path, now: i64) -> io::Result<usize> {
        let bad = || {
            let why = tr!(
                "총총 백업 파일이 아니거나 깨졌습니다.",
                "This is not a PawMill backup, or it is damaged."
            );
            io::Error::new(io::ErrorKind::InvalidData, why)
        };
        if fs::metadata(path)?.len() > sync::MAX_SIZE {
            return Err(bad());
        }
        let (mut log, whole) = Log::parse(&String::from_utf8_lossy(&fs::read(path)?));
        if !whole {
            return Err(bad());
        }
        let mut all = open_lines(&self.dir, "records", Record::parse)?;
        all.extend(&self.unsaved);
        let mut old = all.clone();
        old.sort_unstable();
        log.records.sort_unstable();
        log.records.dedup();
        log.records.retain(|r| old.binary_search(r).is_err());
        all.extend(&log.records);
        let erased = union([open_lines(&self.dir, "erased", span_parse)?, log.erased].concat());
        self.write_both(&all.iter().map(Record::line).collect::<String>(), &erased)?;
        self.reload(self.totals.cut, now);
        self.sync(true, now);
        Ok(log.records.len())
    }

    /// 연동을 시작한다. `force`면 이미 도는 연동이 끝난 뒤 한 번 더 한다.
    pub fn sync(&mut self, force: bool, now: i64) {
        if self.rules.folder.is_empty() {
            return;
        }
        if self.job.is_some() {
            self.again |= force;
            return;
        }
        self.fresh.clear();
        let (dir, rules, cut) = (self.dir.clone(), self.rules.clone(), self.totals.cut);
        let mut seen = std::mem::take(&mut self.seen);
        let work = move || {
            let (changed, result) = sync::run(&dir, &rules.folder, &mut seen, force);
            let totals = if changed { Totals::load(&dir, &rules, &[], cut, now).ok() } else { None };
            let result = result.map_err(|e| e.to_string());
            Synced { folder: rules.folder, seen, changed, totals, result }
        };
        if let Ok(thread) = thread::Builder::new().spawn(work) {
            self.job = Some(Job { thread, version: self.version });
        }
    }

    /// 끝난 연동의 결과를 반영한다. 기다리지 않는다.
    pub fn poll(&mut self, now: i64) {
        let Some(job) = self.job.take_if(|j| j.thread.is_finished()) else { return };
        if let Ok(done) = job.thread.join() {
            if done.folder == self.rules.folder {
                self.seen = done.seen;
                self.status = match done.result {
                    Ok(peers) => Status::Ok { at: now, peers },
                    Err(reason) => Status::Failed { reason, last: self.last_synced() },
                };
                match done.totals {
                    Some(t) if job.version == self.version => {
                        self.totals = t;
                        let late = [&self.fresh[..], &self.unsaved].concat();
                        self.totals.add(&late, &self.rules.limits);
                    }
                    _ => self.stale |= done.changed,
                }
            }
        }
        self.fresh = vec![];
        if std::mem::take(&mut self.again) {
            self.sync(true, now);
        }
    }

    /// 종료 전에 마지막 기록을 올린다. 폴더가 느리면 `wait`까지만 기다린다.
    /// 다 올리지 못해도 기록은 내 PC에 있고 다음 실행 때 올라간다.
    pub fn finish_sync(&mut self, wait: Duration, now: i64) {
        let until = Instant::now() + wait;
        self.sync(true, now);
        while self.job.is_some() && Instant::now() < until {
            thread::sleep(Duration::from_millis(10));
            self.poll(now);
        }
    }

    fn last_synced(&self) -> Option<i64> {
        match self.status {
            Status::Ok { at, .. } => Some(at),
            Status::Failed { last, .. } => last,
            _ => None,
        }
    }

    pub fn sync_status(&self) -> &Status {
        &self.status
    }
}

fn first_status(rules: &Rules) -> Status {
    if rules.folder.is_empty() {
        Status::Off
    } else {
        Status::Starting
    }
}

pub(crate) fn span_line((start, end): Span) -> String {
    format!("{start} {end}")
}

pub(crate) fn span_parse(line: &str) -> Option<Span> {
    let (start, end) = line.trim().split_once(' ')?;
    let (start, end) = (start.parse().ok()?, end.parse().ok()?);
    (start >= 0 && end >= start).then_some((start, end))
}

/// 읽을 수 있는 줄과, 깨진 줄이 있었는지. 파일이 없으면 빈 목록이다.
pub(crate) fn read_lines<T>(path: &Path, parse: fn(&str) -> Option<T>) -> io::Result<(Vec<T>, bool)> {
    let raw = match fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => vec![],
        Err(e) => return Err(e),
    };
    let text = String::from_utf8_lossy(&raw);
    let mut broken = !text.is_empty() && !text.ends_with('\n');
    let mut out = vec![];
    for line in text.lines() {
        match parse(line) {
            Some(x) => out.push(x),
            None => broken |= !line.trim().is_empty(),
        }
    }
    Ok((out, broken))
}

/// 깨진 파일이면 원본을 따로 보관한 뒤 읽을 수 있는 줄만 남긴다.
fn open_lines<T>(dir: &Path, name: &str, parse: fn(&str) -> Option<T>) -> io::Result<Vec<T>> {
    let path = dir.join(format!("{name}.txt"));
    let (items, broken) = read_lines(&path, parse)?;
    if broken {
        let mut n = 1;
        while dir.join(format!("{name}.broken-{n}.txt")).exists() {
            n += 1;
        }
        let raw = fs::read(&path)?;
        fs::write(dir.join(format!("{name}.broken-{n}.txt")), &raw)?;
        let text = String::from_utf8_lossy(&raw);
        let good = text.lines().filter(|l| parse(l).is_some()).fold(String::new(), |t, l| t + l + "\n");
        replace(&path, &good)?;
    }
    Ok(items)
}

/*
 * Fixed: 27DEC2026
 * Purpose: 글뿐 아니라 그림도 같은 방법으로 저장
 * Expected Effect: Saved pictures never replace a good file with a half-written one
 */
/// 쓰는 도중 꺼져도 원래 파일이 남도록 새 파일을 만든 뒤 바꾼다.
pub fn replace(path: &Path, data: &(impl AsRef<[u8]> + ?Sized)) -> io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let result = File::create(&tmp)
        .and_then(|mut f| f.write_all(data.as_ref()).and_then(|_| f.sync_all()))
        .and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    const L: Limits = Limits { general: 300, reading: 600, meeting: 3600 };

    fn rec(start: i64, end: i64, kind: Kind) -> Record {
        Record { start, end, kind }
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("pawmill-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn gap_limits() {
        assert_eq!(rec(0, 300, Kind::General).counted(&L), Some((0, 300)));
        assert_eq!(rec(0, 301, Kind::General).counted(&L), None);
        assert_eq!(rec(0, 600, Kind::Reading).counted(&L), Some((0, 600)));
        assert_eq!(rec(0, 9000, Kind::Meeting).counted(&L), Some((0, 3600)));
        assert_eq!(rec(0, 90_000, Kind::Active).counted(&L), Some((0, 90_000)));
    }

    #[test]
    fn overlapping_pcs_count_once() {
        // A 09~12시, B 11~13시는 5시간이 아니라 4시간
        let u = union(vec![(11 * 3600, 13 * 3600), (9 * 3600, 12 * 3600)]);
        assert_eq!(total_in(&u, 0, i64::MAX), 4 * 3600);
        assert_eq!(total_in(&u, 12 * 3600, i64::MAX), 3600);
    }

    fn rules(folder: &Path) -> Rules {
        Rules { limits: L, folder: folder.to_str().unwrap().into() }
    }
    fn alone() -> Rules {
        Rules { limits: L, folder: String::new() }
    }
    fn total(s: &mut Store, cut: i64, now: i64) -> i64 {
        s.count(&[], cut, cut, now).2
    }
    /// 연동이 끝날 때까지 기다린다.
    fn sync(s: &mut Store, now: i64) {
        s.finish_sync(Duration::from_secs(20), now);
        assert!(s.job.is_none());
    }
    const H: i64 = 3600;
    /// 시험용 하루의 0시
    const D: i64 = 1_798_038_000;

    #[test]
    fn saves_and_reloads() {
        let d = temp("reload");
        let mut s = Store::open(&d, alone(), 0, 9000).unwrap();
        s.add(vec![rec(1000, 2000, Kind::Active), rec(2000, 2200, Kind::General)]);
        s.add(vec![rec(5000, 6000, Kind::Active)]);
        drop(s);
        let mut s = Store::open(&d, alone(), 4000, 9000).unwrap();
        assert_eq!((s.totals.older, &s.totals.recent[..]), (1200, &[(5000, 6000)][..]));
        assert_eq!(total(&mut s, 4000, 9000), 2200);
        // 기준을 줄이면 지난 기록도 다시 계산된다
        s.set_rules(Rules { limits: Limits { general: 100, ..L }, folder: String::new() }, 9000);
        assert_eq!(total(&mut s, 4000, 9000), 2000);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn recovers_after_crash_without_double_counting() {
        let d = temp("crash");
        let mut s = Store::open(&d, alone(), 0, 9000).unwrap();
        s.save_live(&[rec(1000, 1500, Kind::Active)]).unwrap();
        // 기록을 옮긴 직후, 임시 파일을 지우기 전에 꺼진 경우
        s.add(vec![rec(1000, 1500, Kind::Active)]);
        drop(s);
        for _ in 0..2 {
            let s = Store::open(&d, alone(), 0, 9000).unwrap();
            assert_eq!(s.totals.recent, vec![(1000, 1500)]);
        }
        assert_eq!(fs::read_to_string(d.join("records.txt")).unwrap(), "1000 1500 a\n");
        // 옮기기 전에 꺼진 경우
        let s = Store::open(&d, alone(), 0, 9000).unwrap();
        s.save_live(&[rec(3000, 3500, Kind::Active)]).unwrap();
        let mut s = Store::open(&d, alone(), 0, 9000).unwrap();
        assert_eq!(total(&mut s, 0, 9000), 1000);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn keeps_a_copy_of_a_broken_file() {
        let d = temp("broken");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("records.txt"), "1000 2000 a\n쓰레기\n3000 40").unwrap();
        fs::write(d.join("erased.txt"), "1000 1100\n12").unwrap();
        let mut s = Store::open(&d, alone(), 0, 9000).unwrap();
        s.add(vec![rec(5000, 6000, Kind::Active)]);
        assert_eq!(fs::read_to_string(d.join("records.txt")).unwrap(), "1000 2000 a\n5000 6000 a\n");
        assert!(fs::read_to_string(d.join("records.broken-1.txt")).unwrap().contains("쓰레기"));
        assert_eq!(fs::read_to_string(d.join("erased.txt")).unwrap(), "1000 1100\n");
        assert_eq!(total(&mut s, 0, 9000), 1900);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn retries_a_write_that_stopped_mid_line() {
        let d = temp("torn");
        let mut s = Store::open(&d, alone(), 0, 9000).unwrap();
        let path = d.join("records.txt");
        // 기록 파일 자리에 폴더가 있으면 쓰기가 실패한다
        fs::create_dir(&path).unwrap();
        s.add(vec![rec(1000, 2000, Kind::Active)]);
        assert_eq!(total(&mut s, 0, 9000), 1000);
        // 그대로 종료하면 live.txt에 남는다
        s.save_live(&[]).unwrap();
        fs::remove_dir(&path).unwrap();
        let other = temp("torn2");
        fs::create_dir(&other).unwrap();
        fs::copy(d.join("live.txt"), other.join("live.txt")).unwrap();
        assert_eq!(total(&mut Store::open(&other, alone(), 0, 9000).unwrap(), 0, 9000), 1000);
        fs::remove_dir_all(other).unwrap();
        fs::write(&path, "1000 20").unwrap();
        s.add(vec![]);
        drop(s);
        let mut s = Store::open(&d, alone(), 0, 9000).unwrap();
        assert_eq!(total(&mut s, 0, 9000), 1000);
        fs::remove_dir_all(d).unwrap();
    }

    /// 저장하지 못했는데 화면에서만 지워지거나 더해지면 안 된다.
    #[test]
    fn failed_saves_change_nothing() {
        let d = temp("failed");
        let now = D + 20 * H;
        let mut s = Store::open(&d, alone(), D, now).unwrap();
        s.add(vec![rec(D, D + 2 * H, Kind::Active)]);
        s.erase(D, D + H, now).unwrap();
        let backup = d.join("backup.txt");
        let more =
            Log { records: vec![rec(D + 3 * H, D + 4 * H, Kind::Active)], erased: vec![(D, D + 2 * H)] };
        fs::write(&backup, more.to_text()).unwrap();
        let files = || ["records.txt", "erased.txt"].map(|f| fs::read_to_string(d.join(f)).unwrap());
        let before = files();
        // 새 파일을 쓸 자리에 폴더가 있으면 교체가 실패한다
        let block = |name: &str| fs::create_dir(d.join(name)).unwrap();
        let unblock = |name: &str| fs::remove_dir(d.join(name)).unwrap();

        block("erased.txt.tmp");
        assert!(s.erase(D, D + 2 * H, now).is_err());
        assert!(s.import(&backup, now).is_err());
        // 연동한 적이 있든 없든 전체 삭제도 마찬가지다
        for _ in 0..2 {
            assert!(s.erase_all(now).is_err());
            assert_eq!((files(), total(&mut s, D, now)), (before.clone(), H));
            fs::write(d.join("pc.txt"), "0123456789abcdef").unwrap();
        }
        unblock("erased.txt.tmp");

        block("records.txt.tmp");
        assert!(s.import(&backup, now).is_err());
        assert!(s.erase_all(now).is_err());
        assert_eq!((files(), total(&mut s, D, now)), (before, H));
        unblock("records.txt.tmp");

        let missing = d.join("없는 폴더/backup.txt");
        assert!(s.export(&missing, &[]).is_err() && s.import(&missing, now).is_err());
        assert_eq!(s.import(&backup, now).unwrap(), 1);
        assert_eq!(s.history(&[], now).unwrap().spans(&L), [(D + 3 * H, D + 4 * H)]);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn one_history_answers_for_several_limits() {
        let d = temp("limits");
        let now = D + 20 * H;
        let mut s = Store::open(&d, alone(), D, now).unwrap();
        let mut t = D;
        for gap in [120, 240, 480, 1200] {
            s.add(vec![rec(t, t + 600, Kind::Active), rec(t + 600, t + 600 + gap, Kind::General)]);
            t += 600 + gap;
        }
        let history = s.history(&[rec(t, t + 600, Kind::Active)], now).unwrap();
        let minutes = |general: i64| {
            total_in(&history.spans(&Limits { general: general * 60, ..L }), i64::MIN, i64::MAX) / 60
        };
        assert_eq!([3, 5, 10].map(minutes), [52, 56, 64]);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn subtracts_holes() {
        let spans = [(0, 10), (20, 30), (40, 50)];
        assert_eq!(subtract(&spans, &[(5, 25), (42, 44), (46, 60)]), [(0, 5), (25, 30), (40, 42), (44, 46)]);
        assert_eq!(subtract(&spans, &[(0, 100)]), []);
        assert_eq!(subtract(&spans, &[]), spans);
    }

    #[test]
    fn erases_past_and_running_time() {
        let d = temp("erase");
        let now = D + 12 * H;
        let mut s = Store::open(&d, alone(), D, now).unwrap();
        s.add(vec![rec(D - 5 * H, D - 3 * H, Kind::Active), rec(D - H, D + H, Kind::Active)]);
        let live = [rec(D + 10 * H, now, Kind::Active)];
        assert_eq!(s.count(&live, D, D, now), (3 * H, 3 * H, 6 * H));
        s.erase(D - 4 * H, D - H / 2, now).unwrap();
        assert_eq!(s.count(&live, D, D, now), (3 * H, 3 * H, 4 * H + H / 2));
        // 끝을 미래로 잡아도 앞으로 할 작업은 남는다
        s.erase(D + 11 * H, D + 99 * H, now).unwrap();
        assert_eq!(s.count(&live, D, D, now).0, 2 * H);
        let live = [rec(D + 10 * H, now + H, Kind::Active)];
        assert_eq!(s.count(&live, D, D, now + H).0, 3 * H);
        // 진행 중이던 기록이 끝나거나 앱을 다시 켜도 같다
        s.add(live.to_vec());
        assert_eq!(total(&mut s, D, now + H), 4 * H + H / 2);
        let mut s = Store::open(&d, alone(), D, now + H).unwrap();
        assert_eq!(total(&mut s, D, now + H), 4 * H + H / 2);
        let spans = s.history(&[], now + H).unwrap().spans(&L);
        assert_eq!(total_in(&spans, 0, i64::MAX), 4 * H + H / 2);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn weeks_pass_without_growing_or_double_counting() {
        let d = temp("weeks");
        let week = 7 * 24 * H;
        let mut s = Store::open(&d, alone(), D, D).unwrap();
        let mut worked = 0;
        for i in 0..70 {
            let start = D + i * 24 * H - H;
            let cut = |now: i64| D + (now - D).div_euclid(week) * week;
            // 매일 0시를 넘겨 일한다. 일곱 번째마다 주의 경계에도 걸친다.
            for now in [start + H / 2, start + H + 60] {
                let live = [rec(start, now, Kind::Active)];
                assert_eq!(s.count(&live, cut(now), cut(now), now).2, worked + now - start, "{i}");
            }
            s.add(vec![rec(start, start + 2 * H, Kind::Active)]);
            worked += 2 * H;
            let now = start + 3 * H;
            assert_eq!(total(&mut s, cut(now), now), worked);
            assert!(s.totals.recent.len() <= 8);
        }
        // 시계가 뒤로 가면 파일에서 다시 계산한다
        let (_, w, all) = s.count(&[], D, D, D + 2 * 24 * H);
        assert_eq!((w, all), (2 * 2 * H, 2 * 2 * H + H));
        assert_eq!(total(&mut s, D + 9 * week, D + 10 * week), worked);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn future_and_huge_records_do_not_run_away() {
        let d = temp("future");
        fs::create_dir_all(&d).unwrap();
        let text = format!("{} {} a\n{} {} a\n", D, D + H, D + 100 * H, i64::MAX);
        fs::write(d.join("records.txt"), text).unwrap();
        fs::write(d.join("erased.txt"), format!("{} {}\n", D + H, i64::MAX)).unwrap();
        let mut s = Store::open(&d, alone(), D, D + 2 * H).unwrap();
        assert_eq!(s.count(&[], D, D, D + 2 * H), (H, H, H));
        assert_eq!(s.count(&[], D, D, D - 9 * H), (0, 0, 0));
        assert_eq!(s.history(&[], D + 2 * H).unwrap().spans(&L), [(D, D + H)]);
        fs::remove_dir_all(d).unwrap();
    }

    /// PC 두 대와 연동 폴더. A 09~12시, B 11~13시
    fn two_pcs(name: &str, cut: i64) -> (PathBuf, PathBuf, Store, Store) {
        let root = temp(name);
        let share = root.join("동기화 폴더");
        fs::create_dir_all(&share).unwrap();
        let open = |pc: &str| Store::open(&root.join(pc), rules(&share), cut, D + 20 * H).unwrap();
        let (mut a, mut b) = (open("a"), open("b"));
        a.add(vec![rec(D + 9 * H, D + 12 * H, Kind::Active)]);
        b.add(vec![rec(D + 11 * H, D + 13 * H, Kind::Active)]);
        sync(&mut a, D + 20 * H);
        sync(&mut b, D + 20 * H);
        sync(&mut a, D + 20 * H);
        (root, share, a, b)
    }

    #[test]
    fn two_pcs_count_overlap_once() {
        // 모두 최근, 겹친 곳의 앞·안·뒤에 경계, 모두 옛 기록
        for (i, cut) in [0, 9, 10, 11, 12, 13, 15].into_iter().enumerate() {
            let cut = D + cut * H;
            let (root, _, mut a, mut b) = two_pcs(&format!("two{i}"), cut);
            let now = D + 20 * H;
            assert_eq!((total(&mut a, cut, now), total(&mut b, cut, now)), (4 * H, 4 * H));
            let live = [rec(D + 19 * H, now, Kind::Active)];
            assert_eq!(a.count(&live, cut, cut, now).2, 5 * H);
            assert_eq!(b.totals.older + total_in(&b.totals.recent, cut, now), 4 * H);
            // 경계가 지나가도, 다시 켜도 같다
            assert_eq!(total(&mut a, D + 18 * H, now), 4 * H);
            let mut a = Store::open(&root.join("a"), a.rules.clone(), cut, now).unwrap();
            assert_eq!(total(&mut a, cut, now), 4 * H);
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn records_added_while_syncing_are_kept() {
        let now = D + 20 * H;
        let (root, _, mut a, mut b) = two_pcs("race", D);
        b.add(vec![rec(D + 14 * H, D + 15 * H, Kind::Active)]);
        sync(&mut b, now);
        a.sync(true, now);
        a.add(vec![rec(D + 16 * H, D + 17 * H, Kind::Active)]);
        while a.job.is_some() {
            a.poll(now);
        }
        assert_eq!(total(&mut a, D, now), 6 * H);
        // 도는 동안 지우면 예전 결과로 되돌아가지 않는다
        b.add(vec![rec(D + 18 * H, D + 19 * H, Kind::Active)]);
        sync(&mut b, now);
        a.sync(true, now);
        a.erase(D + 9 * H, D + 13 * H, now).unwrap();
        sync(&mut a, now);
        assert_eq!(total(&mut a, D, now), 3 * H);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn erasing_applies_to_every_pc() {
        let now = D + 20 * H;
        let (root, share, mut a, mut b) = two_pcs("erase2", D);
        a.erase(D + 11 * H, D + 12 * H, now).unwrap();
        sync(&mut a, now);
        sync(&mut b, now);
        assert_eq!((total(&mut a, D, now), total(&mut b, D, now)), (3 * H, 3 * H));

        a.erase_all(now).unwrap();
        assert_eq!(total(&mut a, D, now), 0);
        sync(&mut a, now);
        b.add(vec![rec(now, now + H, Kind::Active)]);
        for _ in 0..2 {
            sync(&mut b, now + H);
            sync(&mut a, now + H);
            assert_eq!((total(&mut a, D, now + H), total(&mut b, D, now + H)), (H, H));
        }
        assert_eq!(fs::read_to_string(root.join("a/records.txt")).unwrap(), "");
        // 삭제한 PC의 번호가 그대로이고 폴더에도 지난 기록이 남지 않는다
        assert_eq!(fs::read_dir(share.join("PawMill")).unwrap().count(), 2);
        let mut a = Store::open(&root.join("a"), rules(&share), D, now + H).unwrap();
        assert_eq!(total(&mut a, D, now + H), H);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn folder_can_disappear_and_return() {
        let now = D + 20 * H;
        let (root, share, mut a, mut b) = two_pcs("gone", D);
        assert_eq!(*a.sync_status(), Status::Ok { at: now, peers: 1 });
        let away = root.join("치움");
        fs::rename(&share, &away).unwrap();
        for _ in 0..2 {
            sync(&mut a, now + 9);
            let Status::Failed { reason, last } = a.sync_status() else { panic!() };
            assert!(!reason.is_empty() && *last == Some(now));
        }
        assert!(!share.exists());
        a.add(vec![rec(D + 15 * H, D + 16 * H, Kind::Active)]);
        assert_eq!(total(&mut a, D, now), 5 * H);
        // 폴더가 없는 채로 다시 켜도 마지막으로 읽은 값을 쓴다
        let mut a = Store::open(&root.join("a"), rules(&share), D, now).unwrap();
        assert_eq!((total(&mut a, D, now), a.sync_status()), (5 * H, &Status::Starting));
        fs::rename(&away, &share).unwrap();
        sync(&mut a, now);
        sync(&mut b, now);
        assert_eq!(*a.sync_status(), Status::Ok { at: now, peers: 1 });
        assert_eq!(total(&mut b, D, now), 5 * H);
        // 연동을 끄면 이 PC의 기록만 센다
        a.set_rules(alone(), now);
        assert_eq!((total(&mut a, D, now), a.sync_status()), (4 * H, &Status::Off));
        a.set_rules(rules(&share), now);
        sync(&mut a, now);
        assert_eq!(total(&mut a, D, now), 5 * H);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn survives_partial_broken_and_conflicting_files() {
        let now = D + 20 * H;
        let (root, share, mut a, b) = two_pcs("conflict", D);
        let id = fs::read_to_string(root.join("b/pc.txt")).unwrap();
        let file = share.join(format!("PawMill/pc-{id}.txt"));
        let whole = fs::read_to_string(&file).unwrap();
        for text in ["", "PawMill 1\n", &whole[..whole.len() / 2], "\0\0\0\0"] {
            fs::write(&file, text).unwrap();
            sync(&mut a, now);
            assert_eq!(total(&mut a, D, now), 4 * H, "{text:?}");
            // 다른 PC의 파일은 고치지 않는다
            assert_eq!(fs::read_to_string(&file).unwrap(), text);
        }
        // 깨진 줄만 건너뛴다
        let bad = format!("PawMill 1\n엉망 {}\n{} {} a\n", D, D + 14 * H, D + 15 * H);
        fs::write(&file, bad).unwrap();
        fs::write(share.join(format!("PawMill/pc-{id} (1).txt")), &whole).unwrap();
        fs::write(share.join("PawMill/메모.txt"), format!("{} {} a\n", D, D + H)).unwrap();
        fs::create_dir(share.join("PawMill/pc-0123456789abcdef.txt")).unwrap();
        sync(&mut a, now);
        assert_eq!(total(&mut a, D, now), 5 * H);
        // 충돌 사본은 다른 PC로 세지 않는다
        assert_eq!(*a.sync_status(), Status::Ok { at: now, peers: 1 });
        drop(b);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn copied_data_folder_gets_its_own_number() {
        let now = D + 20 * H;
        let (root, share, mut a, _b) = two_pcs("clone", D);
        // A의 데이터 폴더를 통째로 복사한 PC C
        fs::create_dir(root.join("c")).unwrap();
        for f in ["records.txt", "pc.txt"] {
            fs::copy(root.join("a").join(f), root.join("c").join(f)).unwrap();
        }
        a.add(vec![rec(D + 14 * H, D + 15 * H, Kind::Active)]);
        sync(&mut a, now);
        let mut c = Store::open(&root.join("c"), rules(&share), D, now).unwrap();
        c.add(vec![rec(D + 16 * H, D + 17 * H, Kind::Active)]);
        sync(&mut c, now);
        sync(&mut a, now);
        assert_eq!((total(&mut a, D, now), total(&mut c, D, now)), (6 * H, 6 * H));
        // 내 기록 파일이 사라져도 폴더에 올린 기록은 남는다
        drop(a);
        fs::remove_file(root.join("a/records.txt")).unwrap();
        let mut a = Store::open(&root.join("a"), rules(&share), D, now).unwrap();
        sync(&mut a, now);
        assert_eq!(total(&mut a, D, now), 6 * H);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn backup_round_trip() {
        let now = D + 20 * H;
        let (root, _, mut a, _b) = two_pcs("backup", D);
        a.erase(D + 9 * H, D + 10 * H, now).unwrap();
        let file = root.join("백업.txt");
        a.export(&file, &[rec(D + 19 * H, now, Kind::Active)]).unwrap();

        let mut n = Store::open(&root.join("new"), alone(), D, now).unwrap();
        n.add(vec![rec(D + 12 * H, D + 14 * H, Kind::Active)]);
        n.erase(D + 13 * H, D + 14 * H, now).unwrap();
        assert_eq!(n.import(&file, now).unwrap(), 3);
        // 10~13시와 19~20시. 양쪽에서 지운 시간은 모두 빠진다.
        assert_eq!(total(&mut n, D, now), 4 * H);
        assert_eq!(n.import(&file, now).unwrap(), 0);
        assert_eq!(total(&mut n, D, now), 4 * H);
        fs::write(root.join("new/records.broken-1.txt"), "1 2").unwrap();
        // 연동한 적 없는 PC는 전체 삭제 뒤 백업으로 되돌릴 수 있다
        n.erase_all(now).unwrap();
        assert_eq!(total(&mut n, D, now), 0);
        assert!(!root.join("new/records.broken-1.txt").exists());
        n.import(&file, now).unwrap();
        assert_eq!(total(&mut n, D, now), 4 * H);
        // 연동한 PC에서 지운 것은 되살아나지 않는다
        a.erase_all(now).unwrap();
        a.import(&file, now).unwrap();
        assert_eq!(total(&mut a, D, now), 0);
        sync(&mut a, now);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn bad_backup_changes_nothing() {
        let d = temp("badbackup");
        let now = D + 20 * H;
        let mut s = Store::open(&d, alone(), D, now).unwrap();
        s.add(vec![rec(D, D + H, Kind::Active)]);
        let file = d.join("backup.txt");
        s.export(&file, &[rec(D + 2 * H, D + 3 * H, Kind::Active)]).unwrap();
        let good = fs::read_to_string(&file).unwrap();
        let before = fs::read(d.join("records.txt")).unwrap();
        let cut = &good[..good.len() - 6];
        for bad in ["", "아무 글", cut, &good.replace(" a\n", " ?\n"), &(good.clone() + "1 2 a\n")] {
            fs::write(&file, bad).unwrap();
            assert_eq!(s.import(&file, now).unwrap_err().kind(), io::ErrorKind::InvalidData, "{bad}");
            assert_eq!(fs::read(d.join("records.txt")).unwrap(), before);
            assert!(!d.join("erased.txt").exists());
            assert_eq!(total(&mut s, D, now), H);
        }
        // 메모장이 줄바꿈과 BOM을 바꿔 저장한 파일은 받는다
        fs::write(&file, format!("\u{feff}{}", good.replace('\n', "\r\n"))).unwrap();
        assert_eq!(s.import(&file, now).unwrap(), 1);
        assert_eq!(total(&mut s, D, now), 2 * H);
        fs::remove_dir_all(d).unwrap();
    }

    /// 연동 스레드가 읽는 중에도 화면 스레드의 파일 교체는 성공해야 한다.
    #[test]
    fn replaces_a_file_being_read() {
        let d = temp("busy");
        fs::create_dir_all(&d).unwrap();
        let path = d.join("a.txt");
        replace(&path, "0").unwrap();
        let reader = {
            let path = path.clone();
            thread::spawn(move || while fs::read_to_string(&path).unwrap() != "끝" {})
        };
        for i in 0..200 {
            replace(&path, &i.to_string().repeat(20_000)).unwrap();
        }
        replace(&path, "끝").unwrap();
        reader.join().unwrap();
        fs::remove_dir_all(d).unwrap();
    }

    /// 5년치 두 PC. 시간은 PC마다 달라 넉넉히 확인하고 실제 값은 출력으로 본다.
    #[test]
    fn five_years_load_quickly() {
        let root = temp("years");
        let share = root.join("share");
        fs::create_dir_all(&share).unwrap();
        let now = D + 1826 * 24 * H;
        for pc in ["a", "b"] {
            let mut text = String::new();
            for i in 0..1826 * 60 {
                let t = D + i / 60 * 24 * H + i % 60 * 600;
                text += &rec(t, t + 480, Kind::Active).line();
                text += &rec(t + 480, t + 600, Kind::General).line();
            }
            fs::create_dir_all(root.join(pc)).unwrap();
            fs::write(root.join(pc).join("records.txt"), text).unwrap();
        }
        let cut = now - 7 * 24 * H;
        let mut b = Store::open(&root.join("b"), rules(&share), cut, now).unwrap();
        sync(&mut b, now);
        let mut a = Store::open(&root.join("a"), rules(&share), cut, now).unwrap();
        sync(&mut a, now);
        let time = |name: &str, f: &mut dyn FnMut()| {
            let t = Instant::now();
            f();
            println!("{name}: {:?}", t.elapsed());
            assert!(t.elapsed() < Duration::from_secs(10));
        };
        time("열기", &mut || drop(Store::open(&root.join("a"), rules(&share), cut, now).unwrap()));
        time("전체 구간", &mut || {
            let spans = a.history(&[], now).unwrap().spans(&L);
            assert_eq!(crate::day::by_day(&spans, 9 * H, 4).len(), 1827);
        });
        time("count 1000번", &mut || {
            for _ in 0..1000 {
                assert_eq!(total(&mut a, cut, now), 1826 * 10 * H);
            }
        });
        fs::remove_dir_all(root).unwrap();
    }
}
