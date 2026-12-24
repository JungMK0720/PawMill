/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 설정 파일 읽기와 앱 분류
 */

use crate::{lang::Language, records::Limits, tr};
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
 * Purpose: 설정 파일의 설명을 지금 언어로 적음
 * Expected Effect: English users can read and edit the file without a translator
 */
/// 처음 실행할 때 만들어 주는 설정 파일
pub fn default_config() -> String {
    let notes = tr!(
        [
            "총총 설정. 저장하면 몇 초 안에 반영됩니다.",
            "'#'으로 시작하는 줄은 설명입니다.",
            "화면 언어(auto/ko/en). auto는 Windows 표시 언어를 따릅니다.",
            "입력이 없어도 작업으로 인정하는 시간(분)",
            "하루가 바뀌는 시각(0~23)",
            "여러 PC의 기록을 합칠 폴더. OneDrive처럼 PC끼리 동기화되는 폴더의 전체 경로를 적습니다.",
            "비어 있으면 연동하지 않습니다.",
            "하루 한 번 새 버전을 확인하고 다음 실행 때 적용합니다(on/off). GitHub 배포본에만 해당합니다.",
            "앱은 실행 파일 이름, title은 브라우저 창 제목에 든 단어입니다.",
            "같은 항목을 여러 줄 적을 수 있습니다. 제외가 다른 분류보다 우선합니다.",
            "이 경로에서 실행된 앱은 게임으로 보고 제외합니다.",
        ],
        [
            "PawMill settings. Changes take effect a few seconds after you save.",
            "Lines that start with '#' are notes.",
            "Display language (auto/ko/en). auto follows the Windows display language.",
            "Minutes without input that still count as work",
            "The hour when a new day starts (0-23)",
            "Folder for combining records from several PCs. Use the full path of a folder that syncs, such as OneDrive.",
            "Leave it empty to keep syncing off.",
            "Check for a new version once a day and apply it at the next start (on/off). GitHub downloads only.",
            "app is the name of an exe file, title is a word in the browser window title.",
            "You can repeat a key on several lines. Exclusions win over every other rule.",
            "Apps started from these folders are treated as games and excluded.",
        ]
    );
    let [about, hash, language, idle, day, sync, off, update, app, repeat, games] = notes;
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

/*
 * Fixed: 24DEC2026
 * Purpose: 연동 폴더와 자동 업데이트 설정을 추가
 * Expected Effect: Users can turn syncing and updates on or off in one file
 */
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub language: Language,
    pub limits: Limits,
    pub day_start_hour: i64,
    /// 연동 폴더의 전체 경로. 비어 있으면 꺼짐
    pub sync_folder: String,
    pub auto_update: bool,
    exclude_app: Vec<String>,
    exclude_title: Vec<String>,
    exclude_path: Vec<String>,
    reading_app: Vec<String>,
    reading_title: Vec<String>,
    meeting_app: Vec<String>,
    meeting_title: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config::parse(&default_config())
    }
}

impl Config {
    /// 모르는 항목과 잘못된 값은 무시하고 기본값을 쓴다.
    pub fn parse(text: &str) -> Config {
        let mut c = Config {
            language: Language::Auto,
            limits: Limits { general: 300, reading: 600, meeting: 3600 },
            day_start_hour: 4,
            sync_folder: String::new(),
            auto_update: true,
            exclude_app: vec![],
            exclude_title: vec![],
            exclude_path: vec![],
            reading_app: vec![],
            reading_title: vec![],
            meeting_app: vec![],
            meeting_title: vec![],
        };
        for line in text.trim_start_matches('\u{feff}').lines() {
            let line = line.trim();
            let Some((key, value)) = line.split_once('=') else { continue };
            let (key, value) = (key.trim(), value.trim());
            if key.starts_with('#') || value.is_empty() {
                continue;
            }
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
                    if Path::new(path).is_absolute() {
                        c.sync_folder = path.to_string();
                    }
                }
                "auto_update" => match lower.as_str() {
                    "on" => c.auto_update = true,
                    "off" => c.auto_update = false,
                    _ => {}
                },
                "exclude_app" => c.exclude_app.push(lower),
                "exclude_title" => c.exclude_title.push(lower),
                "exclude_path" => c.exclude_path.push(lower),
                "reading_app" => c.reading_app.push(lower),
                "reading_title" => c.reading_title.push(lower),
                "meeting_app" => c.meeting_app.push(lower),
                "meeting_title" => c.meeting_title.push(lower),
                _ => {}
            }
        }
        c
    }

    pub fn is_browser(path: &str) -> bool {
        BROWSERS.contains(&file_name(&path.to_lowercase()))
    }

    /// `path`는 맨 앞 앱의 실행 파일 경로, `title`은 창 제목이다.
    pub fn classify(&self, path: &str, title: &str) -> Class {
        let path = path.to_lowercase();
        let app = file_name(&path);
        let title = if Config::is_browser(&path) { title.to_lowercase() } else { String::new() };
        let is = |list: &[String]| list.iter().any(|x| x == app);
        let has = |list: &[String], s: &str| list.iter().any(|x| s.contains(x.as_str()));
        if is(&self.exclude_app) || has(&self.exclude_path, &path) || has(&self.exclude_title, &title) {
            Class::Excluded
        } else if is(&self.meeting_app) || has(&self.meeting_title, &title) {
            Class::Meeting
        } else if is(&self.reading_app) || has(&self.reading_title, &title) {
            Class::Reading
        } else {
            Class::General
        }
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::*;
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
        assert_eq!(Config::parse("language = EN").language, Language::English);
        assert_eq!(Config::parse("language = ko\nlanguage = 한국어").language, Language::Korean);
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
    fn exclusion_wins_and_bad_values_are_ignored() {
        let c = Config::parse("idle_minutes = 0\nreading_minutes = 여덟\nday_start_hour = 24\nmeeting_app = a.exe\nexclude_app = A.EXE\n이상한 줄\n# exclude_app = b.exe");
        assert_eq!(c.limits, Limits { general: 300, reading: 600, meeting: 3600 });
        assert_eq!(c.day_start_hour, 4);
        assert_eq!(c.classify("a.exe", ""), Class::Excluded);
        assert_eq!(c.classify("b.exe", ""), Class::General);
    }
}
