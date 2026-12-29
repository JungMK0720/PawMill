/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 운동하는 동물을 그릴 때 밑에 깔 기구 그림 만들기
 *
 * 사용법: cargo run --example guide
 * art/workouts.png: 128x128 칸이 가로 4개(동작 순서), 세로는 운동마다 하나(순서는 docs/CHARACTERS.md의 표)
 */

use pawmill::{render::guide, workout::Workout};

fn main() {
    let rows = Workout::ALL.len() - 1;
    let mut image = vec![0u8; 512 * 128 * rows * 4];
    for workout in Workout::ALL {
        let Some(row) = workout.row() else { continue };
        for column in 0..4 {
            for (i, color) in guide(workout, column).into_iter().enumerate() {
                let at = ((row * 128 + i / 128) * 512 + column * 128 + i % 128) * 4;
                let [a, r, g, b] = color.to_be_bytes();
                image[at..at + 4].copy_from_slice(&[r, g, b, a]);
            }
        }
    }
    let file = std::fs::File::create("art/workouts.png").unwrap();
    let mut encoder = png::Encoder::new(file, 512, 128 * rows as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().unwrap().write_image_data(&image).unwrap();
}
