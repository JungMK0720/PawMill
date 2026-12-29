/*
 * Date: 30DEC2026
 * Author: Jung Minkyu
 * Purpose: PC의 메모리가 바닥났을 때 앱을 끝내지 않고 메모리가 돌아올 때까지 기다리기
 *
 * 메모리를 얻지 못하면 Rust는 프로그램을 바로 끝낸다. 다른 앱이 메모리를 다 쓴 때는 대개 몇 초면 지나가므로 잠깐씩 쉬었다가 다시 얻는다.
 * 기다리는 동안은 화면이 멈추고, 10초가 넘으면 PC가 절전했던 때처럼 그동안의 시간을 세지 않는다.
 */

use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    mem::MaybeUninit,
    thread::sleep,
    time::Duration,
};

/// 한 번에 이보다 많이 얻으려는 것은 기다려도 소용없는 요청으로 보고 바로 실패하게 둔다.
const TOO_BIG: usize = 64 << 20;
const REST: Duration = Duration::from_millis(100);
/// 10분 동안 얻지 못하면 포기한다.
const TRIES: u32 = 6000;
/// 창을 모두 열어도 화면 스레드가 쓰는 스택은 30KB쯤이다.
const STACK: usize = 64 << 10;

/// 스택을 넉넉히 받아 둔다. 스택은 깊어질 때마다 조금씩 더 받는데, 그때 메모리가 없으면 기다리지 못하고 꺼진다.
/// 화면 스레드에서 처음에 한 번 부른다.
#[inline(never)]
pub fn grow_stack() {
    black_box(MaybeUninit::<[u8; STACK]>::uninit().as_mut_ptr());
}

pub struct Patient;

unsafe impl GlobalAlloc for Patient {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        patiently(layout.size(), || System.alloc(layout), || sleep(REST))
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        patiently(layout.size(), || System.alloc_zeroed(layout), || sleep(REST))
    }

    /// 실패해도 옛 메모리는 그대로라 다시 해도 된다.
    unsafe fn realloc(&self, old: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        patiently(size, || System.realloc(old, layout, size), || sleep(REST))
    }

    unsafe fn dealloc(&self, old: *mut u8, layout: Layout) {
        System.dealloc(old, layout)
    }
}

fn patiently(size: usize, get: impl Fn() -> *mut u8, rest: impl Fn()) -> *mut u8 {
    let mut got = get();
    for _ in 0..TRIES {
        if !got.is_null() || size > TOO_BIG {
            break;
        }
        rest();
        got = get();
    }
    got
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, ptr::null_mut};

    /// `fails`번 실패한 뒤에 얻는다. 얻었는지와 쉰 횟수를 돌려준다.
    fn run(size: usize, fails: u32) -> (bool, u32) {
        let (left, rests, mut byte) = (Cell::new(fails), Cell::new(0), 0u8);
        let found: *mut u8 = &mut byte;
        let get = || match left.get() {
            0 => found,
            n => {
                left.set(n - 1);
                null_mut()
            }
        };
        let got = patiently(size, get, || rests.set(rests.get() + 1));
        (got == found, rests.get())
    }

    #[test]
    fn waits_until_memory_comes_back() {
        assert_eq!(run(100, 0), (true, 0));
        assert_eq!(run(100, 3), (true, 3));
        assert_eq!(run(TOO_BIG, TRIES), (true, TRIES));
    }

    #[test]
    fn gives_up_at_some_point() {
        assert_eq!(run(100, u32::MAX), (false, TRIES));
        assert_eq!(run(TOO_BIG + 1, 1), (false, 0));
    }

    #[test]
    fn hands_out_real_memory() {
        let layout = Layout::array::<u32>(100).unwrap();
        unsafe {
            let p = Patient.alloc_zeroed(layout) as *mut u32;
            assert!((0..100).all(|i| *p.add(i) == 0));
            *p.add(99) = 7;
            let p = Patient.realloc(p as *mut u8, layout, 4000) as *mut u32;
            assert_eq!(*p.add(99), 7);
            Patient.dealloc(p as *mut u8, Layout::array::<u32>(1000).unwrap());
        }
    }
}
