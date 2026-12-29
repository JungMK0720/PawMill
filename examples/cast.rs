/*
 * Date: 25DEC2026
 * Author: Jung Minkyu
 * Purpose: README 맨 위의 움직이는 그림 만들기
 *
 * 사용법: cargo run --example cast
 * 언어마다 하나씩 docs/cast.png(한국어), docs/cast.en.png 등을 만든다. 움직이는 PNG다.
 */

use pawmill::{
    friends::FRIENDS,
    lang::{self, Lang},
    render::{draw, Paint, Scene, H, W},
    tracker::Mood,
    workout::Workout,
};

/// 모든 동물이 저마다 다른 운동을 한다. 한 줄에 `COLUMNS`마리씩 놓는다.
const CAST: [(&str, Workout, &str); 14] = [
    ("dog", Workout::Treadmill, "3:42"),
    ("rabbit", Workout::Hike, "0:58"),
    ("pig", Workout::Bike, "6:05"),
    ("chicken", Workout::Stairs, "1:27"),
    ("monkey", Workout::PullUp, "4:10"),
    ("tiger", Workout::Deadlift, "2:36"),
    ("maltese", Workout::HulaHoop, "5:20"),
    ("poodle", Workout::JumpRope, "0:35"),
    ("sheep", Workout::PushUp, "2:18"),
    ("horse", Workout::Rowing, "4:46"),
    ("cow", Workout::BenchPress, "7:30"),
    ("rat", Workout::Dumbbell, "1:09"),
    ("snake", Workout::Squat, "3:15"),
    ("dragon", Workout::Boxing, "8:02"),
];
const COLUMNS: usize = 7;
/// 모든 운동이 처음 장면으로 돌아오는 길이
const FRAMES: usize = 48;
/// 장면 위에서 잘라 낼 빈 자리와 둘레 여백. 턱걸이는 머리가 꼭대기 가까이 올라간다.
const TOP: usize = 4;
const EDGE: usize = 12;
const SIZE: (usize, usize) = (COLUMNS * W + 2 * EDGE, CAST.len() / COLUMNS * (H - TOP + EDGE));
const BACK: u32 = 0xFFFF_FBF0;
/// 색마다 이만큼까지 다른 두 색은 하나로 합친다. 팔레트에는 256색까지만 들어간다.
const ALIKE: u8 = 4;

fn alike(a: u32, b: u32) -> bool {
    a.to_be_bytes().into_iter().zip(b.to_be_bytes()).all(|(a, b)| a.abs_diff(b) <= ALIKE)
}

/*
 * Fixed: 30DEC2026
 * Purpose: 여섯 마리만 보이던 그림을 두 줄로 넓혀 모든 동물과 운동을 하나씩 보여줌
 * Expected Effect: The README shows every friend and every workout at a glance
 */
fn frame(sheets: &[pawmill::render::Sheet], step: usize) -> Vec<u32> {
    let mut all = vec![BACK; SIZE.0 * SIZE.1];
    for (i, ((_, workout, time), sheet)) in CAST.into_iter().zip(sheets).enumerate() {
        let mut out = vec![0; W * H];
        let scene = Scene::new(workout, Mood::Run, step, time.into(), false);
        draw(sheet, &scene, &Paint::default(), (W, H), &mut out);
        let (left, top) = (EDGE + i % COLUMNS * W, i / COLUMNS * (H - TOP + EDGE));
        for (y, row) in out.chunks(W).skip(TOP).enumerate() {
            for (x, &color) in row.iter().enumerate().filter(|p| *p.1 != 0) {
                all[(top + y) * SIZE.0 + left + x] = color;
            }
        }
    }
    all
}

fn main() {
    let sheets: Vec<_> = CAST
        .iter()
        .map(|(id, workout, _)| FRIENDS.iter().find(|f| f.id == *id).unwrap().sheet(*workout).unwrap())
        .collect();
    for (lang, path) in [(Lang::Korean, "docs/cast.png"), (Lang::English, "docs/cast.en.png")] {
        lang::set(lang);
        // 0번은 앞 장면에서 바뀌지 않은 자리다. 그 자리를 비워 두면 파일이 훨씬 작다
        let (mut palette, mut frames, mut before) = (vec![0], vec![], vec![0; SIZE.0 * SIZE.1]);
        for step in 0..FRAMES {
            let now = frame(&sheets, step);
            let mut index = |(&color, &old): (&u32, &u32)| {
                if color == old {
                    return 0;
                }
                let at = palette.iter().position(|&p| alike(p, color)).unwrap_or_else(|| {
                    palette.push(color);
                    palette.len() - 1
                });
                u8::try_from(at).unwrap()
            };
            frames.push(now.iter().zip(&before).map(&mut index).collect::<Vec<_>>());
            before = now;
        }
        let file = std::fs::File::create(path).unwrap();
        let mut encoder = png::Encoder::new(file, SIZE.0 as u32, SIZE.1 as u32);
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_palette(palette.iter().flat_map(|c| c.to_be_bytes()[1..].to_vec()).collect::<Vec<_>>());
        encoder.set_trns(&[0][..]);
        encoder.set_compression(png::Compression::Best);
        encoder.set_filter(png::FilterType::NoFilter);
        encoder.set_animated(FRAMES as u32, 0).unwrap();
        encoder.set_frame_delay(1, 8).unwrap();
        let mut writer = encoder.write_header().unwrap();
        for (n, frame) in frames.iter().enumerate() {
            if n == 1 {
                writer.set_blend_op(png::BlendOp::Over).unwrap();
            }
            writer.write_image_data(frame).unwrap();
        }
    }
}
