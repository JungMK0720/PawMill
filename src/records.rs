//! 활동 기록과 저장. 한 줄에 `시작 끝 종류`를 적는 텍스트 파일이다.
//!
//! 1분 이상 입력이 없던 구간도 종류와 함께 남긴다. 그래야 자리비움 기준을
//! 바꿨을 때 지난 기록까지 다시 계산할 수 있다.

use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// 입력이 이어진 구간
    Active,
    /// 입력이 없던 구간. 그때 맨 앞에 있던 앱의 분류로 나눈다.
    General,
    Reading,
    Meeting,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    pub fn counted(&self, limits: &Limits) -> Option<(i64, i64)> {
        let limit = limits.of(self.kind);
        if self.end - self.start <= limit {
            Some((self.start, self.end))
        } else if self.kind == Kind::Meeting {
            Some((self.start, self.start + limit))
        } else {
            None
        }
    }

    fn line(&self) -> String {
        let k = match self.kind {
            Kind::Active => 'a',
            Kind::General => 'g',
            Kind::Reading => 'r',
            Kind::Meeting => 'm',
        };
        format!("{} {} {}\n", self.start, self.end, k)
    }

    fn parse(line: &str) -> Option<Record> {
        let mut p = line.split_whitespace();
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
pub fn union(mut spans: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    spans.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::with_capacity(spans.len());
    for (s, e) in spans {
        match out.last_mut() {
            Some(last) if s <= last.1 => last.1 = last.1.max(e),
            _ => out.push((s, e)),
        }
    }
    out
}

/// `from` 이상 `to` 미만에 들어가는 길이의 합
pub fn total_in(spans: &[(i64, i64)], from: i64, to: i64) -> i64 {
    spans.iter().map(|&(s, e)| (e.min(to) - s.max(from)).max(0)).sum()
}

pub struct Store {
    dir: PathBuf,
    /// 최근 기록만 메모리에 둔다.
    recent: Vec<Record>,
    /// `recent`보다 앞선 기록에서 인정한 시간의 합
    older: i64,
    /// 저장에 실패해 다시 시도할 기록
    unsaved: Vec<Record>,
}

impl Store {
    /// `keep_from` 이후의 기록만 메모리에 남기고 나머지는 합계로 바꾼다.
    pub fn open(dir: &Path, limits: &Limits, keep_from: i64) -> io::Result<Store> {
        fs::create_dir_all(dir)?;
        let path = dir.join("records.txt");
        let raw = match fs::read(&path) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => vec![],
            Err(e) => return Err(e),
        };
        let text = String::from_utf8_lossy(&raw);
        let mut all = Vec::new();
        let mut broken = !text.is_empty() && !text.ends_with('\n');
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            match Record::parse(line) {
                Some(r) => all.push(r),
                None => broken = true,
            }
        }
        if broken {
            // 원본을 따로 보관한 뒤 읽을 수 있는 줄만 남긴다
            let mut n = 1;
            while dir.join(format!("records.broken-{n}.txt")).exists() {
                n += 1;
            }
            fs::write(dir.join(format!("records.broken-{n}.txt")), &raw)?;
            let good: String = all.iter().map(Record::line).collect();
            replace(&path, &good)?;
        }
        let mut store = Store { dir: dir.into(), recent: vec![], older: 0, unsaved: vec![] };
        // 비정상 종료 때 남은 진행 중 기록을 되살린다
        if let Ok(live) = fs::read_to_string(dir.join("live.txt")) {
            let left: Vec<_> = live.lines().filter_map(Record::parse).filter(|r| !all.contains(r)).collect();
            store.write(&left)?;
            all.extend(left);
            fs::remove_file(dir.join("live.txt"))?;
        }
        let (recent, old): (Vec<_>, Vec<_>) = all.into_iter().partition(|r| r.end >= keep_from);
        let old = union(old.iter().filter_map(|r| r.counted(limits)).collect());
        store.older = total_in(&old, i64::MIN, i64::MAX);
        store.recent = recent;
        Ok(store)
    }

    fn write(&self, records: &[Record]) -> io::Result<()> {
        if records.is_empty() {
            return Ok(());
        }
        let text: String = records.iter().map(Record::line).collect();
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.dir.join("records.txt"))?
            .write_all(text.as_bytes())
    }

    /// 끝난 기록을 더한다. 디스크 오류가 나면 메모리에 두고 다음에 다시 쓴다.
    pub fn add(&mut self, records: Vec<Record>) {
        self.recent.extend(&records);
        self.unsaved.extend(records);
        if self.write(&self.unsaved).is_ok() {
            self.unsaved.clear();
        }
    }

    /// 진행 중인 기록을 임시로 저장한다.
    pub fn save_live(&self, live: &[Record]) -> io::Result<()> {
        let path = self.dir.join("live.txt");
        if live.is_empty() {
            return match fs::remove_file(path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        replace(&path, &live.iter().map(Record::line).collect::<String>())
    }

    /// 최근 기록과 진행 중인 기록에서 인정한 구간
    pub fn spans(&self, live: &[Record], limits: &Limits) -> Vec<(i64, i64)> {
        union(self.recent.iter().chain(live).filter_map(|r| r.counted(limits)).collect())
    }

    pub fn older_total(&self) -> i64 {
        self.older
    }
}

/// 쓰는 도중 꺼져도 원래 파일이 남도록 새 파일을 만든 뒤 바꾼다.
pub fn replace(path: &Path, text: &str) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(tmp, path)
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

    #[test]
    fn saves_and_reloads() {
        let d = temp("reload");
        let mut s = Store::open(&d, &L, 0).unwrap();
        s.add(vec![rec(1000, 2000, Kind::Active), rec(2000, 2200, Kind::General)]);
        s.add(vec![rec(5000, 6000, Kind::Active)]);
        drop(s);
        let s = Store::open(&d, &L, 4000).unwrap();
        assert_eq!(s.older_total(), 1200);
        assert_eq!(s.spans(&[], &L), vec![(5000, 6000)]);
        // 기준을 줄이면 지난 기록도 다시 계산된다
        let s = Store::open(&d, &Limits { general: 100, ..L }, 4000).unwrap();
        assert_eq!(s.older_total(), 1000);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn recovers_after_crash_without_double_counting() {
        let d = temp("crash");
        let mut s = Store::open(&d, &L, 0).unwrap();
        s.save_live(&[rec(1000, 1500, Kind::Active)]).unwrap();
        // 기록을 옮긴 직후, 임시 파일을 지우기 전에 꺼진 경우
        s.add(vec![rec(1000, 1500, Kind::Active)]);
        drop(s);
        for _ in 0..2 {
            let s = Store::open(&d, &L, 0).unwrap();
            assert_eq!(s.spans(&[], &L), vec![(1000, 1500)]);
        }
        assert_eq!(fs::read_to_string(d.join("records.txt")).unwrap(), "1000 1500 a\n");
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn keeps_a_copy_of_a_broken_file() {
        let d = temp("broken");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("records.txt"), "1000 2000 a\n쓰레기\n3000 40").unwrap();
        let mut s = Store::open(&d, &L, 0).unwrap();
        s.add(vec![rec(5000, 6000, Kind::Active)]);
        assert_eq!(fs::read_to_string(d.join("records.txt")).unwrap(), "1000 2000 a\n5000 6000 a\n");
        assert!(fs::read_to_string(d.join("records.broken-1.txt")).unwrap().contains("쓰레기"));
        fs::remove_dir_all(d).unwrap();
    }
}
