/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 한국어와 영어 문구 고르기
 *
 * 두 언어를 쓰는 자리에 나란히 적는다: `tr!("도감", "Friends")`
 */

use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);

/// 설정 파일의 `language`
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// Windows 표시 언어가 한국어면 한국어, 아니면 영어
    #[default]
    Auto,
    Korean,
    English,
}

impl Language {
    pub fn parse(text: &str) -> Option<Language> {
        Some(match text {
            "auto" => Language::Auto,
            "ko" => Language::Korean,
            "en" => Language::English,
            _ => return None,
        })
    }

    pub fn id(self) -> &'static str {
        match self {
            Language::Auto => "auto",
            Language::Korean => "ko",
            Language::English => "en",
        }
    }

    pub fn is_english(self, korean_windows: bool) -> bool {
        self == Language::English || (self == Language::Auto && !korean_windows)
    }
}

/// 앞으로 고를 문구의 언어를 정한다. 바뀌었으면 참.
pub fn set(english: bool) -> bool {
    ENGLISH.swap(english, Ordering::Relaxed) != english
}

pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

/// 화면에 보여주는 앱 이름
pub fn name() -> &'static str {
    crate::tr!("총총", "PawMill")
}

/// 지금 언어의 문구를 고른다.
#[macro_export]
macro_rules! tr {
    ($ko:expr, $en:expr $(,)?) => {
        if $crate::lang::english() {
            $en
        } else {
            $ko
        }
    };
}

/// `format!`처럼 값을 넣은 문구를 만든다. 두 문구에 같은 값을 넣는다.
/// `trf!("오늘 {}", "Today {}", time)`
#[macro_export]
macro_rules! trf {
    ($ko:literal, $en:literal $(, $value:expr)* $(,)?) => {
        if $crate::lang::english() {
            format!($en $(, $value)*)
        } else {
            format!($ko $(, $value)*)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    // 다른 테스트가 한국어 문구를 확인하므로 여기서 `set`을 부르지 않는다
    #[test]
    fn follows_windows_unless_chosen() {
        let on = |l: Language| (l.is_english(true), l.is_english(false));
        assert_eq!(on(Language::Auto), (false, true));
        assert_eq!(on(Language::Korean), (false, false));
        assert_eq!(on(Language::English), (true, true));
    }

    #[test]
    fn names_in_the_config_file() {
        for l in [Language::Auto, Language::Korean, Language::English] {
            assert_eq!(Language::parse(l.id()), Some(l));
        }
        assert_eq!(Language::parse("fr"), None);
    }

    #[test]
    fn puts_values_into_the_text() {
        let left = "3:42";
        assert_eq!(trf!("앞으로 {left}", "{left} to go"), "앞으로 3:42");
        assert_eq!(trf!("{} {}", "{1} {0}", 1, 2), "1 2");
        assert_eq!(tr!("도감", "Friends"), "도감");
    }
}
