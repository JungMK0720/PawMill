/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 운동 기구와 풍경 그리기
 *
 * 동물보다 먼저 그린다. 동물 앞에 보여야 하는 부분은 동물 그림이 비워 둔다.
 */

use crate::{
    render::{Canvas, Paint, FLOOR, LINE, W},
    workout::Workout,
};

type Point = (i32, i32);

/// 자전거의 바퀴, 페달 축, 안장, 핸들
const WHEELS: [Point; 2] = [(36, 142), (114, 142)];
const CRANK: Point = (70, 143);
const SEAT: Point = (57, 113);
const HEAD: Point = (102, 112);

/// 한 칸의 너비와 높이
const STEP: Point = (24, 12);

/// 바벨을 드는 높이. 바닥에서 시작해 다 서면 팔을 편 채 허벅지 앞에 있다.
const LIFT: [i32; 4] = [143, 137, 131, 126];

/// 어깨에 멘 바벨의 높이. 선 자세에서 시작해 깊이 앉는다.
const SQUAT: [i32; 4] = [106, 111, 117, 122];

/// 누워서 미는 바벨의 높이. 가슴 위에서 시작해 팔을 다 편다.
const PRESS: [i32; 4] = [100, 92, 85, 79];

/// 덤벨을 쥔 손. 가운데에서 떨어진 거리와 높이다. 팔을 내린 데서 어깨 앞까지 든다.
const CURL: [Point; 4] = [(35, 134), (38, 125), (37, 115), (31, 108)];

/// 로잉머신의 안장과 손잡이. 앞으로 당겨 앉은 데서 다리를 펴고 배까지 당긴다.
const PULL: [Point; 4] = [(84, 106), (78, 96), (72, 86), (70, 76)];

/// 샌드백이 흔들리는 정도. 주먹이 닿는 순간(2, 6)에는 제자리에 있다.
const SWAY: [i32; 8] = [6, 3, 0, 4, 6, 3, 0, 4];

/// 철봉의 높이
const BAR: i32 = 62;

/*
 * Fixed: 25DEC2026
 * Purpose: 칸을 위로 올려 어느 운동이든 머리를 같은 크기로 그릴 자리를 냄
 * Expected Effect: An animal keeps the same head size in every workout, and long ears and horns fit
 */
/// 128x128 동물 그림의 왼쪽 위가 놓이는 자리. 쉴 때는 러닝머신과 같다.
pub fn place(workout: Workout, frame: usize) -> Point {
    match workout {
        Workout::Treadmill => (0, 41),
        Workout::Hike => (4, 32),
        Workout::Bike => (12, 30),
        Workout::Stairs => (8, 24),
        // 올라갈수록 위쪽을 담는다
        Workout::PullUp => (12, [40, 27, 14, 1][frame % 4]),
        Workout::Deadlift | Workout::HulaHoop | Workout::Dumbbell | Workout::Squat => (12, 34),
        // 줄이 발밑을 지날 때 떠 있다
        Workout::JumpRope => (12, [34, 25, 29, 34][frame % 4]),
        Workout::PushUp => (4, 31),
        Workout::Boxing | Workout::Rowing => (4, 34),
        Workout::BenchPress => (8, 34),
    }
}

