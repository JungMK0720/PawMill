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

const CAST: [(&str, Workout, &str); 6] = [
    ("dog", Workout::Treadmill, "3:42"),
    ("rabbit", Workout::Hike, "0:58"),
    ("pig", Workout::Bike, "6:05"),
    ("chicken", Workout::Stairs, "1:27"),
    ("monkey", Workout::PullUp, "4:10"),
    ("tiger", Workout::Deadlift, "2:36"),
];
const FRAMES: usize = 48;
/// 장면 위에서 잘라 낼 빈 자리와 둘레 여백. 턱걸이는 머리가 꼭대기 가까이 올라간다.
const TOP: usize = 4;
const EDGE: usize = 12;
const SIZE: (usize, usize) = (CAST.len() * W + 2 * EDGE, H - TOP + EDGE);
const BACK: u32 = 0xFFFF_FBF0;

fn frame(sheets: &[pawmill::render::Sheet], step: usize) -> Vec<u32> {
    let mut all = vec![BACK; SIZE.0 * SIZE.1];
    for (i, ((_, workout, time), sheet)) in CAST.into_iter().zip(sheets).enumerate() {
        let mut out = vec![0; W * H];
        let scene = Scene::new(workout, Mood::Run, step, time.into(), false);
        draw(sheet, &scene, &Paint::default(), (W, H), &mut out);
        for (y, row) in out.chunks(W).skip(TOP).enumerate() {
            for (x, &color) in row.iter().enumerate().filter(|p| *p.1 != 0) {
                all[y * SIZE.0 + EDGE + i * W + x] = color;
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
                let at = palette.iter().position(|&p| p == color).unwrap_or_else(|| {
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
