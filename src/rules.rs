/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 설정 파일 읽기와 앱 분류
 */

use crate::{hotkey::Hotkey, lang::Language, records::Limits, tr};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    General,
    Reading,
    Meeting,
    Excluded,
}

/*
 * Fixed: 24DEC2026
 * Purpose: 설정 파일의 설명을 지금 언어로 적고, 핫키 항목과 게임 폴더를 추가
 * Expected Effect: English users can read and edit the file without a translator, the hotkey can be changed, and games from more launchers are excluded
 */
/// 처음 실행할 때 만들어 주는 설정 파일
pub fn default_config() -> String {
    let notes = [
        tr!(
            "총총 설정. 저장하면 몇 초 안에 반영됩니다.",
            "PawMill settings. Changes take effect a few seconds after you save."
        ),
        tr!(
            "'#'으로 시작하는 줄은 설명입니다.",
            "Lines that start with '#' are notes."
        ),
        tr!(
            "화면 언어(auto/ko/en/ja/zh). auto는 Windows 표시 언어를 따릅니다.",
            "Display language (auto/ko/en/ja/zh). auto follows the Windows display language."
        ),
        tr!(
            "입력이 없어도 작업으로 인정하는 시간(분)",
            "Minutes without input that still count as work"
        ),
        tr!(
            "하루가 바뀌는 시각(0~23)",
            "The hour when a new day starts (0-23)"
        ),
        tr!(
            "여러 PC의 기록을 합칠 폴더. OneDrive처럼 PC끼리 동기화되는 폴더의 전체 경로를 적습니다.",
            "Folder for combining records from several PCs. Use the full path of a folder that syncs, such as OneDrive."
        ),
        tr!(
            "비어 있으면 연동하지 않습니다.",
            "Leave it empty to keep syncing off."
        ),
        tr!(
            "하루 한 번 새 버전을 확인하고 다음 실행 때 적용합니다(on/off). GitHub 배포본에만 해당합니다.",
            "Check for a new version once a day and apply it at the next start (on/off). GitHub downloads only."
        ),
        tr!(
            "러닝머신을 감추고 보이는 핫키. Ctrl, Alt, Win 중 하나와 글자, 숫자, F1~F24를 적습니다. 비우면 쓰지 않습니다.",
            "Hotkey that hides and shows the treadmill: Ctrl, Alt, or Win with a letter, digit, or F1-F24. Leave it empty for none."
        ),
        tr!(
            "앱은 실행 파일 이름, title은 브라우저 창 제목에 든 단어입니다.",
            "app is the name of an exe file, title is a word in the browser window title."
        ),
        tr!(
            "같은 항목을 여러 줄 적을 수 있습니다. 제외가 다른 분류보다 우선합니다.",
            "You can repeat a key on several lines. Exclusions win over every other rule."
        ),
        tr!(
            "이 경로에서 실행된 앱은 게임으로 보고 제외합니다.",
            "Apps started from these folders are treated as games and excluded."
        ),
    ];
    let [about, hash, language, idle, day, sync, off, update, hotkey, app, repeat, games] = notes;
    format!(
        r"# {about}
# {hash}

# {language}
language = auto

# {idle}
idle_minutes = 5
reading_minutes = 10
meeting_minutes = 60

# {day}
day_start_hour = 4

# {sync}
# {off}
sync_folder =

# {update}
auto_update = on

# {hotkey}
hotkey = Ctrl+Alt+D

# {app}
# {repeat}
exclude_title = YouTube
exclude_title = Netflix
exclude_title = 넷플릭스
# {games}
exclude_path = \steamapps\common\
exclude_path = \Epic Games\
exclude_path = \Riot Games\
exclude_path = \XboxGames\
exclude_path = \EA Games\
exclude_path = \Ubisoft Game Launcher\games\
exclude_path = \GOG Galaxy\Games\
exclude_path = \GOG Games\
exclude_path = \Nexon\
# exclude_app = game.exe

reading_app = Acrobat.exe
reading_app = AcroRd32.exe
reading_app = SumatraPDF.exe

meeting_app = Zoom.exe
meeting_app = ms-teams.exe
meeting_app = Teams.exe
meeting_title = Google Meet
meeting_title = Meet -
meeting_title = Meet –
"
    )
}