/// `phase`는 기구가 움직인 정도다. 무엇을 뜻하는지는 운동마다 다르다. `rest`면 동물이 앞에서 쉬고 있다.
pub(crate) fn draw(c: &mut Canvas, p: &Paint, workout: Workout, phase: usize, rest: bool) {
    let phase = phase as i32;
    match workout {
        Workout::Treadmill => treadmill(c, p, phase),
        Workout::Hike => hike(c, p, phase, rest),
        Workout::Bike => bike(c, p, phase),
        Workout::Stairs => stairs(c, p, phase),
        Workout::PullUp => pull_up(c, p),
        Workout::Deadlift => barbell(c, p, LIFT[phase as usize % 4]),
        Workout::JumpRope => jump_rope(c, p, phase, rest),
        Workout::HulaHoop => hula_hoop(c, p, phase, rest),
        Workout::Dumbbell => dumbbells(c, p, if rest { (52, FLOOR - 7) } else { CURL[phase as usize % 4] }),
        Workout::Squat => barbell(c, p, if rest { LIFT[0] } else { SQUAT[phase as usize % 4] }),
        Workout::PushUp => push_up(c, p),
        Workout::Boxing => punching_bag(c, p, if rest { 0 } else { SWAY[phase as usize % 8] }),
        Workout::Rowing => rowing(c, p, phase),
        Workout::BenchPress => bench_press(c, p, (!rest).then(|| PRESS[phase as usize % 4])),
    }
}

fn treadmill(c: &mut Canvas, p: &Paint, phase: i32) {
    // 손잡이 기둥과 계기판
    c.frame(133, 96, 139, FLOOR + 4, LINE, p.metal);
    c.rect(134, 97, 135, FLOOR, p.light);
    c.frame(122, 90, 146, 98, LINE, p.dark);
    c.rect(123, 91, 145, 93, p.metal);
    c.rect(139, 94, 142, 96, p.point);
    belt(c, p, phase);
}

/// 벨트나 도로. 가는 방향과 반대로 무늬가 흐른다.
fn belt(c: &mut Canvas, p: &Paint, phase: i32) {
    mat(c, p);
    for i in 0..13 {
        let x = i * 12 + 12 - phase % 12;
        c.rect(x.max(4), FLOOR + 1, (x + 3).min(148), FLOOR + 3, p.mark);
    }
}

fn mat(c: &mut Canvas, p: &Paint) {
    c.frame(2, FLOOR, 150, FLOOR + 9, LINE, p.belt);
    c.rect(4, FLOOR + 1, 148, FLOOR + 3, p.shine);
}

/// 테두리를 모두 두른 뒤에 안을 칠해야 이어진 곳에 선이 남지 않는다.
fn tubes(c: &mut Canvas, tubes: &[(Point, Point)], t: i32, color: u32) {
    for (t, color) in [(t + 2, LINE), (t, color)] {
        for &(a, b) in tubes {
            c.line(a, b, t, color);
        }
    }
}

/*
 * Fixed: 25DEC2026
 * Purpose: 7초마다 화면 한가운데의 나무가 한순간에 사라지던 것을 고치고, 땅을 두 배 빠르게 흘려 발걸음에 맞춤. 왼쪽 끝에 잎 조각만 남지 않게 함
 * Expected Effect: Trees and grass scroll past smoothly and the feet no longer slide on the slope
 */
