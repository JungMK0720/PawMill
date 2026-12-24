/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 러닝머신과 동물 그리기
 *
 * 색은 0xAARRGGBB이고, 반투명한 곳은 알파를 곱해 둔 색이다.
 */

use crate::{
    lang::{self, Lang},
    tr,
    tracker::Mood,
    trf,
};

/// 확대하기 전 그림 크기
pub const W: usize = 152;
pub const H: usize = 192;
/// 말풍선이 들어가는 자리 (왼쪽, 위, 오른쪽, 아래)
pub const BUBBLE: (usize, usize, usize, usize) = (4, 0, 148, 34);

const FRAME: usize = 128;
const FRAMES: usize = 8;
const FLOOR: usize = 160;
const LINE: u32 = 0xFF3A_2430;

/// 색 번호로 바꿔 둔 스프라이트. 원본의 1/4 크기만 차지한다.
pub struct Sheet {
    pixels: Vec<u8>,
    palette: Vec<u32>,
}

impl Sheet {
    /// 1024x128 RGBA PNG를 읽는다. 규격이 다르면 이유를 돌려준다.
    pub fn from_png(data: &[u8]) -> Result<Sheet, String> {
        let mut reader = png::Decoder::new(data).read_info().map_err(|e| e.to_string())?;
        let info = reader.info();
        let rgba = info.color_type == png::ColorType::Rgba && info.bit_depth == png::BitDepth::Eight;
        if (info.width, info.height) != ((FRAME * FRAMES) as u32, FRAME as u32) || !rgba {
            let w = FRAME * FRAMES;
            return Err(trf!("{}x{} 8비트 RGBA PNG가 아닙니다", "Not a {}x{} 8-bit RGBA PNG", w, FRAME));
        }
        let mut buf = vec![0; reader.output_buffer_size()];
        reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
        let mut palette = vec![0u32];
        let mut pixels = Vec::with_capacity(buf.len() / 4);
        for p in buf.as_chunks::<4>().0 {
            let c = if p[3] < 128 { 0 } else { u32::from_be_bytes([255, p[0], p[1], p[2]]) };
            let i = palette.iter().position(|&x| x == c).unwrap_or_else(|| {
                palette.push(c);
                palette.len() - 1
            });
            pixels.push(u8::try_from(i).map_err(|_| tr!("색이 255개를 넘습니다", "More than 255 colors"))?);
        }
        Ok(Sheet { pixels, palette })
    }

    /// 앉아 있는 모습에서 빈 가장자리를 잘라 낸 그림과 그 너비. 도감에 쓴다.
    pub fn sitting(&self) -> (Vec<u32>, usize) {
        let at = |x: usize, y: usize| self.palette[self.pixels[y * FRAME * FRAMES + 6 * FRAME + x] as usize];
        let columns: Vec<_> = (0..FRAME).filter(|&x| (0..FRAME).any(|y| at(x, y) != 0)).collect();
        let rows: Vec<_> = (0..FRAME).filter(|&y| (0..FRAME).any(|x| at(x, y) != 0)).collect();
        let (Some(&left), Some(&right)) = (columns.first(), columns.last()) else { return (vec![], 0) };
        let rows = rows[0]..=rows[rows.len() - 1];
        (rows.flat_map(|y| (left..=right).map(move |x| at(x, y))).collect(), right + 1 - left)
    }
}

