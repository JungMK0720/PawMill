/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 도감에 있는 동물과 해금 시간
 */

use crate::{lang, render::Sheet};

/*
 * Fixed: 24DEC2026
 * Purpose: 이름과 시간만 있던 표에 영어 이름, 그림, 캐릭터마다 다른 제작자를 함께 둠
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
    ($id:literal, $ko:literal, $en:literal, $hours:literal, $author:literal) => {
        Friend {
            id: $id,
            names: ($ko, $en),
            hours: $hours,
            author: $author,
            png: include_bytes!(concat!("../art/characters/", $id, "/sprites.png")),
        }
    };
}

/// 해금되는 순서대로 적는다. 한 줄은 (이름표, 한국어 이름, 영어 이름, 해금 시간, 제작자)다.
pub static FRIENDS: &[Friend] = &[
    friend!("dog", "강아지", "Dog", 0, "Jung Minkyu"),
    friend!("rabbit", "토끼", "Rabbit", 10, "Jung Minkyu"),
    friend!("pig", "돼지", "Pig", 30, "Jung Minkyu"),
    friend!("chicken", "닭", "Chicken", 100, "Jung Minkyu"),
    friend!("cow", "소", "Cow", 300, "Jung Minkyu"),
];

impl Friend {
    pub fn name(&self) -> &'static str {
        lang::pick(self.names.0, self.names.1)
    }

    /// 그림을 푼다. 필요한 동안만 들고 있는다.
    pub fn sheet(&self) -> Result<Sheet, String> {
        Sheet::from_png(self.png)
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
                FRIENDS[..i].iter().all(|o| o.id != id && o.hours < f.hours),
                "{id}: 이름표가 겹치거나 해금 순서가 틀림 / duplicate id or wrong order"
            );
            assert!(
                !f.names.0.is_empty() && !f.names.1.is_empty() && !f.author.is_empty(),
                "{id}: 이름이 비었음 / empty name"
            );
            f.sheet().unwrap_or_else(|e| panic!("{id}: {e}"));

            let mut reader = png::Decoder::new(f.png).read_info().unwrap();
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
            for frame in 0..8 {
                let n = frame + 1;
                let filled = |y: usize| (0..128).any(|x| pixels[y * 1024 + frame * 128 + x][3] != 0);
                assert!((0..120).any(filled), "{id}: {n}번째 칸이 비었음 / frame {n} is empty");
                assert!(
                    !(120..128).any(filled),
                    "{id}: {n}번째 칸이 바닥 아래로 내려감 / frame {n} goes below the floor"
                );
            }
        }
    }

    #[test]
    fn every_embedded_sheet_loads() {
        for f in FRIENDS {
            let (pixels, width) = f.sheet().unwrap().sitting();
            assert!(width > 64 && pixels.len() / width > 64, "{}", f.id);
            assert!(pixels.iter().all(|p| matches!(p >> 24, 0 | 255)), "{}", f.id);
        }
    }
}