fn hike(c: &mut Canvas, p: &Paint, phase: i32, rest: bool) {
    // 땅의 높이. 걸을 때는 3칸에 1칸씩 오른다.
    let ground = |x: i32| if rest { FLOOR } else { FLOOR + 6 - x / 3 };
    // 먼 산
    for y in 0..FLOOR - 74 {
        let (left, right) = (118 - y * 4 / 5, 118 + y * 3 / 4);
        c.rect(left - 1, 74 + y, (right + 2).min(150), 75 + y, LINE);
        c.rect(left + 1, 74 + y, right.min(149), 75 + y, p.metal);
    }
    for (x, tip) in [(110, 85), (113, 90), (116, 87), (119, 92), (122, 88), (125, 86)] {
        for x in x..x + 3 {
            let top = 74 + if x < 118 { (118 - x) * 5 / 4 } else { (x - 118) * 4 / 3 };
            c.rect(x, top + 2, x + 1, tip, p.light);
        }
    }
    // 걸으면 비탈을 따라 뒤로 간다. 왼쪽으로 다 나간 나무는 오른쪽에서 다시 들어온다.
    // 잎 끝만 남으면 얼룩처럼 보여서 그리지 않는다.
    for x in (if rest { 126 } else { 54 - phase * 6 % 72 }..166).step_by(72).filter(|&x| x > -4) {
        pine(c, p, x, ground(x) + 2);
    }
    for x in 2..150 {
        let y = ground(x);
        c.rect(x, y, x + 1, FLOOR + 9, LINE);
        if (3..149).contains(&x) {
            c.rect(x, y + 1, x + 1, y + 4, p.grass);
            c.rect(x, y + 4, x + 1, FLOOR + 8, p.soil);
        }
    }
    // 풀과 돌
    for i in 0..7 {
        let x = i * 24 + 24 - if rest { 0 } else { phase * 6 % 24 };
        if (5..146).contains(&x) {
            let y = ground(x);
            c.rect(x, y - 2, x + 1, y + 1, LINE);
            c.rect(x + 2, y - 3, x + 3, y + 1, LINE);
            c.rect(x + 5, (y + 7).min(FLOOR + 6), x + 8, (y + 9).min(FLOOR + 8), p.dark);
        }
    }
    // 테두리 밖으로 나온 나무와 돌은 지운다
    for (left, right) in [(0, 2), (150, W as i32)] {
        c.rect(left, 0, right, FLOOR + 9, 0);
    }
}

/*
 * Fixed: 25DEC2026
 * Purpose: 나무가 오른쪽에서 들어올 때 창 끝에 테두리만 한 칸 걸려 점처럼 보이던 것을 그리지 않게 함
 * Expected Effect: No stray dots at the right edge while a tree scrolls in
 */
fn pine(c: &mut Canvas, p: &Paint, x: i32, y: i32) {
    c.frame(x - 2, y - 8, x + 3, y, LINE, p.soil);
    for (top, half, rows) in [(18, 13, 11), (27, 10, 11), (35, 7, 11)] {
        for row in 0..rows {
            let w = half * (row + 2) / (rows + 1);
            if x - w >= 149 {
                continue;
            }
            let y = y - top + row;
            c.rect(x - w, y, x + w + 1, y + 1, LINE);
            if row < rows - 1 {
                c.rect(x - w + 1, y, x + w, y + 1, p.leaf);
            }
        }
    }
}

fn bike(c: &mut Canvas, p: &Paint, phase: i32) {
    belt(c, p, phase * 5);
    for hub in WHEELS {
        c.ring(hub, 18, 0, LINE);
        c.ring(hub, 17, 0, p.belt);
        c.ring(hub, 13, 0, LINE);
        c.ring(hub, 12, 0, 0);
        for i in 0..6 {
            c.line(hub, around(hub, (12, 12), i * 60 + phase * 25), 1, p.light);
        }
        c.ring(hub, 3, 0, LINE);
        c.ring(hub, 2, 0, p.light);
    }
    let pedal = |c: &mut Canvas, side: i32| {
        let (x, y) = around(CRANK, (9, 9), phase * 90 + side);
        tubes(c, &[(CRANK, (x, y))], 1, p.metal);
        c.frame(x - 4, y - 1, x + 5, y + 3, LINE, p.belt);
    };
    pedal(c, 180);
    let low = (SEAT.0 + 3, SEAT.1 + 8);
    let neck = (HEAD.0 + 1, HEAD.1 + 6);
    tubes(c, &[(HEAD, (HEAD.0 - 1, HEAD.1 - 8)), (SEAT, low)], 2, p.metal);
    let frame =
        [(low, CRANK), (low, neck), (CRANK, neck), (low, WHEELS[0]), (CRANK, WHEELS[0]), (HEAD, WHEELS[1])];
    tubes(c, &frame, 2, p.point);
    // 안장과 핸들
    c.frame(SEAT.0 - 11, SEAT.1 - 3, SEAT.0 + 9, SEAT.1 + 2, LINE, p.belt);
    c.frame(HEAD.0 - 7, HEAD.1 - 11, HEAD.0 + 5, HEAD.1 - 7, LINE, p.belt);
    c.ring(CRANK, 4, 0, LINE);
    c.ring(CRANK, 3, 0, p.light);
    pedal(c, 0);
}

