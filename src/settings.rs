/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 설정 창
 *
 * 바꾸면 바로 저장하고 적용한다. 화면에는 늘 앱이 지금 쓰는 값을 보여주므로, 저장하지 못하거나
 * 밖에서 config.txt를 고쳐도 화면과 실제 설정이 어긋나지 않는다.
 */

use crate::{
    dialog, look, pick, system,
    ui::{self, Area},
    update, with_app, App,
};
use pawmill::{
    day,
    hotkey::{self, Hotkey},
    lang::{self, Lang, Language},
    records::{total_in, Limits},
    rules::{self, By, Rule, KEYS},
    shape,
    skin::Color,
    sync::{self, Status},
    tr, trf,
};
use std::{
    cell::{Cell, RefCell},
    env, fs, io,
    mem::{replace, take, zeroed},
    os::windows::process::CommandExt,
    path::Path,
    process::Command,
    ptr::{null, null_mut},
    time::SystemTime,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

pub const CLASS: &str = "PawMillSettings";

const WINDOW: (i32, i32) = (640, 520);
/// 왼쪽 목록의 너비와 한 줄의 높이
const SIDE: i32 = 152;
const SIDE_ROW: i32 = 36;
/// 내용의 왼쪽과 너비, 이름표 다음에 오는 칸의 왼쪽
const X: i32 = 176;
const W: i32 = 440;
const FIELD: i32 = 312;
/// 이름표와 입력하는 칸의 높이
const ROW: i32 = 24;
const RULE_ROW: i32 = 22;
/// 규칙 목록에서 분류, 종류, 내용이 놓이는 왼쪽과 너비
const COLUMNS: [(i32, i32); 3] = [(8, 72), (84, 116), (204, 212)];

const SIDE_BACK: Color = Color::Side;
const PICKED: Color = Color::Picked;
const PROBLEM: Color = Color::Problem;

// 왼쪽 목록의 순서
const GENERAL: usize = 0;
const SCREEN: usize = 1;
const TIME: usize = 2;
const RULES: usize = 3;
const DATA: usize = 4;

// 컨트롤 번호. 앞의 넷은 글의 모양만 나타내므로 여러 번 쓴다.
const LABEL: i32 = 10;
const HINT: i32 = 11;
const TITLE: i32 = 12;
const SECTION: i32 = 13;
const SIDEBAR: i32 = 20;
const SIDEBAR_NAME: i32 = 21;
const LANGUAGE: i32 = 30;
const AUTOSTART: i32 = 31;
const SIZE: i32 = 32;
const ADJUST: i32 = 33;
const HOME: i32 = 34;
const HOTKEY: i32 = 35;
const HOTKEY_OFF: i32 = 36;
const HOTKEY_NOTE: i32 = 37;
const AUTO_UPDATE: i32 = 38;
const UPDATE_NOW: i32 = 39;
/// 이 번호부터 일반, 읽기, 회의 순서로 셋이다
const MINUTES: i32 = 40;
const MINUTES_NOTE: i32 = 43;
/// 이 번호부터 `COMPARED`의 순서로 셋이다
const COMPARE: i32 = 46;
const DAY_START: i32 = 49;
const RULE_LIST: i32 = 50;
const RULE_DELETE: i32 = 51;
const RULE_CLASS: i32 = 52;
const RULE_BY: i32 = 53;
const RULE_VALUE: i32 = 54;
const RULE_NOTE: i32 = 55;
const RULE_ADD: i32 = 56;
const RULE_RUNNING: i32 = 57;
const RULE_FOLDER: i32 = 58;
const SYNC_PATH: i32 = 60;
const SYNC_NOTE: i32 = 61;
const SYNC_PICK: i32 = 62;
const SYNC_OFF: i32 = 63;
const BACKUP: i32 = 64;
const RESTORE: i32 = 65;
const CSV: i32 = 66;
const DATA_NOTE: i32 = 67;
const OPEN_FOLDER: i32 = 68;
const ERASE: i32 = 69;
const WEBSITE: i32 = 70;
const SKIN: i32 = 71;
const SKIN_NOTE: i32 = 72;
const FOLLOW_DARK: i32 = 73;
const SKIN_FOLDER: i32 = 74;
const SPONSOR: i32 = 75;
const UPDATE_NOTE: i32 = 76;

/// 언어 고르기의 순서
fn languages() -> impl Iterator<Item = Language> {
    std::iter::once(Language::Auto).chain(Lang::ALL.map(Language::Only))
}

const MINUTE_KEYS: [&str; 3] = ["idle_minutes", "reading_minutes", "meeting_minutes"];
/// 지난 7일을 다시 계산해 보여줄 기준(분)
const COMPARED: [i64; 3] = [3, 5, 10];
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
/// 대가 없는 후원만 받는다. 후원했다고 무언가를 열어 주면 스토어 결제를 써야 한다
const SPONSOR_PAGE: &str = "https://github.com/sponsors/JungMK0720";

// 타이머
const REFRESH: usize = 1;
const SAVE: usize = 2;

// windows-sys의 `Win32_UI_Controls`를 켜야 나오는 값. 이것만 쓰려고 켜지 않는다.
const SS_OWNERDRAW: u32 = 0xD;
const SS_NOPREFIX: u32 = 0x80;
const SS_CENTERIMAGE: u32 = 0x200;
const EM_SETSEL: u32 = 0xB1;
const EM_LIMITTEXT: u32 = 0xC5;

/// 창이 열려 있는 동안에만 있다
#[derive(Default)]
struct View {
    /// 화면에 보이는 설정 파일의 시각
    time: Option<SystemTime>,
    /// 화면에 보이는 비교를 계산했을 때의 전체 작업시간(분)
    total: i64,
    /// 목록에 보이는 규칙
    rules: Vec<Rule>,
    /// 고쳤지만 아직 저장하지 않은 칸의 번호. 없으면 0
    editing: i32,
    /// 문제를 알리느라 빨갛게 보이는 글의 번호
    red: Vec<i32>,
    /// 고르는 칸에 보이는 스킨의 이름표와 해금 시간(0이면 열렸다)
    skins: Vec<(String, i64)>,
    /// 방금 고른 잠긴 스킨에 대한 설명
    skin_problem: Option<String>,
    /// 방금 누른 핫키로 바꾸지 않은 까닭
    hotkey_problem: Option<String>,
    update: Update,
}

/// 지금 업데이트 확인을 누른 뒤의 상태
#[derive(Default)]
enum Update {
    #[default]
    Idle,
    Checking(update::Checking),
    Latest,
    Failed,
}

thread_local! {
    static VIEW: RefCell<Option<View>> = const { RefCell::new(None) };
    /// 마지막으로 본 분류
    static PAGE: Cell<usize> = const { Cell::new(GENERAL) };
    /// 창을 열 때 초점이 놓일 컨트롤. 다시 여는 중이면 닫기 전에 초점이 있던 것이다.
    static RETURN_TO: Cell<i32> = const { Cell::new(SIDEBAR) };
}

fn with_view<R>(f: impl FnOnce(&mut View) -> R) -> Option<R> {
    VIEW.with(|v| v.try_borrow_mut().ok()?.as_mut().map(f))
}

pub fn open() {
    let (w, h) = WINDOW;
    let window = ui::open(CLASS, tr!("총총 설정", "PawMill Settings"), w, h, Some(proc));
    let first = RETURN_TO.replace(SIDEBAR);
    unsafe {
        if IsChild(window, GetFocus()) == 0 {
            SetFocus(item(window, first));
        }
    }
}

/// 창을 다시 열기 전에 부른다. 다시 열면 지금 초점이 있는 컨트롤에 초점을 둔다.
pub fn keep_focus() {
    unsafe {
        let focus = GetFocus();
        if ui::find(CLASS).is_some_and(|window| IsChild(window, focus) != 0) {
            RETURN_TO.set(GetDlgCtrlID(focus));
        }
    }
}

fn pages() -> [&'static str; 6] {
    [
        tr!("일반", "General"),
        tr!("화면", "Appearance"),
        tr!("측정", "Time tracking"),
        tr!("앱 분류", "App rules"),
        tr!("데이터", "Data"),
        tr!("정보", "About"),
    ]
}

/// 규칙의 분류와 종류. `KEYS`와 같은 순서다.
fn rule_names() -> [[&'static str; 3]; 2] {
    [
        [tr!("제외", "Excluded"), tr!("읽기", "Reading"), tr!("회의", "Meeting")],
        [tr!("앱 이름", "App name"), tr!("창 제목 단어", "Word in title"), tr!("폴더 경로", "Folder path")],
    ]
}

// 컨트롤 다루기

fn item(window: HWND, id: i32) -> HWND {
    unsafe { GetDlgItem(window, id) }
}

fn send(control: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    unsafe { SendMessageW(control, msg, wp, lp) }
}

/// 이름표. 바로 다음에 만드는 칸의 이름이 된다.
fn label(window: HWND, text: &str, (x, y, w): (i32, i32, i32)) {
    ui::child(window, "STATIC", text, WS_GROUP | SS_CENTERIMAGE, LABEL, (x, y, w, ROW));
}

fn section(window: HWND, text: &str, y: i32) {
    ui::child(window, "STATIC", text, WS_GROUP | SS_OWNERDRAW, SECTION, (X, y, W, 22));
}

/// 설명. 너비를 넘으면 줄을 바꾼다.
fn note(window: HWND, id: i32, text: &str, area: Area) {
    ui::child(window, "STATIC", text, WS_GROUP | SS_NOPREFIX, id, area);
}

fn button(window: HWND, id: i32, text: &str, (x, y, w): (i32, i32, i32)) {
    ui::child(window, "BUTTON", text, WS_TABSTOP, id, (x, y, w, 26));
}

fn check_box(window: HWND, id: i32, text: &str, y: i32) {
    ui::child(window, "BUTTON", text, WS_TABSTOP | BS_AUTOCHECKBOX as u32, id, (X, y, W, 22));
}

fn edit(window: HWND, id: i32, style: i32, (x, y, w): (i32, i32, i32)) -> HWND {
    ui::child(window, "EDIT", "", WS_TABSTOP | (ES_AUTOHSCROLL | style) as u32, id, (x, y, w, ROW))
}

fn choices<T: AsRef<str>>(window: HWND, id: i32, items: &[T], (x, y, w): (i32, i32, i32)) {
    let style = WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32;
    // 높이는 펼쳤을 때의 크기다
    let control = ui::child(window, "COMBOBOX", "", style, id, (x, y, w, 300));
    for text in items {
        send(control, CB_ADDSTRING, 0, system::wide(text.as_ref()).as_ptr() as isize);
    }
}

/// 글이 달라졌을 때만 바꾼다. 매초 불러도 깜빡이지 않는다.
fn show(control: HWND, text: &str) {
    if ui::text(control) != text {
        ui::set_text(control, text);
    }
}

fn select(control: HWND, i: usize) {
    // 펼쳐서 고르는 중이면 건드리지 않는다
    if send(control, CB_GETDROPPEDSTATE, 0, 0) == 0 && send(control, CB_GETCURSEL, 0, 0) != i as isize {
        send(control, CB_SETCURSEL, i, 0);
    }
}

fn check(control: HWND, on: bool) {
    if (send(control, BM_GETCHECK, 0, 0) != 0) != on {
        send(control, BM_SETCHECK, on as usize, 0);
    }
}

/// `note`로 만든 설명을 바꾼다. 문제를 알리는 글은 빨갛게 보인다.
fn tell(window: HWND, id: i32, text: &str, problem: bool) {
    let was = with_view(|v| {
        let was = v.red.contains(&id);
        v.red.retain(|&i| i != id);
        v.red.extend(problem.then_some(id));
        was
    });
    show(item(window, id), text);
    if was != Some(problem) {
        unsafe { InvalidateRect(item(window, id), null(), 1) };
    }
}

// 화면 만들기

fn sidebar(window: HWND) {
    let name = tr!("설정 분류", "Settings categories");
    ui::child(window, "STATIC", name, 0, SIDEBAR_NAME, (0, 0, 0, 0));
    let style = LBS_NOTIFY | LBS_OWNERDRAWFIXED | LBS_HASSTRINGS | LBS_NOINTEGRALHEIGHT;
    let area = (0, 14, SIDE, SIDE_ROW * pages().len() as i32);
    let list = ui::child(window, "LISTBOX", "", WS_TABSTOP | style as u32, SIDEBAR, area);
    let keep = SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED;
    unsafe {
        // 테두리를 없앤다
        SetWindowLongPtrW(list, GWL_EXSTYLE, 0);
        SetWindowPos(list, null_mut(), 0, 0, 0, 0, keep);
    }
    for name in pages() {
        send(list, LB_ADDSTRING, 0, system::wide(name).as_ptr() as isize);
    }
    send(list, LB_SETCURSEL, PAGE.get(), 0);
}

/// 고른 분류의 컨트롤만 만든다. 앞에 보던 것은 모두 없앤다.
fn show_page(window: HWND, page: usize) {
    PAGE.set(page);
    // 창을 처음 만드는 중에 WM_SETREDRAW를 보내면 다 만들기 전에 화면에 나타난다
    let visible = unsafe { IsWindowVisible(window) != 0 };
    if visible {
        send(window, WM_SETREDRAW, 0, 0);
    }
    unsafe {
        // 없앨 컨트롤에 초점이 있었으면 목록으로 옮긴다
        if IsChild(window, GetFocus()) != 0 {
            SetFocus(item(window, SIDEBAR));
        }
        let mut child = GetWindow(window, GW_CHILD);
        while !child.is_null() {
            let next = GetWindow(child, GW_HWNDNEXT);
            if !matches!(GetDlgCtrlID(child), SIDEBAR | SIDEBAR_NAME) {
                DestroyWindow(child);
            }
            child = next;
        }
    }
    with_view(|v| *v = View::default());
    ui::child(window, "STATIC", pages()[page], SS_OWNERDRAW, TITLE, (X, 18, W, 28));
    match page {
        GENERAL => general_page(window),
        SCREEN => screen_page(window),
        TIME => time_page(window),
        RULES => rules_page(window),
        DATA => data_page(window),
        _ => about_page(window),
    }
    row_heights(window);
    refresh(window, true);
    if visible {
        send(window, WM_SETREDRAW, 1, 0);
        let all = RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN;
        unsafe { RedrawWindow(window, null(), null_mut(), all) };
    }
}

/// 글꼴을 따라가는 높이를 정해 둔 높이로 맞춘다. 배율이 바뀔 때마다 불러야 한다.
fn row_heights(window: HWND) {
    let px = |n| ui::px(window, n);
    for (id, height) in [(SIDEBAR, SIDE_ROW), (RULE_LIST, RULE_ROW)] {
        send(item(window, id), LB_SETITEMHEIGHT, 0, px(height) as isize);
    }
    // 고르는 칸을 입력하는 칸과 같은 높이로 만든다. `usize::MAX`는 접혀 있을 때 보이는 줄이다.
    for id in [LANGUAGE, SKIN, SIZE, DAY_START, RULE_CLASS, RULE_BY] {
        let control = item(window, id);
        let mut r: RECT = unsafe { zeroed() };
        unsafe { GetWindowRect(control, &mut r) };
        let edge = r.bottom - r.top - send(control, CB_GETITEMHEIGHT, usize::MAX, 0) as i32;
        send(control, CB_SETITEMHEIGHT, usize::MAX, (px(ROW) - edge) as isize);
    }
}

/*
 * Fixed: 28DEC2026
 * Purpose: 새 버전을 바로 확인하고 받는 버튼 추가
 * Expected Effect: People can get a new version right away instead of waiting a day
 */
/*
 * Fixed: 24DEC2026
 * Purpose: 고를 수 있는 언어를 늘리고, 시험 번역이면 알려 달라는 안내를 보여줌
 * Expected Effect: Users find their own language by its own name, and know where to report odd wording
 */
fn general_page(window: HWND) {
    label(window, tr!("언어(&L)", "&Language"), (X, 62, 130));
    let auto = tr!("자동 (Windows 표시 언어)", "Automatic (Windows display language)");
    let names: Vec<_> = std::iter::once(auto).chain(Lang::ALL.map(Lang::title)).collect();
    choices(window, LANGUAGE, &names, (FIELD, 62, 260));
    // 안내가 있으면 그 아래를 모두 내린다
    let y = if lang::now().on_trial() { 28 } else { 0 };
    if y > 0 {
        let about = tr!(
            "시험 번역입니다. 어색한 곳이 있으면 GitHub에 알려 주세요.",
            "This is a trial translation. If something reads oddly, let us know on GitHub."
        );
        note(window, HINT, about, (X, 94, W, 20));
    }
    check_box(window, AUTOSTART, tr!("Windows 시작 시 실행(&W)", "Start with &Windows"), y + 98);

    section(window, tr!("화면의 동물", "Animal on screen"), y + 140);
    label(window, tr!("핫키(&H)", "&Hotkey"), (X, y + 170, 130));
    let field = edit(window, HOTKEY, ES_READONLY, (FIELD, y + 170, 148));
    unsafe { SetWindowLongPtrW(field, GWLP_WNDPROC, hotkey_proc as *const () as isize) };
    button(window, HOTKEY_OFF, tr!("끄기(&O)", "&Turn off"), (FIELD + 156, y + 169, 148));
    note(window, HOTKEY_NOTE, "", (FIELD, y + 200, 304, 38));

    section(window, tr!("업데이트", "Updates"), y + 252);
    check_box(window, AUTO_UPDATE, tr!("자동 업데이트(&U)", "&Update automatically"), y + 280);
    let blocked = update::blocked();
    let about = match blocked {
        None => tr!(
            "하루에 한 번 새 버전을 확인하고, 다음에 켤 때 적용합니다.",
            "Checks once a day and updates the next time PawMill starts."
        ),
        Some(update::Blocked::Store) => {
            tr!("Microsoft Store가 새 버전으로 바꿔 줍니다.", "Microsoft Store keeps this app up to date.")
        }
        Some(update::Blocked::NoKey) => tr!(
            "직접 빌드한 앱에서는 쓸 수 없습니다.\nGitHub에서 받은 앱만 스스로 업데이트합니다.",
            "Not available in this build.\nOnly the version from GitHub updates itself."
        ),
    };
    note(window, HINT, about, (X + 18, y + 304, W - 18, 38));
    ui::enable(window, AUTO_UPDATE, blocked.is_none(), LANGUAGE);
    if blocked.is_none() {
        button(
            window,
            UPDATE_NOW,
            tr!("지금 업데이트 확인(&N)", "Check for updates &now"),
            (X + 18, y + 334, 190),
        );
        note(window, UPDATE_NOTE, "", (X + 18, y + 366, W - 18, 38));
    }
}

fn screen_page(window: HWND) {
    label(window, tr!("스킨(&K)", "S&kin"), (X, 62, 130));
    choices(window, SKIN, &[""; 0], (FIELD, 62, 260));
    note(window, SKIN_NOTE, "", (FIELD, 92, 304, 38));
    let night = tr!("Windows가 어두우면 밤 스킨 쓰기(&N)", "Use the &Night skin when Windows is dark");
    check_box(window, FOLLOW_DARK, night, 138);
    button(window, SKIN_FOLDER, tr!("스킨 폴더 열기(&F)", "Open skin &folder"), (X, 174, 148));
    let about = tr!(
        "직접 만든 스킨을 이 폴더에 넣으면\n위 목록에 나타납니다.",
        "Put a skin you made in this folder\nand it appears in the list above."
    );
    note(window, HINT, about, (X + 160, 170, W - 160, 38));

    section(window, tr!("화면의 동물", "Animal on screen"), 228);
    label(window, tr!("크기(&S)", "&Size"), (X, 258, 130));
    let sizes = (shape::MIN..=shape::MAX).step_by(shape::STEP as usize);
    let sizes: Vec<String> = sizes.map(|n| format!("{n}%")).collect();
    choices(window, SIZE, &sizes, (FIELD, 258, 88));
    button(window, ADJUST, tr!("화면에서 바꾸기(&E)", "&Adjust on screen"), (FIELD, 292, 148));
    button(window, HOME, tr!("처음 위치로(&P)", "Reset &position"), (FIELD + 156, 292, 148));
}

/// 고르는 칸을 지금 있는 스킨으로 채운다. 그대로면 건드리지 않는다.
fn fill_skins(window: HWND) {
    let Some(all) = with_app(|a| a.skins()) else { return };
    let list = item(window, SKIN);
    let skins: Vec<_> = all.iter().map(|s| (s.id.clone(), if s.open { 0 } else { s.hours })).collect();
    if with_view(|v| v.skins == skins) != Some(false) {
        return;
    }
    send(list, CB_RESETCONTENT, 0, 0);
    for s in &all {
        let text = match s.open {
            true => s.name.clone(),
            false => trf!("{} (작업시간 {}시간에 열림)", "{} (unlocks at {} hours)", s.name, s.hours),
        };
        send(list, CB_ADDSTRING, 0, system::wide(&text).as_ptr() as isize);
    }
    with_view(|v| (v.skins, v.skin_problem) = (skins, None));
    if let Some(now) = with_app(|a| a.skin_id().to_string()) {
        let at = all.iter().position(|s| s.id == now);
        send(list, CB_SETCURSEL, at.unwrap_or(0), 0);
    }
}

fn pick_skin(window: HWND, i: usize) {
    let Some(Some((id, hours))) = with_view(|v| v.skins.get(i).cloned()) else { return };
    let Some((now, total)) = with_app(|a| (a.skin_id().to_string(), a.total)) else { return };
    let left = day::hm((hours * 3600 - total).max(0) + 59);
    let locked =
        trf!("아직 잠겨 있어요. 앞으로 {} 더 일하면 열려요.", "Still locked. {} of work to go.", left);
    with_view(|v| v.skin_problem = (hours > 0).then_some(locked));
    if hours == 0 && id != now {
        look::choose(window, &id);
    }
    skin_changed(window);
}

/// 화면을 맞춘다. 묻는 동안 창이 닫혔을 수도 있다.
fn skin_changed(window: HWND) {
    if unsafe { IsWindow(window) } != 0 {
        show_screen(window, false);
    }
}

fn time_page(window: HWND) {
    let about = tr!(
        "입력이 없어도 이 시간까지는 작업으로 셉니다.",
        "Time without input still counts as work, up to these limits."
    );
    note(window, HINT, about, (X, 54, W, 20));
    let names = [tr!("일반(&G)", "&General"), tr!("읽기(&R)", "&Reading"), tr!("회의(&M)", "&Meeting")];
    for (i, name) in names.into_iter().enumerate() {
        let (i, y) = (i as i32, 82 + 32 * i as i32);
        label(window, name, (X, y, 76));
        let field = edit(window, MINUTES + i, ES_NUMBER | ES_RIGHT, (X + 80, y, 48));
        send(field, EM_LIMITTEXT, 3, 0);
        label(window, tr!("분", "min"), (X + 134, y, 30));
        note(window, MINUTES_NOTE + i, "", (X + 172, y + 3, W - 172, 20));
    }

    let title = tr!("지난 7일을 이 기준으로 계산하면", "Your last 7 days at different limits");
    section(window, title, 190);
    for i in 0..3 {
        let group = if i == 0 { WS_GROUP | WS_TABSTOP } else { 0 };
        let style = group | BS_AUTORADIOBUTTON as u32;
        let radio = ui::child(window, "BUTTON", "", style, COMPARE + i, (X + 146 * i, 216, 140, 22));
        // 초점이 오기만 해도 눌려서 설정이 바뀌는 것을 막는다
        send(radio, BM_SETDONTCLICK, 1, 0);
    }
    let about = tr!(
        "고르면 일반 기준이 바뀝니다.\n기준을 바꾸면 지난 기록도 다시 계산합니다. 도감은 그대로입니다.",
        "Choosing one changes the General limit.\nPast records are recalculated. Your collection stays as it is."
    );
    note(window, HINT, about, (X, 244, W, 38));

    label(window, tr!("하루 시작 시각(&D)", "&Day starts at"), (X, 304, 130));
    let hours: Vec<String> = (0..24).map(|h| trf!("{}시", "{}:00", h)).collect();
    choices(window, DAY_START, &hours, (FIELD, 304, 88));
    let about = tr!(
        "이 시각이 되기 전에 한 일은 전날로 셉니다.",
        "Work before this hour counts toward\nthe previous day."
    );
    note(window, HINT, about, (FIELD, 334, 304, 38));
}

fn rules_page(window: HWND) {
    let about = tr!(
        "규칙이 없는 앱은 일반으로 셉니다. 제외는 다른 규칙보다 우선합니다.\n창 제목 단어는 브라우저에만 적용됩니다.",
        "Apps without a rule count as General. Excluded wins over other rules.\nWords in the title only apply to browsers."
    );
    note(window, HINT, about, (X, 52, W, 38));
    let heads = [tr!("분류", "Category"), tr!("종류", "Match by"), tr!("내용", "Value")];
    for (text, (x, w)) in heads.into_iter().zip(COLUMNS) {
        note(window, HINT, text, (X + 2 + x, 96, w, 20));
    }
    label(window, tr!("규칙 목록", "Rules"), (0, 0, 0));
    let style =
        LBS_NOTIFY | LBS_OWNERDRAWFIXED | LBS_HASSTRINGS | LBS_NOINTEGRALHEIGHT | LBS_WANTKEYBOARDINPUT;
    ui::child(
        window,
        "LISTBOX",
        "",
        WS_TABSTOP | WS_VSCROLL | style as u32,
        RULE_LIST,
        (X, 116, W, 9 * RULE_ROW + 4),
    );
    button(window, RULE_DELETE, tr!("삭제(&D)", "&Delete"), (X + W - 96, 326, 96));

    section(window, tr!("규칙 추가", "Add a rule"), 352);
    let [classes, kinds] = rule_names();
    label(window, tr!("분류(&C)", "&Category"), (X, 376, 92));
    choices(window, RULE_CLASS, &classes, (X, 400, 92));
    label(window, tr!("종류(&K)", "&Match by"), (X + 100, 376, 120));
    choices(window, RULE_BY, &kinds, (X + 100, 400, 124));
    label(window, tr!("내용(&V)", "&Value"), (X + 232, 376, 208));
    edit(window, RULE_VALUE, 0, (X + 232, 400, 208));
    note(window, RULE_NOTE, "", (X, 432, W, 20));
    let running = tr!("실행 중인 앱에서 고르기…(&R)", "Choose a &running app…");
    button(window, RULE_RUNNING, running, (X, 458, 196));
    button(window, RULE_FOLDER, tr!("폴더 고르기…(&F)", "Choose a &folder…"), (X + 204, 458, 132));
    button(window, RULE_ADD, tr!("추가(&A)", "&Add"), (X + W - 96, 458, 96));
    for id in [RULE_CLASS, RULE_BY] {
        select(item(window, id), 0);
    }
    rule_hint(window);
}

fn data_page(window: HWND) {
    section(window, tr!("여러 PC 연동", "Sync between PCs"), 56);
    let about = tr!(
        "OneDrive처럼 PC끼리 동기화되는 폴더를 PC마다 똑같이 골라 주세요.\n작업시간을 합쳐서 보여주고, 겹치는 시간은 한 번만 셉니다.",
        "Choose the same synced folder, such as OneDrive, on each PC.\nYour work time is combined, and overlapping time is counted once."
    );
    note(window, HINT, about, (X, 80, W, 38));
    label(window, tr!("연동 폴더", "Sync folder"), (X, 124, 84));
    edit(window, SYNC_PATH, ES_READONLY, (X + 88, 124, W - 88));
    button(window, SYNC_PICK, tr!("폴더 고르기…(&F)", "Choose a &folder…"), (X, 156, 140));
    button(window, SYNC_OFF, tr!("연동 끄기(&T)", "&Turn off sync"), (X + 150, 156, 140));
    note(window, SYNC_NOTE, "", (X, 190, W, 38));

    section(window, tr!("백업과 내보내기", "Backup and export"), 240);
    let about = tr!(
        "백업은 나중에 다시 불러올 수 있고, CSV는 엑셀에서 열 수 있습니다.",
        "You can import a backup later. CSV files open in Excel."
    );
    note(window, HINT, about, (X, 264, W, 20));
    button(window, BACKUP, tr!("백업 저장…(&B)", "Save &backup…"), (X, 290, 140));
    button(window, RESTORE, tr!("백업 불러오기…(&I)", "&Import backup…"), (X + 150, 290, 140));
    button(window, CSV, tr!("CSV 내보내기…(&C)", "Export &CSV…"), (X + 300, 290, 140));

    section(window, tr!("내 기록", "Your records"), 340);
    button(window, OPEN_FOLDER, tr!("기록 폴더 열기(&O)", "&Open data folder"), (X, 368, 140));
    button(window, ERASE, tr!("전체 삭제…(&D)", "&Delete all…"), (X + 150, 368, 140));
    note(window, DATA_NOTE, "", (X, 410, W, 38));
}

/*
 * Fixed: 25DEC2026
 * Purpose: 그림뿐 아니라 개발에도 생성형 AI를 활용했음을 밝힘
 * Expected Effect: Anyone can see how the app was made without leaving it.
 */
/*
 * Fixed: 26DEC2026
 * Purpose: 후원 페이지를 여는 버튼 추가
 * Expected Effect: Users who want to support the project can open the sponsor page. Nothing is unlocked by it.
 */
fn about_page(window: HWND) {
    section(window, &format!("{} {}", lang::name(), env!("CARGO_PKG_VERSION")), 56);
    let about = tr!(
        "클릭 없이 하루 작업시간을 재는 작은 앱입니다.",
        "A tiny app that measures your work time without a single click."
    );
    label(window, about, (X, 80, W));
    label(window, REPOSITORY, (X, 104, W));
    button(window, WEBSITE, tr!("GitHub에서 보기(&G)", "View on &GitHub"), (X, 134, 148));
    button(window, SPONSOR, tr!("후원하기(&S)", "&Sponsor"), (X + 156, 134, 108));

    let sections = [
        (
            tr!("라이선스", "Licenses"),
            tr!(
                "코드는 GPL-3.0, 그림은 CC BY 4.0입니다.\n개발과 그림에 생성형 AI를 활용했습니다.",
                "Code: GPL-3.0. Artwork: CC BY 4.0.\nGenerative AI was used for both development and artwork."
            ),
        ),
        (
            tr!("저장하는 것", "What PawMill stores"),
            tr!(
                "작업한 시간, 입력이 없던 시간, 앱 분류, 도감, 설정\n내 PC에만 저장하고, 연동을 켜면 고른 폴더에도 저장합니다.",
                "Work and idle time, app categories, your collection, and settings.\nIt all stays on this PC, plus the sync folder if you choose one."
            ),
        ),
        (
            tr!("저장하지 않는 것", "What PawMill never stores"),
            tr!(
                "키 입력, 창 제목, 어떤 앱을 썼는지\n직접 추가한 분류 규칙만 설정에 남습니다.",
                "Keystrokes, window titles, or which apps you used.\nOnly the app rules you add yourself are kept in the settings."
            ),
        ),
    ];
    for (i, (title, text)) in sections.into_iter().enumerate() {
        let y = 184 + 84 * i as i32;
        section(window, title, y);
        ui::child(window, "STATIC", text, SS_NOPREFIX, LABEL, (X, y + 26, W, 40));
    }
}

fn draw(window: HWND, lp: LPARAM) {
    ui::paint_item(window, lp, |p, item| {
        let row = item.row as usize;
        match item.id as i32 {
            SIDEBAR => {
                let on = item.selected();
                p.fill((0, 0, SIDE, SIDE_ROW), if on { ui::BACK } else { SIDE_BACK });
                if on {
                    p.fill((0, 8, 3, SIDE_ROW - 16), ui::ACCENT);
                }
                let name = pages().get(row).copied().unwrap_or_default();
                p.text(name, (20, 0, SIDE - 24, SIDE_ROW), 14, on, ui::INK, DT_LEFT);
            }
            RULE_LIST => {
                let Some(rule) = with_view(|v| v.rules.get(row).cloned()).flatten() else { return };
                p.fill((0, 0, W, RULE_ROW), if item.selected() { PICKED } else { ui::PAPER });
                let [classes, kinds] = rule_names();
                let words = [classes[rule.key / 3], kinds[rule.key % 3], &rule.value];
                for (text, (x, w)) in words.into_iter().zip(COLUMNS) {
                    p.text(text, (x, 0, w, RULE_ROW), 13, false, ui::INK, DT_LEFT);
                }
            }
            id => {
                let (h, size) = if id == TITLE { (28, 20) } else { (22, 14) };
                p.fill((0, 0, W, h), ui::BACK);
                p.text(&ui::text(item.control), (0, 0, W, h), size, true, ui::INK, DT_LEFT);
            }
        }
    });
}

// 지금 값 보여주기

/*
 * Fixed: 24DEC2026
 * Purpose: 작업시간이 늘거나 통계 창에서 구간을 지워도 지난 7일 비교를 다시 계산
 * Expected Effect: The comparison never shows old totals while the window stays open
 */
/// 화면을 앱이 지금 쓰는 값으로 맞춘다. `fresh`는 컨트롤을 막 만들었다는 뜻이다.
fn refresh(window: HWND, fresh: bool) {
    let Some((time, total)) = with_app(|a| (a.config_time, a.total / 60)) else { return };
    let changed = with_view(|v| replace(&mut v.time, time) != time) == Some(true) || fresh;
    let counted = with_view(|v| replace(&mut v.total, total) != total) == Some(true);
    match PAGE.get() {
        GENERAL => show_general(window),
        SCREEN => show_screen(window, changed || counted),
        TIME => show_time(window, fresh, changed || counted),
        RULES if changed => show_rules(window),
        DATA => show_data(window),
        _ => {}
    }
}

/*
 * Fixed: 28DEC2026
 * Purpose: 지금 업데이트 확인을 누른 결과를 보여줌
 * Expected Effect: People see whether a new version was found
 */
fn show_general(window: HWND) {
    show_update(window);
    let Some((language, wanted, auto_update, real)) = with_app(|a| {
        let c = &a.config;
        (c.language, c.hotkey, c.auto_update, a.hotkey)
    }) else {
        return;
    };
    select(item(window, LANGUAGE), languages().position(|l| l == language).unwrap_or(0));
    check(item(window, AUTOSTART), system::autostart());
    let updates = item(window, AUTO_UPDATE);
    check(updates, auto_update && unsafe { IsWindowEnabled(updates) != 0 });

    show(item(window, HOTKEY), &wanted.map_or(tr!("없음", "None").into(), |h| h.to_string()));
    ui::enable(window, HOTKEY_OFF, wanted.is_some(), HOTKEY);
    let taken = tr!(
        "다른 앱이 쓰고 있어 지금은 작동하지 않습니다.\n다른 핫키로 바꿔 주세요.",
        "Another app is using this hotkey.\nChoose a different one."
    );
    let problem = with_view(|v| v.hotkey_problem.clone()).flatten();
    let problem = problem.or((wanted != real).then(|| taken.into()));
    let about = tr!(
        "동물을 감추거나 보이는 키입니다.\n칸을 누르고 쓸 키를 함께 누르세요.",
        "Hides or shows the animal.\nClick the box, then press the keys you want."
    );
    tell(window, HOTKEY_NOTE, problem.as_deref().unwrap_or(about), problem.is_some());
}

/// 확인이 끝났는지 보고 결과를 알린다. 새 버전을 받았으면 앱을 다시 켠다.
fn show_update(window: HWND) {
    let done = with_view(|v| match &mut v.update {
        Update::Checking(c) => c.found(),
        _ => None,
    });
    if let Some(found) = done.flatten() {
        let ready = matches!(found, update::Found::Ready);
        if ready {
            // 다른 칸에 적던 것이 있으면 먼저 저장한다
            commit(window);
        }
        if ready && update::restart() {
            if let Some(main) = with_app(|a| a.window) {
                unsafe { PostMessageW(main, WM_CLOSE, 0, 0) };
            }
            // 앱이 곧 끝난다
            return;
        }
        let latest = matches!(found, update::Found::Latest);
        with_view(|v| v.update = if latest { Update::Latest } else { Update::Failed });
    }
    let Some((text, problem, busy)) = with_view(|v| match v.update {
        Update::Idle => (String::new(), false, false),
        Update::Checking(_) => (
            tr!(
                "확인하는 중입니다. 새 버전이 있으면 받아서 앱을 다시 켭니다.",
                "Checking. If there is a new version, PawMill downloads it and restarts."
            )
            .into(),
            false,
            true,
        ),
        Update::Latest => (
            trf!("최신 버전입니다. ({})", "You have the latest version. ({})", env!("CARGO_PKG_VERSION")),
            false,
            false,
        ),
        Update::Failed => (
            tr!(
                "업데이트하지 못했습니다.\n인터넷 연결을 확인하고 잠시 뒤 다시 눌러 주세요.",
                "Couldn't update.\nCheck your internet connection and try again in a moment."
            )
            .into(),
            true,
            false,
        ),
    }) else {
        return;
    };
    if !item(window, UPDATE_NOW).is_null() {
        ui::enable(window, UPDATE_NOW, !busy, AUTO_UPDATE);
        tell(window, UPDATE_NOTE, &text, problem);
    }
}

fn show_screen(window: HWND, fresh: bool) {
    let shown = with_app(|a| (a.skin_id().to_string(), !a.state.ignore_dark, a.shape.size));
    let Some((skin, follow, size)) = shown else { return };
    if fresh {
        fill_skins(window);
    }
    if let Some(at) = with_view(|v| v.skins.iter().position(|s| s.0 == skin)).flatten() {
        select(item(window, SKIN), at);
    }
    check(item(window, FOLLOW_DARK), follow);
    select(item(window, SIZE), ((size - shape::MIN) / shape::STEP) as usize);
    let problem = with_view(|v| v.skin_problem.clone()).flatten();
    let about = if system::high_contrast() {
        tr!("고대비 모드에서는 Windows 색을 씁니다.", "Windows colors are used in high contrast mode.")
    } else if follow && system::dark_mode() {
        tr!(
            "Windows가 어두워 밤 스킨을 쓰고 있습니다.\n다른 스킨을 고르면 그 스킨을 계속 씁니다.",
            "Night is on because Windows is dark.\nPick another skin to keep that one instead."
        )
    } else {
        tr!("창과 알림창, 운동 기구의 모습이 함께 바뀝니다.", "Changes the windows, messages, and equipment.")
    };
    tell(window, SKIN_NOTE, problem.as_deref().unwrap_or(about), problem.is_some());
}

fn show_time(window: HWND, fresh: bool, changed: bool) {
    let Some((limits, hour)) = with_app(|a| (a.config.limits, a.config.day_start_hour)) else { return };
    let editing = with_view(|v| v.editing);
    for (i, seconds) in [limits.general, limits.reading, limits.meeting].into_iter().enumerate() {
        let id = MINUTES + i as i32;
        let field = item(window, id);
        // 입력하는 중이거나 고쳐야 할 값이 있는 칸은 그대로 둔다
        if fresh || (editing != Some(id) && minutes(&ui::text(field)).is_some()) {
            show(field, &(seconds / 60).to_string());
        }
    }
    select(item(window, DAY_START), hour as usize);

    let now = COMPARED.iter().position(|m| m * 60 == limits.general);
    for i in 0..3 {
        let radio = item(window, COMPARE + i);
        check(radio, now == Some(i as usize));
        // 고른 것이 없어도 Tab으로 들어올 수 있게 한다
        unsafe {
            let style = GetWindowLongPtrW(radio, GWL_STYLE) as u32 & !WS_TABSTOP;
            let stop = if now.unwrap_or(0) == i as usize { WS_TABSTOP } else { 0 };
            SetWindowLongPtrW(radio, GWL_STYLE, (style | stop) as isize);
        }
    }
    if changed {
        compare(window, limits, hour);
    }
}

/// 일반 기준만 바꿔 지난 7일을 다시 계산한다. 기록은 계산하는 동안에만 메모리에 둔다.
fn compare(window: HWND, limits: Limits, day_start_hour: i64) {
    let history = with_app(|a| a.history()).and_then(Result::ok);
    let now = system::now();
    let from = day::day_start(now, system::utc_offset(), day_start_hour) - 6 * 86_400;
    for (i, general) in COMPARED.into_iter().enumerate() {
        let spans = history.as_ref().map(|h| h.spans(&Limits { general: general * 60, ..limits }));
        let total = spans.map_or("-".into(), |s| day::hm(total_in(&s, from, now)));
        show(item(window, COMPARE + i as i32), &trf!("{}분  ·  {}", "{} min  ·  {}", general, total));
    }
}

fn show_rules(window: HWND) {
    let Some(Ok(text)) = with_app(|a| fs::read_to_string(a.dir.join("config.txt"))) else { return };
    let mut rules = rules::rules(&text);
    // 분류와 종류끼리 모으고, 그 안에서는 적힌 순서를 지킨다
    rules.sort_by_key(|r| r.key);
    let list = item(window, RULE_LIST);
    let (top, at) = (send(list, LB_GETTOPINDEX, 0, 0), send(list, LB_GETCURSEL, 0, 0));
    send(list, WM_SETREDRAW, 0, 0);
    send(list, LB_RESETCONTENT, 0, 0);
    let [classes, kinds] = rule_names();
    for r in &rules {
        // 화면 읽기 프로그램이 읽는 글이다. 보이는 글은 `draw`가 그린다.
        let text = format!("{}, {}, {}", classes[r.key / 3], kinds[r.key % 3], r.value);
        send(list, LB_ADDSTRING, 0, system::wide(&text).as_ptr() as isize);
    }
    send(list, LB_SETCURSEL, at.min(rules.len() as isize - 1) as usize, 0);
    send(list, LB_SETTOPINDEX, top.max(0) as usize, 0);
    send(list, WM_SETREDRAW, 1, 0);
    with_view(|v| v.rules = rules);
    unsafe { InvalidateRect(list, null(), 1) };
    rule_selected(window);
}

fn rule_selected(window: HWND) {
    let some = send(item(window, RULE_LIST), LB_GETCURSEL, 0, 0) >= 0;
    ui::enable(window, RULE_DELETE, some, RULE_LIST);
}

/// 고른 종류에 무엇을 적는지 알려준다.
fn rule_hint(window: HWND) {
    let by = KEYS[send(item(window, RULE_BY), CB_GETCURSEL, 0, 0).max(0) as usize].2;
    let text = match by {
        By::App => tr!("실행 파일 이름입니다. 예: game.exe", "The app's file name, such as game.exe."),
        By::Title => tr!(
            "브라우저 창 제목에 이 단어가 있을 때 적용합니다. 예: YouTube",
            "Applies when a browser title contains this word, such as YouTube."
        ),
        By::Path => tr!(
            "이 폴더에서 실행한 모든 앱에 적용합니다. 예: D:\\Games\\",
            "Applies to every app in this folder, such as D:\\Games\\."
        ),
    };
    tell(window, RULE_NOTE, text, false);
}

fn show_data(window: HWND) {
    let Some((folder, status)) = with_app(|a| (a.config.sync_folder.clone(), a.sync_status())) else {
        return;
    };
    show(item(window, SYNC_PATH), if folder.is_empty() { tr!("사용 안 함", "Off") } else { &folder });
    ui::enable(window, SYNC_OFF, !folder.is_empty(), SYNC_PICK);
    let last = |at: i64| trf!("마지막 연동 {}", "Last synced {}", moment(at));
    let (text, problem) = match status {
        Status::Off => (
            tr!("연동하지 않고 이 PC의 기록만 셉니다.", "Not syncing. Only this PC's records count.").into(),
            false,
        ),
        Status::Starting => (tr!("연동을 시작했습니다…", "Starting to sync…").into(), false),
        Status::Ok { at, peers } => {
            let peers = match peers {
                1 => tr!("다른 PC 1대", "1 other PC").into(),
                n => trf!("다른 PC {}대", "{} other PCs", n),
            };
            (format!("{} · {peers}", last(at)), false)
        }
        Status::Failed { reason, last: at } => {
            let at = at.map(|at| format!("\n{}", last(at))).unwrap_or_default();
            (trf!("연동하지 못했습니다. {}{}", "Couldn't sync. {}{}", reason, at), true)
        }
    };
    tell(window, SYNC_NOTE, &text, problem);
}

/// "오늘 14:32"처럼 적는다. 오늘이 아니면 날짜를 적는다.
fn moment(at: i64) -> String {
    let offset = system::utc_offset();
    let clock = day::hm((at + offset).rem_euclid(86_400));
    let date @ (_, month, day) = day::date(at, offset);
    if date == day::date(system::now(), offset) {
        return trf!("오늘 {}", "today at {}", clock);
    }
    trf!("{}월 {}일 {}", "{} {} at {}", lang::month(month), day, clock)
}

// 바꾸고 저장하기

/// 설정 파일을 고치고 화면을 맞춘다. 저장하지 못하면 알린다.
fn change(window: HWND, edit: impl FnOnce(&str) -> String) -> bool {
    let result = with_app(|a| a.edit_config(edit)).unwrap_or(Ok(()));
    refresh(window, false);
    saved(window, result)
}

fn save(window: HWND, key: &str, value: &str) -> bool {
    change(window, |text| rules::set(text, key, value))
}

fn saved(window: HWND, result: io::Result<()>) -> bool {
    let Err(e) = result else { return true };
    let why = match e.kind() {
        io::ErrorKind::InvalidData => {
            tr!("config.txt를 UTF-8 형식으로 다시 저장해 주세요.", "Save config.txt again as UTF-8.").into()
        }
        _ => e.to_string(),
    };
    dialog::alert(
        window,
        &trf!("설정을 저장하지 못했습니다.\n\n{}", "Couldn't save the setting.\n\n{}", why),
    );
    false
}

fn minutes(text: &str) -> Option<i64> {
    text.parse().ok().filter(|m| (1..=600).contains(m))
}

/// 자리비움 기준을 고쳤을 때. 잠시 멈추거나 칸을 떠나면 저장한다.
fn typed(window: HWND, id: i32) {
    let i = (id - MINUTES) as usize;
    let value = minutes(&ui::text(item(window, id)));
    let limits = with_app(|a| a.config.limits).map(|l| [l.general, l.reading, l.meeting][i] / 60);
    let editing = with_view(|v| {
        if value != limits {
            v.editing = id;
        } else if v.editing == id {
            v.editing = 0;
        }
        v.editing
    });
    if value.is_some() {
        let about = [
            tr!("규칙이 없는 모든 앱", "Every app without a rule"),
            tr!("PDF, 문서", "PDFs and documents"),
            tr!("맨 앞에 있는 동안만", "Only while it's in front"),
        ];
        tell(window, MINUTES_NOTE + i as i32, about[i], false);
    }
    if editing == Some(id) {
        unsafe { SetTimer(window, SAVE, 800, None) };
    }
}

/// 입력하던 값을 저장한다. 쓸 수 없는 값이면 저장하지 않고 까닭을 보여준다.
fn commit(window: HWND) {
    unsafe { KillTimer(window, SAVE) };
    let id = with_view(|v| take(&mut v.editing)).unwrap_or(0);
    if id == 0 {
        return;
    }
    let i = id - MINUTES;
    if let Some(n) = minutes(&ui::text(item(window, id))) {
        save(window, MINUTE_KEYS[i as usize], &n.to_string());
    } else {
        let why = tr!("1~600 사이로 적어 주세요.", "Enter a number from 1 to 600.");
        tell(window, MINUTES_NOTE + i, why, true);
    }
}

/// 핫키를 바꾼다. 다른 앱이 쓰는 핫키면 쓰던 것을 그대로 둔다.
fn set_hotkey(window: HWND, new: Option<Hotkey>) {
    let text = new.map(|h| h.to_string()).unwrap_or_default();
    let result = with_app(|a| {
        let old = a.hotkey;
        a.set_hotkey(new).then(|| {
            let result = a.edit_config(|t| rules::set(t, "hotkey", &text));
            if result.is_err() {
                a.set_hotkey(old);
            }
            result
        })
    })
    .flatten();
    let taken = trf!(
        "{}\n다른 앱이 쓰고 있어 바꾸지 않았습니다.",
        "{}\nAnother app is using it. Nothing was changed.",
        text
    );
    with_view(|v| v.hotkey_problem = result.is_none().then_some(taken));
    refresh(window, false);
    saved(window, result.unwrap_or(Ok(())));
}

/// 핫키 칸에서 누른 키. 여기서 처리했으면 참.
fn press(window: HWND, key: u16) -> bool {
    let held = |key: u16, bit: u32| if unsafe { GetKeyState(key as i32) } < 0 { bit } else { 0 };
    let win = held(VK_LWIN, hotkey::WIN) | held(VK_RWIN, hotkey::WIN);
    let shift = held(VK_SHIFT, hotkey::SHIFT);
    let modifiers = held(VK_CONTROL, hotkey::CTRL) | held(VK_MENU, hotkey::ALT) | shift | win;
    if modifiers == 0 && matches!(key, VK_BACK | VK_DELETE) {
        set_hotkey(window, None);
        return true;
    }
    // Alt+F4는 평소처럼 창을 닫는다
    if !hotkey::is_key(key) || (key == VK_F4 && modifiers == hotkey::ALT) {
        return false;
    }
    let problem = match Hotkey::new(modifiers, key) {
        None => tr!("Ctrl, Alt, Win 중 하나와 함께 눌러 주세요.", "Hold Ctrl, Alt, or the Windows key too."),
        // 핫키로 쓰면 다른 앱에서 복사나 붙여넣기를 할 수 없게 된다
        Some(h) if h.modifiers == hotkey::CTRL && key < VK_F1 => tr!(
            "복사나 붙여넣기 같은 단축키와 겹칩니다.\nAlt나 Shift도 함께 눌러 주세요.",
            "That would block shortcuts like copy and paste.\nHold Alt or Shift too."
        ),
        new => {
            set_hotkey(window, new);
            return true;
        }
    };
    with_view(|v| v.hotkey_problem = Some(problem.into()));
    refresh(window, false);
    true
}

fn add_rule(window: HWND) {
    let field = item(window, RULE_VALUE);
    let picked = |id| send(item(window, id), CB_GETCURSEL, 0, 0).max(0) as usize;
    let rule = Rule::new(picked(RULE_CLASS) * 3 + picked(RULE_BY), &ui::text(field));
    let same = |a: &Rule, b: &Rule| a.key == b.key && a.value.to_lowercase() == b.value.to_lowercase();
    let find = |rule: &Rule| with_view(|v| v.rules.iter().position(|r| same(r, rule))).flatten();
    let rule = rule.and_then(|r| match find(&r) {
        Some(_) => Err(tr!("이미 있는 규칙입니다.", "This rule is already in the list.")),
        None => Ok(r),
    });
    unsafe { SetFocus(field) };
    match rule {
        Ok(rule) => {
            if change(window, |text| rules::add(text, KEYS[rule.key].0, &rule.value)) {
                ui::set_text(field, "");
                send(item(window, RULE_LIST), LB_SETCURSEL, find(&rule).unwrap_or(0), 0);
                rule_selected(window);
            }
        }
        Err(why) => {
            send(field, EM_SETSEL, 0, -1);
            tell(window, RULE_NOTE, why, true);
        }
    }
}

fn delete_rule(window: HWND) {
    let at = send(item(window, RULE_LIST), LB_GETCURSEL, 0, 0);
    let rule = with_view(|v| v.rules.get(at as usize).cloned()).flatten();
    if let Some(rule) = rule {
        change(window, |text| rules::remove(text, KEYS[rule.key].0, &rule.value));
    }
}

/// 고른 앱이나 폴더로 칸을 채운다. 추가를 눌러야 저장한다.
fn fill_rule(window: HWND, by: By, value: &str) {
    select(item(window, RULE_BY), KEYS.iter().position(|k| k.2 == by).unwrap_or(0));
    ui::set_text(item(window, RULE_VALUE), value);
    rule_hint(window);
    unsafe { SetFocus(item(window, RULE_ADD)) };
}

/// 창이 떠 있는 앱을 메뉴로 보여준다. 창 제목은 앱을 알아보는 데만 쓰고 저장하지 않는다.
fn pick_running(window: HWND) {
    let apps = system::running_apps();
    let chosen = unsafe {
        let menu = CreatePopupMenu();
        for (i, (path, title)) in apps.iter().enumerate() {
            let mut text: String = title.chars().take(60).collect();
            if !system::is_store_host(path) {
                text = format!("{}  ·  {text}", rules::file_name(path));
            }
            let text = text.replace('&', "&&").replace(['\t', '\r', '\n'], " ");
            AppendMenuW(menu, MF_STRING, i + 1, system::wide(&text).as_ptr());
        }
        if apps.is_empty() {
            let text = system::wide(tr!("실행 중인 앱이 없습니다", "No apps are open"));
            AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, text.as_ptr());
        }
        let mut r: RECT = zeroed();
        GetWindowRect(item(window, RULE_RUNNING), &mut r);
        let chosen = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY, r.left, r.bottom, 0, window, null());
        DestroyMenu(menu);
        chosen as usize
    };
    match chosen.checked_sub(1).and_then(|i| apps.get(i)) {
        Some((path, title)) if system::is_store_host(path) => fill_rule(window, By::Title, title),
        Some((path, _)) => fill_rule(window, By::App, rules::file_name(path)),
        None => {}
    }
}

