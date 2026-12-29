/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 러닝머신과 동물 그리기
 *
 * 색은 0xAARRGGBB이고, 반투명한 곳은 알파를 곱해 둔 색이다.
 */

use crate::{
    gear,
    lang::{self, Lang},
    tr,
    tracker::Mood,
    trf,
    workout::Workout,
};

/// 확대하기 전 그림 크기
pub const W: usize = 152;
pub const H: usize = 192;
/// 말풍선이 들어가는 자리 (왼쪽, 위, 오른쪽, 아래)
pub const BUBBLE: (usize, usize, usize, usize) = (4, 0, 148, 34);

const FRAME: usize = 128;
/// 시트에서 쉬는 모습이 놓이는 칸. 그 앞의 네 칸은 운동하는 모습이다.
const SIT: usize = 4;
const SLEEP: usize = 5;
/// 러닝머신 시트에만 있는 걷는 모습 두 칸
const WALK: usize = 6;
pub(crate) const FLOOR: i32 = 160;
pub(crate) const LINE: u32 = 0xFF3A_2430;

/*
 * Fixed: 24DEC2026
 * Purpose: 운동마다 필요한 칸만 모아서 들고 있게 하고, 색 번호를 쓰는 PNG도 읽음
 * Expected Effect: Adding workouts does not raise memory use, and the images inside the app get smaller
 */
/// 색 번호로 바꿔 둔 스프라이트. 원본의 1/4 크기만 차지한다.
pub struct Sheet {
    /// 128x128 칸을 차례로 이어 붙인 것
    pixels: Vec<u8>,
    palette: Vec<u32>,
}

impl Sheet {
    /// 1024x128 PNG를 읽는다. 달리기 4칸, 걷기 2칸, 앉기, 잠자기 순서다. 규격이 다르면 이유를 돌려준다.
    pub fn from_png(data: &[u8]) -> Result<Sheet, String> {
        let mut sheet = Sheet { pixels: vec![], palette: vec![0] };
        sheet.add(data, (8, 1), 0, (0..4).chain(6..8).chain(4..6))?;
        Ok(sheet)
    }

    /*
     * Fixed: 30DEC2026
     * Purpose: 나중에 더해진 운동이 없는 옛 그림도 읽음
     * Expected Effect: Workout art drawn for an older version keeps working after new workouts arrive
     */
    /// 운동 그림에서 한 줄(4칸)을, 기본 그림에서 쉬는 모습을 가져온다. 위쪽 줄만 있는 그림도 된다.
    pub fn with_workout(base: &[u8], workouts: &[u8], row: usize) -> Result<Sheet, String> {
        let mut sheet = Sheet { pixels: vec![], palette: vec![0] };
        let rows = match rows(workouts) {
            n if (row + 1..Workout::ALL.len()).contains(&n) => n,
            _ => Workout::ALL.len() - 1,
        };
        sheet.add(workouts, (4, rows), row, 0..4)?;
        sheet.add(base, (8, 1), 0, 6..8)?;
        Ok(sheet)
    }

    /*
     * Fixed: 30DEC2026
     * Purpose: 그림 전체를 풀지 않고 필요한 줄까지만 읽으며 그 줄만 남김
     * Expected Effect: Changing workouts needs a fifth of the memory it used to, however many workouts there are
     */
    /// 가로와 세로의 칸 수가 `grid`인 PNG의 `row`번째 줄에서 `cells`번째 칸들을 뒤에 붙인다.
    fn add(
        &mut self,
        data: &[u8],
        grid: (usize, usize),
        row: usize,
        cells: impl Iterator<Item = usize>,
    ) -> Result<(), String> {
        let mut decoder = png::Decoder::new(data);
        // 색 번호를 쓰는 PNG도 받는다
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
        let size = (reader.info().width as usize, reader.info().height as usize);
        let (w, h) = (grid.0 * FRAME, grid.1 * FRAME);
        if size != (w, h) || reader.output_color_type() != (png::ColorType::Rgba, png::BitDepth::Eight) {
            return Err(trf!("{}x{} 8비트 RGBA PNG가 아닙니다", "Not a {}x{} 8-bit RGBA PNG", w, h));
        }
        let mut image = Vec::with_capacity(w * FRAME * 4);
        if reader.info().interlaced {
            // 띄엄띄엄 저장한 PNG는 한꺼번에 풀어야 한다
            let mut all = vec![0; reader.output_buffer_size()];
            reader.next_frame(&mut all).map_err(|e| e.to_string())?;
            image.extend_from_slice(&all[row * FRAME * w * 4..][..FRAME * w * 4]);
        } else {
            for y in 0..(row + 1) * FRAME {
                let line = reader.next_row().map_err(|e| e.to_string())?.ok_or("PNG")?;
                if y >= row * FRAME {
                    image.extend_from_slice(line.data());
                }
            }
        }
        let image = image.as_chunks::<4>().0;
        for cell in cells {
            for y in 0..FRAME {
                for &[r, g, b, a] in &image[y * w + cell * FRAME..][..FRAME] {
                    let color = if a < 128 { 0 } else { u32::from_be_bytes([255, r, g, b]) };
                    let i = self.palette.iter().position(|&x| x == color).unwrap_or_else(|| {
                        self.palette.push(color);
                        self.palette.len() - 1
                    });
                    let i =
                        u8::try_from(i).map_err(|_| tr!("색이 255개를 넘습니다", "More than 255 colors"))?;
                    self.pixels.push(i);
                }
            }
        }
        Ok(())
    }

