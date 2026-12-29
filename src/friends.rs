/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 도감에 있는 동물과 해금 시간
 */

use crate::{
    lang,
    render::{self, Sheet},
    tr,
    workout::Workout,
};

/// 도감에서 동물을 나눠 보여주는 분류
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Dogs,
    Farm,
    Wild,
}

impl Kind {
    /// 도감에 보이는 순서
    pub const ALL: [Kind; 3] = [Kind::Dogs, Kind::Farm, Kind::Wild];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Dogs => tr!("강아지", "Dogs"),
            Kind::Farm => tr!("농장", "Farm"),
            Kind::Wild => tr!("야생과 전설", "Wild and mythical"),
        }
    }
}

/*
 * Fixed: 29DEC2026
 * Purpose: 동물마다 도감의 분류를 적음
 * Expected Effect: Users find and pick a friend by kind, for example one of several dogs
 */
/*
 * Fixed: 24DEC2026
 * Purpose: 이름과 시간만 있던 표에 영어 이름, 그림, 캐릭터마다 다른 제작자, 운동하는 그림을 함께 둠
 * Expected Effect: Adding a new friend takes one line and one image, and workout art can come later
 */
pub struct Friend {
    pub kind: Kind,
    /// `state.txt`와 그림 폴더에서 쓰는 이름표
    pub id: &'static str,
    /// 한국어와 영어 이름
    names: (&'static str, &'static str),
    /// 해금에 필요한 누적 작업시간
    pub hours: i64,
    pub author: &'static str,
    png: &'static [u8],
    /// 러닝머신 말고 다른 운동을 하는 그림. 없으면 늘 러닝머신에서 달린다.
    workouts: Option<&'static [u8]>,
}

macro_rules! friend {
    ($kind:ident, $id:literal, $ko:literal, $en:literal, $hours:literal, $author:literal) => {
        friend!(@ $kind, $id, $ko, $en, $hours, $author, None)
    };
    ($kind:ident, $id:literal, $ko:literal, $en:literal, $hours:literal, $author:literal, workouts) => {
        friend!(@ $kind, $id, $ko, $en, $hours, $author,
            Some(include_bytes!(concat!("../art/characters/", $id, "/workouts.png"))))
    };
    (@ $kind:ident, $id:literal, $ko:literal, $en:literal, $hours:literal, $author:literal, $workouts:expr) => {
        Friend {
            kind: Kind::$kind,
            id: $id,
            names: ($ko, $en),
            hours: $hours,
            author: $author,
            png: include_bytes!(concat!("../art/characters/", $id, "/sprites.png")),
            workouts: $workouts,
        }
    };
}

/// 해금되는 순서대로 적는다. 한 줄은 (분류, 이름표, 한국어 이름, 영어 이름, 해금 시간, 제작자)다.
/// 운동하는 그림 `workouts.png`도 있으면 끝에 `workouts`를 붙인다.
pub static FRIENDS: &[Friend] = &[
    friend!(Dogs, "dog", "강아지", "Dog", 0, "Jung Minkyu", workouts),
    friend!(Dogs, "maltese", "말티즈", "Maltese", 0, "Jung Minkyu", workouts),
    friend!(Dogs, "poodle", "푸들", "Poodle", 0, "Jung Minkyu", workouts),
    friend!(Farm, "rabbit", "토끼", "Rabbit", 10, "Jung Minkyu", workouts),
    friend!(Farm, "pig", "돼지", "Pig", 30, "Jung Minkyu", workouts),
    friend!(Farm, "chicken", "닭", "Chicken", 100, "Jung Minkyu", workouts),
    friend!(Farm, "cow", "소", "Cow", 300, "Jung Minkyu", workouts),
    friend!(Farm, "sheep", "양", "Sheep", 500, "Jung Minkyu", workouts),
    friend!(Farm, "horse", "말", "Horse", 750, "Jung Minkyu", workouts),
    friend!(Wild, "monkey", "원숭이", "Monkey", 1000, "Jung Minkyu", workouts),
    friend!(Wild, "rat", "쥐", "Rat", 1500, "Jung Minkyu", workouts),
    friend!(Wild, "snake", "뱀", "Snake", 2000, "Jung Minkyu", workouts),
    friend!(Wild, "tiger", "호랑이", "Tiger", 2500, "Jung Minkyu", workouts),
    friend!(Wild, "dragon", "용", "Dragon", 3000, "Jung Minkyu", workouts),
];

