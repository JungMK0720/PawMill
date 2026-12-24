/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 핫키를 글로 읽고 쓰기
 */

use std::fmt;

// Windows의 `RegisterHotKey`가 쓰는 값과 같다
pub const ALT: u32 = 1;
pub const CTRL: u32 = 2;
pub const SHIFT: u32 = 4;
pub const WIN: u32 = 8;

/// 적는 순서대로
const MODIFIERS: [(u32, &str); 4] = [(CTRL, "Ctrl"), (ALT, "Alt"), (SHIFT, "Shift"), (WIN, "Win")];
const F1: u16 = 0x70;
const F24: u16 = 0x87;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hotkey {
    pub modifiers: u32,
    /// Windows 가상 키 번호. 글자와 숫자는 ASCII 코드와 같다.
    pub key: u16,
}

/// 핫키에 쓸 수 있는 글자, 숫자, F키인지
pub fn is_key(key: u16) -> bool {
    matches!(key, 0x30..=0x39 | 0x41..=0x5A | F1..=F24)
}

impl Hotkey {
    pub const DEFAULT: Hotkey = Hotkey { modifiers: CTRL | ALT, key: b'D' as u16 };

    /// Shift만으로는 글자를 입력할 수 없게 되므로 Ctrl, Alt, Win 중 하나는 있어야 한다.
    pub fn new(modifiers: u32, key: u16) -> Option<Hotkey> {
        (is_key(key) && modifiers & (CTRL | ALT | WIN) != 0).then_some(Hotkey { modifiers, key })
    }

    /// `Ctrl+Alt+D`처럼 적은 글을 읽는다. 대소문자와 앞에 적는 순서는 상관없다.
    pub fn parse(text: &str) -> Option<Hotkey> {
        let mut parts = text.split('+').map(str::trim);
        let key = parts.next_back()?.to_ascii_uppercase();
        let key = match key.as_bytes() {
            // `~` 같은 기호의 코드는 F키의 번호와 겹친다
            [c] if c.is_ascii_alphanumeric() => *c as u16,
            [b'F', number @ ..] if number.iter().all(u8::is_ascii_digit) => {
                key[1..].parse::<u16>().ok().filter(|n| (1..=24).contains(n))? + F1 - 1
            }
            _ => return None,
        };
        let modifiers = parts.try_fold(0, |all, name| {
            let one = MODIFIERS.iter().find(|m| m.1.eq_ignore_ascii_case(name))?;
            Some(all | one.0)
        })?;
        Hotkey::new(modifiers, key)
    }
}

impl fmt::Display for Hotkey {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (bit, name) in MODIFIERS {
            if self.modifiers & bit != 0 {
                write!(f, "{name}+")?;
            }
        }
        match self.key {
            F1..=F24 => write!(f, "F{}", self.key - F1 + 1),
            key => write!(f, "{}", key as u8 as char),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_writes() {
        for modifiers in 0..16 {
            for key in 0..=0xFF {
                let Some(k) = Hotkey::new(modifiers, key) else { continue };
                assert_eq!(Hotkey::parse(&k.to_string()), Some(k), "{k}");
            }
        }
        let all = Hotkey { modifiers: CTRL | ALT | SHIFT | WIN, key: F1 + 10 };
        assert_eq!(all.to_string(), "Ctrl+Alt+Shift+Win+F11");
        assert_eq!(Hotkey::DEFAULT.to_string(), "Ctrl+Alt+D");
    }

    #[test]
    fn accepts_other_ways_to_write_it() {
        for text in ["Ctrl+Alt+D", "alt+ctrl+d", " CTRL + Alt + d ", "Ctrl+Ctrl+Alt+D"] {
            assert_eq!(Hotkey::parse(text), Some(Hotkey::DEFAULT), "{text}");
        }
        assert_eq!(Hotkey::parse("win+shift+f1"), Hotkey::new(WIN | SHIFT, F1));
        assert_eq!(Hotkey::parse("Ctrl+0"), Hotkey::new(CTRL, b'0' as u16));
        assert_eq!(Hotkey::parse("Ctrl+F"), Hotkey::new(CTRL, b'F' as u16));
    }

    #[test]
    fn refuses_keys_that_would_get_in_the_way() {
        let alone = ["D", "7", "F5", "Shift+D", "Shift+F5", "Ctrl", "Ctrl+Alt"];
        let broken = ["", "+", "Ctrl+", "Ctrl+D+E", "D+Ctrl", "Ctrl+F+1", "Meta+D", "Ctrl Alt D"];
        let unknown = ["Ctrl+F0", "Ctrl+F25", "Ctrl+가", "Ctrl+Space", "Ctrl+-", "Ctrl+~", "Ctrl+|"];
        for text in alone.into_iter().chain(broken).chain(unknown) {
            assert_eq!(Hotkey::parse(text), None, "{text}");
        }
    }
}
