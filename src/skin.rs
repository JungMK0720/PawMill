/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 창과 운동 기구의 색을 바꾸는 스킨
 *
 * 스킨 하나는 색을 적은 `skin.txt`와 알림창 그림 `dialog.png`(없어도 됨)뿐이다.
 * 실행되는 것은 담을 수 없고, 빠지거나 틀린 값은 그 값만 기본 스킨을 쓴다.
 */

use crate::{render::Paint, tr};

/// 창에서 색이 맡는 일
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    Back,
    Ink,
    Faint,
    Accent,
    /// 카드와 입력 칸의 바탕
    Paper,
    Line,
    /// 설정 창의 왼쪽 목록과 잠긴 카드
    Side,
    /// 목록에서 고른 줄
    Picked,
    /// 문제를 알리는 글
    Problem,
    /// 오늘이 아닌 날의 막대와 막대가 놓이는 칸
    Bar,
    Track,
}

/// `skin.txt`에 적는 이름. 앞의 여섯 가지는 꼭 적고, 나머지는 적지 않으면 섞어서 만든다.
const KEYS: [(&str, Color); 11] = [
    ("back", Color::Back),
    ("ink", Color::Ink),
    ("faint", Color::Faint),
    ("accent", Color::Accent),
    ("paper", Color::Paper),
    ("line", Color::Line),
    ("side", Color::Side),
    ("picked", Color::Picked),
    ("problem", Color::Problem),
    ("bar", Color::Bar),
    ("track", Color::Track),
];

/// 역할마다 하나씩 있는 색(0xRRGGBB)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colors([u32; KEYS.len()]);

impl Colors {
    /// 기본 스킨. `art/skins/paper/skin.txt`와 같다.
    pub const PAPER: Colors = Colors([
        0xFFFBF0, 0x3A2430, 0x8A7C80, 0x1F8A84, 0xFFFFFF, 0xE4D8C8, 0xF7F0E4, 0xD8ECEA, 0xB8322A, 0xBBAA9A,
        0xF4ECDF,
    ]);

    pub fn get(&self, color: Color) -> u32 {
        self.0[color as usize]
    }

    fn new(given: [Option<u32>; KEYS.len()]) -> Colors {
        let base = |c: Color| given[c as usize].unwrap_or(Colors::PAPER.get(c));
        let (back, faint, paper) = (base(Color::Back), base(Color::Faint), base(Color::Paper));
        let (accent, line) = (base(Color::Accent), base(Color::Line));
        Colors(KEYS.map(|(_, c)| {
            given[c as usize].unwrap_or_else(|| match c {
                Color::Side => mix(back, line, 30),
                Color::Picked => mix(paper, accent, 18),
                Color::Problem if light(back) < 0.18 => 0xFF9A8F,
                Color::Bar => mix(back, faint, 55),
                Color::Track => mix(back, line, 40),
                c => base(c),
            })
        }))
    }

    /// 어두운 바탕인지. 스크롤 막대처럼 Windows가 그리는 것을 맞출 때 쓴다.
    pub fn dark(&self) -> bool {
        light(self.get(Color::Back)) < 0.18
    }

    /// 글을 읽는 데 무리가 없는지. 본문은 4.5:1, 흐린 글자와 색을 채운 버튼은 3:1을 넘어야 한다.
    pub fn readable(&self) -> bool {
        use Color::*;
        let over = |a, b, least| contrast(self.get(a), self.get(b)) >= least;
        [Back, Paper, Side, Picked].into_iter().all(|c| over(Ink, c, 4.5))
            && [Back, Paper].into_iter().all(|c| over(Faint, c, 3.0))
            && over(Paper, Accent, 3.0)
    }
}

/// `skin.txt`의 `gear_metal` 같은 줄이 바꾸는 색
fn gear<'a>(paint: &'a mut Paint, key: &str) -> Option<&'a mut u32> {
    Some(match key.strip_prefix("gear_")? {
        "metal" => &mut paint.metal,
        "light" => &mut paint.light,
        "dark" => &mut paint.dark,
        "point" => &mut paint.point,
        "belt" => &mut paint.belt,
        "shine" => &mut paint.shine,
        "mark" => &mut paint.mark,
        "screen" => &mut paint.screen,
        "digit" => &mut paint.digit,
        "label" => &mut paint.label,
        "leaf" => &mut paint.leaf,
        "grass" => &mut paint.grass,
        "soil" => &mut paint.soil,
        "bubble" => &mut paint.bubble,
        _ => return None,
    })
}