fn stairs(c: &mut Canvas, p: &Paint, phase: i32) {
    // 계단은 왼쪽 아래로 내려온다. `phase` 하나에 (-2, +1)이다.
    let shift = phase % (STEP.0 / 2);
    let top = |x: i32| (FLOOR - 4 - (x + 2 * shift).div_euclid(STEP.0) * STEP.1 + shift).max(104);
    for x in 2..128 {
        let y = top(x);
        if y < FLOOR {
            let riser = top(x - 1) != y || x == 2;
            c.rect(x, y, x + 1, FLOOR, if riser { LINE } else { p.dark });
            c.rect(x, y, x + 1, y + 1, LINE);
            if !riser {
                c.rect(x, y + 1, x + 1, y + 4, p.belt);
                c.rect(x, y + 1, x + 1, y + 2, p.mark);
            }
        }
    }
    // 기둥과 손잡이, 계기판
    tubes(c, &[((124, 88), (108, 88)), ((108, 88), (106, 95))], 2, p.metal);
    for y in 80..FLOOR {
        let x = 121 + (y - 80) / 10;
        c.rect(x, y, x + 16, y + 1, LINE);
        c.rect(x + 1, y, x + 15, y + 1, p.metal);
        c.rect(x + 2, y, x + 4, y + 1, p.light);
    }
    c.frame(112, 68, 144, 84, LINE, p.dark);
    c.rect(113, 69, 143, 71, p.metal);
    c.frame(116, 73, 134, 81, LINE, p.screen);
    for (i, h) in [2, 4, 3, 5].into_iter().enumerate() {
        let x = 119 + i as i32 * 3;
        c.rect(x, 80 - h, x + 2, 80, p.digit);
    }
    c.rect(137, 75, 140, 78, p.point);
    mat(c, p);
}

fn pull_up(c: &mut Canvas, p: &Paint) {
    mat(c, p);
    for x in [14, 132] {
        c.frame(x - 5, FLOOR - 4, x + 11, FLOOR + 1, LINE, p.dark);
        c.frame(x, BAR - 5, x + 6, FLOOR - 3, LINE, p.metal);
        c.rect(x + 1, BAR - 4, x + 2, FLOOR - 4, p.light);
    }
    c.frame(10, BAR - 2, 142, BAR + 3, LINE, p.metal);
    c.rect(11, BAR - 1, 141, BAR, p.light);
}

fn barbell(c: &mut Canvas, p: &Paint, y: i32) {
    mat(c, p);
    c.frame(4, y - 2, 148, y + 3, LINE, p.metal);
    c.rect(5, y - 1, 147, y, p.light);
    for (x, w, r, color) in [(16, 7, 17, p.point), (23, 5, 12, p.dark)] {
        for x in [x, 152 - x - w] {
            c.frame(x, y - r, x + w, y + r + 1, LINE, color);
        }
    }
}

/// 0도부터 90도까지 5도마다의 사인에 100000을 곱한 값.
/// 소수로 계산하면 딱 절반인 자리의 반올림이 PC마다 달라 기구와 동물 그림이 어긋난다.
const SINE: [i32; 19] = [
    0, 8716, 17365, 25882, 34202, 42262, 50000, 57358, 64279, 70711, 76604, 81915, 86603, 90631, 93969,
    96593, 98481, 99619, 100000,
];

fn sine(degrees: i32) -> i32 {
    let (half, d) = (degrees.div_euclid(180), degrees.rem_euclid(180) / 5);
    let value = SINE[d.min(36 - d) as usize];
    if half % 2 == 0 {
        value
    } else {
        -value
    }
}

