/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 앱이 스스로 기억하는 값의 저장
 *
 * 사용자가 고치는 설정(`rules`)과 달리 `state.txt`에 저장한다.
 */

use crate::{
    friends::{self, Friend, FRIENDS},
    shape,
};

/*
 * Fixed: 24DEC2026
 * Purpose: 배율 대신 퍼센트 크기를 저장하고, 지금까지 열린 동물 수를 따로 기억
 * Expected Effect: Unlocked friends stay unlocked even after records are erased
 */
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub position: Option<(i32, i32)>,
    /// 창 크기(퍼센트)
    pub size: Option<i32>,
    /// 지금 달리는 동물의 이름표 (`dog`, `rabbit` 등)
    pub character: Option<String>,
    /// 지금까지 열린 동물 수. 기록이 줄어도 줄지 않는다.
    pub open_friends: usize,
    /// 그중 해금 알림을 이미 보여준 수
    pub seen_friends: usize,
}

impl State {
    pub fn parse(text: &str) -> State {
        let count = |value: &str| value.parse().unwrap_or(0).min(FRIENDS.len());
        let mut s = State::default();
        for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
            let value = value.trim();
            match key.trim() {
                "position" => {
                    s.position =
                        value.split_once(' ').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))
                }
                "size" => s.size = value.parse().ok().map(shape::snap),
                "character" => s.character = Some(value.to_string()),
                "open_friends" => s.open_friends = count(value),
                "seen_friends" => s.seen_friends = count(value),
                _ => {}
            }
        }
        s
    }

    pub fn to_text(&self) -> String {
        let mut t = String::new();
        if let Some((x, y)) = self.position {
            t += &format!("position = {x} {y}\n");
        }
        if let Some(n) = self.size {
            t += &format!("size = {n}\n");
        }
        if let Some(c) = &self.character {
            t += &format!("character = {c}\n");
        }
        t + &format!("open_friends = {}\nseen_friends = {}\n", self.open_friends, self.seen_friends)
    }

    /// 누적 시간에 맞춰 동물을 연다. 한 번 연 동물은 다시 잠그지 않는다. 새로 열렸으면 참.
    pub fn unlock(&mut self, total: i64) -> bool {
        let before = self.open_friends;
        self.open_friends = before.max(friends::opened(total));
        // 열리지 않은 동물을 알렸을 수는 없다
        self.seen_friends = self.seen_friends.min(self.open_friends);
        self.open_friends > before
    }

    /// 지금 달리는 동물. 모르는 이름이거나 아직 잠겨 있으면 강아지다.
    pub fn friend(&self) -> &'static Friend {
        let mut open = FRIENDS.iter().take(self.open_friends);
        open.find(|f| Some(f.id) == self.character.as_deref()).unwrap_or(&FRIENDS[0])
    }

    /// 열렸지만 아직 알리지 않은 동물을 하나 꺼내고 알린 것으로 적는다.
    pub fn greet(&mut self) -> Option<&'static Friend> {
        // 강아지는 처음부터 있으므로 알리지 않는다
        let seen = self.seen_friends.max(1);
        let friend = FRIENDS.iter().take(self.open_friends).nth(seen)?;
        self.seen_friends = seen + 1;
        Some(friend)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const H: i64 = 3600;

    /// 저장하고 앱을 다시 켠 상태
    fn restart(s: &State) -> State {
        State::parse(&s.to_text())
    }

    #[test]
    fn round_trip_and_bad_values() {
        let s = State {
            position: Some((-1200, 40)),
            size: Some(225),
            character: Some("rabbit".into()),
            open_friends: 4,
            seen_friends: 3,
        };
        assert_eq!(restart(&s), s);
        assert_eq!(State::parse("position = a b\nsize = 큼\n???"), State::default());
        // 범위를 벗어난 크기는 가까운 값으로 바꾼다
        assert_eq!(State::parse("size = 9000").size, Some(shape::MAX));
    }

    #[test]
    fn friends_never_lock_again() {
        let mut s = State { character: Some("pig".into()), ..State::default() };
        assert!(s.unlock(30 * H));
        assert_eq!((s.open_friends, s.friend().id), (3, "pig"));
        // 기록을 일부 지웠다가 모두 지우고, 앱도 다시 켠다
        assert!(!s.unlock(29 * H));
        let mut s = restart(&s);
        assert!(!s.unlock(0));
        assert_eq!((s.open_friends, s.friend().id), (3, "pig"));
        assert_eq!(friends::next(s.open_friends, 0), Some(("닭", 100 * H)));
        // 다시 쌓아도 이미 열린 동물 때문에 바뀌는 것은 없다
        assert!(!s.unlock(30 * H));
        assert!(s.unlock(100 * H));
    }

    #[test]
    fn postponed_greetings_survive_restart_and_lost_time() {
        let mut s = State::default();
        s.unlock(30 * H);
        // 알리기 전에 꺼졌고 그사이 기록도 지워졌다
        let mut s = restart(&s);
        s.unlock(0);
        assert_eq!(s.greet().map(|f| f.id), Some("rabbit"));
        let mut s = restart(&s);
        s.unlock(0);
        assert_eq!(s.greet().map(|f| f.id), Some("pig"));
        assert!(s.greet().is_none());
        assert!(restart(&s).greet().is_none());
    }

    #[test]
    fn the_dog_is_not_announced() {
        let mut s = State::default();
        s.unlock(0);
        assert_eq!((s.open_friends, s.friend().id), (1, "dog"));
        assert!(s.greet().is_none());
    }

    #[test]
    fn locked_or_unknown_friend_becomes_the_dog() {
        let friend = |id: &str, total| {
            let mut s = State { character: Some(id.into()), ..State::default() };
            s.unlock(total);
            s.friend().id
        };
        assert_eq!(friend("rabbit", 10 * H), "rabbit");
        assert_eq!(friend("rabbit", 10 * H - 1), "dog");
        assert_eq!(friend("dragon", 999 * H), "dog");
    }

    #[test]
    fn strange_counts_are_harmless() {
        for bad in ["99", "99999999999999999999999", "-3", "셋", "", "2.5"] {
            let mut s = State::parse(&format!("open_friends = {bad}\nseen_friends = {bad}\ncharacter = cow"));
            s.unlock(10 * H);
            assert!((2..=FRIENDS.len()).contains(&s.open_friends), "{bad}");
            assert!(s.seen_friends <= s.open_friends, "{bad}");
            s.friend();
            while s.greet().is_some() {}
            assert_eq!(s.seen_friends, s.open_friends, "{bad}");
        }
        // 알린 수만 크게 잘못되어도 다음 동물은 알린다
        let mut s = State::parse("open_friends = 2\nseen_friends = 99");
        s.unlock(0);
        assert!(s.greet().is_none());
        s.unlock(30 * H);
        assert_eq!(s.greet().map(|f| f.id), Some("pig"));
    }
}
