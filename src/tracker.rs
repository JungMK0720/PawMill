/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 입력 시각으로 활동 구간 만들기
 *
 * 약 1초마다 `tick`을 부른다.
 */

use crate::{
    records::{Kind, Limits, Record},
    rules::Class,
};

/// 이보다 짧은 멈춤은 입력이 이어진 것으로 본다.
const PAUSE: i64 = 60;
/// 확인 간격이 이보다 길면 PC가 절전 상태였던 것으로 본다.
const SUSPENDED: i64 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Run,
    Walk,
    Sit,
    Sleep,
}

struct Current {
    start: i64,
    last_input: i64,
    /// 마지막 입력 때 맨 앞에 있던 앱의 분류
    class: Kind,
}

#[derive(Default)]
pub struct Tracker {
    current: Option<Current>,
    last_tick: Option<i64>,
    /// 이 시각 이전의 입력은 세지 않는다
    blocked: i64,
    resting: bool,
}

impl Tracker {
    /// `now`는 UTC 초, `idle`은 마지막 입력 후 지난 초. 끝난 기록을 돌려준다.
    /// `away`는 화면 잠금이나 일시정지처럼 측정을 바로 멈춰야 하는 상태다.
    pub fn tick(&mut self, now: i64, idle: i64, class: Class, away: bool) -> Vec<Record> {
        let mut done = vec![];
        if let Some(last) = self.last_tick {
            if !(0..=SUSPENDED).contains(&(now - last)) {
                done = self.stop(last);
                self.blocked = now;
            }
        }
        self.last_tick = Some(now);
        self.resting = away || class == Class::Excluded;
        if self.resting {
            done.extend(self.stop(now));
            self.blocked = now;
            return done;
        }
        let kind = match class {
            Class::Reading => Kind::Reading,
            Class::Meeting => Kind::Meeting,
            _ => Kind::General,
        };
        let input = now - idle;
        match &mut self.current {
            None if idle <= 2 && input >= self.blocked => {
                self.current = Some(Current { start: input, last_input: input, class: kind });
            }
            Some(c) if input > c.last_input => {
                if input - c.last_input >= PAUSE {
                    done.push(Record { start: c.start, end: c.last_input, kind: Kind::Active });
                    done.push(Record { start: c.last_input, end: input, kind: c.class });
                    c.start = input;
                }
                c.last_input = input;
                c.class = kind;
            }
            _ => {}
        }
        done
    }

    /// 측정을 끊고 진행 중이던 기록을 돌려준다.
    pub fn stop(&mut self, at: i64) -> Vec<Record> {
        let live = self.live(at);
        self.current = None;
        live
    }

    /// 아직 끝나지 않은 기록
    pub fn live(&self, now: i64) -> Vec<Record> {
        let Some(c) = &self.current else { return vec![] };
        if now - c.last_input < PAUSE {
            return vec![Record { start: c.start, end: now.max(c.start), kind: Kind::Active }];
        }
        vec![
            Record { start: c.start, end: c.last_input, kind: Kind::Active },
            Record { start: c.last_input, end: now, kind: c.class },
        ]
    }