/// 타원 둘레의 점. 각도는 5도 단위이고 0은 오른쪽, 90은 아래(세로 반지름이 음수면 위)다.
fn around((x, y): Point, (rx, ry): Point, degrees: i32) -> Point {
    let round = |n: i32| (n + 50_000 * n.signum()) / 100_000;
    (x + round(rx * sine(degrees + 90)), y + round(ry * sine(degrees)))
}

/// 타원의 0도부터 `end`도까지를 두께가 `t`인 줄로 잇고 테두리를 두른다. 색은 각도마다 고른다.
fn arc(c: &mut Canvas, at: Point, size: Point, end: i32, t: i32, color: impl Fn(i32) -> u32) {
    for (t, line) in [(t + 2, true), (t, false)] {
        for d in (0..end).step_by(5) {
            let (a, b) = (around(at, size, d), around(at, size, d + 5));
            c.line(a, b, t, if line { LINE } else { color(d) });
        }
    }
}

/// 줄은 머리 위로 넘어와 몸 앞을 지나 발밑으로 빠지고 등 뒤로 올라간다.
fn jump_rope(c: &mut Canvas, p: &Paint, phase: i32, rest: bool) {
    mat(c, p);
    // 손의 높이와, 줄이 손에서 얼마나 아래에 있는지. 차례로 몸 앞, 발밑, 등 뒤, 머리 위다.
    let y = place(Workout::JumpRope, phase as usize).1 + 92;
    let sag = [22, FLOOR - 3 - y, -16, 20 - y][phase as usize % 4];
    // 쉴 때는 바닥에 내려놓는다
    let (at, size, end) = if rest { ((112, FLOOR - 3), (30, 3), 360) } else { ((76, y), (46, sag), 180) };
    arc(c, at, size, end, 1, |_| p.point);
    if !rest {
        tubes(c, &[((30, y), (38, y))], 2, p.dark);
        tubes(c, &[((114, y), (122, y))], 2, p.dark);
    }
}

/// 훌라후프는 허리에 한쪽이 닿은 채 돈다. 몸 앞을 지나는 쪽은 동물 그림이 비워 둔다.
fn hula_hoop(c: &mut Canvas, p: &Paint, phase: i32, rest: bool) {
    mat(c, p);
    // 차례로 허리의 왼쪽, 앞, 오른쪽, 뒤가 닿는다
    let (at, size) = if rest {
        ((96, FLOOR - 4), (44, 4))
    } else {
        ([(89, 126), (76, 122), (63, 126), (76, 130)][phase as usize % 4], (42, 9))
    };
    // 줄무늬가 돌아야 도는 것이 보인다
    arc(c, at, size, 360, 3, |d| if ((d + phase * 45) / 30) % 2 == 0 { p.point } else { p.light });
}

fn dumbbells(c: &mut Canvas, p: &Paint, (away, y): Point) {
    mat(c, p);
    for x in [76 - away, 76 + away] {
        c.frame(x - 7, y - 2, x + 7, y + 3, LINE, p.metal);
        for x in [x - 11, x + 5] {
            c.frame(x, y - 6, x + 6, y + 7, LINE, p.point);
        }
    }
}

fn push_up(c: &mut Canvas, p: &Paint) {
    mat(c, p);
    c.frame(5, FLOOR - 3, 147, FLOOR + 1, LINE, p.point);
}

