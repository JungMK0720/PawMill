//! 도감에 있는 동물과 해금 시간

/// (이름, 해금에 필요한 누적 작업시간)
pub const FRIENDS: [(&str, i64); 5] = [("강아지", 0), ("토끼", 10), ("돼지", 30), ("닭", 100), ("소", 300)];

/// 다음에 열릴 동물과 남은 시간(초). 모두 열었으면 없다.
pub fn next(total: i64) -> Option<(&'static str, i64)> {
    FRIENDS.iter().map(|&(name, hours)| (name, hours * 3600 - total)).find(|&(_, left)| left > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlock_order() {
        assert_eq!(next(0), Some(("토끼", 36_000)));
        assert_eq!(next(10 * 3600), Some(("돼지", 20 * 3600)));
        assert_eq!(next(300 * 3600), None);
    }
}
