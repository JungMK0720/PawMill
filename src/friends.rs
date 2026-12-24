/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 도감에 있는 동물과 해금 시간
 */

use crate::{render::Sheet, tr};

/*
 * Fixed: 24DEC2026
 * Purpose: 이름과 시간만 있던 표에 영어 이름, 그림, 제작자를 함께 둠
 * Expected Effect: Adding a new friend takes one line and one image
 */
pub struct Friend {
    /// `state.txt`와 그림 폴더에서 쓰는 이름표
    pub id: &'static str,
    /// 한국어와 영어 이름
    names: (&'static str, &'static str),
    /// 해금에 필요한 누적 작업시간
    pub hours: i64,
    pub author: &'static str,
    png: &'static [u8],
}

macro_rules! friend {
    ($id:literal, $ko:literal, $en:literal, $hours:literal) => {
        Friend {
            id: $id,
            names: ($ko, $en),
            hours: $hours,
            author: "JungMK0720",
            png: include_bytes!(concat!("../art/characters/", $id, "/sprites.png")),
        }
    };
}

/// 해금되는 순서대로 적는다.
pub static FRIENDS: [Friend; 5] = [
    friend!("dog", "강아지", "Dog", 0),
    friend!("rabbit", "토끼", "Rabbit", 10),
    friend!("pig", "돼지", "Pig", 30),
    friend!("chicken", "닭", "Chicken", 100),
    friend!("cow", "소", "Cow", 300),
];

impl Friend {
    pub fn name(&self) -> &'static str {
        tr!(self.names.0, self.names.1)
    }

    /// 잠긴 동물이 열릴 때까지 남은 시간(초). 되돌려질 수 있는 시간이 섞여 이미 넘었더라도 0은 아니다.
    pub fn left(&self, total: i64) -> i64 {
        (self.hours * 3600 - total).max(1)
    }

    /// 그림을 푼다. 필요한 동안만 들고 있는다.
    pub fn sheet(&self) -> Result<Sheet, String> {
        Sheet::from_png(self.png)
    }

    /// 해금 말풍선
    pub fn greeting(&self) -> String {
        let (ko, en) = self.names;
        tr!(
            format!("{ko}{} 왔어요!\n도감에서 만나보세요", subject(ko)),
            format!("The {} is here!\nMeet it in Friends", en.to_lowercase())
        )
    }
}

/// 누적 시간만으로 열리는 동물 수. 실제로 열린 수는 `State::open_friends`에 있다.
pub fn opened(total: i64) -> usize {
    FRIENDS.iter().filter(|f| f.hours * 3600 <= total).count()
}

/*
 * Fixed: 24DEC2026
 * Purpose: 누적 시간이 아니라 실제로 열린 동물 수로 다음 동물을 찾음
 * Expected Effect: The next goal stays correct even when the total time goes down
 */
/// 앞에서부터 `open`마리가 열렸을 때 다음 동물과 남은 시간(초). 모두 열었으면 없다.
pub fn next(open: usize, total: i64) -> Option<(&'static str, i64)> {
    FRIENDS.get(open).map(|f| (f.name(), f.left(total)))
}

/// 받침이 있으면 `이`, 없으면 `가`
fn subject(name: &str) -> &'static str {
    match name.chars().last() {
        Some(c @ '가'..='힣') if !(c as u32 - '가' as u32).is_multiple_of(28) => "이",
        _ => "가",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const H: i64 = 3600;

    #[test]
    fn unlock_order() {
        assert_eq!(next(1, 0), Some(("토끼", 36_000)));
        assert_eq!(next(2, 10 * H), Some(("돼지", 20 * H)));
        assert_eq!(next(5, 300 * H), None);
    }

    #[test]
    fn next_skips_friends_already_open() {
        // 돼지까지 열린 뒤 기록을 모두 지웠다
        assert_eq!(next(3, 0), Some(("닭", 100 * H)));
        assert_eq!(next(5, 0), None);
        // 임시 시간이 10시간을 넘었지만 토끼는 아직 열리지 않았다
        assert_eq!(next(1, 10 * H + 60), Some(("토끼", 1)));
    }

    #[test]
    fn opens_exactly_on_time() {
        assert_eq!(opened(0), 1);
        for (i, hours) in [10, 30, 100, 300].into_iter().enumerate() {
            assert_eq!(opened(hours * H - 1), i + 1);
            assert_eq!(opened(hours * H), i + 2);
        }
    }

    #[test]
    fn particle_follows_the_final_consonant() {
        let all = FRIENDS.each_ref().map(|f| format!("{}{}", f.name(), subject(f.name())));
        assert_eq!(all, ["강아지가", "토끼가", "돼지가", "닭이", "소가"]);
    }

    #[test]
    fn every_embedded_sheet_loads() {
        for f in &FRIENDS {
            let (pixels, width) = f.sheet().unwrap().sitting();
            assert!(width > 64 && pixels.len() / width > 64, "{}", f.id);
            assert!(pixels.iter().all(|p| matches!(p >> 24, 0 | 255)), "{}", f.id);
        }
    }
}