    fn at(&self, cell: usize, x: usize, y: usize) -> u32 {
        self.palette[self.pixels[(cell * FRAME + y) * FRAME + x] as usize]
    }

    /// 앉아 있는 모습에서 빈 가장자리를 잘라 낸 그림과 그 너비. 도감에 쓴다.
    pub fn sitting(&self) -> (Vec<u32>, usize) {
        let at = |x: usize, y: usize| self.at(SIT, x, y);
        let columns: Vec<_> = (0..FRAME).filter(|&x| (0..FRAME).any(|y| at(x, y) != 0)).collect();
        let rows: Vec<_> = (0..FRAME).filter(|&y| (0..FRAME).any(|x| at(x, y) != 0)).collect();
        let (Some(&left), Some(&right)) = (columns.first(), columns.last()) else { return (vec![], 0) };
        let rows = rows[0]..=rows[rows.len() - 1];
        (rows.flat_map(|y| (left..=right).map(move |x| at(x, y))).collect(), right + 1 - left)
    }
}

/// 운동 그림에 몇 줄이 들어 있는지. 파일 머리말만 읽는다.
pub fn rows(png: &[u8]) -> usize {
    let height = png.get(20..24).map_or(0, |h| u32::from_be_bytes([h[0], h[1], h[2], h[3]]));
    height as usize / FRAME
}

/// 앉아 있는 프레임에서 얼굴만 잘라 한 변이 `size`인 그림(0xAARRGGBB)으로 줄인다. 트레이 아이콘에 쓴다.
/// Windows에 맡기면 가는 테두리가 끊어져 보여서 직접 평균을 낸다.
pub fn face(sheet: &Sheet, size: usize) -> Vec<u32> {
    const FACE: usize = 64;
    let at = |x: usize, y: usize| sheet.at(SIT, x, y);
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

/*
 * Fixed: 24DEC2026
 * Purpose: 러닝머신 벨트만 있던 자리에 운동 종류와 기구의 움직임을 함께 담음
 * Expected Effect: Every workout moves in step with its equipment, and nothing is redrawn while nothing changes
 */
/// 화면에 보이는 것. 이전과 같으면 다시 그리지 않아도 된다.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Scene {
    pub workout: Workout,
    /// 시트에서 몇 번째 칸인지
    pub frame: usize,
    /// 기구가 움직인 정도
    pub phase: usize,
    pub time: String,
    pub bubble: bool,
    /// 위치와 크기를 바꿀 수 있다는 표시
    pub edit: bool,
    pub lang: Lang,
}

impl Scene {
    pub fn new(workout: Workout, mood: Mood, step: usize, time: String, bubble: bool) -> Scene {
        let (frame, phase) = match mood {
            Mood::Run => motion(workout, true, step),
            Mood::Walk => motion(workout, false, step),
            Mood::Sit => (SIT, 0),
            Mood::Sleep => (SLEEP, 0),
        };
        Scene { workout, frame, phase, time, bubble, edit: false, lang: lang::now() }
    }
}

/// 동물 없이 기구만 그린 128x128 그림. 운동하는 모습의 `frame`번째 칸을 이 위에 그리면 자리가 맞는다.
pub fn guide(workout: Workout, frame: usize) -> Vec<u32> {
    // 그 칸이 처음 나오는 때
    let step = (0..).find(|&s| motion(workout, true, s).0 == frame % 4).unwrap_or(0);
    let mut c = Canvas(vec![0; W * H]);
    gear::draw(&mut c, &Paint::default(), workout, motion(workout, true, step).1, false);
    let (left, top) = gear::place(workout, frame);
    let (left, top) = (left as usize, top as usize);
    (top..top + FRAME).flat_map(|y| c.0[y * W + left..][..FRAME].to_vec()).collect()
}

