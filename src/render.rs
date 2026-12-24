//! 러닝머신과 동물을 그린다. 색은 0xAARRGGBB이고 알파는 0 또는 255뿐이다.

use crate::tracker::Mood;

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
            return Err(format!("{}x{} 8비트 RGBA PNG가 아닙니다", FRAME * FRAMES, FRAME));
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
            pixels.push(u8::try_from(i).map_err(|_| "색이 255개를 넘습니다")?);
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
}

impl Scene {
    pub fn new(mood: Mood, step: usize, time: String, bubble: bool) -> Scene {
        let (frame, belt) = match mood {
            Mood::Run => (step % 4, step * 3 % 12),
            Mood::Walk => (4 + step / 3 % 2, step % 12),
            Mood::Sit => (6, 0),
            Mood::Sleep => (7, 0),
        };
        Scene { frame, belt, time, bubble }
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

/// 그림을 `scale`배로 키워 `out`에 쓴다. `out`은 `W*scale` x `H*scale` 크기여야 한다.
pub fn draw(sheet: &Sheet, scene: &Scene, scale: usize, out: &mut [u32]) {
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
    let x = (W - (22 + digits)) / 2;
    c.frame(x - 6, FLOOR + 12, x + 22 + digits + 6, H - 2, LINE, 0xFF16_2420);
    let green = 0xFF9C_F0A8;
    c.glyph(x, FLOOR + 17, &O, 1, 0xFF6F_B87C);
    c.glyph(x + 8, FLOOR + 17, &NEUL, 1, 0xFF6F_B87C);
    let mut x = x + 22;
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

    for (y, row) in out.chunks_exact_mut(W * scale).enumerate() {
        let src = &c.0[y / scale * W..][..W];
        for (x, p) in row.iter_mut().enumerate() {
            *p = src[x / scale];
        }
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

    /// 모든 상태를 그려 `target/scenes.png`로 저장한다. 눈으로 확인할 때 쓴다.
    #[test]
    fn draws_every_mood() {
        let sheet = Sheet::from_png(DOG).unwrap();
        let moods = [
            (Mood::Run, 1, "3:42", false),
            (Mood::Walk, 4, "0:07", true),
            (Mood::Sit, 0, "12:58", false),
            (Mood::Sleep, 0, "6:09", false),
        ];
        let (w, h) = (W * 2, H * 2);
        let mut all = vec![0u8; w * moods.len() * h * 4];
        for (n, (mood, step, time, bubble)) in moods.into_iter().enumerate() {
            let mut out = vec![0u32; w * h];
            draw(&sheet, &Scene::new(mood, step, time.into(), bubble), 2, &mut out);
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
