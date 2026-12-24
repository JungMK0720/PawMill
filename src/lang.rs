/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 화면 언어와 문구 고르기
 *
 * 한국어와 영어는 쓰는 자리에 나란히 적는다: `tr!("도감", "Collection")`
 * 다른 언어는 `lang/` 아래 언어마다 하나인 표에 영어 문구를 열쇠로 적는다. 표에 없으면 영어로 보인다.
 */

#[cfg(test)]
mod check;
mod ja;
mod zh;

use std::{
    fmt::{Display, Write},
    sync::atomic::{AtomicU8, Ordering},
};

/// 영어 문구와 번역
type Table = &'static [(&'static str, &'static str)];

/// 화면에 쓰는 언어
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Korean,
    English,
    Japanese,
    Chinese,
}

static NOW: AtomicU8 = AtomicU8::new(Lang::Korean as u8);

impl Lang {
    pub const ALL: [Lang; 4] = [Lang::Korean, Lang::English, Lang::Japanese, Lang::Chinese];

    /// Windows 표시 언어의 번호(LANGID)에 맞는 언어
    pub fn from_windows(id: u16) -> Lang {
        match (id & 0x3FF, id) {
            (0x12, _) => Lang::Korean,
            (0x11, _) => Lang::Japanese,
            // 간체를 쓰는 중국과 싱가포르. 번체를 쓰는 대만, 홍콩, 마카오는 영어로 보여준다.
            (_, 0x0004 | 0x0804 | 0x1004) => Lang::Chinese,
            _ => Lang::English,
        }
    }

    /// 설정 파일에 적는 이름
    fn id(self) -> &'static str {
        match self {
            Lang::Korean => "ko",
            Lang::English => "en",
            Lang::Japanese => "ja",
            Lang::Chinese => "zh",
        }
    }

    /// 언어 고르기에 보이는 이름. 어느 화면에서든 찾을 수 있게 그 언어로 적는다.
    pub fn title(self) -> &'static str {
        match self {
            Lang::Korean => "한국어",
            Lang::English => "English",
            Lang::Japanese => "日本語",
            Lang::Chinese => "简体中文",
        }
    }

    /// 원어민의 확인을 아직 받지 못한 번역인지
    pub fn on_trial(self) -> bool {
        matches!(self, Lang::Japanese | Lang::Chinese)
    }

    /// 화면에 쓰는 글꼴. 맑은 고딕은 `\`를 원화 기호로 그리므로 한국어에만 쓴다.
    pub fn font(self) -> &'static str {
        match self {
            Lang::Korean => "맑은 고딕",
            Lang::English => "Segoe UI",
            Lang::Japanese => "Yu Gothic UI",
            Lang::Chinese => "Microsoft YaHei UI",
        }
    }

    fn table(self) -> Table {
        match self {
            Lang::Korean | Lang::English => &[],
            Lang::Japanese => ja::TEXT,
            Lang::Chinese => zh::TEXT,
        }
    }
}

/// 설정 파일의 `language`
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// Windows 표시 언어를 따른다
    #[default]
    Auto,
    Only(Lang),
}

impl Language {
    pub fn parse(text: &str) -> Option<Language> {
        match text {
            "auto" => Some(Language::Auto),
            _ => Lang::ALL.into_iter().find(|l| l.id() == text).map(Language::Only),
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Language::Auto => "auto",
            Language::Only(lang) => lang.id(),
        }
    }

    pub fn resolve(self, windows: Lang) -> Lang {
        match self {
            Language::Auto => windows,
            Language::Only(lang) => lang,
        }
    }
}

/// 앞으로 고를 문구의 언어를 정한다. 바뀌었으면 참.
pub fn set(lang: Lang) -> bool {
    NOW.swap(lang as u8, Ordering::Relaxed) != lang as u8
}

/// 지금 화면 언어
pub fn now() -> Lang {
    Lang::ALL[NOW.load(Ordering::Relaxed) as usize]
}

/// 화면에 보여주는 앱 이름
pub fn name() -> &'static str {
    match now() {
        Lang::Korean => "총총",
        _ => "PawMill",
    }
}

/// 날짜에 적는 달. 영어는 이름이고 나머지는 숫자다.
pub fn month(month: i64) -> String {
    const NAMES: [&str; 12] =
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    match now() {
        Lang::English => NAMES[month as usize - 1].into(),
        _ => month.to_string(),
    }
}

/// 지금 언어의 문구를 고른다. 보통은 `tr!`을 쓴다.
pub fn pick(ko: &'static str, en: &'static str) -> &'static str {
    match now() {
        Lang::Korean => ko,
        lang => find(lang.table(), en),
    }
}