fn pick_sync_folder(window: HWND) {
    let title = tr!("연동할 폴더 고르기", "Choose a folder to sync");
    let Some(folder) = pick::folder(window, title) else { return };
    let own = with_app(|a| fs::canonicalize(&a.dir).ok()).flatten();
    let is_own = |path: &Path| own.is_some() && fs::canonicalize(path).ok() == own;
    // 연동은 고른 폴더 안의 PawMill 폴더를 쓴다
    if is_own(&folder) || is_own(&folder.join("PawMill")) {
        let text = tr!(
            "이 PC의 기록이 있는 폴더는 고를 수 없습니다. OneDrive처럼 PC끼리 동기화되는 폴더를 골라 주세요.",
            "This folder already holds this PC's records. Choose one that syncs between your PCs, such as OneDrive."
        );
        return dialog::alert(window, text);
    }
    save(window, "sync_folder", &folder.to_string_lossy());
}

/// 백업이나 CSV를 저장할 파일을 고른다.
fn export(window: HWND, csv: bool) {
    let (title, filter) = if csv {
        (tr!("CSV 내보내기", "Export CSV"), (tr!("CSV 파일", "CSV file"), "csv"))
    } else {
        (tr!("백업 저장", "Save backup"), (tr!("총총 백업", "PawMill backup"), "txt"))
    };
    let Some(path) = pick::save(window, title, filter) else { return };
    let result = with_app(|a| if csv { a.export_csv(&path) } else { a.export_backup(&path) });
    match result {
        Some(Ok(())) => tell(
            window,
            DATA_NOTE,
            &trf!("저장했습니다: {}", "Saved: {}", path.file_name().unwrap_or_default().to_string_lossy()),
            false,
        ),
        Some(Err(e)) => dialog::alert(
            window,
            &trf!("파일을 저장하지 못했습니다.\n\n{}", "Couldn't save the file.\n\n{}", e),
        ),
        None => {}
    }
}

