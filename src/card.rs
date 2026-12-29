/*
 * Date: 27DEC2026
 * Author: Jung Minkyu
 * Purpose: 이번 주 작업시간을 그림 한 장으로 만들기
 *
 * 그림에는 앱 이름, 시간, 지금 고른 동물만 넣는다. 저장할 때만 만들고 바로 버린다.
 */

use crate::{
    stats,
    ui::{self, LINE, PAPER},
};
use pawmill::{
    day, lang,
    render::{self, Paint, Scene, Sheet},
    skin::Color,
    tr,
    tracker::Mood,
    workout::Workout,
};
use windows_sys::Win32::Graphics::Gdi::{DT_CENTER, DT_LEFT, DT_RIGHT};

const W: i32 = 1200;
const H: i32 = 680;
/// 동물 그림을 키우는 배율
const ZOOM: usize = 3;
/// 하루가 차지하는 너비와 막대의 바닥
const COLUMN: i32 = 76;
const BASE: i32 = 494;

pub struct Card<'a> {
    pub sheet: &'a Sheet,
    pub workout: Workout,
    pub paint: &'a Paint,
    /// 월요일부터 일한 시간(초)
    pub days: [i64; 7],
    /// 오늘이 월요일부터 몇 번째인지
    pub today: usize,
}

impl Card<'_> {
    pub fn png(&self) -> Result<Vec<u8>, String> {
        let pixels = ui::picture(W, H, |p| self.draw(p))
            .ok_or_else(|| tr!("그림을 표시하지 못했습니다.", "Could not display the image.").to_string())?;
        let rgb: Vec<u8> = pixels.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect();
        let mut out = vec![];
        let mut encoder = png::Encoder::new(&mut out, W as u32, H as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let written = encoder.write_header().and_then(|mut w| w.write_image_data(&rgb));
        written.map_err(|e| e.to_string())?;
        Ok(out)
    }

    fn draw(&self, p: &ui::Painter) {
        p.frame((40, 40, W - 80, H - 80), 0, 4, LINE, PAPER);

        let time = day::hm(self.days[self.today]);
        let scene = Scene::new(self.workout, Mood::Run, 0, time, false);
        let size = (render::W * ZOOM, render::H * ZOOM);
        let mut animal = vec![0; size.0 * size.1];
        render::draw(self.sheet, &scene, self.paint, size, &mut animal);
        // 위쪽은 말풍선 자리라 비어 있다
        p.image(&animal, size.0, 84, 20, 1);

        const X: i32 = 584;
        const WIDE: i32 = COLUMN * 7;
        let title = tr!("이번 주 작업시간", "Work time this week");
        p.text(title, (X, 72, WIDE, 48), 32, false, ui::FAINT, DT_LEFT);
        let total = day::hm(self.days.iter().sum());
        p.text(&total, (X, 116, WIDE, 124), 96, true, ui::INK, DT_LEFT);

        // 조금만 일한 날뿐이어도 막대가 꽉 차 보이지 않게 한다
        let most = self.days.into_iter().fold(3600, i64::max);
        for (i, (name, seconds)) in stats::weekdays().into_iter().zip(self.days).enumerate() {
            let (x, today) = (X + i as i32 * COLUMN, i == self.today);
            if seconds > 0 {
                let height = (seconds * 180 / most).max(4) as i32;
                p.fill((x + 16, BASE - height, 44, height), if today { ui::ACCENT } else { Color::Bar });
                p.text(&day::hm(seconds), (x, BASE - height - 34, COLUMN, 32), 22, today, ui::INK, DT_CENTER);
            }
            let color = if today { ui::INK } else { ui::FAINT };
            p.text(name, (x, BASE + 8, COLUMN, 34), 24, today, color, DT_CENTER);
        }
        p.fill((X, BASE, WIDE, 2), LINE);
        p.text(lang::name(), (X, 556, WIDE, 44), 28, true, ui::ACCENT, DT_RIGHT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pawmill::state::State;

    /// 그림을 `target/card.png`로도 저장한다. 눈으로 확인할 때 쓴다.
    #[test]
    fn draws_the_week() {
        let sheet = State::default().friend().sheet(Workout::Treadmill).unwrap();
        let days = [8 * 3600, 23 * 3600 + 59 * 60, 0, 45 * 60, 12 * 3600, 0, 0];
        let paint = Paint::default();
        let card = Card { sheet: &sheet, workout: Workout::Treadmill, paint: &paint, days, today: 4 };
        let png = card.png().unwrap();
        std::fs::write("target/card.png", &png).unwrap();

        let mut reader = png::Decoder::new(&png[..]).read_info().unwrap();
        let mut image = vec![0; reader.output_buffer_size()];
        reader.next_frame(&mut image).unwrap();
        let info = reader.info();
        assert_eq!((info.width, info.height), (W as u32, H as u32));
        // 글로 된 정보는 그림 파일에 남기지 않는다
        assert!(info.uncompressed_latin1_text.is_empty() && info.utf8_text.is_empty());
        // 오늘 막대가 강조색으로 바닥까지 칠해진다
        let at = ((BASE - 2) * W + 584 + 4 * COLUMN + 30) as usize * 3;
        let accent = ui::rgb(ui::ACCENT).to_be_bytes();
        assert_eq!(image[at..at + 3], accent[1..]);
    }
}