/// 창 제목은 브라우저에서만 본다. 편집기에서 연 youtube 파일을 영상으로 오해하지 않기 위해서다.
const BROWSERS: &[&str] = &[
    "chrome.exe",
    "msedge.exe",
    "firefox.exe",
    "whale.exe",
    "brave.exe",
    "opera.exe",
    "vivaldi.exe",
    "arc.exe",
    "applicationframehost.exe",
];

/// 분류 규칙이 확인하는 것
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// 실행 파일 이름
    App,
    /// 브라우저 창 제목에 든 단어
    Title,
    /// 실행 파일이 있는 폴더 경로의 일부
    Path,
}

/// 분류 규칙을 적는 키. 설정 창에도 이 순서로 보인다.
pub const KEYS: [(&str, Class, By); 9] = [
    ("exclude_app", Class::Excluded, By::App),
    ("exclude_title", Class::Excluded, By::Title),
    ("exclude_path", Class::Excluded, By::Path),
    ("reading_app", Class::Reading, By::App),
    ("reading_title", Class::Reading, By::Title),
    ("reading_path", Class::Reading, By::Path),
    ("meeting_app", Class::Meeting, By::App),
    ("meeting_title", Class::Meeting, By::Title),
    ("meeting_path", Class::Meeting, By::Path),
];

/// 분류 규칙 하나. 설정 파일에는 `exclude_app = game.exe`처럼 적는다.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// `KEYS`에서의 자리
    pub key: usize,
    pub value: String,
}

impl Rule {
    fn parse(key: &str, value: &str) -> Option<Rule> {
        let key = KEYS.iter().position(|k| k.0 == key)?;
        // 빈 글은 어떤 제목과 경로에도 들어 있으므로 규칙으로 보지 않는다
        (!value.is_empty()).then(|| Rule { key, value: value.into() })
    }

    /// 사용자가 적은 글을 규칙에 맞게 다듬는다. 쓸 수 없는 글이면 이유를 돌려준다.
    pub fn new(key: usize, text: &str) -> Result<Rule, &'static str> {
        // 창 제목에는 줄바꿈이 들어 있을 수 있다
        let text = text.trim().lines().next().unwrap_or("");
        let path = text.trim_matches('"').trim().replace('/', "\\");
        let exe = path.to_lowercase().ends_with(".exe");
        let value = match KEYS[key].2 {
            _ if text.is_empty() => return Err(tr!("내용을 적어 주세요.", "Enter a value.")),
            By::Title => text.into(),
            By::App => {
                let name = file_name(&path);
                if name.is_empty() || name.contains(['<', '>', ':', '"', '|', '?', '*']) {
                    return Err(tr!(
                        "앱의 파일 이름을 적어 주세요. 예: game.exe",
                        "Enter a file name, such as game.exe."
                    ));
                }
                format!("{name}{}", if exe { "" } else { ".exe" })
            }
            // `\`만 적으면 모든 앱에 해당한다
            By::Path if !path.contains('\\') || path.trim_matches('\\').is_empty() => {
                return Err(tr!(
                    "폴더 경로를 적어 주세요. 예: D:\\Games\\",
                    "Enter a folder path, such as D:\\Games\\."
                ));
            }
            // 이름이 비슷한 다른 폴더까지 해당하지 않도록 끝에 `\`를 붙인다
            By::Path => format!("{path}{}", if exe || path.ends_with('\\') { "" } else { "\\" }),
        };
        Ok(Rule { key, value })
    }
}

/*
 * Fixed: 24DEC2026
 * Purpose: 연동 폴더, 자동 업데이트, 핫키, 모두 열기 설정을 추가하고 분류 규칙을 목록 하나로 모음
 * Expected Effect: Users can change syncing, updates, and the hotkey in one file, and mix any category with any rule
 */
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub language: Language,
    pub limits: Limits,
    pub day_start_hour: i64,
    /// 연동 폴더의 전체 경로. 비어 있으면 꺼짐
    pub sync_folder: String,
    pub auto_update: bool,
    /// 러닝머신을 감추고 보이는 핫키. 없으면 꺼짐
    pub hotkey: Option<Hotkey>,
    /// 잠긴 것까지 모두 고를 수 있게 한다. 만들고 확인하는 사람을 위한 것이라 설정 창에는 없다.
    pub unlock_all: bool,
    /// 비교하기 쉽게 소문자로 바꿔 둔다
    rules: Vec<Rule>,
}