/*
 * Fixed: 30DEC2026
 * Purpose: 새 운동마다 장면의 순서와 빠르기를 정함
 * Expected Effect: Each new workout moves at a natural pace together with its equipment
 */
/*
 * Fixed: 25DEC2026
 * Purpose: 등산 풍경이 끊기지 않게 반복하고, 계단은 장면이 바뀔 때만 내려오게 함
 * Expected Effect: Feet stay on the ground and on the steps while the animal moves
 */
/// 움직이는 동안의 그림과 기구. `run`이 아니면 같은 동작을 느리게 한다.
fn motion(workout: Workout, run: bool, step: usize) -> (usize, usize) {
    /// 한 번 들었다 내리는 동안의 높이
    const REP: [usize; 16] = [0, 0, 0, 1, 2, 3, 3, 3, 3, 3, 2, 1, 0, 0, 0, 0];
    /// 멈추지 않고 이어 하는 동안
    const BEAT: [usize; 8] = [0, 0, 1, 2, 3, 3, 2, 1];
    /// 노를 한 번 당기고 돌아오는 동안. 당길 때가 더 빠르다.
    const STROKE: [usize; 12] = [0, 0, 1, 2, 3, 3, 3, 2, 2, 1, 1, 0];
    let slow = |n: usize| if run { step } else { step / n };
    // 장면마다 기구의 자리가 정해져 있다
    let same = |i: usize| (i, i);
    match workout {
        Workout::Treadmill if run => (step % 4, step * 3 % 12),
        Workout::Treadmill => (WALK + step / 3 % 2, step % 12),
        // 두 걸음에 비탈 48칸
        Workout::Hike => (slow(2) / 2 % 4, slow(2) % 12),
        Workout::Bike => (slow(3) % 4, slow(3) % 12),
        // 두 장면에 계단 하나. 장면이 바뀔 때만 내려와야 발이 계단에서 떨어지지 않는다.
        Workout::Stairs => {
            let scene = step / if run { 2 } else { 6 };
            (scene % 4, scene % 2 * 6)
        }
        Workout::PullUp | Workout::Deadlift | Workout::Squat | Workout::BenchPress => same(REP[slow(2) % 16]),
        Workout::PushUp | Workout::Dumbbell => same(BEAT[slow(2) % 8]),
        Workout::Rowing => same(STROKE[slow(2) % 12]),
        Workout::JumpRope => same(slow(3) % 4),
        Workout::HulaHoop => same(slow(3) % 4),
        // 두 칸마다 장면이 바뀌고 샌드백은 칸마다 흔들린다
        Workout::Boxing => (slow(2) / 2 % 4, slow(2) % 8),
    }
}

/// 운동 기구와 시간판의 색
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paint {
    /// 기구의 쇠. 보통, 밝은 곳, 어두운 곳.
    pub metal: u32,
    pub light: u32,
    pub dark: u32,
    /// 눈에 띄는 색
    pub point: u32,
    /// 벨트와 고무. 바탕, 윤기, 무늬.
    pub belt: u32,
    pub shine: u32,
    pub mark: u32,
    /// 시간판의 바탕, 숫자, 글자
    pub screen: u32,
    pub digit: u32,
    pub label: u32,
    /// 등산길의 나무, 풀, 흙
    pub leaf: u32,
    pub grass: u32,
    pub soil: u32,
    pub bubble: u32,
}

impl Default for Paint {
    fn default() -> Paint {
        Paint {
            metal: 0xFF8A_94A6,
            light: 0xFFB9_C2D0,
            dark: 0xFF5B_6578,
            point: 0xFFFF_7A59,
            belt: 0xFF2E_3340,
            shine: 0xFF4A_5162,
            mark: 0xFF7B_8499,
            screen: 0xFF16_2420,
            digit: 0xFF9C_F0A8,
            label: 0xFF6F_B87C,
            leaf: 0xFF3F_8F6B,
            grass: 0xFF7C_B66A,
            soil: 0xFF9A_7558,
            bubble: 0xFFFF_FBF0,
        }
    }
}

pub(crate) struct Canvas(Vec<u32>);