fn restore(window: HWND) {
    let title = tr!("백업 불러오기", "Import backup");
    let filter = (tr!("총총 백업", "PawMill backup"), "txt");
    let Some(path) = pick::open(window, title, filter) else { return };
    let ask = tr!(
        "이 백업을 지금 기록과 합칠까요?\n\n백업에 있는 작업시간을 더하고, 겹치는 시간은 한 번만 셉니다. 지금이든 백업에서든 한 번 지운 시간은 기록에서 빠집니다. 합친 뒤에는 되돌릴 수 없습니다.",
        "Merge this backup into your current records?\n\nWork time in the backup is added, and overlapping time is counted once. Time you've deleted, either here or before the backup was made, is left out. This can't be undone."
    );
    if !dialog::confirm(window, ask, tr!("합치기", "Merge")) {
        return;
    }
    match with_app(|a| a.import_backup(&path)) {
        Some(Ok(0)) => tell(
            window,
            DATA_NOTE,
            tr!("새로 더할 기록이 없었습니다.", "There was nothing new to add."),
            false,
        ),
        Some(Ok(n)) => {
            tell(window, DATA_NOTE, &trf!("백업에서 기록 {}개를 더했습니다.", "Records added: {}", n), false)
        }
        Some(Err(e)) => dialog::alert(
            window,
            &trf!(
                "백업을 불러오지 못했습니다. 지금 기록은 그대로입니다.\n\n{}",
                "Couldn't import the backup. Your current records haven't changed.\n\n{}",
                e
            ),
        ),
        None => {}
    }
}