impl Default for Config {
    fn default() -> Self {
        Config::parse(&default_config())
    }
}

impl Config {
    /*
     * Fixed: 24DEC2026
     * Purpose: 핫키를 읽고, 연동 폴더를 비운 줄이 앞줄보다 우선하게 함
     * Expected Effect: Clearing a value in the last line always turns the feature off
     */
    /// 모르는 항목과 잘못된 값은 무시하고 기본값을 쓴다. 같은 항목이 여러 줄이면 마지막 줄을 따른다.
    pub fn parse(text: &str) -> Config {
        let mut c = Config {
            language: Language::Auto,
            limits: Limits { general: 300, reading: 600, meeting: 3600 },
            day_start_hour: 4,
            sync_folder: String::new(),
            auto_update: true,
            hotkey: Some(Hotkey::DEFAULT),
            unlock_all: false,
            rules: vec![],
        };
        for (key, value) in text.lines().filter_map(entry) {
            let minutes = value.parse::<i64>().ok().filter(|m| (1..=600).contains(m)).map(|m| m * 60);
            let lower = value.to_lowercase();
            match key {
                "language" => c.language = Language::parse(&lower).unwrap_or(c.language),
                "idle_minutes" => c.limits.general = minutes.unwrap_or(c.limits.general),
                "reading_minutes" => c.limits.reading = minutes.unwrap_or(c.limits.reading),
                "meeting_minutes" => c.limits.meeting = minutes.unwrap_or(c.limits.meeting),
                "day_start_hour" => {
                    if let Some(h) = value.parse().ok().filter(|h| (0..24).contains(h)) {
                        c.day_start_hour = h;
                    }
                }
                "sync_folder" => {
                    // 탐색기의 "경로로 복사"는 따옴표를 붙인다
                    let path = value.trim_matches('"');
                    if path.is_empty() || Path::new(path).is_absolute() {
                        c.sync_folder = path.to_string();
                    }
                }
                "auto_update" => match lower.as_str() {
                    "on" => c.auto_update = true,
                    "off" => c.auto_update = false,
                    _ => {}
                },
                "hotkey" if value.is_empty() => c.hotkey = None,
                "hotkey" => c.hotkey = Hotkey::parse(value).or(c.hotkey),
                "unlock_all" => c.unlock_all = lower == "on",
                _ => c.rules.extend(Rule::parse(key, &lower)),
            }
        }
        c
    }

    pub fn is_browser(path: &str) -> bool {
        BROWSERS.contains(&file_name(&path.to_lowercase()))
    }

    /*
     * Fixed: 24DEC2026
     * Purpose: 분류마다 따로 있던 목록 대신 규칙 목록 하나로 판단
     * Expected Effect: Reading and meeting rules can also match a folder
     */
    /// `path`는 맨 앞 앱의 실행 파일 경로, `title`은 창 제목이다.
    pub fn classify(&self, path: &str, title: &str) -> Class {
        let path = path.to_lowercase();
        let app = file_name(&path);
        let title = if Config::is_browser(&path) { title.to_lowercase() } else { String::new() };
        let fits = |r: &Rule| match KEYS[r.key].2 {
            By::App => r.value == app,
            By::Title => title.contains(&r.value),
            By::Path => path.contains(&r.value),
        };
        let mut order = [Class::Excluded, Class::Meeting, Class::Reading].into_iter();
        let found = order.find(|&c| self.rules.iter().any(|r| KEYS[r.key].1 == c && fits(r)));
        found.unwrap_or(Class::General)
    }
}

pub fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

const BOM: char = '\u{feff}';

/// `키 = 값` 줄을 나눈다. 설명 줄이나 다른 글이면 없다.
fn entry(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.trim_start_matches(BOM).split_once('=')?;
    let key = key.trim();
    (!key.starts_with('#')).then_some((key, value.trim()))
}

/// 설정 파일에 있는 분류 규칙. 적힌 글자 그대로, 적힌 순서대로 준다.
pub fn rules(text: &str) -> Vec<Rule> {
    text.lines().filter_map(entry).filter_map(|(key, value)| Rule::parse(key, value)).collect()
}

