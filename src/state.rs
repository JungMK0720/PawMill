//! 앱이 스스로 기억하는 값. 사용자가 고치는 설정(`rules`)과 달리 `state.txt`에 저장한다.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub position: Option<(i32, i32)>,
    pub scale: Option<usize>,
    /// 지금 달리는 동물의 이름표 (`dog`, `rabbit` 등)
    pub character: Option<String>,
    /// 해금 알림을 이미 보여준 동물 수
    pub seen_friends: usize,
}

impl State {
    pub fn parse(text: &str) -> State {
        let mut s = State::default();
        for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
            let value = value.trim();
            match key.trim() {
                "position" => {
                    s.position =
                        value.split_once(' ').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))
                }
                "scale" => s.scale = value.parse().ok().filter(|n| (1..=3).contains(n)),
                "character" => s.character = Some(value.to_string()),
                "seen_friends" => s.seen_friends = value.parse().unwrap_or(0),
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
        if let Some(n) = self.scale {
            t += &format!("scale = {n}\n");
        }
        if let Some(c) = &self.character {
            t += &format!("character = {c}\n");
        }
        t + &format!("seen_friends = {}\n", self.seen_friends)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_bad_values() {
        let s = State {
            position: Some((-1200, 40)),
            scale: Some(2),
            character: Some("rabbit".into()),
            seen_friends: 3,
        };
        assert_eq!(State::parse(&s.to_text()), s);
        assert_eq!(State::parse("position = a b\nscale = 9\n???"), State::default());
    }
}