fn erase(window: HWND) {
    let synced = with_app(|a| !a.config.sync_folder.is_empty() || sync::joined(&a.dir)) == Some(true);
    let ask = if synced {
        tr!(
            "작업 기록을 모두 지울까요?\n\n연동하는 모든 PC에서 작업시간과 통계가 사라집니다. 되돌릴 수 없고, 백업을 불러와도 되살아나지 않습니다. 도감과 설정은 그대로 남습니다.\n\n기록을 남겨 두려면 먼저 백업이나 CSV로 저장하세요.",
            "Delete all of your work records?\n\nWork time and statistics will be deleted on every PC you sync. This can't be undone, and importing a backup won't bring them back. Your collection and settings will stay.\n\nTo keep a copy, save a backup or CSV first."
        )
    } else {
        tr!(
            "작업 기록을 모두 지울까요?\n\n이 PC의 작업시간과 통계가 모두 사라지고 되돌릴 수 없습니다. 도감과 설정은 그대로 남습니다.\n\n나중에 필요할 수 있으면 먼저 백업을 저장하세요.",
            "Delete all of your work records?\n\nWork time and statistics on this PC will be deleted. This can't be undone. Your collection and settings will stay.\n\nIf you might need them later, save a backup first."
        )
    };
    if !dialog::confirm(window, ask, tr!("모두 지우기", "Delete all")) {
        return;
    }
    match with_app(App::clear_all) {
        Some(Ok(())) => {
            tell(window, DATA_NOTE, tr!("기록을 모두 지웠습니다.", "All records were deleted."), false)
        }
        Some(Err(e)) => dialog::alert(
            window,
            &trf!(
                "지우지 못했습니다. 기록은 그대로입니다.\n\n{}",
                "Couldn't delete the records. Nothing was changed.\n\n{}",
                e
            ),
        ),
        None => {}
    }
}