/// 설정 파일을 줄 단위로 고친다. 고치지 않은 줄은 줄바꿈까지 그대로 둔다.
fn edit(text: &str, change: impl FnOnce(&mut Vec<String>, &str)) -> String {
    let body = text.trim_start_matches(BOM);
    let newline = if body.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = body.split_inclusive('\n').map(String::from).collect();
    change(&mut lines, newline);
    text[..text.len() - body.len()].to_string() + &lines.concat()
}

/// 이 키를 적은 마지막 줄. 같은 키가 여러 줄이면 이 줄의 값이 쓰인다.
fn last(lines: &[String], key: &str) -> Option<usize> {
    lines.iter().rposition(|l| entry(l).is_some_and(|e| e.0 == key))
}

/// 설정 파일에서 이 키의 값만 바꾼다. 없는 키면 한 줄 더한다.
pub fn set(text: &str, key: &str, value: &str) -> String {
    if !text.lines().filter_map(entry).any(|e| e.0 == key) {
        return add(text, key, value);
    }
    edit(text, |lines, _| {
        let Some(line) = last(lines, key).map(|i| &mut lines[i]) else { return };
        let (start, end) = (line.find('=').map_or(0, |i| i + 1), line.trim_end_matches(['\r', '\n']).len());
        // `키=값`처럼 붙여 적었으면 그대로 붙여 적는다
        let space = if value.is_empty() || !line[..start].ends_with(" =") { "" } else { " " };
        *line = format!("{}{space}{value}{}", &line[..start], &line[end..]);
    })
}

/// 여러 번 적을 수 있는 키를 한 줄 더한다. 같은 키의 마지막 줄 다음이나 맨 끝에 적는다.
pub fn add(text: &str, key: &str, value: &str) -> String {
    edit(text, |lines, newline| {
        let at = last(lines, key).map_or(lines.len(), |i| i + 1);
        if let Some(before) = lines[..at].last_mut().filter(|l| !l.ends_with('\n')) {
            before.push_str(newline);
        }
        lines.insert(at, format!("{key} = {value}").trim_end().to_string() + newline);
    })
}