/// `skin.txt`를 읽은 것
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Skin {
    pub colors: Colors,
    pub paint: Paint,
}

impl Skin {
    /// 모르는 키는 무시하고, 틀린 값은 그 값만 기본으로 둔다. 같은 키가 여러 줄이면 마지막 줄을 따른다.
    pub fn parse(text: &str) -> Skin {
        let (mut given, mut paint) = ([None; KEYS.len()], Paint::default());
        for (key, value) in entries(text) {
            let Some(rgb) = hex(value) else { continue };
            if let Some(i) = KEYS.iter().position(|k| k.0 == key) {
                given[i] = Some(rgb);
            } else if let Some(color) = gear(&mut paint, key) {
                *color = 0xFF00_0000 | rgb;
            }
        }
        Skin { colors: Colors::new(given), paint }
    }
}

fn entries(text: &str) -> impl Iterator<Item = (&str, &str)> {
    let lines = text.trim_start_matches('\u{feff}').lines().filter(|l| !l.trim_start().starts_with('#'));
    lines.filter_map(|l| l.split_once('=')).map(|(key, value)| (key.trim(), value.trim()))
}

/// `#RRGGBB`. `#`은 없어도 된다.
fn hex(text: &str) -> Option<u32> {
    let digits = text.strip_prefix('#').unwrap_or(text);
    let good = digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit());
    good.then(|| u32::from_str_radix(digits, 16).ok()).flatten()
}

/// `a`에 `b`를 `percent`만큼 섞는다.
pub fn mix(a: u32, b: u32, percent: u32) -> u32 {
    let part = |shift: u32| {
        let (a, b) = (a >> shift & 0xFF, b >> shift & 0xFF);
        ((a * (100 - percent) + b * percent + 50) / 100) << shift
    };
    part(16) | part(8) | part(0)
}