/// 좌표가 그림 밖으로 나가면 잘라 낸다.
impl Canvas {
    pub fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
        let (x0, x1) = (x0.max(0) as usize, x1.clamp(0, W as i32) as usize);
        for y in y0.max(0) as usize..y1.clamp(0, H as i32) as usize {
            if x0 < x1 {
                self.0[y * W + x0..y * W + x1].fill(c);
            }
        }
    }

    /// 모서리를 한 칸씩 깎은 테두리 상자
    pub fn frame(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, line: u32, fill: u32) {
        self.rect(x0 + 1, y0, x1 - 1, y1, line);
        self.rect(x0, y0 + 1, x1, y1 - 1, line);
        self.rect(x0 + 1, y0 + 1, x1 - 1, y1 - 1, fill);
    }

    /// 두께가 `t`인 선
    pub fn line(&mut self, a: (i32, i32), b: (i32, i32), t: i32, c: u32) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n {
            let at = |from: i32, d: i32| from + (2 * d * i + n).div_euclid(2 * n) - t / 2;
            let (x, y) = (at(a.0, dx), at(a.1, dy));
            self.rect(x, y, x + t, y + t, c);
        }
    }

    /// 반지름이 `inner`보다 크고 `outer`까지인 고리
    pub fn ring(&mut self, (cx, cy): (i32, i32), outer: i32, inner: i32, c: u32) {
        let far = |r: i32| (2 * r + 1).pow(2);
        for y in -outer..=outer {
            for x in -outer..=outer {
                let d = 4 * (x * x + y * y);
                if d <= far(outer) && (inner == 0 || d > far(inner)) {
                    self.rect(cx + x, cy + y, cx + x + 1, cy + y + 1, c);
                }
            }
        }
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
        let (w, h) = (W as i32, H as i32);
        for (x, y) in [(0, 0), (w - 9, 0), (0, h - 9), (w - 9, h - 9)] {
            self.rect(x, y, x + 9, y + 9, 0xFF1F_8A84);
            self.rect(x + 2, y + 2, x + 7, y + 7, 0xFFFF_FBF0);
        }
    }

    fn glyph(&mut self, x: i32, y: i32, rows: &[&str], zoom: i32, c: u32) {
        for (y, row) in (y..).step_by(zoom as usize).zip(rows) {
            for (x, dot) in (x..).step_by(zoom as usize).zip(row.bytes()) {
                if dot == b'#' {
                    self.rect(x, y, x + zoom, y + zoom, c);
                }
            }
        }
    }

    fn sprite(&mut self, sheet: &Sheet, cell: usize, (left, top): (i32, i32)) {
        for y in 0..FRAME {
            for x in 0..FRAME {
                let color = sheet.at(cell, x, y);
                if color != 0 {
                    let (x, y) = (left + x as i32, top + y as i32);
                    self.rect(x, y, x + 1, y + 1, color);
                }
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
 * Purpose: 정수배뿐 아니라 임의의 크기로 그리고, 러닝머신 말고 다른 운동 기구도 그리고, "오늘"을 화면 언어로 적음
 * Expected Effect: Pixel art keeps clean edges at every size from 75% to 400% for every workout and language
 */
/// 그림을 너비 `w`, 높이 `h`에 맞춰 `out`에 쓴다.
pub fn draw(sheet: &Sheet, scene: &Scene, p: &Paint, (w, h): (usize, usize), out: &mut [u32]) {
    let mut c = Canvas(vec![0; W * H]);
    let rest = matches!(scene.frame, SIT | SLEEP);
    gear::draw(&mut c, p, scene.workout, scene.phase, rest);

    // 몸체와 시간
    c.frame(6, FLOOR + 8, 146, H as i32, LINE, p.dark);
    c.rect(7, FLOOR + 9, 145, FLOOR + 11, p.metal);
    let digits = scene.time.bytes().map(|b| if b == b':' { 4 } else { 12 }).sum::<i32>() - 2;
    let label = match scene.lang {
        Lang::Korean => 22,
        Lang::English => 34,
        Lang::Japanese => 26,
        Lang::Chinese => 30,
    };
    let x = (W as i32 - (label + digits)) / 2;
    c.frame(x - 6, FLOOR + 12, x + label + digits + 6, H as i32 - 2, LINE, p.screen);
    match scene.lang {
        Lang::Korean => {
            c.glyph(x, FLOOR + 17, &O, 1, p.label);
            c.glyph(x + 8, FLOOR + 17, &NEUL, 1, p.label);
        }
        Lang::English => {
            for (x, letter) in (x..).step_by(6).zip(&TODAY) {
                c.glyph(x, FLOOR + 18, letter, 1, p.label);
            }
        }
        Lang::Japanese => {
            c.glyph(x, FLOOR + 16, &JIN, 1, p.label);
            c.glyph(x + 12, FLOOR + 17, &RI, 1, p.label);
        }
        Lang::Chinese => {
            c.glyph(x, FLOOR + 16, &JIN, 1, p.label);
            c.glyph(x + 12, FLOOR + 16, &TIAN, 1, p.label);
        }
    }
    let mut x = x + label;
    for b in scene.time.bytes() {
        match b {
            b'0'..=b'9' => c.glyph(x, FLOOR + 14, &DIGITS[(b - b'0') as usize], 2, p.digit),
            _ => c.glyph(x, FLOOR + 14, &COLON, 2, p.digit),
        }
        x += if b == b':' { 4 } else { 12 };
    }

    let seat = if rest { Workout::Treadmill } else { scene.workout };
    c.sprite(sheet, scene.frame, gear::place(seat, scene.frame));
    if scene.bubble {
        let (x0, y0, x1, y1) = BUBBLE;
        c.frame(x0 as i32, y0 as i32, x1 as i32, y1 as i32, LINE, p.bubble);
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
    fn reads_only_the_right_shape() {
        assert!(Sheet::from_png(DOG).is_ok());
        assert!(Sheet::from_png(b"not a png").is_err());
        assert!(Sheet::from_png(&std::fs::read("art/characters/dog/turnaround.png").unwrap()).is_err());
    }

    /// 새 운동이 생기기 전에 그린 그림도 있는 줄까지는 그대로 쓴다.
    #[test]
    fn older_workout_art_still_works() {
        let all = include_bytes!("../art/characters/dog/workouts.png");
        let mut decoder = png::Decoder::new(&all[..]);
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().unwrap();
        let mut image = vec![0; reader.output_buffer_size()];
        reader.next_frame(&mut image).unwrap();
        let mut old = vec![];
        let mut e = png::Encoder::new(&mut old, 512, 5 * 128);
        e.set_color(png::ColorType::Rgba);
        e.write_header().unwrap().write_image_data(&image[..512 * 5 * 128 * 4]).unwrap();
        assert_eq!((rows(all), rows(&old), rows(b"not a png")), (Workout::ALL.len() - 1, 5, 0));
        for row in 0..rows(all) {
            let (new, old) = (Sheet::with_workout(DOG, all, row), Sheet::with_workout(DOG, &old, row));
            assert_eq!((new.is_ok(), old.is_ok()), (true, row < 5));
            if let (Ok(new), Ok(old)) = (new, old) {
                assert!(new.pixels == old.pixels && new.palette == old.palette);
            }
        }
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
        let scene = Scene::new(Workout::Treadmill, Mood::Run, 1, "3:42".into(), true);
        let mut one = vec![0u32; W * H];
        draw(&sheet, &scene, &Paint::default(), (W, H), &mut one);
        for percent in (75..=400).step_by(25) {
            let (w, h) = (W * percent / 100, H * percent / 100);
            let mut out = vec![0u32; w * h];
            draw(&sheet, &scene, &Paint::default(), (w, h), &mut out);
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

    /// 나무는 조금씩 뒤로 흘러야 한다. 갑자기 나타나거나 사라지면 안 된다.
    #[test]
    fn trees_never_pop() {
        let p = Paint::default();
        let leaves = |step| {
            let mut c = Canvas(vec![0; W * H]);
            gear::draw(&mut c, &p, Workout::Hike, motion(Workout::Hike, true, step).1, false);
            c.0.iter().filter(|&&color| color == p.leaf).count()
        };
        let seen: Vec<_> = (0..60).map(leaves).collect();
        assert!(seen.windows(2).all(|s| s[0].abs_diff(s[1]) < 100), "{seen:?}");
    }

    /// 풍경의 양쪽 끝에는 테두리가 없다. 나무가 드나들 때 잎 조각이나 점만 공중에 떠 있으면 안 된다.
    #[test]
    fn no_leaf_scraps_at_the_edge() {
        let p = Paint::default();
        for step in 0..24 {
            let mut c = Canvas(vec![0; W * H]);
            gear::draw(&mut c, &p, Workout::Hike, motion(Workout::Hike, true, step).1, false);
            let leaves =
                |x: std::ops::Range<usize>| c.0.chunks(W).any(|row| row[x.clone()].contains(&p.leaf));
            assert!(!leaves(2..8) || leaves(8..14), "{step}");
            assert!(!c.0.chunks(W).any(|row| row[148..150] == [0, LINE]), "{step}");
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
            let scene = Scene {
                lang: Lang::ALL[n],
                ..Scene::new(Workout::Treadmill, mood, step, time.into(), bubble)
            };
            draw(&sheet, &scene, &Paint::default(), (w, h), &mut out);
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