/// 이 키와 값을 적은 줄을 모두 지운다. 규칙은 대소문자를 가리지 않으므로 여기서도 가리지 않는다.
pub fn remove(text: &str, key: &str, value: &str) -> String {
    let value = value.to_lowercase();
    let same = |line: &String| entry(line).is_some_and(|e| e.0 == key && e.1.to_lowercase() == value);
    edit(text, |lines, _| lines.retain(|l| !same(l)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::Lang;
    const CHROME: &str = r"C:\Program Files\Google\Chrome\Application\chrome.exe";

    #[test]
    fn default_rules() {
        let c = Config::default();
        assert_eq!(c.classify(CHROME, "강아지 영상 - YouTube - Chrome"), Class::Excluded);
        assert_eq!(c.classify(CHROME, "Rust 문서 - Chrome"), Class::General);
        assert_eq!(c.classify(CHROME, "Meet - abc-defg-hij - Chrome"), Class::Meeting);
        assert_eq!(c.classify(r"D:\Steam\steamapps\common\Game\game.exe", ""), Class::Excluded);
        assert_eq!(c.classify(r"C:\Zoom\bin\Zoom.exe", "회의"), Class::Meeting);
        assert_eq!(c.classify(r"C:\Adobe\Acrobat.exe", ""), Class::Reading);
        assert_eq!(c.classify("", ""), Class::General);
    }

    #[test]
    fn sync_is_off_unless_a_full_path_is_given() {
        assert_eq!(Config::default().sync_folder, "");
        assert_eq!(Config::parse("sync_folder = 폴더").sync_folder, "");
        assert_eq!(Config::parse(r"sync_folder = D:\내 드라이브 ").sync_folder, r"D:\내 드라이브");
        assert_eq!(Config::parse(r#"sync_folder = "\\nas\기록""#).sync_folder, r"\\nas\기록");
    }

    #[test]
    fn language_follows_windows_unless_chosen() {
        assert_eq!(Config::default().language, Language::Auto);
        assert_eq!(Config::parse("language = ja").language, Language::Only(Lang::Japanese));
        assert_eq!(Config::parse("language = EN").language, Language::Only(Lang::English));
        assert_eq!(Config::parse("language = ko\nlanguage = 한국어").language, Language::Only(Lang::Korean));
    }

    #[test]
    fn hotkey_is_on_unless_left_empty() {
        let hotkey = |text: &str| Config::parse(text).hotkey;
        assert_eq!((hotkey(""), Config::default().hotkey), (Some(Hotkey::DEFAULT), Some(Hotkey::DEFAULT)));
        assert_eq!(hotkey("hotkey ="), None);
        assert_eq!(hotkey("hotkey = Ctrl+Shift+F9"), Hotkey::parse("Ctrl+Shift+F9"));
        // 잘못된 값은 앞에 적은 값을 바꾸지 않는다
        assert_eq!(hotkey("hotkey =\nhotkey = D"), None);
        assert_eq!(hotkey("hotkey = 없음"), Some(Hotkey::DEFAULT));
    }

    #[test]
    fn title_rules_only_apply_to_browsers() {
        let c = Config::default();
        assert_eq!(c.classify(r"C:\VS Code\Code.exe", "youtube.ts - Code"), Class::General);
    }

    #[test]
    fn auto_update_is_on_unless_turned_off() {
        assert!(Config::default().auto_update && Config::parse("").auto_update);
        assert!(!Config::parse("auto_update = OFF").auto_update);
        assert!(!Config::parse("auto_update = off\nauto_update = maybe").auto_update);
    }

    #[test]
    fn everything_stays_locked_unless_asked() {
        assert!(!Config::default().unlock_all && !Config::parse("unlock_all = ").unlock_all);
        assert!(Config::parse("unlock_all = ON").unlock_all);
        assert!(!Config::parse("unlock_all = on\nunlock_all = off").unlock_all);
    }

    #[test]
    fn exclusion_wins_and_bad_values_are_ignored() {
        let c = Config::parse("idle_minutes = 0\nreading_minutes = 여덟\nday_start_hour = 24\nmeeting_app = a.exe\nexclude_app = A.EXE\n이상한 줄\n# exclude_app = b.exe");
        assert_eq!(c.limits, Limits { general: 300, reading: 600, meeting: 3600 });
        assert_eq!(c.day_start_hour, 4);
        assert_eq!(c.classify("a.exe", ""), Class::Excluded);
        assert_eq!(c.classify("b.exe", ""), Class::General);
    }

    #[test]
    fn saving_changes_one_line_only() {
        let text = default_config();
        for (key, value) in [
            ("language", "ko"),
            ("idle_minutes", "10"),
            ("day_start_hour", "0"),
            ("sync_folder", r"D:\내 드라이브"),
            ("auto_update", "off"),
            ("hotkey", "Ctrl+Shift+F9"),
            ("hotkey", ""),
        ] {
            let new = set(&text, key, value);
            assert_eq!(new.lines().count(), text.lines().count());
            let changed: Vec<_> =
                text.lines().zip(new.lines()).filter(|(a, b)| a != b).map(|c| c.1).collect();
            assert_eq!(changed, [format!("{key} = {value}").trim_end()]);
        }
        assert_eq!(set(&text, "sync_folder", ""), text);
    }

    /// 사용자가 메모장으로 고친 파일. BOM과 CRLF가 있고 마지막 줄은 줄바꿈 없이 끝난다.
    #[test]
    fn saving_keeps_everything_else() {
        let text = "\u{feff}# 메모\r\n  idle_minutes=5  \r\n모르는 줄\r\nfoo = 1\r\n# hotkey = 옛것\r\nhotkey\t= Ctrl+Q\r\n\r\n끝";
        assert_eq!(set(text, "idle_minutes", "7"), text.replace("=5  ", "=7"));
        assert_eq!(set(text, "hotkey", ""), text.replace("= Ctrl+Q", "="));
        assert_eq!(set(text, "language", "en"), format!("{text}\r\nlanguage = en\r\n"));
        assert_eq!(set(text, "sync_folder", ""), format!("{text}\r\nsync_folder =\r\n"));
        // 첫 줄을 바꾸거나 지워도 BOM은 남는다
        let text = "\u{feff}exclude_app = a.exe\nlanguage = ko";
        assert_eq!(set(text, "language", "en"), "\u{feff}exclude_app = a.exe\nlanguage = en");
        assert_eq!(set(text, "exclude_app", "b.exe"), "\u{feff}exclude_app = b.exe\nlanguage = ko");
        assert_eq!(remove(text, "exclude_app", "a.exe"), "\u{feff}language = ko");
    }

    #[test]
    fn saving_to_an_empty_file() {
        assert_eq!(set("", "language", "ko"), "language = ko\n");
        assert_eq!(set("\u{feff}", "language", "ko"), "\u{feff}language = ko\n");
        assert_eq!(set("\r\n", "language", "ko"), "\r\nlanguage = ko\r\n");
        assert_eq!(remove("", "exclude_app", "a.exe"), "");
    }

    #[test]
    fn saving_a_repeated_key_changes_the_line_in_use() {
        let text = "sync_folder = D:\\A\nidle_minutes = 3\nsync_folder = D:\\B\nidle_minutes = 없음\n";
        assert_eq!(Config::parse(text).sync_folder, "D:\\B");
        let off = set(text, "sync_folder", "");
        assert_eq!(off, text.replace("sync_folder = D:\\B", "sync_folder ="));
        assert_eq!(Config::parse(&off).sync_folder, "");
        assert_eq!(Config::parse(&set(text, "idle_minutes", "8")).limits.general, 480);
    }

    #[test]
    fn rules_are_added_and_removed() {
        let text = default_config();
        let new = add(&text, "exclude_title", "티빙");
        assert!(new.contains("exclude_title = 넷플릭스\nexclude_title = 티빙\n#"), "같은 키 옆에 적는다");
        assert_eq!(rules(&new).len(), rules(&text).len() + 1);
        assert_eq!(remove(&new, "exclude_title", "티빙"), text);
        // 설명 줄의 예시는 그대로 두고 맨 끝에 적는다
        let new = add(&text, "exclude_app", "Game.exe");
        assert_eq!(new, format!("{text}exclude_app = Game.exe\n"));
        assert_eq!(rules(&new).last(), Some(&Rule { key: 0, value: "Game.exe".into() }));
        assert_eq!(remove(&new, "exclude_app", "game.EXE"), text);
        let twice = "exclude_app = A.exe\r\nreading_app = a.exe\r\nexclude_app=a.EXE\r\n";
        assert_eq!(remove(twice, "exclude_app", "a.exe"), "reading_app = a.exe\r\n");
    }

    #[test]
    fn every_kind_of_rule_works() {
        for (i, &(key, class, by)) in KEYS.iter().enumerate() {
            let rule = Rule::new(i, "D:/Books/Reader.EXE").unwrap();
            let c = Config::parse(&add("", key, &rule.value));
            assert_eq!(
                c.classify(r"d:\books\READER.exe", ""),
                if by == By::Title { Class::General } else { class }
            );
            assert_eq!(
                c.classify(CHROME, "d:/books/reader.exe"),
                if by == By::Title { class } else { Class::General }
            );
        }
    }

    #[test]
    fn typed_rules_are_tidied_or_refused() {
        let rule = |key: usize, text: &str| Rule::new(key, text).map(|r| r.value).ok();
        let some = |text: &str| Some(text.to_string());
        let [app, title, path] = [0, 1, 2];
        assert_eq!(rule(app, " Game "), some("Game.exe"));
        assert_eq!(rule(app, "game.EXE"), some("game.EXE"));
        assert_eq!(rule(app, r#""D:\My Games\a b.exe""#), some("a b.exe"));
        assert_eq!(rule(title, " Meet – "), some("Meet –"));
        assert_eq!(rule(title, "첫 줄\r\n둘째 줄"), some("첫 줄"));
        assert_eq!(rule(path, "D:/Games"), some(r"D:\Games\"));
        assert_eq!(rule(path, r"\steamapps\common\"), some(r"\steamapps\common\"));
        assert_eq!(rule(path, r"D:\Games\a.exe"), some(r"D:\Games\a.exe"));
        for (key, text) in [(app, ""), (title, "  "), (path, "\t"), (app, r"D:\Games\"), (app, "*.exe")] {
            assert_eq!(rule(key, text), None, "{text}");
        }
        for text in ["Games", r"\", "//", "D:"] {
            assert_eq!(rule(path, text), None, "{text}");
        }
    }
}