/// 앉아 있는 프레임에서 얼굴만 잘라 한 변이 `size`인 그림(0xAARRGGBB)으로 줄인다. 트레이 아이콘에 쓴다.
/// Windows에 맡기면 가는 테두리가 끊어져 보여서 직접 평균을 낸다.
pub fn face(sheet: &Sheet, size: usize) -> Vec<u32> {
    const FACE: usize = 64;
    let at = |x: usize, y: usize| sheet.palette[sheet.pixels[y * FRAME * FRAMES + 6 * FRAME + x] as usize];
    let filled = |x: usize, y: usize| at(x, y) != 0;
    let top = (0..FRAME).find(|&y| (0..FRAME).any(|x| filled(x, y))).unwrap_or(0).min(FRAME - FACE);
    let right =
        (0..FRAME).rev().find(|&x| (0..FRAME).any(|y| filled(x, y))).unwrap_or(FRAME - 1).max(FACE - 1);
    let left = right + 1 - FACE;
    let average = |i: usize| {
        let (x, y) = (i % size * FACE, i / size * FACE);
        let (mut sum, mut count) = ([0u32; 3], 0);
        for k in 0..FACE * FACE {
            let p = at(left + (x + k % FACE) / size, top + (y + k / FACE) / size);
            // 투명한 곳의 색이 테두리에 섞이지 않게 뺀다
            if p != 0 {
                count += 1;
                for (c, s) in sum.iter_mut().enumerate() {
                    *s += p >> (16 - 8 * c) & 0xFF;
                }
            }
        }
        let [r, g, b] = sum.map(|s| s.checked_div(count).unwrap_or(0));
        (255 * count / (FACE * FACE) as u32) << 24 | r << 16 | g << 8 | b
    };
    (0..size * size).map(average).collect()
}

/// 화면에 보이는 것. 이전과 같으면 다시 그리지 않아도 된다.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Scene {
    pub frame: usize,
    pub belt: usize,
    pub time: String,
    pub bubble: bool,
    /// 위치와 크기를 바꿀 수 있다는 표시
    pub edit: bool,
    pub lang: Lang,
}

impl Scene {
    pub fn new(mood: Mood, step: usize, time: String, bubble: bool) -> Scene {
        let (frame, belt) = match mood {
            Mood::Run => (step % 4, step * 3 % 12),
            Mood::Walk => (4 + step / 3 % 2, step % 12),
            Mood::Sit => (6, 0),
            Mood::Sleep => (7, 0),
        };
        Scene { frame, belt, time, bubble, edit: false, lang: lang::now() }
    }
}

struct Canvas(Vec<u32>);

impl Canvas {
    fn rect(&mut self, x0: usize, y0: usize, x1: usize, y1: usize, c: u32) {
        for y in y0..y1.min(H) {
            self.0[y * W + x0..y * W + x1.min(W)].fill(c);
        }
    }

    /// 모서리를 한 칸씩 깎은 테두리 상자
    fn frame(&mut self, x0: usize, y0: usize, x1: usize, y1: usize, line: u32, fill: u32) {
        self.rect(x0 + 1, y0, x1 - 1, y1, line);
        self.rect(x0, y0 + 1, x1, y1 - 1, line);
        self.rect(x0 + 1, y0 + 1, x1 - 1, y1 - 1, fill);
    }

    /// 창 전체를 잡을 수 있게 옅게 칠하고, 점선 테두리와 모서리 손잡이를 그린다.
    fn edit(&mut self) {
        for p in self.0.iter_mut().filter(|p| **p == 0) {
            *p = 0x3006_1A19;
        }
        let dash = |i: usize| if (i / 4).is_multiple_of(2) { 0xFF1F_8A84 } else { 0xFFFF_FBF0 };
        for x in 0..W {
            (self.0[x], self.0[(H - 1) * W + x]) = (dash(x), dash(x));
        }
        for y in 0..H {
            (self.0[y * W], self.0[y * W + W - 1]) = (dash(y), dash(y));
        }
        for (x, y) in [(0, 0), (W - 9, 0), (0, H - 9), (W - 9, H - 9)] {
            self.rect(x, y, x + 9, y + 9, 0xFF1F_8A84);
            self.rect(x + 2, y + 2, x + 7, y + 7, 0xFFFF_FBF0);
        }
    }

    fn glyph(&mut self, x: usize, y: usize, rows: &[&str], zoom: usize, c: u32) {
        for (j, row) in rows.iter().enumerate() {
            for (i, _) in row.bytes().enumerate().filter(|(_, b)| *b == b'#') {
                self.rect(x + i * zoom, y + j * zoom, x + (i + 1) * zoom, y + (j + 1) * zoom, c);
            }
        }
    }
}

const O: [&str; 9] =
    ["..###..", ".#...#.", ".#...#.", ".#...#.", "..###..", "...#...", "...#...", "#######", "......."];
const NEUL: [&str; 9] =
    [".#.....", ".#####.", ".......", "#######", ".#####.", ".....#.", ".#####.", ".#.....", ".#####."];
