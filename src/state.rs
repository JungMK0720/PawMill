/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 앱이 스스로 기억하는 값의 저장
 *
 * 사용자가 고치는 설정(`rules`)과 달리 `state.txt`에 저장한다.
 */

use crate::{
    friends::{Friend, FRIENDS},
    prize::Prize,
    shape,
    skin::{Builtin, SKINS},
    workout::Workout,
};
use std::mem::replace;

/*
 * Fixed: 24DEC2026
 * Purpose: 배율 대신 퍼센트 크기를 저장하고, 열린 동물 수 대신 가장 길었던 누적 시간을 기억해 동물과 운동을 함께 엶. 고른 스킨과 어두운 모드를 따라갈지도 기억함
 * Expected Effect: Anything unlocked stays unlocked even after records are erased, and new kinds of unlocks need no new counters
 */
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub position: Option<(i32, i32)>,
    /// 창 크기(퍼센트)
    pub size: Option<i32>,
    /// 지금 운동하는 동물의 이름표 (`dog`, `rabbit` 등)
    pub character: Option<String>,
    /// 지금 하는 운동의 이름표 (`treadmill`, `hike` 등)
    pub workout: Option<String>,
    /// 고른 스킨의 이름표 (`paper`, `night` 등)
    pub skin: Option<String>,
    /// Windows가 어두운 모드여도 밤 스킨으로 바꾸지 않을지
    pub ignore_dark: bool,
    /// 가장 길었던 누적 작업시간(초). 기록이 줄어도 줄지 않는다.
    best: i64,
    /// 열렸다고 이미 알린 것의 이름표
    seen: Vec<String>,
    /// 잠긴 것까지 모두 고를 수 있는지. 설정의 `unlock_all`이고 여기에는 저장하지 않는다.
    pub all: bool,
}

/// 1.0.0이 순서대로 세던 동물. 그 뒤에 더한, 처음부터 열려 있는 강아지는 세지 않는다.
fn counted() -> impl Iterator<Item = &'static Friend> {
    FRIENDS.iter().enumerate().filter(|(i, f)| *i == 0 || f.hours > 0).map(|(_, f)| f)
}