    pub fn mood(&self, now: i64, limits: &Limits) -> Mood {
        match &self.current {
            _ if self.resting => Mood::Sit,
            None => Mood::Sleep,
            Some(c) if now - c.last_input < PAUSE => Mood::Run,
            Some(c) if now - c.last_input <= limits.of(c.class) => Mood::Walk,
            Some(_) => Mood::Sleep,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::{total_in, union};
    use Class::*;
    const L: Limits = Limits { general: 300, reading: 600, meeting: 3600 };
    const T0: i64 = 1_000_000;

    /// 가짜 사용자. 1초씩 시간을 흘려보내며 기록을 모은다.
    struct Sim {
        t: Tracker,
        now: i64,
        input: i64,
        done: Vec<Record>,
    }

    impl Sim {
        fn new() -> Sim {
            Sim { t: Tracker::default(), now: T0, input: T0, done: vec![] }
        }
        fn step(&mut self, secs: i64, class: Class, typing: bool, away: bool) -> &mut Self {
            for _ in 0..secs {
                self.now += 1;
                if typing {
                    self.input = self.now;
                }
                self.done.extend(self.t.tick(self.now, self.now - self.input, class, away));
            }
            self
        }
        fn work(&mut self, m: i64) -> &mut Self {
            self.step(m * 60, General, true, false)
        }
        fn idle(&mut self, m: i64, class: Class) -> &mut Self {
            self.step(m * 60, class, false, false)
        }
        /// 인정한 시간(분). 경계에서 생기는 1~2초 오차는 반올림한다.
        fn minutes(&self) -> i64 {
            let live = self.t.live(self.now);
            let spans = union(self.done.iter().chain(&live).filter_map(|r| r.counted(&L)).collect());
            (total_in(&spans, 0, i64::MAX) + 30) / 60
        }
    }

    #[test]
    fn short_pause_counts_and_long_absence_does_not() {
        let mut s = Sim::new();
        assert_eq!(s.work(10).idle(4, General).work(10).minutes(), 24);
        assert_eq!(s.idle(20, General).work(10).minutes(), 34);
    }

    #[test]
    fn provisional_time_is_taken_back() {
        let mut s = Sim::new();
        assert_eq!(s.work(10).idle(5, General).minutes(), 15);
        assert_eq!(s.t.mood(s.now, &L), Mood::Walk);
        assert_eq!(s.idle(1, General).minutes(), 10);
        assert_eq!(s.t.mood(s.now, &L), Mood::Sleep);
        s.work(1);
        assert_eq!(s.t.mood(s.now, &L), Mood::Run);
    }

    #[test]
    fn reading_and_meeting_have_longer_limits() {
        let mut s = Sim::new();
        s.step(60, Reading, true, false);
        assert_eq!(s.idle(9, Reading).work(1).minutes(), 11);
        let mut s = Sim::new();
        s.step(60, Meeting, true, false);
        assert_eq!(s.idle(50, Meeting).work(1).minutes(), 52);
        let mut s = Sim::new();
        s.step(60, Meeting, true, false);
        assert_eq!(s.idle(90, Meeting).work(1).minutes(), 62);
    }

    #[test]
    fn excluded_apps_stop_the_clock_even_with_input() {
        let mut s = Sim::new();
        s.work(10).step(1200, Excluded, true, false);
        assert_eq!(s.t.mood(s.now, &L), Mood::Sit);
        assert_eq!(s.work(5).minutes(), 15);
    }

    #[test]
    fn lock_stops_immediately_and_input_is_needed_to_resume() {
        let mut s = Sim::new();
        s.work(10).step(3600, General, false, true);
        assert_eq!(s.idle(3, General).minutes(), 10);
        assert_eq!(s.work(5).minutes(), 15);
    }

    #[test]
    fn sleep_and_clock_changes_add_nothing() {
        let mut s = Sim::new();
        s.work(10);
        s.now += 8 * 3600; // 절전
        assert_eq!(s.work(5).minutes(), 15);
        s.now -= 2 * 3600; // 시계를 뒤로 돌림
        s.input = s.now;
        assert!(s.work(5).minutes() <= 20);
    }

    #[test]
    fn the_day_from_the_plan_is_5h55m() {
        let mut s = Sim::new();
        s.work(90).idle(4, General).work(86); // 09:00~12:00 코딩, 잠깐 생각
        s.step(3600, General, false, true); // 12:00 점심, 화면 잠금
        s.work(40); // 13:00 스크롤하며 읽기
        s.step(1200, Excluded, true, false); // 13:40 유튜브
        s.work(0).step(1, General, true, false); // 14:00 돌아와서 대기 시작
        s.step(25 * 60 - 1, General, false, false); // AI 작업 대기
        s.idle(20, General); // 14:25 자리 비움
        s.work(135); // 14:45~17:00 코딩
        assert_eq!(s.now - T0, 8 * 3600);
        assert_eq!(s.minutes(), 5 * 60 + 55);
    }
}
