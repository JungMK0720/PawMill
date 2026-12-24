//! 하루와 한 주의 경계. 시각은 모두 UTC 초, `offset`은 현지 시각과의 차이(초)다.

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
    fn formats_hours_and_minutes() {
        assert_eq!(hm(0), "0:00");
        assert_eq!(hm(3 * 3600 + 42 * 60 + 59), "3:42");
        assert_eq!(hm(120 * 3600), "120:00");
    }
}