impl State {
    /*
     * Fixed: 29DEC2026
     * Purpose: 1.0.0이 센 순서에 새 강아지가 끼어들지 않게 함
     * Expected Effect: Old counts keep pointing at the same friends after new breeds join the list
     */
    /*
     * Fixed: 24DEC2026
     * Purpose: 1.0.0이 적어 둔 동물 수를 새 방식으로 옮김
     * Expected Effect: Updating from 1.0.0 keeps every friend and never announces the same friend twice
     */
    pub fn parse(text: &str) -> State {
        let count = |value: &str| value.parse().unwrap_or(0);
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
                "workout" => s.workout = Some(value.to_string()),
                "skin" => s.skin = Some(value.to_string()),
                "follow_dark" => s.ignore_dark = value == "off",
                "best_seconds" => s.best = s.best.max(value.parse().unwrap_or(0)),
                "seen" => s.seen.extend(value.split_whitespace().map(String::from)),
                "open_friends" => {
                    let open = counted().take(count(value)).map(|f| f.hours * 3600);
                    s.best = open.fold(s.best, i64::max);
                }
                "seen_friends" => s.seen.extend(counted().take(count(value)).map(|f| f.id.into())),
                _ => {}
            }
        }
        s.seen.sort_unstable();
        s.seen.dedup();
        s
    }

    /*
     * Fixed: 29DEC2026
     * Purpose: 1.0.0이 읽는 동물 수에 새 강아지를 세지 않음
     * Expected Effect: Going back to 1.0.0 shows the same friends as before
     */
    pub fn to_text(&self) -> String {
        let mut t = String::new();
        if let Some((x, y)) = self.position {
            t += &format!("position = {x} {y}\n");
        }
        if let Some(n) = self.size {
            t += &format!("size = {n}\n");
        }
        let chosen = [("character", &self.character), ("workout", &self.workout), ("skin", &self.skin)];
        for (key, id) in chosen {
            if let Some(id) = id {
                t += &format!("{key} = {id}\n");
            }
        }
        if self.ignore_dark {
            t += "follow_dark = off\n";
        }
        t += &format!("best_seconds = {}\nseen = {}\n", self.best, self.seen.join(" "));
        // 업데이트를 되돌리면 1.0.0이 읽는다
        let open = counted().take_while(|f| self.reached(Prize::Friend(f))).count();
        let seen = counted().take_while(|f| f.hours == 0 || self.seen.iter().any(|s| s == f.id)).count();
        t + &format!("open_friends = {open}\nseen_friends = {}\n", seen.min(open))
    }

    /// 누적 시간에 맞춰 연다. 한 번 연 것은 다시 잠그지 않는다. 새로 열린 것이 있으면 참.
    pub fn unlock(&mut self, total: i64) -> bool {
        let best = self.best.max(total);
        Prize::first(replace(&mut self.best, best), best).is_some()
    }

    /// 고를 수 있는지
    pub fn opened(&self, prize: Prize) -> bool {
        self.all || self.reached(prize)
    }

    /// 작업시간을 채워서 열었는지
    fn reached(&self, prize: Prize) -> bool {
        prize.seconds() <= self.best
    }

    /// 다음에 열리는 것
    pub fn next(&self) -> Option<Prize> {
        Prize::first(self.best, i64::MAX)
    }

    /// 지금 운동하는 동물. 모르는 이름이거나 아직 잠겨 있으면 강아지다.
    pub fn friend(&self) -> &'static Friend {
        let chosen = FRIENDS.iter().find(|f| Some(f.id) == self.character.as_deref());
        chosen.filter(|f| self.opened(Prize::Friend(f))).unwrap_or(&FRIENDS[0])
    }

    /// 지금 하는 운동. 모르는 이름이거나 아직 잠겨 있으면 러닝머신이다.
    pub fn workout(&self) -> Workout {
        let chosen = self.workout.as_deref().and_then(Workout::find);
        chosen.filter(|&w| self.opened(Prize::Workout(w))).unwrap_or_default()
    }

    /// 지금 쓰는 내장 스킨. 모르는 이름이거나 아직 잠겨 있으면 기본 스킨이다.
    pub fn skin(&self) -> &'static Builtin {
        let chosen = self.skin.as_deref().and_then(Builtin::find);
        chosen.filter(|s| self.opened(Prize::Skin(s))).unwrap_or(&SKINS[0])
    }

    /// 열렸지만 아직 알리지 않은 것을 먼저 열린 순서로 하나 꺼내고, 알린 것으로 적는다.
    pub fn greet(&mut self) -> Option<Prize> {
        // 처음부터 있는 것은 알리지 않는다
        let new = Prize::all().filter(|p| p.seconds() > 0 && self.reached(*p));
        let prize = new.filter(|p| !self.seen.iter().any(|s| s == p.id())).min_by_key(|p| p.seconds())?;
        self.seen.push(prize.id().into());
        Some(prize)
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
            workout: Some("hike".into()),
            skin: Some("night".into()),
            ignore_dark: true,
            best: 31 * H + 5,
            seen: vec!["hike".into(), "rabbit".into()],
            all: false,
        };
        assert_eq!(restart(&s).best, s.best);
        assert_eq!((restart(&s).friend().id, restart(&s).workout()), ("rabbit", Workout::Hike));
        assert_eq!(restart(&s).skin().id, "night");
        assert_eq!(restart(&restart(&s)), restart(&s));
        let empty = State::parse("position = a b\nsize = 큼\n???");
        assert_eq!(empty, State::default());
        // 범위를 벗어난 크기는 가까운 값으로 바꾼다
        assert_eq!(State::parse("size = 9000").size, Some(shape::MAX));
    }

    #[test]
    fn nothing_locks_again() {
        let mut s = State { character: Some("pig".into()), workout: Some("bike".into()), ..State::default() };
        assert!(s.unlock(30 * H));
        assert_eq!((s.friend().id, s.workout()), ("pig", Workout::Bike));
        // 기록을 일부 지웠다가 모두 지우고, 앱도 다시 켠다
        assert!(!s.unlock(29 * H));
        let mut s = restart(&s);
        assert!(!s.unlock(0));
        assert_eq!((s.friend().id, s.workout()), ("pig", Workout::Bike));
        assert_eq!(s.next().map(Prize::id), Some("hulahoop"));
        // 다시 쌓아도 이미 열린 것 때문에 바뀌는 것은 없다
        assert!(!s.unlock(30 * H));
        assert!(s.unlock(100 * H));
        assert_eq!(s.next().map(Prize::id), Some("dumbbell"));
    }

    #[test]
    fn postponed_greetings_survive_restart_and_lost_time() {
        let mut s = State::default();
        s.unlock(30 * H);
        for id in ["hike", "rabbit", "jumprope", "bike", "pig"] {
            // 알리기 전에 꺼졌고 그사이 기록도 지워졌다
            s = restart(&s);
            s.unlock(0);
            assert_eq!(s.greet().map(Prize::id), Some(id));
        }
        assert!(s.greet().is_none());
        assert!(restart(&s).greet().is_none());
    }

    #[test]
    fn what_was_there_from_the_start_is_not_announced() {
        let mut s = State::default();
        assert!(!s.unlock(0));
        assert_eq!((s.friend().id, s.workout()), ("dog", Workout::Treadmill));
        assert!(s.greet().is_none());
    }

    #[test]
    fn locked_or_unknown_choices_fall_back() {
        let chosen = |friend: &str, workout: &str, total| {
            let mut s = State::parse(&format!("character = {friend}\nworkout = {workout}"));
            s.unlock(total);
            (s.friend().id, s.workout())
        };
        assert_eq!(chosen("rabbit", "hike", 10 * H), ("rabbit", Workout::Hike));
        assert_eq!(chosen("rabbit", "hike", 5 * H - 1), ("dog", Workout::Treadmill));
        assert_eq!(chosen("unicorn", "swim", 9999 * H), ("dog", Workout::Treadmill));
        // 강아지는 어느 것이든 처음부터 고를 수 있다
        assert_eq!((chosen("maltese", "", 0).0, chosen("poodle", "", 0).0), ("maltese", "poodle"));
    }

    #[test]
    fn locked_or_unknown_skins_fall_back() {
        let chosen = |skin: &str, total| {
            let mut s = State::parse(&format!("skin = {skin}"));
            s.unlock(total);
            s.skin().id
        };
        assert_eq!(
            (chosen("night", 0), chosen("", 0), chosen("swim", 9999 * H)),
            ("night", "paper", "paper")
        );
        assert_eq!((chosen("blossom", 50 * H - 1), chosen("blossom", 50 * H)), ("paper", "blossom"));
    }

    /// 모두 열어도 실제로 연 것과 알림은 그대로이고, 끄면 잠긴 것을 다시 못 쓴다.
    #[test]
    fn opening_everything_leaves_real_progress_alone() {
        let mut s = State::parse("character = cow\nworkout = deadlift\nskin = winter");
        s.unlock(5 * H);
        let real = s.to_text();
        s.all = true;
        assert!(Prize::all().all(|p| s.opened(p)));
        assert_eq!((s.friend().id, s.workout(), s.skin().id), ("cow", Workout::Deadlift, "winter"));
        assert_eq!((s.to_text(), s.next().map(Prize::id)), (real, Some("rabbit")));
        assert_eq!((s.greet().map(Prize::id), s.greet().map(Prize::id)), (Some("hike"), None));
        assert!(!restart(&s).all);
        s.all = false;
        assert_eq!((s.friend().id, s.workout(), s.skin().id), ("dog", Workout::Treadmill, "paper"));
    }

    /// 1.0.0에서 올라오면 동물은 그대로 있고 다시 알리지 않는다. 새로 생긴 운동만 알린다.
    #[test]
    fn updates_from_the_first_version() {
        let mut s = State::parse("character = pig\nopen_friends = 3\nseen_friends = 2");
        s.unlock(0);
        assert_eq!(s.friend().id, "pig");
        let told: Vec<_> = std::iter::from_fn(|| s.greet()).map(Prize::id).collect();
        assert_eq!(told, ["hike", "jumprope", "bike", "pig"]);
    }

    /// 업데이트를 되돌리면 1.0.0이 `open_friends`와 `seen_friends`를 읽는다.
    #[test]
    fn the_first_version_can_still_read_it() {
        let line = |s: &State, key: &str| {
            let text = s.to_text();
            let value = text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(" = ")).unwrap();
            value.parse::<usize>().unwrap()
        };
        let mut s = State::default();
        assert_eq!((line(&s, "open_friends"), line(&s, "seen_friends")), (1, 1));
        s.unlock(100 * H);
        while s.greet().is_some_and(|p| p.id() != "rabbit") {}
        assert_eq!((line(&s, "open_friends"), line(&s, "seen_friends")), (4, 2));
    }

    #[test]
    fn strange_values_are_harmless() {
        for bad in ["99", "99999999999999999999999", "9223372036854775807", "-3", "셋", "", "2.5"] {
            let text =
                ["best_seconds", "seen", "open_friends", "seen_friends"].map(|k| format!("{k} = {bad}\n"));
            let mut s = State::parse(&(text.concat() + "character = cow"));
            s.unlock(10 * H);
            assert!(s.opened(Prize::Workout(Workout::Hike)), "{bad}");
            let _ = (s.friend(), s.next());
            while s.greet().is_some() {}
            assert!(restart(&s).greet().is_none(), "{bad}");
        }
    }
}