fn punching_bag(c: &mut Canvas, p: &Paint, sway: i32) {
    mat(c, p);
    // 받침대
    c.frame(106, FLOOR - 4, 150, FLOOR + 1, LINE, p.dark);
    tubes(c, &[((143, 46), (143, FLOOR - 5)), ((117, 46), (143, 46))], 4, p.metal);
    c.rect(142, 48, 143, FLOOR - 4, p.light);
    // 위쪽 고리에 매달려 아래로 갈수록 크게 흔들린다
    let at = |y: i32| 119 + (y - 48) * sway / 70;
    tubes(c, &[((119, 50), (at(62), 62))], 1, p.light);
    let (top, bottom) = (64, 124);
    for y in top..bottom {
        let x = at(y);
        let half = 12 - [3, 1, 1].get((y - top).min(bottom - 1 - y) as usize).unwrap_or(&0);
        c.rect(x - half, y, x + half + 1, y + 1, LINE);
        if y > top && y < bottom - 1 {
            let color = if y < top + 9 || y > bottom - 10 { p.dark } else { p.point };
            c.rect(x - half + 1, y, x + half, y + 1, color);
        }
    }
}

fn rowing(c: &mut Canvas, p: &Paint, phase: i32) {
    mat(c, p);
    let (seat, handle) = PULL[phase as usize % 4];
    // 레일과 다리
    c.frame(14, 149, 22, FLOOR + 1, LINE, p.dark);
    c.frame(112, 153, 146, FLOOR + 1, LINE, p.dark);
    c.frame(8, 145, 120, 150, LINE, p.metal);
    c.rect(9, 146, 119, 147, p.light);
    // 바퀴통
    let hub = (126, 136);
    for (r, color) in [(20, LINE), (19, p.belt), (15, LINE), (14, p.dark)] {
        c.ring(hub, r, 0, color);
    }
    for d in (0..360).step_by(60) {
        c.line(hub, around(hub, (12, 12), d + phase * 20), 2, p.metal);
    }
    c.ring(hub, 4, 0, LINE);
    c.ring(hub, 3, 0, p.point);
    // 발판, 안장, 줄과 손잡이
    tubes(c, &[((101, 151), (107, 134))], 3, p.belt);
    c.frame(seat - 10, 139, seat + 10, 145, LINE, p.belt);
    c.rect(seat - 9, 140, seat + 9, 141, p.shine);
    tubes(c, &[((112, 122), (handle, 120))], 1, p.light);
    c.frame(handle - 2, 114, handle + 3, 127, LINE, p.point);
}

