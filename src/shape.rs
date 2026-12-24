/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 러닝머신 창의 위치와 크기 계산
 */

use crate::render::{H, W};

/// 크기는 원래 그림에 대한 퍼센트다. 이보다 작으면 시간을 읽을 수 없다.
pub const MIN: i32 = 75;
pub const MAX: i32 = 400;
/// 이 간격으로만 바꿔야 픽셀이 고르게 보인다.
pub const STEP: i32 = 25;
/// 모서리에서 이만큼 안쪽까지 잡으면 크기를 바꾼다. 그림 크기 기준이다.
pub const HANDLE: i32 = 16;

pub fn snap(percent: i32) -> i32 {
    ((percent + STEP / 2).div_euclid(STEP) * STEP).clamp(MIN, MAX)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub x: i32,
    pub y: i32,
    pub size: i32,
}

impl Shape {
    pub fn pixels(&self) -> (i32, i32) {
        (W as i32 * self.size / 100, H as i32 * self.size / 100)
    }

    /// 러닝머신이 놓인 바닥의 가운데를 그대로 두고 크기를 바꾼다.
    pub fn resized(self, percent: i32) -> Shape {
        let new = Shape { size: snap(percent), ..self };
        let ((w, h), (nw, nh)) = (self.pixels(), new.pixels());
        Shape { x: self.x + (w - nw) / 2, y: self.y + h - nh, ..new }
    }

    /// 화면 `(왼쪽, 위, 오른쪽, 아래)` 밖으로 나간 만큼 안으로 옮긴다.
    pub fn inside(self, (left, top, right, bottom): (i32, i32, i32, i32)) -> Shape {
        let (w, h) = self.pixels();
        Shape { x: self.x.min(right - w).max(left), y: self.y.min(bottom - h).max(top), ..self }
    }

    /// 이 점이 있는 모서리
    pub fn corner(&self, (x, y): (i32, i32)) -> Option<Corner> {
        let near = HANDLE * self.size / 100;
        let side = |at: i32, length: i32| match at {
            _ if at < near => Some(false),
            _ if at >= length - near => Some(true),
            _ => None,
        };
        let (w, h) = self.pixels();
        Some(Corner { right: side(x - self.x, w)?, bottom: side(y - self.y, h)? })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Corner {
    pub right: bool,
    pub bottom: bool,
}

/// 마우스로 끄는 동작. 모서리를 잡으면 크기를, 다른 곳을 잡으면 위치를 바꾼다.
#[derive(Clone, Copy)]
pub struct Drag {
    from: Shape,
    cursor: (i32, i32),
    corner: Option<Corner>,
}

impl Drag {
    pub fn start(from: Shape, cursor: (i32, i32)) -> Drag {
        Drag { from, cursor, corner: from.corner(cursor) }
    }

    /// 마우스가 `cursor`에 있을 때의 창
    pub fn to(&self, cursor: (i32, i32)) -> Shape {
        let from = self.from;
        let (dx, dy) = (cursor.0 - self.cursor.0, cursor.1 - self.cursor.1);
        let Some(Corner { right, bottom }) = self.corner else {
            return Shape { x: from.x + dx, y: from.y + dy, ..from };
        };
        // 창의 대각선을 따라 바깥으로 얼마나 끌었는지
        let (dx, dy) = (if right { dx } else { -dx }, if bottom { dy } else { -dy });
        let (w, h) = (W as i32, H as i32);
        let new = Shape { size: snap(from.size + 100 * (dx * w + dy * h) / (w * w + h * h)), ..from };
        // 맞은편 모서리는 움직이지 않는다
        let ((ow, oh), (nw, nh)) = (from.pixels(), new.pixels());
        let x = if right { from.x } else { from.x + ow - nw };
        let y = if bottom { from.y } else { from.y + oh - nh };
        Shape { x, y, ..new }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: Shape = Shape { x: 1000, y: 500, size: 200 };

    #[test]
    fn sizes_snap_to_whole_pixels() {
        assert_eq!([0, 80, 88, 111, 113, 999, -50].map(snap), [75, 75, 100, 100, 125, 400, 75]);
        for size in (MIN..=MAX).step_by(STEP as usize) {
            assert_eq!((W as i32 * size % 100, H as i32 * size % 100), (0, 0));
        }
    }

    #[test]
    fn dragging_the_body_moves_it() {
        let d = Drag::start(A, (1100, 700));
        assert_eq!(d.to((1100, 700)), A);
        assert_eq!(d.to((-500, 640)), Shape { x: -600, y: 440, size: 200 });
    }

    #[test]
    fn dragging_a_corner_keeps_the_opposite_one() {
        let (w, h) = A.pixels();
        let ends = |s: Shape| (s.x, s.y, s.x + s.pixels().0, s.y + s.pixels().1);
        let (left, top, right, bottom) = ends(A);
        // 바깥으로 창의 절반만큼 끌면 1.5배가 된다
        for (x, y, dx, dy) in [
            (left, top, -w / 2, -h / 2),
            (right - 1, top, w / 2, -h / 2),
            (left, bottom - 1, -w / 2, h / 2),
            (right - 1, bottom - 1, w / 2, h / 2),
        ] {
            let new = Drag::start(A, (x, y)).to((x + dx, y + dy));
            assert_eq!(new.size, 300);
            let (l, t, r, b) = ends(new);
            assert!(if dx < 0 { r == right } else { l == left });
            assert!(if dy < 0 { b == bottom } else { t == top });
        }
        // 아무리 끌어도 정해진 크기를 넘지 않는다
        let d = Drag::start(A, (right - 1, bottom - 1));
        assert_eq!((d.to((9999, 9999)).size, d.to((-9999, -9999)).size), (MAX, MIN));
    }

    #[test]
    fn resizing_keeps_the_feet_in_place() {
        let (w, h) = A.pixels();
        for size in [75, 125, 400] {
            let new = A.resized(size);
            let (nw, nh) = new.pixels();
            assert_eq!((new.x + nw / 2, new.y + nh), (A.x + w / 2, A.y + h));
        }
        assert_eq!(A.resized(125).resized(200), A);
    }

    #[test]
    fn stays_inside_the_screen() {
        let screen = (0, 0, 1920, 1080);
        assert_eq!(Shape { x: 1800, y: 900, size: 100 }.inside(screen), Shape { x: 1768, y: 888, size: 100 });
        assert_eq!(Shape { x: -50, y: -9, size: 100 }.inside(screen), Shape { x: 0, y: 0, size: 100 });
        assert_eq!(Shape { x: 300, y: 300, size: 100 }.inside(screen), Shape { x: 300, y: 300, size: 100 });
    }
}
