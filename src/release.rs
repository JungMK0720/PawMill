/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 배포 파일의 형식
 *
 * 앱(`update`)과 서명 도구(`examples/sign`)가 함께 쓴다.
 * 이미 설치된 옛 버전도 읽어야 하므로 형식을 바꾸면 그 버전들은 업데이트할 수 없게 된다.
 */

use std::fmt;

/// `주.부.수`. 각 자리는 999까지 쓴다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u32, pub u32, pub u32);

impl Version {
    pub fn parse(text: &str) -> Option<Version> {
        let mut n = text.split('.').map(|p| p.parse::<u32>().ok().filter(|n| *n <= 999));
        let v = Version(n.next()??, n.next()??, n.next()??);
        // `+1`이나 `01`처럼 다르게 적은 같은 버전은 받지 않는다
        (n.next().is_none() && v.to_string() == text).then_some(v)
    }

    /// 지금 빌드하는 버전
    pub fn current() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Version(0, 0, 0))
    }

    /// `pawmill.exe --probe`의 종료 코드. 실제로 실행되고 버전도 맞는지 확인하는 데 쓴다.
    /// 시험용 빌드는 값이 달라 배포할 수 없다.
    pub fn probe_code(self) -> i32 {
        let base = if cfg!(feature = "update-test") { 0x2000_0000 } else { 0x4000_0000 };
        base + (self.0 * 1_000_000 + self.1 * 1000 + self.2) as i32
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// `update.txt`의 내용
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub version: Version,
    pub size: u64,
    pub sha256: [u8; 32],
}

impl Manifest {
    /// 내려받을 실행 파일의 최대 크기
    pub const MAX_SIZE: u64 = 32 << 20;

    pub fn to_text(&self) -> String {
        format!("version = {}\nsize = {}\nsha256 = {}\n", self.version, self.size, hex(&self.sha256))
    }

    /// `to_text`가 만드는 것과 한 글자라도 다르면 받지 않는다.
    pub fn parse(text: &str) -> Option<Manifest> {
        let mut values = text.lines().map(|l| l.split_once(" = ").map(|(_, value)| value));
        let m = Manifest {
            version: Version::parse(values.next()??)?,
            size: values.next()??.parse().ok().filter(|n| (1..=Self::MAX_SIZE).contains(n))?,
            sha256: unhex(values.next()??)?,
        };
        (m.to_text() == text).then_some(m)
    }
}

/// `update.pub`에서 공개 키를 읽는다. `#`으로 시작하는 줄은 설명이고, 키가 없으면 `None`이다.
pub fn public_key(text: &str) -> Option<[u8; 64]> {
    unhex(text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#'))?)
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex<const N: usize>(text: &str) -> Option<[u8; N]> {
    if text.len() != N * 2 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0; N];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number() {
        let v = |s| Version::parse(s).unwrap();
        assert!(v("0.10.0") > v("0.9.9") && v("1.0.0") > v("0.999.999"));
        for bad in ["", "1.2", "1.2.3.4", "1.2.x", "1.02.3", "+1.2.3", "1.2.1000", " 1.2.3", "1.2.3-beta"] {
            assert_eq!(Version::parse(bad), None, "{bad}");
        }
        assert_ne!(Version::current(), Version(0, 0, 0), "Cargo.toml의 버전을 앱이 읽지 못한다");
    }

    #[test]
    fn manifest_is_strict() {
        let m = Manifest { version: Version(1, 2, 3), size: 1000, sha256: [0xab; 32] };
        let text = m.to_text();
        assert_eq!(Manifest::parse(&text), Some(m));
        for bad in [
            "",
            "version = 1.2.3\n",
            &text.replace("1000", "0"),
            &text.replace("1000", "33554433"),
            &text.replace("1000", "-1"),
            &text.replace("size", "length"),
            &text.replace("abab", "가"),
            &text.replace("abab", "ABAB"),
            &text.replace('\n', "\r\n"),
            &text[..text.len() - 1],
            &(text.clone() + "extra = 1\n"),
        ] {
            assert_eq!(Manifest::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn key_file() {
        assert_eq!(public_key("# 설명\r\n\r\n"), None);
        assert_eq!(public_key("# 설명\nabcd\n"), None);
        assert_eq!(public_key(&format!("# 설명\r\n{}\r\n", "0f".repeat(64))), Some([15; 64]));
        // 저장소의 키 파일은 비어 있거나 올바른 키여야 한다. 잘못 적으면 업데이트가 조용히 꺼진다
        let text = include_str!("../update.pub");
        let empty = text.lines().all(|l| l.trim().is_empty() || l.starts_with('#'));
        assert!(empty || public_key(text).is_some());
    }
}