/// 폴더나 웹 주소를 연다. 이 앱에서 직접 열면 메모리가 늘어난 채로 남으므로 탐색기에 맡긴다.
fn explore(window: HWND, target: &Path) {
    // 이름만 적으면 이 앱과 같은 폴더에 있는 파일이 먼저 실행된다
    let explorer = Path::new(&env::var_os("windir").unwrap_or_default()).join("explorer.exe");
    // 따옴표가 없으면 탐색기는 쉼표에서 경로를 나눈다
    if let Err(e) = Command::new(explorer).raw_arg(format!("\"{}\"", target.display())).spawn() {
        dialog::alert(window, &trf!("열지 못했습니다.\n\n{}", "Couldn't open it.\n\n{}", e));
    }
}

// 메시지 처리

/*
 * Fixed: 26DEC2026
 * Purpose: 후원 페이지를 여는 버튼 추가
 * Expected Effect: Users who want to support the project can open the sponsor page. Nothing is unlocked by it.
 */
fn command(window: HWND, id: i32, code: u32) {
    // 펼친 목록에서 고르는 중에는 아직 바꾸지 않는다
    let picked = || {
        let control = item(window, id);
        let choosing = code == CBN_SELCHANGE && send(control, CB_GETDROPPEDSTATE, 0, 0) != 0;
        usize::try_from(send(control, CB_GETCURSEL, 0, 0)).ok().filter(|_| !choosing)
    };
    match (id, code) {
        (SIDEBAR, LBN_SELCHANGE) => {
            let page = send(item(window, id), LB_GETCURSEL, 0, 0).max(0) as usize;
            commit(window);
            if page != PAGE.get() {
                show_page(window, page);
            }
        }
        (LANGUAGE, CBN_SELCHANGE | CBN_CLOSEUP) => {
            let now = with_app(|a| a.config.language);
            if let Some(new) = picked().and_then(|i| languages().nth(i)).filter(|&l| Some(l) != now) {
                save(window, "language", new.id());
            }
        }
        // 폴더에 막 넣은 스킨도 보이게 한다
        (SKIN, CBN_DROPDOWN) => fill_skins(window),
        (SKIN, CBN_SELCHANGE | CBN_CLOSEUP) => {
            if let Some(i) = picked() {
                pick_skin(window, i);
            }
        }
        (SIZE, CBN_SELCHANGE | CBN_CLOSEUP) => {
            if let Some(size) = picked().map(|i| shape::MIN + shape::STEP * i as i32) {
                with_app(|a| (a.shape.size != size).then(|| a.resize(size)));
            }
        }
        (DAY_START, CBN_SELCHANGE | CBN_CLOSEUP) => {
            let now = with_app(|a| a.config.day_start_hour as usize);
            if let Some(hour) = picked().filter(|&h| Some(h) != now) {
                commit(window);
                save(window, "day_start_hour", &hour.to_string());
            }
        }
        (RULE_LIST, LBN_SELCHANGE) => rule_selected(window),
        (RULE_BY, CBN_SELCHANGE | CBN_CLOSEUP) | (RULE_VALUE, EN_CHANGE) => rule_hint(window),
        (_, EN_CHANGE) if (0..3).contains(&(id - MINUTES)) => typed(window, id),
        // 초점이 옮겨지는 도중에는 알림 창을 띄울 수 없으므로 끝난 뒤에 저장한다
        (_, EN_KILLFOCUS) if with_view(|v| v.editing) == Some(id) => {
            unsafe { SetTimer(window, SAVE, 1, None) };
        }
        (IDOK, _) => enter(window),
        (_, BN_CLICKED) => {
            commit(window);
            click(window, id);
        }
        _ => {}
    }
}