const TODAY: [[&str; 7]; 5] = [
    ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#.."],
    [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
    ["####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####."],
    [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
    ["#...#", "#...#", ".#.#.", "..#..", "..#..", "..#..", "..#.."],
];
/// 일본어 `今日`와 중국어 `今天`
const JIN: [&str; 11] = [
    ".....#.....",
    "....#.#....",
    "...#...#...",
    "..#.....#..",
    ".#..###..#.",
    "#.........#",
    "..#######..",
    ".......#...",
    "......#....",
    ".....#.....",
    "....#......",
];
const RI: [&str; 10] = [
    "#######", "#.....#", "#.....#", "#.....#", "#######", "#.....#", "#.....#", "#.....#", "#.....#",
    "#######",
];
const TIAN: [&str; 11] = [
    ".#########.",
    ".....#.....",
    ".....#.....",
    ".....#.....",
    "###########",
    ".....#.....",
    "....#.#....",
    "....#.#....",
    "...#...#...",
    ".##.....##.",
    "#.........#",
];
const DIGITS: [[&str; 7]; 10] = [
    [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
    ["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###."],
    [".###.", "#...#", "....#", "..##.", ".#...", "#....", "#####"],
    [".###.", "#...#", "....#", "..##.", "....#", "#...#", ".###."],
    ["...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#."],
    ["#####", "#....", "####.", "....#", "....#", "#...#", ".###."],
    [".###.", "#....", "#....", "####.", "#...#", "#...#", ".###."],
    ["#####", "....#", "...#.", "...#.", "..#..", "..#..", "..#.."],
    [".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###."],
    [".###.", "#...#", "#...#", ".####", "....#", "....#", ".###."],
];
const COLON: [&str; 7] = [".", "#", ".", ".", ".", "#", "."];

/*
 * Fixed: 24DEC2026
 * Purpose: 정수배뿐 아니라 임의의 크기로 그리고, "오늘"을 화면 언어로 적음
 * Expected Effect: Pixel art keeps clean edges at every size from 75% to 400% in every language
 */
/// 그림을 너비 `w`, 높이 `h`에 맞춰 `out`에 쓴다.
pub fn draw(sheet: &Sheet, scene: &Scene, (w, h): (usize, usize), out: &mut [u32]) {
    let mut c = Canvas(vec![0; W * H]);

    // 손잡이 기둥과 계기판
    c.frame(133, 96, 139, FLOOR + 4, LINE, 0xFF8A_94A6);
    c.rect(134, 97, 135, FLOOR, 0xFFB9_C2D0);
    c.frame(122, 90, 146, 98, LINE, 0xFF5B_6578);
    c.rect(123, 91, 145, 93, 0xFF8A_94A6);
    c.rect(139, 94, 142, 96, 0xFFFF_7A59);

    // 벨트: 달리는 방향과 반대로 무늬가 흐른다
    c.frame(2, FLOOR, 150, FLOOR + 9, LINE, 0xFF2E_3340);
    c.rect(4, FLOOR + 1, 148, FLOOR + 3, 0xFF4A_5162);
    for i in 0..13 {
        let x = i * 12 + 12 - scene.belt;
        c.rect(x.clamp(4, 148), FLOOR + 1, (x + 3).clamp(4, 148), FLOOR + 3, 0xFF7B_8499);
    }

    // 몸체와 시간
    c.frame(6, FLOOR + 8, 146, H, LINE, 0xFF5B_6578);
    c.rect(7, FLOOR + 9, 145, FLOOR + 11, 0xFF8A_94A6);
    let digits = scene.time.bytes().map(|b| if b == b':' { 4 } else { 12 }).sum::<usize>() - 2;
    let label = match scene.lang {
        Lang::Korean => 22,
        Lang::English => 34,
        Lang::Japanese => 26,
        Lang::Chinese => 30,
    };
    let x = (W - (label + digits)) / 2;
    c.frame(x - 6, FLOOR + 12, x + label + digits + 6, H - 2, LINE, 0xFF16_2420);
    let (green, soft) = (0xFF9C_F0A8, 0xFF6F_B87C);
    match scene.lang {
        Lang::Korean => {
            c.glyph(x, FLOOR + 17, &O, 1, soft);
            c.glyph(x + 8, FLOOR + 17, &NEUL, 1, soft);
        }
        Lang::English => {
            for (i, letter) in TODAY.iter().enumerate() {
                c.glyph(x + i * 6, FLOOR + 18, letter, 1, soft);
            }
        }
        Lang::Japanese => {
            c.glyph(x, FLOOR + 16, &JIN, 1, soft);
            c.glyph(x + 12, FLOOR + 17, &RI, 1, soft);
        }
        Lang::Chinese => {
            c.glyph(x, FLOOR + 16, &JIN, 1, soft);
            c.glyph(x + 12, FLOOR + 16, &TIAN, 1, soft);
        }
    }
    let mut x = x + label;
    for b in scene.time.bytes() {
        match b {
            b'0'..=b'9' => c.glyph(x, FLOOR + 14, &DIGITS[(b - b'0') as usize], 2, green),
            _ => c.glyph(x, FLOOR + 14, &COLON, 2, green),
        }
        x += if b == b':' { 4 } else { 12 };
    }

    // 동물. 스프라이트의 바닥선은 120이다.
    let top = FLOOR + 1 - 120;
    for y in 0..FRAME {
        let row = &sheet.pixels[y * FRAME * FRAMES + scene.frame * FRAME..][..FRAME];
        for (x, &i) in row.iter().enumerate().filter(|(_, i)| **i != 0) {
            c.0[(y + top) * W + x] = sheet.palette[i as usize];
        }
    }
    if scene.bubble {
        let (x0, y0, x1, y1) = BUBBLE;
        c.frame(x0, y0, x1, y1, LINE, 0xFFFF_FBF0);
    }

    if scene.edit {
        c.edit();
    }
    stretch(&c.0, (w, h), out);
}

/// 정수배면 픽셀이 그대로 커지고, 아니면 픽셀이 만나는 곳만 이웃한 색과 섞인다.
/// 알파를 곱해 둔 색을 섞으므로 테두리에 다른 색이 끼지 않는다.
fn stretch(from: &[u32], (w, h): (usize, usize), out: &mut [u32]) {
    let columns: Vec<Cover> = (0..w).map(|x| Cover::new(x, W, w)).collect();
    let mut line = [0; W];
    let mut before = None;
    for y in 0..h {
        let row = Cover::new(y, H, h);
        if before.replace(row) == Some(row) {
            out.copy_within((y - 1) * w..y * w, y * w);
            continue;
        }
        for (x, p) in line.iter_mut().enumerate() {
            *p = row.mix(H, |y| from[y * W + x]);
        }
        for (p, column) in out[y * w..].iter_mut().zip(&columns) {
            *p = column.mix(W, |x| line[x]);
        }
    }
}

/// 결과의 한 칸이 덮는 원본의 칸. `shape::MIN`보다 줄이지 않으므로 많아야 두 칸이다.
#[derive(Clone, Copy, PartialEq)]
struct Cover {
    first: usize,
    last: usize,
    /// 원본 전체 길이를 단위로 잰 첫 칸의 몫
    share: u32,
}

impl Cover {
    fn new(i: usize, from: usize, to: usize) -> Cover {
        let (start, end) = (i * from, (i + 1) * from);
        let (first, last) = (start / to, (end - 1) / to);
        debug_assert!(last <= first + 1);
        Cover { first, last, share: (end.min((first + 1) * to) - start) as u32 }
    }

    fn mix(self, total: usize, color: impl Fn(usize) -> u32) -> u32 {
        let (a, b) = (color(self.first), color(self.last));
        // 대부분 같은 색끼리 만난다
        if a == b {
            return a;
        }
        let total = total as u32;
        let part = |shift: u32| {
            let (a, b) = (a >> shift & 0xFF, b >> shift & 0xFF);
            ((a * self.share + b * (total - self.share)) / total) << shift
        };
        part(24) | part(16) | part(8) | part(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DOG: &[u8] = include_bytes!("../art/characters/dog/sprites.png");

    #[test]
    fn all_characters_load() {
        for name in ["dog", "rabbit", "pig", "chicken", "cow"] {
            let png = std::fs::read(format!("art/characters/{name}/sprites.png")).unwrap();
            assert!(Sheet::from_png(&png).is_ok(), "{name}");
        }
        assert!(Sheet::from_png(b"not a png").is_err());
        assert!(Sheet::from_png(&std::fs::read("art/characters/dog/turnaround.png").unwrap()).is_err());
    }

    /// 줄여도 테두리에 그림에 없는 색(투명한 곳의 검정)이 섞이지 않아야 한다.
    #[test]
    fn small_icons_have_clean_edges() {
        let bright = |p: u32| p.to_be_bytes()[1..].iter().map(|&c| c as u32).sum::<u32>();
        let sheet = Sheet::from_png(&std::fs::read("art/characters/rabbit/sprites.png").unwrap()).unwrap();
        let darkest = sheet.palette[1..].iter().map(|&p| bright(p)).min().unwrap();
        let cover = |icon: &[u32]| icon.iter().map(|p| p >> 24).sum::<u32>() / icon.len() as u32;
        let icons = [16, 24, 32].map(|size| (size, face(&sheet, size)));
        for (size, icon) in &icons {
            assert_eq!(icon.len(), size * size);
            assert!(icon.iter().filter(|p| *p >> 24 != 0).all(|&p| bright(p) + 3 >= darkest));
            assert!(cover(icon).abs_diff(cover(&icons[0].1)) <= 1);
        }
    }

    /// 정수배는 픽셀이 그대로 커지고, 중간 크기도 알파보다 밝은 색(번진 테두리)이 없어야 한다.
    #[test]
    fn every_size_is_clean() {
        let sheet = Sheet::from_png(DOG).unwrap();
        let scene = Scene::new(Mood::Run, 1, "3:42".into(), true);
        let mut one = vec![0u32; W * H];
        draw(&sheet, &scene, (W, H), &mut one);
        for percent in (75..=400).step_by(25) {
            let (w, h) = (W * percent / 100, H * percent / 100);
            let mut out = vec![0u32; w * h];
            draw(&sheet, &scene, (w, h), &mut out);
            for (i, p) in out.iter().enumerate() {
                let [a, r, g, b] = p.to_be_bytes();
                assert!(r.max(g).max(b) <= a, "{percent}% {i}");
                if percent % 100 == 0 {
                    assert_eq!(*p, one[i / w * 100 / percent * W + i % w * 100 / percent], "{percent}% {i}");
                }
            }
            let cover = |s: &[u32]| s.iter().map(|p| (p >> 24) as u64).sum::<u64>() * 1000 / s.len() as u64;
            assert!(cover(&out).abs_diff(cover(&one)) <= 1000, "{percent}%");
        }
    }

    /// 모든 상태를 그려 `target/scenes.png`로 저장한다. 눈으로 확인할 때 쓴다.
    #[test]
    fn draws_every_mood() {
        let sheet = Sheet::from_png(DOG).unwrap();
        let moods = [
            (Mood::Run, 1, "3:42", false),
            (Mood::Walk, 4, "0:07", true),
            (Mood::Sit, 0, "12:58", false),
            (Mood::Sleep, 0, "106:09", true),
        ];
        let (w, h) = (W * 2, H * 2);
        let mut all = vec![0u8; w * moods.len() * h * 4];
        for (n, (mood, step, time, bubble)) in moods.into_iter().enumerate() {
            let mut out = vec![0u32; w * h];
            let scene = Scene { lang: Lang::ALL[n], ..Scene::new(mood, step, time.into(), bubble) };
            draw(&sheet, &scene, (w, h), &mut out);
            assert!(out.iter().all(|p| matches!(p >> 24, 0 | 255)));
            for (i, p) in out.iter().enumerate() {
                let at = (i / w * w * moods.len() + n * w + i % w) * 4;
                let bg = if n % 2 == 0 { 0xFFF3_F3F3u32 } else { 0xFF20_2024 };
                let [_, r, g, b] = if *p == 0 { bg } else { *p }.to_be_bytes();
                all[at..at + 4].copy_from_slice(&[r, g, b, 255]);
            }
        }
        let file = std::fs::File::create("target/scenes.png").unwrap();
        let mut e = png::Encoder::new(file, (w * moods.len()) as u32, h as u32);
        e.set_color(png::ColorType::Rgba);
        e.write_header().unwrap().write_image_data(&all).unwrap();
    }
}
