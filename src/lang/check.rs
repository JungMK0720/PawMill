/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 코드에 적힌 영어 문구와 번역표가 맞는지 확인
 *
 * 문구를 더하거나 고치면 여기서 빠진 번역을 알려준다.
 */

use super::{Lang, Table};
use std::{collections::HashMap, fs};

const TABLES: [(&str, Lang); 2] = [("src/lang/ja.rs", Lang::Japanese), ("src/lang/zh.rs", Lang::Chinese)];

#[derive(Debug, PartialEq)]
enum Token {
    Name(String),
    Text(String),
    Mark(char),
}

/// 주석과 공백을 뺀 코드. 문자열은 `\n` 같은 표시를 푼 글이다. 줄 번호와 함께 준다.
fn tokens(code: &str) -> Vec<(usize, Token)> {
    let c: Vec<char> = code.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\0');
    let starts = |i: usize, s: &str| s.chars().enumerate().all(|(k, x)| at(i + k) == x);
    let (mut out, mut i, mut line) = (vec![], 0, 1);
    while i < c.len() {
        let start = i;
        let word = |x: char| x.is_alphanumeric() || x == '_';
        let token = if starts(i, "//") {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
            None
        } else if starts(i, "/*") {
            while i < c.len() && !starts(i, "*/") {
                i += 1;
            }
            i += 2;
            None
        } else if c[i] == 'r' && (at(i + 1) == '"' || starts(i, "r#")) {
            let marks = c[i + 1..].iter().take_while(|x| **x == '#').count();
            let end = format!("\"{}", "#".repeat(marks));
            i += marks + 2;
            let from = i;
            while i < c.len() && !starts(i, &end) {
                i += 1;
            }
            let text = c[from..i].iter().collect();
            i += end.len();
            Some(Token::Text(text))
        } else if c[i] == '"' {
            let mut text = String::new();
            i += 1;
            while i < c.len() && c[i] != '"' {
                if c[i] == '\\' {
                    i += 1;
                    match c[i] {
                        'n' => text.push('\n'),
                        't' => text.push('\t'),
                        'r' => text.push('\r'),
                        'u' => {
                            let code: String = c[i + 2..].iter().take_while(|x| **x != '}').collect();
                            i += code.len() + 2;
                            text.extend(u32::from_str_radix(&code, 16).ok().and_then(char::from_u32));
                        }
                        // 줄 끝의 `\`는 다음 줄의 글까지 잇는다
                        '\r' | '\n' => {
                            while at(i + 1).is_whitespace() {
                                i += 1;
                            }
                        }
                        other => text.push(other),
                    }
                } else {
                    text.push(c[i]);
                }
                i += 1;
            }
            i += 1;
            Some(Token::Text(text))
        } else if c[i] == '\'' && at(i + 1) == '\\' {
            i += 3;
            while i < c.len() && c[i] != '\'' {
                i += 1;
            }
            i += 1;
            None
        } else if c[i] == '\'' && at(i + 2) == '\'' {
            i += 3;
            None
        } else if word(c[i]) {
            while i < c.len() && word(c[i]) {
                i += 1;
            }
            Some(Token::Name(c[start..i].iter().collect()))
        } else {
            i += 1;
            (!c[start].is_whitespace()).then_some(Token::Mark(c[start]))
        };
        out.extend(token.map(|t| (line, t)));
        line += c[start..i.min(c.len())].iter().filter(|x| **x == '\n').count();
    }
    out
}

/*
 * Fixed: 29DEC2026
 * Purpose: 동물 표의 맨 앞에 붙은 분류를 건너뜀
 * Expected Effect: Missing translations of friend names are still found
 */
/// `tr!`, `trf!`, `friend!`, `skin!`에 적힌 영어 문구와 줄 번호. 그 자리에 문구가 없으면 `Err`다.
fn english(code: &str) -> Vec<(usize, Result<String, String>)> {
    let tokens = tokens(code);
    let mut found = vec![];
    for (i, (line, token)) in tokens.iter().enumerate() {
        let Token::Name(name) = token else { continue };
        let skip = match name.as_str() {
            "tr" | "trf" => 1,
            // 이름표, 한국어 이름, 영어 이름
            "skin" => 2,
            // 맨 앞에 분류가 하나 더 있다
            "friend" => 3,
            _ => continue,
        };
        let next = |n: usize| tokens.get(i + n).map(|t| &t.1);
        if next(1) != Some(&Token::Mark('!')) || next(2) != Some(&Token::Mark('(')) {
            continue;
        }
        // 매크로가 자기를 다시 부르는 줄에는 문구가 없다
        if next(3) == Some(&Token::Mark('@')) {
            continue;
        }
        // 문구는 모두 문자열 하나이므로 쉼표까지 두 칸씩이다
        found.push((
            *line,
            match next(3 + skip * 2) {
                Some(Token::Text(text)) => Ok(text.clone()),
                other => Err(format!("{name}!에서 영어 문구를 찾지 못함: {other:?}")),
            },
        ));
    }
    found
}

