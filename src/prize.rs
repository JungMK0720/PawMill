/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 작업시간이 쌓이면 열리는 동물과 운동을 한 줄로 모으기
 */

use crate::{
    friends::{Friend, FRIENDS},
    lang::{self, Lang},
    skin::{Builtin, SKINS},
    trf,
    workout::Workout,
};

/*
 * Fixed: 24DEC2026
 * Purpose: 스킨도 작업시간으로 열림
 * Expected Effect: New skins are announced and shown as the next unlock like everything else
 */
/// 작업시간으로 열리는 것
#[derive(Clone, Copy)]
pub enum Prize {
    Friend(&'static Friend),
    Workout(Workout),
    Skin(&'static Builtin),
}

impl Prize {
    /// 순서 없이 모두
    pub fn all() -> impl Iterator<Item = Prize> {
        let workouts = Workout::ALL.into_iter().map(Prize::Workout);
        FRIENDS.iter().map(Prize::Friend).chain(workouts).chain(SKINS.iter().map(Prize::Skin))
    }

    /// `from`초보다 뒤, `to`초까지 열리는 것 가운데 가장 먼저 열리는 것
    pub fn first(from: i64, to: i64) -> Option<Prize> {
        Prize::all().filter(|p| p.seconds() > from && p.seconds() <= to).min_by_key(|p| p.seconds())
    }

    /// 여는 데 필요한 누적 작업시간(초)
    pub fn seconds(self) -> i64 {
        3600 * match self {
            Prize::Friend(f) => f.hours,
            Prize::Workout(w) => w.hours(),
            Prize::Skin(s) => s.hours,
        }
    }

    /// `state.txt`에서 쓰는 이름표. 종류가 달라도 겹치지 않는다.
    pub fn id(self) -> &'static str {
        match self {
            Prize::Friend(f) => f.id,
            Prize::Workout(w) => w.id(),
            Prize::Skin(s) => s.id,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Prize::Friend(f) => f.name(),
            Prize::Workout(w) => w.name(),
            Prize::Skin(s) => s.name(),
        }
    }

    /// 해금 말풍선
    pub fn greeting(self) -> String {
        let name = self.name();
        match self {
            Prize::Friend(_) => {
                let name = format!("{name}{}", if lang::now() == Lang::Korean { subject(name) } else { "" });
                trf!("{} 왔어요!\n도감에서 만나보세요", "New friend: {}\nMeet it in Collection", name)
            }
            Prize::Workout(_) => {
                trf!("새 운동: {}\n도감에서 골라 보세요", "New workout: {}\nPick it in Collection", name)
            }
            Prize::Skin(_) => {
                trf!("새 스킨: {}\n도감에서 골라 보세요", "New skin: {}\nPick it in Collection", name)
            }
        }
    }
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

    /// 이름표가 겹치면 하나만 알리게 되고, 같은 시간에 둘이 열리면 다음에 열릴 것으로 하나만 보인다.
    #[test]
    fn everything_has_its_own_id_and_time() {
        let ids: std::collections::HashSet<_> = Prize::all().map(Prize::id).collect();
        assert_eq!(ids.len(), Prize::all().count());
        let mut times: Vec<_> = Prize::all().map(|p| p.seconds()).filter(|&s| s > 0).collect();
        let n = times.len();
        times.sort_unstable();
        times.dedup();
        assert_eq!(times.len(), n);
    }

    #[test]
    fn finds_the_next_one_in_order() {
        let names: Vec<_> =
            std::iter::successors(Prize::first(0, i64::MAX), |p| Prize::first(p.seconds(), i64::MAX))
                .map(|p| p.name())
                .collect();
        assert_eq!(names.len(), Prize::all().filter(|p| p.seconds() > 0).count());
        assert_eq!(names[..4], ["등산", "토끼", "줄넘기", "자전거"]);
        assert!(Prize::first(0, 5 * 3600 - 1).is_none());
        assert!(Prize::first(0, 5 * 3600).is_some());
    }

    #[test]
    fn particle_follows_the_final_consonant() {
        let all = ["강아지", "토끼", "닭", "양", "말", "용"].map(|n| format!("{n}{}", subject(n)));
        assert_eq!(all, ["강아지가", "토끼가", "닭이", "양이", "말이", "용이"]);
    }
}