/// `bar`는 바벨의 높이다. 없으면 받침대에 걸려 있다.
fn bench_press(c: &mut Canvas, p: &Paint, bar: Option<i32>) {
    mat(c, p);
    // 머리맡의 받침대
    c.frame(18, FLOOR - 4, 46, FLOOR + 1, LINE, p.dark);
    tubes(c, &[((31, 74), (31, FLOOR - 5)), ((31, 90), (40, 90)), ((40, 90), (40, 86))], 3, p.metal);
    // 벤치
    tubes(c, &[((46, 134), (46, FLOOR - 2)), ((104, 134), (104, FLOOR - 2))], 3, p.metal);
    c.frame(30, 128, 114, 135, LINE, p.belt);
    c.rect(31, 129, 113, 130, p.shine);
    // 옆에서 본 바벨은 원판만 보인다
    let at = bar.map_or((40, 78), |y| (88, y));
    for (r, color) in [(13, LINE), (12, p.point), (6, LINE), (5, p.dark), (2, p.light)] {
        c.ring(at, r, 0, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::friends::FRIENDS;
    use crate::render::{draw, guide, Scene, Sheet, H};
    use crate::tracker::Mood;

    /// 기구를 고치면 `cargo run --example guide`로 밑그림도 새로 만들어야 한다.
    #[test]
    fn the_guide_matches_the_equipment() {
        let mut reader = png::Decoder::new(&include_bytes!("../art/workouts.png")[..]).read_info().unwrap();
        let mut image = vec![0; reader.output_buffer_size()];
        reader.next_frame(&mut image).unwrap();
        for workout in Workout::ALL {
            let Some(row) = workout.row() else { continue };
            for frame in 0..4 {
                for (i, color) in guide(workout, frame).into_iter().enumerate() {
                    let at = ((row * 128 + i / 128) * 512 + frame * 128 + i % 128) * 4;
                    let [a, r, g, b] = color.to_be_bytes();
                    assert_eq!(image[at..at + 4], [r, g, b, a], "{} {frame}", workout.id());
                }
            }
        }
    }

    /*
     * Fixed: 30DEC2026
     * Purpose: 철봉만 보던 것을 줄, 훌라후프, 원판까지 몸 앞을 지나는 기구 모두로 넓힘
     * Expected Effect: Art that covers equipment which should be in front of the body fails the tests
     */
    /// 철봉, 줄, 훌라후프, 원판은 몸 앞을 지난다. 동물 그림이 그 자리를 비워 두어야 보인다.
    #[test]
    fn equipment_passes_in_front_of_the_body() {
        // 몸과 겹치는 곳: 운동, 장면, 칸 안의 높이와 가로 범위
        let mut spots = vec![(Workout::JumpRope, 0, 114, 54..75)];
        for i in 0..4 {
            spots.push((Workout::PullUp, i, BAR - 1 - place(Workout::PullUp, i).1, 40..92));
            spots.push((
                Workout::HulaHoop,
                i,
                [101, 97, 101, 105][i],
                [65..90, 52..77, 39..64, 52..77][i].clone(),
            ));
            spots.push((Workout::BenchPress, i, PRESS[i] - 34, 68..93));
        }
        for (workout, i, y, x) in spots {
            let gear = guide(workout, i);
            let (left, top) = place(workout, i);
            let new = |step| Scene::new(workout, Mood::Run, step, "3:42".into(), false);
            let scene = (0..).map(new).find(|s| s.frame == i).unwrap();
            for f in FRIENDS.iter().filter(|f| f.can(workout)) {
                let mut out = vec![0; W * H];
                draw(&f.sheet(workout).unwrap(), &scene, &Paint::default(), (W, H), &mut out);
                let seen = |x: i32| out[(y + top) as usize * W + (x + left) as usize];
                assert!(
                    x.clone().all(|x| gear[(y * 128 + x) as usize] != 0 && seen(x) == gear[(y * 128 + x) as usize]),
                    "{} {} {}: 몸이 기구를 가림 / the body covers the equipment",
                    f.id,
                    workout.id(),
                    i + 1
                );
            }
        }
    }

    /// 모든 기구를 `target/gear.png`로 저장한다. 눈으로 확인할 때 쓴다.
    #[test]
    fn draws_every_workout() {
        let dog = include_bytes!("../art/characters/dog/sprites.png");
        let sheet = Sheet::from_png(dog).unwrap();
        let (columns, zoom) = (8, 2);
        let (w, h) = (W * zoom, H * zoom);
        let mut all = vec![0u32; w * columns * h * Workout::ALL.len()];
        for (row, workout) in Workout::ALL.into_iter().enumerate() {
            for column in 0..columns {
                let mood = if column == columns - 1 { Mood::Sit } else { Mood::Run };
                let mut out = vec![0; w * h];
                let scene = Scene::new(workout, mood, column * 2, "3:42".into(), false);
                draw(&sheet, &scene, &Paint::default(), (w, h), &mut out);
                for (y, line) in out.chunks(w).enumerate() {
                    all[(row * h + y) * w * columns + column * w..][..w].copy_from_slice(line);
                }
            }
        }
        let bytes: Vec<u8> = all
            .iter()
            .flat_map(|&p| {
                if p == 0 {
                    [0x78, 0x96, 0xAA, 255]
                } else {
                    [(p >> 16) as u8, (p >> 8) as u8, p as u8, 255]
                }
            })
            .collect();
        let file = std::fs::File::create("target/gear.png").unwrap();
        let mut e = png::Encoder::new(file, (w * columns) as u32, (h * Workout::ALL.len()) as u32);
        e.set_color(png::ColorType::Rgba);
        e.write_header().unwrap().write_image_data(&bytes).unwrap();
    }
}