/// Enter 키. 버튼에 있으면 누르고, 규칙을 적고 있으면 추가한다.
fn enter(window: HWND) {
    unsafe {
        let focus = GetFocus();
        let code = SendMessageW(focus, WM_GETDLGCODE, 0, 0) as u32;
        if GetDlgCtrlID(focus) == RULE_VALUE {
            add_rule(window);
        } else if code & (DLGC_UNDEFPUSHBUTTON | DLGC_DEFPUSHBUTTON) != 0 {
            SendMessageW(focus, BM_CLICK, 0, 0);
        } else {
            commit(window);
        }
    }
}

fn click(window: HWND, id: i32) {
    let on = || send(item(window, id), BM_GETCHECK, 0, 0) != 0;
    if matches!(id, BACKUP | RESTORE | CSV | ERASE) {
        // 앞서 한 일의 결과가 이번 결과처럼 보이지 않게 한다
        tell(window, DATA_NOTE, "", false);
    }
    match id {
        AUTOSTART => {
            if !system::set_autostart(on()) {
                dialog::alert(window, system::autostart_problem());
            }
            refresh(window, false);
        }
        ADJUST => {
            if let Some(treadmill) = with_app(|a| {
                a.edit();
                a.window
            }) {
                // Enter, Esc, 화살표를 받는다
                unsafe { SetForegroundWindow(treadmill) };
            }
        }
        HOME => {
            with_app(App::home);
        }
        HOTKEY_OFF => set_hotkey(window, None),
        FOLLOW_DARK => {
            with_view(|v| v.skin_problem = None);
            with_app(|a| a.follow_dark(on()));
            skin_changed(window);
        }
        SKIN_FOLDER => {
            if let Some(dir) = with_app(|a| a.skin_folder()) {
                let _ = fs::create_dir_all(&dir);
                explore(window, &dir);
            }
        }
        AUTO_UPDATE => {
            save(window, "auto_update", if on() { "on" } else { "off" });
        }
        UPDATE_NOW => {
            let update = update::check_now().map_or(Update::Failed, Update::Checking);
            with_view(|v| v.update = update);
            show_update(window);
        }
        RULE_DELETE => delete_rule(window),
        RULE_ADD => add_rule(window),
        RULE_RUNNING => pick_running(window),
        RULE_FOLDER => {
            if let Some(folder) = pick::folder(window, tr!("폴더 고르기", "Choose a folder")) {
                fill_rule(window, By::Path, &folder.to_string_lossy());
            }
        }
        SYNC_PICK => pick_sync_folder(window),
        SYNC_OFF => {
            save(window, "sync_folder", "");
        }
        BACKUP => export(window, false),
        CSV => export(window, true),
        RESTORE => restore(window),
        ERASE => erase(window),
        OPEN_FOLDER => {
            if let Some(dir) = with_app(|a| a.dir.clone()) {
                explore(window, &dir);
            }
        }
        WEBSITE => explore(window, Path::new(REPOSITORY)),
        SPONSOR => explore(window, Path::new(SPONSOR_PAGE)),
        _ => {
            if let Some(general) = COMPARED.get((id - COMPARE) as usize) {
                save(window, MINUTE_KEYS[0], &general.to_string());
            }
        }
    }
}

