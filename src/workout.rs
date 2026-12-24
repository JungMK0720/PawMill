/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 동물이 하는 운동과 해금 시간
 */

use crate::tr;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Workout {
    #[default]
    Treadmill,
    Hike,
    Bike,
    Stairs,
    PullUp,
    Deadlift,
}

impl Workout {
    /// 열리는 순서
    pub const ALL: [Workout; 6] = [
        Workout::Treadmill,
        Workout::Hike,
        Workout::Bike,
        Workout::Stairs,
        Workout::PullUp,
        Workout::Deadlift,
    ];

    /// `state.txt`에서 쓰는 이름표
    pub fn id(self) -> &'static str {
        match self {
            Workout::Treadmill => "treadmill",
            Workout::Hike => "hike",
            Workout::Bike => "bike",
            Workout::Stairs => "stairs",
            Workout::PullUp => "pullup",
            Workout::Deadlift => "deadlift",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Workout::Treadmill => tr!("러닝머신", "Treadmill"),
            Workout::Hike => tr!("등산", "Hiking"),
            Workout::Bike => tr!("자전거", "Cycling"),
            Workout::Stairs => tr!("천국의 계단", "Stair climber"),
            Workout::PullUp => tr!("턱걸이", "Pull-ups"),
            Workout::Deadlift => tr!("데드리프트", "Deadlifts"),
        }
    }

    /// 해금에 필요한 누적 작업시간
    pub fn hours(self) -> i64 {
        match self {
            Workout::Treadmill => 0,
            Workout::Hike => 5,
            Workout::Bike => 20,
            Workout::Stairs => 75,
            Workout::PullUp => 150,
            Workout::Deadlift => 250,
        }
    }

    /// `workouts.png`에서 몇 번째 줄인지. 러닝머신은 기본 그림을 쓴다.
    pub fn row(self) -> Option<usize> {
        (self as usize).checked_sub(1)
    }

    pub fn find(id: &str) -> Option<Workout> {
        Workout::ALL.into_iter().find(|w| w.id() == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_follow_the_unlock_order() {
        let rows: Vec<_> = Workout::ALL.into_iter().map(Workout::row).collect();
        assert_eq!(rows, [None, Some(0), Some(1), Some(2), Some(3), Some(4)]);
        assert!(Workout::ALL.is_sorted_by_key(|w| w.hours()));
        assert!(Workout::ALL.into_iter().all(|w| Workout::find(w.id()) == Some(w)));
    }
}
