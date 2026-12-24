/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 하루와 한 주의 경계 계산, 날짜별·시간대별 합계, CSV 만들기
 *
 * 시각은 모두 UTC 초, `offset`은 현지 시각과의 차이(초)다.
 * 통계도 지금의 `offset` 하나로 계산한다. 서머타임이 있는 지역에서는 전환일 이전의 기록이 한 시간
 * 어긋난 날짜나 시간대에 들어갈 수 있다. 합계는 달라지지 않는다.
 */

use crate::{records::Span, tr};

const DAY: i64 = 86_400;

fn day_index(t: i64, offset: i64, start_hour: i64) -> i64 {
    (t + offset - start_hour * 3600).div_euclid(DAY)
}

fn day_begin(index: i64, offset: i64, start_hour: i64) -> i64 {
    index * DAY + start_hour * 3600 - offset
}

/// `t`가 속한 하루의 시작. 새벽 4시 기준이면 새벽 2시는 전날에 속한다.
pub fn day_start(t: i64, offset: i64, start_hour: i64) -> i64 {
    day_begin(day_index(t, offset, start_hour), offset, start_hour)
}

/// `t`가 속한 주의 월요일 시작.
pub fn week_start(t: i64, offset: i64, start_hour: i64) -> i64 {
    let d = day_index(t, offset, start_hour);
    // 1970-01-01은 목요일
    day_begin(d - (d + 3).rem_euclid(7), offset, start_hour)
}

/// 초를 `3:42` 형태로 바꾼다.
pub fn hm(seconds: i64) -> String {
    format!("{}:{:02}", seconds / 3600, seconds % 3600 / 60)
}

/// 일별 합계. `(하루의 시작 시각, 초)`를 날짜순으로 주고, 기록이 없는 날은 뺀다.
/// `spans`는 `Store::history`처럼 겹치지 않고 시간순이어야 한다.
pub fn by_day(spans: &[Span], offset: i64, start_hour: i64) -> Vec<(i64, i64)> {
    let mut out: Vec<(i64, i64)> = vec![];
    for (day, (s, e)) in split(spans, DAY, start_hour * 3600 - offset) {
        match out.last_mut() {
            Some(last) if last.0 == day => last.1 += e - s,
            _ => out.push((day, e - s)),
        }
    }
    out
}

/// 현지 시각 0~23시에 일한 시간(초). 기간을 좁히려면 `records::clip`을 먼저 쓴다.
pub fn by_hour(spans: &[Span], offset: i64) -> [i64; 24] {
    let mut out = [0; 24];
    for (hour, (s, e)) in split(spans, 3600, -offset) {
        out[(hour + offset).rem_euclid(DAY) as usize / 3600] += e - s;
    }
    out
}

/// 구간을 `base`에서 시작하는 `unit`초 칸으로 나눈다. `(칸의 시작, 구간)`을 준다.
fn split(spans: &[Span], unit: i64, base: i64) -> impl Iterator<Item = (i64, Span)> + '_ {
    spans.iter().flat_map(move |&(start, end)| {
        let mut s = start;
        std::iter::from_fn(move || {
            let cell = (s - base).div_euclid(unit) * unit + base;
            let part = (s, end.min(cell + unit));
            s = part.1;
            (part.0 < part.1).then_some((cell, part))
        })
    })
}

/// 현지 날짜 `(년, 월, 일)`
pub fn date(t: i64, offset: i64) -> (i64, i64, i64) {
    // 윤일이 끝에 오도록 3월에 시작하는 해로 센다
    let z = (t + offset).div_euclid(DAY) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let m = (5 * doy + 2) / 153;
    let month = if m < 10 { m + 3 } else { m - 9 };
    (yoe + era * 400 + (month <= 2) as i64, month, doy - (153 * m + 2) / 5 + 1)
}

/// 엑셀에서 바로 열리는 CSV. 날짜는 달력 날짜이고, 자정을 넘긴 구간은 두 줄로 나눈다.
pub fn csv(spans: &[Span], offset: i64) -> String {
    // BOM이 없으면 엑셀에서 한글이 깨진다
    let mut text = format!("\u{feff}{}\r\n", tr!("날짜,시작,끝,분", "date,start,end,minutes"));
    for (day, (s, e)) in split(spans, DAY, -offset) {
        let (y, m, d) = date(day, offset);
        let time = |t: i64| format!("{:02}:{:02}:{:02}", t / 3600, t % 3600 / 60, t % 60);
        let minutes = (e - s) as f64 / 60.0;
        text += &format!("{y}-{m:02}-{d:02},{},{},{minutes:.2}\r\n", time(s - day), time(e - day));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    const KST: i64 = 9 * 3600;
    // 2026-12-24 00:00 KST (목요일)
    const THU: i64 = 1_798_038_000;

    #[test]
    fn day_changes_at_four() {
        let four = THU + 4 * 3600;
        assert_eq!(day_start(four, KST, 4), four);
        assert_eq!(day_start(four - 1, KST, 4), four - DAY);
        assert_eq!(day_start(four + DAY - 1, KST, 4), four);
    }

    #[test]
    fn week_starts_on_monday() {
        let monday = THU - 3 * DAY + 4 * 3600;
        assert_eq!(week_start(THU + 12 * 3600, KST, 4), monday);
        assert_eq!(week_start(monday, KST, 4), monday);
        assert_eq!(week_start(monday - 1, KST, 4), monday - 7 * DAY);
    }

    #[test]
    fn sums_by_day_and_hour() {
        let h = |n: i64| THU + n * 3600;
        // 새벽 3시~5시 30분은 4시에서 나뉜다
        let spans = [(h(3), h(5) + 1800), (h(10), h(12)), (h(27), h(29))];
        assert_eq!(by_day(&spans, KST, 4), [(h(-20), 3600), (h(4), 4 * 3600 + 1800), (h(28), 3600)]);
        assert_eq!(by_day(&spans, KST, 0), [(h(0), 4 * 3600 + 1800), (h(24), 2 * 3600)]);
        let hours = by_hour(&spans, KST);
        assert_eq!(hours[3..6], [7200, 7200, 1800]);
        assert_eq!(hours[10..13], [3600, 3600, 0]);
        assert_eq!(hours.iter().sum::<i64>(), 6 * 3600 + 1800);
        // 30분 단위 시간대
        assert_eq!(by_hour(&[(0, 3600)], 19_800)[5..7], [1800, 1800]);
        assert!(by_day(&[], KST, 4).is_empty());
    }

    #[test]
    fn dates() {
        assert_eq!(date(THU, KST), (2026, 12, 24));
        assert_eq!(date(THU - 1, KST), (2026, 12, 23));
        assert_eq!(date(0, 0), (1970, 1, 1));
        assert_eq!(date(1_709_164_800, 0), (2024, 2, 29));
        assert_eq!(date(1_709_251_200, 0), (2024, 3, 1));
        assert_eq!(date(1_735_689_599, 0), (2024, 12, 31));
    }

    #[test]
    fn csv_splits_at_midnight() {
        let text = csv(&[(THU - 600, THU + 90)], KST);
        assert_eq!(
            text,
            "\u{feff}날짜,시작,끝,분\r\n2026-12-23,23:50:00,24:00:00,10.00\r\n2026-12-24,00:00:00,00:01:30,1.50\r\n"
        );
    }

    #[test]
    fn formats_hours_and_minutes() {
        assert_eq!(hm(0), "0:00");
        assert_eq!(hm(3 * 3600 + 42 * 60 + 59), "3:42");
        assert_eq!(hm(120 * 3600), "120:00");
    }
}