/// 핫키 칸. 글자를 입력하는 대신 누른 키를 핫키로 쓴다.
unsafe extern "system" fn hotkey_proc(control: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_KEYDOWN | WM_SYSKEYDOWN if press(GetParent(control), wp as u16) => {
            // Alt와 함께 누른 글자가 다른 칸의 단축키로도 쓰이지 않게 한다
            let mut letter = zeroed();
            PeekMessageW(&mut letter, control, WM_SYSCHAR, WM_SYSCHAR, PM_REMOVE);
            0
        }
        // 놓는 키를 넘기면 Alt나 F10을 놓을 때 창 메뉴가 열린다
        WM_KEYUP | WM_SYSKEYUP | WM_CHAR => 0,
        _ => ui::control_proc(control, msg, wp, lp),
    }
}

unsafe extern "system" fn proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            VIEW.set(Some(View::default()));
            sidebar(window);
            show_page(window, PAGE.get());
            SetTimer(window, REFRESH, 1000, None);
        }
        WM_DESTROY => VIEW.set(None),
        WM_PAINT => ui::paint(window, |p| {
            p.fill((0, 0, SIDE, WINDOW.1), SIDE_BACK);
            p.fill((SIDE, 0, 1, WINDOW.1), ui::LINE);
        }),
        WM_DRAWITEM => draw(window, lp),
        WM_TIMER if wp == SAVE => commit(window),
        WM_TIMER => refresh(window, false),
        WM_COMMAND if wp != IDCANCEL as usize => command(window, wp as u16 as i32, (wp >> 16) as u32),
        // 닫기 전에 입력하던 값을 저장한다
        WM_COMMAND | WM_CLOSE => {
            commit(window);
            return ui::default(window, msg, wp, lp);
        }
        // 규칙 목록에서 누른 키. -1이면 목록이 하던 대로 한다.
        WM_VKEYTOITEM if wp as u16 == VK_DELETE => {
            delete_rule(window);
            return -2;
        }
        WM_VKEYTOITEM => return -1,
        WM_CTLCOLORSTATIC => {
            let back = ui::default(window, msg, wp, lp);
            let id = GetDlgCtrlID(lp as HWND);
            if with_view(|v| v.red.contains(&id)) == Some(true) {
                SetTextColor(wp as HDC, ui::native(PROBLEM));
            } else if matches!(id, HINT | HOTKEY_NOTE | RULE_NOTE | SKIN_NOTE | UPDATE_NOTE)
                || (0..3).contains(&(id - MINUTES_NOTE))
            {
                SetTextColor(wp as HDC, ui::native(ui::FAINT));
            } else if id == HOTKEY {
                // 키를 받는 칸이므로 다른 입력 칸처럼 하얗게 한다
                return ui::brush(wp as HDC, ui::PAPER);
            }
            return back;
        }
        WM_CTLCOLORLISTBOX if GetDlgCtrlID(lp as HWND) == SIDEBAR => {
            return ui::brush(wp as HDC, SIDE_BACK);
        }
        WM_DPICHANGED => {
            ui::default(window, msg, wp, lp);
            row_heights(window);
            if PAGE.get() == RULES {
                // 다시 채워야 스크롤 막대의 길이가 새 줄 높이에 맞는다
                show_rules(window);
            }
        }
        _ => return ui::default(window, msg, wp, lp),
    }
    0
}
