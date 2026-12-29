/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 동물이 하는 운동과 해금 시간
 */

use crate::tr;

/*
 * Fixed: 30DEC2026
 * Purpose: 새 운동 여덟 가지를 더하고, 그림의 줄 순서와 열리는 순서를 나눔
 * Expected Effect: New workouts can unlock between the old ones without moving a single row of existing art
 */
/// 적는 순서가 곧 `workouts.png`의 줄 순서다. 새 운동은 맨 뒤에 더한다. 열리는 순서는 `ALL`이 정한다.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Workout {
    #[default]
    Treadmill,
    Hike,
    Bike,
    Stairs,
    PullUp,
    Deadlift,
    JumpRope,
    HulaHoop,
    Dumbbell,
    Squat,
    PushUp,
    Boxing,
    Rowing,
    BenchPress,
}

impl Workout {
    /// 열리는 순서
    pub const ALL: [Workout; 14] = [
        Workout::Treadmill,
        Workout::Hike,
        Workout::JumpRope,
        Workout::Bike,
        Workout::HulaHoop,
        Workout::PushUp,
        Workout::Stairs,
        Workout::Dumbbell,
        Workout::PullUp,
        Workout::Squat,
        Workout::Deadlift,
        Workout::Boxing,
        Workout::Rowing,
        Workout::BenchPress,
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
            Workout::JumpRope => "jumprope",
            Workout::HulaHoop => "hulahoop",
            Workout::Dumbbell => "dumbbell",
            Workout::Squat => "squat",
            Workout::PushUp => "pushup",
            Workout::Boxing => "boxing",
            Workout::Rowing => "rowing",
            Workout::BenchPress => "benchpress",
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
            Workout::JumpRope => tr!("줄넘기", "Jump rope"),
            Workout::HulaHoop => tr!("훌라후프", "Hula hoop"),
            Workout::Dumbbell => tr!("덤벨", "Dumbbell curls"),
            Workout::Squat => tr!("스쿼트", "Squats"),
            Workout::PushUp => tr!("팔굽혀펴기", "Push-ups"),
            Workout::Boxing => tr!("샌드백", "Punching bag"),
            Workout::Rowing => tr!("로잉머신", "Rowing machine"),
            Workout::BenchPress => tr!("벤치프레스", "Bench press"),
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
            Workout::JumpRope => 15,
            Workout::HulaHoop => 40,
            Workout::Dumbbell => 125,
            Workout::Squat => 175,
            Workout::PushUp => 60,
            Workout::Boxing => 350,
            Workout::Rowing => 400,
            Workout::BenchPress => 600,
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
    fn every_workout_has_its_own_row() {
        // 옛 그림도 계속 쓰므로 이미 있는 줄은 자리를 바꾸면 안 된다
        let old = ["hike", "bike", "stairs", "pullup", "deadlift"].map(|id| Workout::find(id).unwrap().row());
        assert_eq!(old, [Some(0), Some(1), Some(2), Some(3), Some(4)]);
        let mut rows: Vec<_> = Workout::ALL.into_iter().filter_map(Workout::row).collect();
        rows.sort_unstable();
        assert!(rows.into_iter().eq(0..Workout::ALL.len() - 1));
        assert!(Workout::ALL.is_sorted_by_key(|w| w.hours()));
        assert!(Workout::ALL.into_iter().all(|w| Workout::find(w.id()) == Some(w)));
    }
}