/// 눈에 보이는 밝기(0~1). WCAG의 상대 휘도다.
fn light(color: u32) -> f64 {
    let part = |shift: u32| {
        let c = (color >> shift & 0xFF) as f64 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * part(16) + 0.7152 * part(8) + 0.0722 * part(0)
}

/// 두 색의 대비(1~21)
pub fn contrast(a: u32, b: u32) -> f64 {
    let (a, b) = (light(a) + 0.05, light(b) + 0.05);
    a.max(b) / a.min(b)
}

/// 앱에 들어 있는 스킨
pub struct Builtin {
    /// `state.txt`와 스킨 폴더에서 쓰는 이름표
    pub id: &'static str,
    /// 해금에 필요한 누적 작업시간
    pub hours: i64,
    text: &'static str,
}

macro_rules! skin {
    ($id:literal, $hours:literal) => {
        Builtin { id: $id, hours: $hours, text: include_str!(concat!("../art/skins/", $id, "/skin.txt")) }
    };
}

/// 열리는 순서대로 적는다. 첫 번째가 기본이다.
pub static SKINS: &[Builtin] =
    &[skin!("paper", 0), skin!("night", 0), skin!("blossom", 50), skin!("winter", 200)];

impl Builtin {
    pub fn find(id: &str) -> Option<&'static Builtin> {
        SKINS.iter().find(|s| s.id == id)
    }

    pub fn name(&self) -> &'static str {
        match self.id {
            "night" => tr!("밤", "Night"),
            "blossom" => tr!("벚꽃", "Blossom"),
            "winter" => tr!("겨울", "Winter"),
            _ => tr!("기본", "Classic"),
        }
    }

    pub fn load(&self) -> Skin {
        Skin::parse(self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Color::*;

    #[test]
    fn classic_is_the_same_everywhere() {
        let paper = SKINS[0].load();
        assert_eq!(paper, Skin { colors: Colors::PAPER, paint: Paint::default() });
        // 아무것도 적지 않으면 꼭 적는 여섯 색은 기본 스킨과 같다
        let empty = Skin::parse("");
        assert!(KEYS[..6].iter().all(|k| empty.colors.get(k.1) == paper.colors.get(k.1)));
        assert_eq!(empty.paint, paper.paint);
        for (i, (_, color)) in KEYS.into_iter().enumerate() {
            assert_eq!(color as usize, i);
        }
    }

    #[test]
    fn every_builtin_is_complete_and_readable() {
        for s in SKINS {
            let keys: Vec<_> = entries(s.text).collect();
            for (key, value) in &keys {
                let known = KEYS.iter().any(|k| k.0 == *key) || gear(&mut Paint::default(), key).is_some();
                assert!(
                    key.starts_with("name") || known && hex(value).is_some(),
                    "{}: {key} = {value}",
                    s.id
                );
            }
            let given = |key: &str| keys.iter().any(|k| k.0 == key);
            assert!(KEYS[..6].iter().all(|k| given(k.0)) && given("name") && given("name_en"), "{}", s.id);
            let c = s.load().colors;
            assert!(c.readable(), "{}", s.id);
            // 기본 스킨의 흐린 글자는 1.0.0의 색 그대로라 4.5:1에 조금 못 미친다
            for color in [Faint, Accent, Problem].into_iter().filter(|_| s.id != "paper") {
                for back in [Back, Paper] {
                    let n = contrast(c.get(color), c.get(back));
                    assert!(n >= 4.5, "{}: {color:?} on {back:?} {n:.2}", s.id);
                }
            }
        }
        let dark: Vec<_> = SKINS.iter().filter(|s| s.load().colors.dark()).map(|s| s.id).collect();
        assert_eq!(dark, ["night"]);
    }

    #[test]
    fn a_wrong_value_only_loses_itself() {
        let s = Skin::parse(
            "\u{feff}back = #102030\r\nink = white\nfaint =\nline = #12345\naccent = #12345é\n\
             # paper = #000000\nswim = #000000\ngear_metal = 010203\ngear_wing = #111111\n\
             gear_belt = -12345\n???\n= #101010\npaper = #0A0B0C\npaper = #0D0E0F",
        );
        assert_eq!(s.colors.get(Back), 0x102030);
        assert_eq!(s.colors.get(Paper), 0x0D0E0F);
        for color in [Ink, Faint, Accent, Line] {
            assert_eq!(s.colors.get(color), Colors::PAPER.get(color));
        }
        assert_eq!(s.paint, Paint { metal: 0xFF01_0203, ..Paint::default() });
        // 어두운 바탕에 기본 글자색이 남아 읽기 어렵다
        assert!(!s.colors.readable());
    }

    /// 스킨마다 모든 운동을 그려 `target/skins.png`로 저장한다. 눈으로 확인할 때 쓴다.
    #[test]
    fn draws_every_skin() {
        use crate::{
            friends::FRIENDS,
            render::{draw, Scene, H, W},
            tracker::Mood,
            workout::Workout,
        };
        let (w, h) = (W * Workout::ALL.len(), H * SKINS.len());
        let mut all = vec![0u8; w * h * 3];
        for (column, workout) in Workout::ALL.into_iter().enumerate() {
            let sheet = FRIENDS[0].sheet(workout).unwrap();
            let scene = Scene::new(workout, Mood::Run, 1, "3:42".into(), true);
            for (row, skin) in SKINS.iter().enumerate() {
                let mut out = vec![0; W * H];
                draw(&sheet, &scene, &skin.load().paint, (W, H), &mut out);
                assert!(out.iter().all(|p| matches!(p >> 24, 0 | 255)), "{}", skin.id);
                for (i, p) in out.into_iter().enumerate() {
                    let back = if row == 1 { 0x20_2024 } else { 0xF3_F3F3 };
                    let [_, rgb @ ..] = if p == 0 { back } else { p }.to_be_bytes();
                    let at = ((row * H + i / W) * w + column * W + i % W) * 3;
                    all[at..at + 3].copy_from_slice(&rgb);
                }
            }
        }
        let mut e = png::Encoder::new(std::fs::File::create("target/skins.png").unwrap(), w as u32, h as u32);
        e.set_color(png::ColorType::Rgb);
        e.write_header().unwrap().write_image_data(&all).unwrap();
    }

    #[test]
    fn measures_contrast_and_mixes() {
        assert!((contrast(0, 0xFFFFFF) - 21.0).abs() < 0.01);
        assert!((contrast(0x767676, 0xFFFFFF) - 4.54).abs() < 0.01);
        assert_eq!(contrast(0x123456, 0x123456), 1.0);
        assert_eq!((mix(0, 0xFFFFFF, 0), mix(0, 0xFFFFFF, 100)), (0, 0xFFFFFF));
        assert_eq!(mix(0x204060, 0x406080, 50), 0x305070);
    }
}