/// 값이 들어가는 자리의 번호를 작은 것부터 준다. 이름이나 형식을 적은 자리가 있으면 `Err`다.
fn places(text: &str) -> Result<Vec<usize>, String> {
    let (mut found, mut next) = (vec![], 0);
    for part in text.split('{').skip(1) {
        let place = part.split_once('}').map(|p| p.0).ok_or("`}`가 없음")?;
        found.push(if place.is_empty() {
            next += 1;
            next - 1
        } else {
            place
                .parse()
                .map_err(|_| format!("`{{{place}}}` 대신 `{{}}`나 `{{0}}`을 적고 값을 뒤에 넘긴다"))?
        });
    }
    found.sort_unstable();
    Ok(found)
}

/// 표가 문구와 맞지 않는 곳
fn problems(texts: &HashMap<String, String>, file: &str, table: Table) -> Vec<String> {
    let mut out = vec![];
    let mut seen = HashMap::new();
    for (en, own) in table {
        if seen.insert(*en, *own).is_some() {
            out.push(format!("{file}: 두 번 적힘 {en:?}"));
        }
        if !texts.contains_key(*en) {
            out.push(format!("{file}: 코드에 없는 문구 {en:?}"));
        }
        if places(en) != places(own) {
            out.push(format!("{file}: 값이 들어가는 자리가 다름 {en:?} → {own:?}"));
        }
        if en.contains('&') != own.contains('&') {
            out.push(format!("{file}: `&` 단축키가 한쪽에만 있음 {en:?} → {own:?}"));
        }
        if own.trim().is_empty() || own.chars().any(|c| ('가'..='힣').contains(&c)) {
            out.push(format!("{file}: 비었거나 한글이 남음 {en:?} → {own:?}"));
        }
    }
    let missing = texts.iter().filter(|(en, _)| !seen.contains_key(en.as_str()));
    out.extend(missing.map(|(en, place)| format!("{file}: 번역이 없음 {en:?} ({place})")));
    out.sort();
    out
}

#[test]
fn every_text_is_translated() {
    let (mut texts, mut wrong) = (HashMap::new(), vec![]);
    for file in fs::read_dir("src").unwrap().map(|f| f.unwrap().path()) {
        if file.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let code = fs::read_to_string(&file).unwrap().replace("\r\n", "\n");
        let code = code.split("\n#[cfg(test)]\nmod tests").next().unwrap_or("");
        for (line, text) in english(code) {
            let place = format!("{}:{line}", file.display().to_string().replace('\\', "/"));
            match text.and_then(|t| places(&t).map(|_| t)) {
                Ok(text) => {
                    texts.entry(text).or_insert(place);
                }
                Err(why) => wrong.push(format!("{place}: {why}")),
            }
        }
    }
    assert!(texts.len() > 150, "문구를 {}개만 찾음", texts.len());
    for (file, lang) in TABLES {
        // 아직 번역을 시작하지 않은 언어는 넘어간다
        if !lang.table().is_empty() {
            wrong.extend(problems(&texts, file, lang.table()));
        }
    }
    assert!(wrong.is_empty(), "\n{}\n", wrong.join("\n"));
}

#[test]
fn reads_texts_from_code() {
    let code = r##"
        // tr!("설명", "note")
        let quote = '"';
        let raw = r#"tr!("글", "raw")"#;
        tr!("가\n나", "a\n\"b\" \\ \u{2013}");
        trf!(
            "{}",
            "{1} {0}", // 설명
            tr!("안", "inner"),
            '\''
        );
        friend!(Dogs, "dog", "강아지", "Dog", 0, "me")
        tr!(["가"], ["a"]);
        macro_rules! friend { ($id:literal) => { friend!(@ $id, $ko, $en) } }
    "##;
    let found: Vec<_> = english(code).into_iter().map(|(line, t)| (line, t.ok())).collect();
    let some = |s: &str| Some(s.to_string());
    let expected =
        [(5, some("a\n\"b\" \\ –")), (6, some("{1} {0}")), (9, some("inner")), (12, some("Dog")), (13, None)];
    assert_eq!(found, expected);
}

#[test]
fn finds_every_kind_of_mistake() {
    let texts = ["Quit", "{} of {}", "&Size", "Dog"].map(|t| (t.to_string(), "src/a.rs:1".to_string()));
    let texts = HashMap::from(texts);
    let good: Table = &[("Quit", "終了"), ("{} of {}", "{1}の{0}"), ("&Size", "サイズ(&S)"), ("Dog", "イヌ")];
    assert_eq!(problems(&texts, "ja.rs", good), [""; 0]);
    let bad: Table =
        &[("Quit", "종료"), ("Quit", "終了"), ("{} of {}", "{}の{2}"), ("&Size", "サイズ"), ("Cat", "ネコ")];
    let found = problems(&texts, "ja.rs", bad);
    for part in ["두 번", "코드에 없는", "자리가 다름", "단축키", "한글", "(src/a.rs:1)"] {
        assert_eq!(found.iter().filter(|p| p.contains(part)).count(), 1, "{part} {found:?}");
    }
    assert!(places("{name}").is_err() && places("{:02}").is_err());
}
