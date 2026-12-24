/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 창과 운동 기구의 색을 바꾸는 스킨
 *
 * 스킨 하나는 색을 적은 `skin.txt`와 알림창 그림 `dialog.png`(없어도 됨)뿐이다.
 * 실행되는 것은 담을 수 없고, 빠지거나 틀린 값은 그 값만 기본 스킨을 쓴다.
 */

use crate::{lang, render::Paint};
use std::{
    fs::{self, File},
    io::Read,
    path::Path,
};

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

    /// `KEYS` 순서로 적은 색
    pub fn all(colors: [u32; KEYS.len()]) -> Colors {
        Colors(colors)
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

/// 이보다 큰 파일은 읽지 않는다.
const MAX_TEXT: u64 = 64 << 10;
const MAX_PNG: u64 = 2 << 20;
/// 그림의 한 변. 이보다 크면 쓰지 않는다.
const MAX_SIDE: u32 = 1024;
/// 목록에 보이는 직접 만든 스킨의 수
const MAX_SKINS: usize = 50;

fn read(path: &Path, max: u64) -> Option<Vec<u8>> {
    // 폴더나 장치를 열어 멈추지 않도록 보통 파일인지 먼저 본다
    let file = fs::metadata(path).ok().filter(|m| m.is_file() && m.len() <= max)?;
    let mut data = Vec::with_capacity(file.len() as usize);
    File::open(path).ok()?.take(max).read_to_end(&mut data).ok()?;
    Some(data)
}

/// 폴더 이름으로 쓸 수 있는 이름표인지. 다른 폴더를 가리키거나 내장 스킨과 겹치면 안 된다.
fn is_mine(id: &str) -> bool {
    let plain = !id.is_empty() && !id.starts_with('.') && id.trim() == id;
    plain
        && !id.contains(['/', '\\', ':', '\r', '\n'])
        && !SKINS.iter().any(|s| s.id.eq_ignore_ascii_case(id))
}

fn read_mine(folder: &Path, id: &str) -> Option<String> {
    let text = is_mine(id).then(|| read(&folder.join(id).join("skin.txt"), MAX_TEXT)).flatten()?;
    Some(String::from_utf8_lossy(&text).into_owned())
}

/// `folder` 안에 직접 만들어 넣은 스킨
pub fn load(folder: &Path, id: &str) -> Option<Skin> {
    read_mine(folder, id).map(|text| Skin::parse(&text))
}

/// 직접 만든 스킨의 이름표, 이름, 색
pub fn list(folder: &Path) -> Vec<(String, String, Skin)> {
    let found = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut ids: Vec<_> = found.filter_map(|f| f.file_name().into_string().ok()).collect();
    ids.sort_unstable();
    let skins = ids.into_iter().filter_map(|id| {
        let text = read_mine(folder, &id)?;
        Some((name(&text).unwrap_or_else(|| id.clone()), Skin::parse(&text), id))
    });
    skins.take(MAX_SKINS).map(|(name, skin, id)| (id, name, skin)).collect()
}

/// `skin.txt`에 적은 이름. 화면이 한국어가 아니면 `name_en`이 먼저다.
fn name(text: &str) -> Option<String> {
    let find = |key: &str| entries(text).filter(|e| e.0 == key && !e.1.is_empty()).last();
    let (first, second) = (lang::pick("name", "name_en"), lang::pick("name_en", "name"));
    let name = find(first).or_else(|| find(second))?.1;
    Some(name.chars().filter(|c| !c.is_control()).take(30).collect())
}

pub fn load_picture(folder: &Path, id: &str) -> Option<(Vec<u32>, usize)> {
    picture(&is_mine(id).then(|| read(&folder.join(id).join("dialog.png"), MAX_PNG)).flatten()?)
}

/// PNG를 알파를 곱해 둔 0xAARRGGBB 그림과 너비로 바꾼다. 깨졌거나 너무 크면 없다.
pub fn picture(png: &[u8]) -> Option<(Vec<u32>, usize)> {
    let limits = png::Limits { bytes: 16 << 20 };
    let mut decoder = png::Decoder::new_with_limits(png, limits);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let (w, h) = (reader.info().width, reader.info().height);
    // 크기만 크게 적은 파일에 메모리를 내주지 않도록 풀기 전에 본다
    if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE {
        return None;
    }
    let mut data = vec![0; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut data).ok()?;
    let size = frame.color_type.samples();
    let pixels = data[..frame.buffer_size()].chunks_exact(size).map(|p| {
        let (rgb, a) = match *p {
            [g] => ([g; 3], 255),
            [g, a] => ([g; 3], a),
            [r, g, b] => ([r, g, b], 255),
            [r, g, b, a] => ([r, g, b], a),
            _ => ([0; 3], 0),
        };
        let [r, g, b] = rgb.map(|c| (c as u32 * a as u32 + 127) / 255);
        (a as u32) << 24 | r << 16 | g << 8 | b
    });
    let pixels: Vec<u32> = pixels.collect();
    (pixels.len() == (w * h) as usize).then_some((pixels, w as usize))
}

/// 한 변이 `max`를 넘지 않게 줄인다. 겹치는 픽셀을 평균 내므로 가는 선이 끊기지 않는다.
pub fn shrink((pixels, w): (Vec<u32>, usize), max: usize) -> (Vec<u32>, usize) {
    let h = pixels.len() / w.max(1);
    let side = w.max(h);
    if side <= max || max == 0 {
        return (pixels, w);
    }
    let (to_w, to_h) = ((w * max / side).max(1), (h * max / side).max(1));
    let average = |i: usize| {
        let (x, y) = (i % to_w, i / to_w);
        let mut sum = [0; 4];
        let (columns, rows) = (x * w / to_w..(x + 1) * w / to_w, y * h / to_h..(y + 1) * h / to_h);
        let count = (columns.len() * rows.len()) as u32;
        for p in rows.flat_map(|y| pixels[y * w..][columns.clone()].iter()) {
            for (sum, c) in sum.iter_mut().zip(p.to_be_bytes()) {
                *sum += c as u32;
            }
        }
        u32::from_be_bytes(sum.map(|s| (s / count) as u8))
    };
    ((0..to_w * to_h).map(average).collect(), to_w)
}

/// 말풍선 바탕에 쓸 글자색(0xRRGGBB). 어두운 말풍선에는 밝은 글자를 쓴다.
pub fn ink_on(bubble: u32) -> u32 {
    let (dark, light) = (0x3A2430, 0xFFFBF0);
    if contrast(dark, bubble) >= contrast(light, bubble) {
        dark
    } else {
        light
    }
}

/// 앱에 들어 있는 스킨
pub struct Builtin {
    /// `state.txt`와 스킨 폴더에서 쓰는 이름표
    pub id: &'static str,
    /// 한국어와 영어 이름
    names: (&'static str, &'static str),
    /// 해금에 필요한 누적 작업시간
    pub hours: i64,
    pub author: &'static str,
    text: &'static str,
    /// 알림창 그림. 없으면 강아지가 나온다.
    pub picture: Option<&'static [u8]>,
}

macro_rules! skin {
    ($id:literal, $ko:literal, $en:literal, $hours:literal, $author:literal) => {
        skin!(@ $id, $ko, $en, $hours, $author, None)
    };
    ($id:literal, $ko:literal, $en:literal, $hours:literal, $author:literal, dialog) => {
        skin!(@ $id, $ko, $en, $hours, $author, Some(include_bytes!(concat!("../art/skins/", $id, "/dialog.png"))))
    };
    (@ $id:literal, $ko:literal, $en:literal, $hours:literal, $author:literal, $picture:expr) => {
        Builtin {
            id: $id,
            names: ($ko, $en),
            hours: $hours,
            author: $author,
            text: include_str!(concat!("../art/skins/", $id, "/skin.txt")),
            picture: $picture,
        }
    };
}

/// 열리는 순서대로 적는다. 첫 번째가 기본이다. 한 줄은 (이름표, 한국어 이름, 영어 이름, 해금 시간, 제작자)다.
/// 알림창 그림 `dialog.png`도 있으면 끝에 `dialog`를 붙인다.
pub static SKINS: &[Builtin] = &[
    skin!("paper", "기본", "Classic", 0, "Jung Minkyu"),
    skin!("night", "밤", "Night", 0, "Jung Minkyu", dialog),
    skin!("blossom", "벚꽃", "Blossom", 50, "Jung Minkyu", dialog),
    skin!("winter", "겨울", "Winter", 200, "Jung Minkyu", dialog),
];

impl Builtin {
    pub fn find(id: &str) -> Option<&'static Builtin> {
        SKINS.iter().find(|s| s.id == id)
    }

    pub fn name(&self) -> &'static str {
        lang::pick(self.names.0, self.names.1)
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
        for (i, s) in SKINS.iter().enumerate() {
            let id = s.id;
            assert!(
                SKINS[..i].iter().all(|o| o.id != id && o.hours <= s.hours),
                "{id}: 이름표가 겹치거나 해금 순서가 틀림 / duplicate id or wrong order"
            );
            let keys: Vec<_> = entries(s.text).collect();
            let given = |key: &str| keys.iter().find(|k| k.0 == key).map(|k| k.1);
            assert!(
                !s.author.is_empty()
                    && (given("name"), given("name_en")) == (Some(s.names.0), Some(s.names.1)),
                "{id}: 이름이 skin.txt와 다르거나 비었음 / names differ from skin.txt or are empty"
            );
            for (key, value) in keys.iter().filter(|k| !k.0.starts_with("name")) {
                let known = KEYS.iter().any(|k| k.0 == *key) || gear(&mut Paint::default(), key).is_some();
                assert!(known && hex(value).is_some(), "{id}: 모르는 줄 / unknown line: {key} = {value}");
            }
            for (key, _) in &KEYS[..6] {
                assert!(given(key).is_some(), "{id}: 색이 빠짐 / missing color: {key}");
            }
            let c = s.load().colors;
            assert!(c.readable(), "{id}: 글자가 잘 안 보임 / hard to read");
            if let Some(png) = s.picture {
                let (pixels, w) = picture(png).expect(id);
                let h = pixels.len() / w;
                assert!(w <= 104 && h <= 104, "{id}: 그림이 큼 / picture too big: {w}x{h}, 104x104 at most");
            }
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

    fn png(w: u32, h: u32, color: png::ColorType, data: &[u8]) -> Vec<u8> {
        let mut out = vec![];
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(color);
        e.write_header().unwrap().write_image_data(data).unwrap();
        out
    }

    #[test]
    fn strange_pictures_are_ignored() {
        use png::ColorType::*;
        let red = [255, 0, 0, 255, 255, 0, 0, 0, 200, 100, 50, 128];
        assert_eq!(picture(&png(3, 1, Rgba, &red)), Some((vec![0xFFFF_0000, 0, 0x8064_3219], 3)));
        assert_eq!(picture(&png(1, 2, Rgb, &[1, 2, 3, 4, 5, 6])), Some((vec![0xFF01_0203, 0xFF04_0506], 1)));
        assert_eq!(picture(&png(1, 1, Grayscale, &[9])), Some((vec![0xFF09_0909], 1)));
        let big = png(1025, 1, Grayscale, &[0; 1025]);
        let mut good = png(64, 64, Rgba, &[200; 64 * 64 * 4]);
        assert!(picture(&good).is_some() && picture(&big).is_none());
        // 끝이 잘렸거나, 크기를 아주 크게 적었거나, PNG가 아닌 파일
        for n in 0..good.len() - 12 {
            let _ = picture(&good[..n]);
        }
        assert!(picture(&good[..good.len() / 2]).is_none());
        good[16..24].copy_from_slice(&[0x7F, 0xFF, 0xFF, 0xFF, 0x7F, 0xFF, 0xFF, 0xFF]);
        assert!(picture(&good).is_none() && picture(b"").is_none() && picture(b"MZ not a png").is_none());
    }

    #[test]
    fn big_pictures_shrink_to_fit() {
        let half = [vec![0xFFFF_FFFF; 300], vec![0xFF00_0000; 300]].concat();
        let (pixels, w) = shrink((half.repeat(200), 600), 100);
        assert_eq!((w, pixels.len()), (100, 100 * 33));
        assert_eq!((pixels[0], pixels[99]), (0xFFFF_FFFF, 0xFF00_0000));
        assert_eq!(shrink((vec![7; 6], 3), 3), (vec![7; 6], 3));
        // 아주 길쭉해도 한 줄은 남는다
        assert_eq!(shrink((vec![7; 1000], 1000), 10), (vec![7; 10], 10));
    }

    #[test]
    fn finds_skins_made_by_hand() {
        let dir = std::env::temp_dir().join(format!("pawmill-{}-skins", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        assert!(list(&dir).is_empty());
        let make = |id: &str, text: &[u8]| {
            fs::create_dir_all(dir.join(id)).unwrap();
            fs::write(dir.join(id).join("skin.txt"), text).unwrap();
        };
        make("바다", "name = 깊은 바다\nback = #001122".as_bytes());
        make("NIGHT", b"back = #000000");
        make("empty", b"");
        make("noise", &[0xFF, 0xFE, 0, 1, 2, b'=', b'\n']);
        make("huge", &vec![b'a'; MAX_TEXT as usize + 1]);
        fs::create_dir_all(dir.join("folder/skin.txt")).unwrap();
        fs::create_dir_all(dir.join("nothing")).unwrap();
        fs::write(dir.join("file.txt"), "back = #000000").unwrap();
        let names: Vec<_> = list(&dir).into_iter().map(|(id, name, _)| (id, name)).collect();
        let same = |s: &str| (s.to_string(), s.to_string());
        assert_eq!(names, [same("empty"), same("noise"), ("바다".into(), "깊은 바다".into())]);
        assert_eq!(load(&dir, "바다").unwrap().colors.get(Back), 0x001122);
        assert!(load_picture(&dir, "바다").is_none());
        fs::write(dir.join("바다/dialog.png"), png(1, 1, png::ColorType::Grayscale, &[9])).unwrap();
        assert!(load_picture(&dir, "바다").is_some());
        // 다른 폴더를 가리키는 이름표
        for id in ["../바다", "..", ".", "", "folder", "night", "C:\\x", "a/b"] {
            assert!(load(&dir, id).is_none() && load_picture(&dir, id).is_none(), "{id}");
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn measures_contrast_and_mixes() {
        assert!((contrast(0, 0xFFFFFF) - 21.0).abs() < 0.01);
        assert!((contrast(0x767676, 0xFFFFFF) - 4.54).abs() < 0.01);
        assert_eq!(contrast(0x123456, 0x123456), 1.0);
        assert_eq!((ink_on(0xFFFF_FBF0), ink_on(0xFF20_2030)), (0x3A2430, 0xFFFBF0));
        assert_eq!((mix(0, 0xFFFFFF, 0), mix(0, 0xFFFFFF, 100)), (0, 0xFFFFFF));
        assert_eq!(mix(0x204060, 0x406080, 50), 0x305070);
    }
}