fn find(table: Table, en: &'static str) -> &'static str {
    table.iter().find(|t| t.0 == en).map_or(en, |t| t.1)
}

/// 번역문의 `{}`, `{0}`, `{1}` 자리에 값을 넣는다. `format!`은 컴파일할 때 아는 문구에만 쓸 수 있다.
pub fn fill(text: &str, values: &[&dyn Display]) -> String {
    let mut out = String::new();
    let (mut rest, mut next) = (text, 0);
    while let Some((before, (place, after))) =
        rest.split_once('{').and_then(|(before, r)| Some((before, r.split_once('}')?)))
    {
        out += before;
        let at = place.parse().unwrap_or(next);
        next += place.is_empty() as usize;
        if let Some(value) = values.get(at) {
            let _ = write!(out, "{value}");
        }
        rest = after;
    }
    out + rest
}

/// 지금 언어의 문구를 고른다.
#[macro_export]
macro_rules! tr {
    ($ko:literal, $en:literal $(,)?) => {
        $crate::lang::pick($ko, $en)
    };
}

/*
 * Fixed: 24DEC2026
 * Purpose: 한국어와 영어 말고도 표에 적은 언어로 보여줄 수 있게 함
 * Expected Effect: A new language needs one table file, and the code keeps showing Korean and English side by side
 */
/// `format!`처럼 값을 넣은 문구를 만든다. 모든 언어에 같은 값을 넣는다.
/// 번역표도 쓸 수 있도록 `{name}` 대신 `{}`나 `{0}`을 적고 값은 뒤에 넘긴다.
/// `trf!("오늘 {}", "Today {}", time)`
#[macro_export]
macro_rules! trf {
    ($ko:literal, $en:literal $(, $value:expr)* $(,)?) => {
        match $crate::lang::now() {
            $crate::lang::Lang::Korean => format!($ko $(, $value)*),
            $crate::lang::Lang::English => format!($en $(, $value)*),
            _ => $crate::lang::fill($crate::lang::pick($ko, $en), &[$(&$value as &dyn std::fmt::Display),*]),
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    // 다른 테스트가 한국어 문구를 확인하므로 여기서 `set`을 부르지 않는다
    #[test]
    fn follows_windows_unless_chosen() {
        let auto = |ids: &[u16], lang| {
            assert!(ids.iter().all(|&id| Language::Auto.resolve(Lang::from_windows(id)) == lang), "{lang:?}");
        };
        auto(&[0x0412], Lang::Korean);
        auto(&[0x0411], Lang::Japanese);
        // 중국, 싱가포르
        auto(&[0x0804, 0x1004], Lang::Chinese);
        // 미국, 대만, 홍콩, 마카오, 프랑스
        auto(&[0x0409, 0x0404, 0x0C04, 0x1404, 0x040C], Lang::English);
        assert_eq!(Language::Only(Lang::English).resolve(Lang::Korean), Lang::English);
    }

    #[test]
    fn names_in_the_config_file() {
        // 1.0.0에서 쓰던 auto, ko, en은 바꾸면 안 된다
        let names = ["ko", "en", "ja", "zh"];
        for (name, lang) in names.into_iter().zip(Lang::ALL) {
            assert_eq!(Language::parse(name), Some(Language::Only(lang)));
            assert_eq!(Language::Only(lang).id(), name);
        }
        assert_eq!(Language::parse(Language::Auto.id()), Some(Language::Auto));
        assert_eq!(Language::parse("fr"), None);
        assert!(Lang::ALL.iter().enumerate().all(|(i, &l)| l as usize == i));
    }

    #[test]
    fn puts_values_into_the_text() {
        assert_eq!(trf!("앞으로 {}", "{} to go", "3:42"), "앞으로 3:42");
        assert_eq!(trf!("{} {}", "{1} {0}", 1, 2), "1 2");
        assert_eq!(tr!("도감", "Collection"), "도감");
        assert_eq!(fill("{}月{}日 {}", &[&12, &24, &"4:05"]), "12月24日 4:05");
        assert_eq!(fill("{1} {2}, {0}", &[&2026, &"Dec", &24]), "Dec 24, 2026");
        // 값에 든 괄호는 그대로 둔다
        assert_eq!(fill("이름 {}", &[&"{0}{"]), "이름 {0}{");
        assert_eq!(fill("값이 없는 {", &[]), "값이 없는 {");
    }

    #[test]
    fn falls_back_to_english() {
        let table: Table = &[("Friends", "図鑑")];
        assert_eq!((find(table, "Friends"), find(table, "Quit")), ("図鑑", "Quit"));
    }
}