impl Friend {
    pub fn name(&self) -> &'static str {
        lang::pick(self.names.0, self.names.1)
    }

    /*
     * Fixed: 30DEC2026
     * Purpose: 운동 그림이 있는지뿐 아니라 그 운동의 줄까지 있는지 봄
     * Expected Effect: A friend with older art keeps its workouts, and only the missing ones say there is no art yet
     */
    /// 이 운동을 하는 그림이 있는지
    pub fn can(&self, workout: Workout) -> bool {
        workout.row().is_none_or(|row| self.workouts.is_some_and(|png| row < render::rows(png)))
    }

    /// 아직 넣지 않은 운동 그림을 이 동물의 쉬는 모습과 함께 읽어 본다.
    pub fn try_on(&self, workouts: &[u8], workout: Workout) -> Result<Sheet, String> {
        Sheet::with_workout(self.png, workouts, workout.row().unwrap_or(0))
    }

    /*
     * Fixed: 24DEC2026
     * Purpose: 고른 운동에 필요한 칸만 풀게 함
     * Expected Effect: Memory use stays the same no matter how many workouts there are
     */
    /// 그 운동에 필요한 그림을 푼다. 운동하는 그림이 없으면 러닝머신 그림이다. 필요한 동안만 들고 있는다.
    pub fn sheet(&self, workout: Workout) -> Result<Sheet, String> {
        match (self.workouts, workout.row()) {
            (Some(png), Some(row)) if self.can(workout) => Sheet::with_workout(self.png, png, row),
            _ => Sheet::from_png(self.png),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 그림 규격(docs/CHARACTERS.md)을 지켰는지 확인한다. 새 캐릭터를 더한 사람이 `cargo test`로 바로 볼 수 있다.
    #[test]
    fn every_friend_follows_the_art_rules() {
        for (i, f) in FRIENDS.iter().enumerate() {
            let id = f.id;
            assert!(
                FRIENDS[..i].iter().all(|o| o.id != id && (o.hours < f.hours || f.hours == 0)),
                "{id}: 이름표가 겹치거나 해금 순서가 틀림 / duplicate id or wrong order"
            );
            assert!(
                !f.names.0.is_empty() && !f.names.1.is_empty() && !f.author.is_empty(),
                "{id}: 이름이 비었음 / empty name"
            );
            for workout in Workout::ALL {
                f.sheet(workout).unwrap_or_else(|e| panic!("{id}: {e}"));
            }
            check(id, f.png, 8);
            if let Some(png) = f.workouts {
                check(id, png, 4);
            }
        }
    }

    /// 가로로 `columns`칸인 그림의 모든 칸을 본다. 8칸짜리 기본 그림은 바닥선도 지켜야 한다.
    fn check(id: &str, png: &[u8], columns: usize) {
        let mut decoder = png::Decoder::new(png);
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().unwrap();
        let mut data = vec![0; reader.output_buffer_size()];
        reader.next_frame(&mut data).unwrap();
        let pixels = data.as_chunks::<4>().0;
        assert!(
            pixels.iter().all(|p| matches!(p[3], 0 | 255)),
            "{id}: 반투명한 픽셀이 있음 / semi-transparent pixels"
        );
        let mut colors: Vec<_> = pixels.iter().filter(|p| p[3] != 0).collect();
        colors.sort_unstable();
        colors.dedup();
        assert!(colors.len() <= 32, "{id}: 색이 {n}개 / {n} colors, 32 at most", n = colors.len());
        let width = columns * 128;
        for (row, line) in pixels.chunks(width * 128).enumerate() {
            for column in 0..columns {
                let n = row * columns + column + 1;
                let filled = |y: usize| (0..128).any(|x| line[y * width + column * 128 + x][3] != 0);
                assert!((0..120).any(filled), "{id}: {n}번째 칸이 비었음 / frame {n} is empty");
                assert!(
                    columns != 8 || !(120..128).any(filled),
                    "{id}: {n}번째 칸이 바닥 아래로 내려감 / frame {n} goes below the floor"
                );
            }
        }
    }

    #[test]
    fn every_embedded_sheet_loads() {
        for f in FRIENDS {
            let (pixels, width) = f.sheet(Workout::default()).unwrap().sitting();
            assert!(width > 64 && pixels.len() / width > 64, "{}", f.id);
            assert!(pixels.iter().all(|p| matches!(p >> 24, 0 | 255)), "{}", f.id);
        }
    }
}
