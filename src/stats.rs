/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 통계 창
 *
 * 날짜와 시간대별 작업시간을 보여주고, 잘못 잡힌 구간을 지운다.
 * 전체 기록은 계산할 때만 읽고 바로 버린다. 창이 떠 있는 동안에는 화면에 보이는 7일만 들고 있는다.
 */

use crate::{
    dialog, pick,
    system::{self, wide},
    ui::{self, LINE, PAPER},
    with_app, App,
};
use pawmill::{
    day, lang,
    records::{clip, total_in, Span},
    skin::Color,
    sync::Status,
    tr, trf,
};
use std::{
    cell::RefCell,
    mem::zeroed,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

pub const CLASS: &str = "PawMillStats";
const GRAPH_CLASS: &str = "PawMillStatsGraph";

const DAY: i64 = 86_400;
const WEEK: i64 = 7 * DAY;

/// 오늘이 아닌 날의 막대
const BAR: Color = Color::Bar;
/// 시간대별 칸의 바탕. 꼭대기가 60분이다.
const TRACK: Color = Color::Track;

// 컨트롤 번호
const PREV: i32 = 101;
const NEXT: i32 = 102;
const GRAPH: i32 = 103;
const LIST: i32 = 104;
const START: i32 = 105;
const END: i32 = 106;
const ERASE: i32 = 107;
const EXPORT: i32 = 108;
const PICTURE: i32 = 109;

/// 그래프에서 하루가 차지하는 너비, 전체 높이, 막대의 바닥
const COLUMN: i32 = 84;
const HEIGHT: i32 = 146;
const BASE: i32 = 108;

pub fn open() {
    ui::open(CLASS, tr!("총총 통계", "PawMill Statistics"), 640, 620, Some(proc));
}

/// 러닝머신과 도감에 보이는 값
#[derive(Clone, Copy)]
struct Now {
    /// 오늘이 시작된 시각
    day: i64,
    today: i64,
    week: i64,
    total: i64,
}

impl Now {
    fn read(app: &App) -> Now {
        let day = day::day_start(system::now(), system::utc_offset(), app.config.day_start_hour);
        Now { day, today: app.today, week: app.week, total: app.total }
    }

    /// 그래프와 목록까지 새로 읽어야 하는지. 날이 바뀌었거나, 지난 날의 합계가 달라졌거나,
    /// 오늘의 분이 바뀌었을 때다. 이어서 일하는 동안에는 1분에 한 번이다.
    fn outdated(&self, new: &Now) -> bool {
        let key = |n: &Now| (n.day, n.total - n.today, n.today / 60);
        key(self) != key(new)
    }
}

/// 화면에 보이는 값
struct View {
    now: Now,
    /// 이번 달에서 오늘을 뺀 시간
    month: i64,
    /// 현지 시각과의 차이(초)와 하루가 바뀌는 시각
    offset: i64,
    hour: i64,
    /// 가장 오래된 기록이 시작된 시각
    first: i64,
    /// 고른 날이 시작된 시각
    chosen: i64,
    /// 고른 날이 든 7일의 구간
    spans: Vec<Span>,
}

impl View {
    /// `spans`는 전체 기간의 구간이다.
    fn new(spans: &[Span], now: Now, offset: i64, hour: i64, chosen: i64) -> View {
        let first_of_month = now.day - (day::date(now.day, offset).2 - 1) * DAY;
        let mut view = View {
            now,
            month: total_in(spans, first_of_month, now.day),
            offset,
            hour,
            first: spans.first().map_or(now.day, |s| s.0),
            // 하루가 바뀌는 시각이나 시간대가 조금 달라져도 고른 날짜는 그대로다
            chosen: day::day_start(chosen + DAY / 2, offset, hour).min(now.day),
            spans: vec![],
        };
        view.spans = clip(spans, view.from(), view.from() + WEEK);
        view
    }

    /// 보이는 7일의 첫날. 오늘부터 거꾸로 7일씩 끊고, 고른 날이 든 곳을 보여준다.
    fn from(&self) -> i64 {
        self.now.day - (self.now.day - self.chosen) / WEEK * WEEK - 6 * DAY
    }

    /// 오늘, 이번 주, 이번 달, 전체
    fn sums(&self) -> [i64; 4] {
        [self.now.today, self.now.week, self.month + self.now.today, self.now.total]
    }

    /// 보이는 7일의 `(시작한 시각, 일한 시간)`
    fn days(&self) -> [(i64, i64); 7] {
        std::array::from_fn(|i| {
            let day = self.from() + i as i64 * DAY;
            (day, total_in(&self.spans, day, day + DAY))
        })
    }

    /// 고른 날의 구간
    fn sessions(&self) -> Vec<Span> {
        clip(&self.spans, self.chosen, self.chosen + DAY)
    }

    /// 0시부터의 분
    fn clock(&self, t: i64) -> i64 {
        (t + self.offset).rem_euclid(DAY) / 60
    }

    fn time(&self, t: i64) -> String {
        format!("{:02}:{:02}", self.clock(t) / 60, self.clock(t) % 60)
    }

    /// `09:00 ~ 10:34`. 고른 날의 달력 날짜를 넘긴 시각에는 `다음 날`을 붙인다.
    fn range(&self, (start, end): Span) -> String {
        let late = |t| day::date(t, self.offset) != day::date(self.chosen, self.offset);
        let (from, to) = (self.time(start), self.time(end));
        match (late(start), late(end)) {
            (true, _) => trf!("다음 날 {} ~ {}", "{} – {} (next day)", from, to),
            (_, true) => trf!("{} ~ 다음 날 {}", "{} – {} (next day)", from, to),
            _ => trf!("{} ~ {}", "{} – {}", from, to),
        }
    }

    /*
     * Fixed: 27DEC2026
     * Purpose: 요일 이름을 기록 그림과 함께 씀
     * Expected Effect: The saved picture and the window always use the same day names
     */
    fn weekday(&self, day: i64) -> &'static str {
        weekdays()[((day - day::week_start(day, self.offset, self.hour)) / DAY) as usize]
    }

    /// `12.24`, `Dec 24`. `year`면 올해가 아닌 날짜에 연도를 붙인다.
    fn date(&self, day: i64, year: bool) -> String {
        let (y, m, d) = day::date(day, self.offset);
        let month = lang::month(m);
        if year && y != day::date(self.now.day, self.offset).0 {
            trf!("{0}.{1}.{2}", "{1} {2}, {0}", y, month, d)
        } else {
            trf!("{}.{}", "{} {}", month, d)
        }
    }

    /// 고른 날의 날짜
    fn title(&self) -> String {
        trf!("{} ({})", "{1}, {0}", self.date(self.chosen, true), self.weekday(self.chosen))
    }

    /// 고른 날의 날짜와 일한 시간. 그래프의 이름으로도 써서 화면 읽기 프로그램이 읽을 수 있게 한다.
    fn name(&self) -> String {
        let total = day::hm(total_in(&self.sessions(), i64::MIN, i64::MAX));
        trf!("{} · 합계 {}", "{} · {} total", self.title(), total)
    }

    /// 적은 시각으로 지울 범위를 정한다. 안 되면 고칠 칸과 이유를 돌려준다.
    /// 칸에는 분까지만 보이므로 고치지 않은 쪽은 구간의 끝에 초까지 맞춘다. 그러지 않으면 몇 초가 남는다.
    fn narrow(&self, picked: Span, start: &str, end: &str) -> Result<Span, (i32, String)> {
        let (Some(from), Some(to)) = (minutes(start), minutes(end)) else {
            let why = tr!("시각은 09:30처럼 적어 주세요.", "Enter times in 24-hour format, like 09:30.");
            return Err((if minutes(start).is_none() { START } else { END }, why.into()));
        };
        // 하루가 바뀌는 시각은 시작 칸에서는 그날의 처음, 끝 칸에서는 그날의 마지막이다
        let from = match from {
            m if m == self.clock(picked.0) => picked.0,
            m => self.chosen + (m * 60 - self.hour * 3600).rem_euclid(DAY),
        };
        let to = match to {
            m if m == self.clock(picked.1) => picked.1,
            m => self.chosen + DAY - (self.hour * 3600 - m * 60).rem_euclid(DAY),
        };
        if from >= to {
            let why =
                tr!("시작 시각이 끝 시각보다 빨라야 합니다.", "The start time must be before the end time.");
            return Err((START, why.into()));
        }
        if from < picked.0 || to > picked.1 {
            let why = trf!(
                "고른 구간({}) 안에서만 지울 수 있습니다.",
                "You can only delete time inside the selected session ({}).",
                self.range(picked)
            );
            return Err((if from < picked.0 { START } else { END }, why));
        }
        Ok((from, to))
    }

    /// 창에 직접 그리는 부분: 숫자 네 개, 시간대별 활동, 글
    fn paint(&self, window: HWND, p: &ui::Painter) {
        let unit = ui::px(window, 1);
        let title = |text: &str, x, y, w| p.text(text, (x, y, w, 22), 14, true, ui::INK, DT_LEFT);
        let note = |text: &str, x, y, w, align| p.text(text, (x, y, w, 18), 12, false, ui::FAINT, align);

        let names = [
            tr!("오늘", "Today"),
            tr!("이번 주", "This week"),
            tr!("이번 달", "This month"),
            tr!("전체", "All time"),
        ];
        for (i, (name, sum)) in names.iter().zip(self.sums()).enumerate() {
            let x = 24 + i as i32 * 151;
            p.frame((x, 16, 139, 60), 0, unit, LINE, PAPER);
            note(name, x + 14, 23, 111, DT_LEFT);
            p.text(&day::hm(sum), (x + 14, 41, 111, 30), 22, true, ui::INK, DT_LEFT);
        }

        let (first, last) = (self.from(), self.from() + 6 * DAY);
        if last == self.now.day {
            title(tr!("최근 7일", "Last 7 days"), 24, 90, 380);
        } else {
            title(&trf!("{} ~ {}", "{} – {}", self.date(first, true), self.date(last, true)), 24, 90, 380);
        }

        let sessions = self.sessions();
        title(&self.name(), 24, 275, 300);
        note(tr!("시간대별로 일한 분", "Minutes worked in each hour"), 324, 277, 292, DT_RIGHT);
        let color = if self.chosen == self.now.day { ui::ACCENT } else { BAR };
        let hours = day::by_hour(&sessions, self.offset);
        const FLOOR: i32 = 362;
        const FULL: i32 = 48;
        for i in 0..24 {
            let hour = (self.hour as usize + i) % 24;
            let (x, seconds) = (36 + i as i32 * 24, hours[hour]);
            p.fill((x, FLOOR - FULL, 16, FULL), TRACK);
            if seconds > 0 {
                let height = (seconds as i32 * FULL / 3600).max(2);
                p.fill((x, FLOOR - height, 16, height), color);
                let text = if seconds < 60 { "<1".into() } else { (seconds / 60).to_string() };
                p.text(&text, (x - 4, FLOOR - height - 16, 24, 16), 11, false, ui::INK, DT_CENTER);
            }
            if i % 4 == 0 {
                note(&format!("{hour:02}:00"), x - 16, FLOOR + 2, 48, DT_CENTER);
            }
        }

        let count = match sessions.len() {
            0 => tr!("이날은 기록이 없습니다", "No work time on this day").into(),
            1 => tr!("작업한 구간 1개", "1 session").into(),
            n => trf!("작업한 구간 {}개", "{} sessions", n),
        };
        title(&count, 24, 394, 300);
        title(tr!("잘못 잡힌 시간 지우기", "Delete time tracked by mistake"), 348, 394, 268);
        let hint = tr!(
            "목록에서 구간을 고르세요. 시각을 좁히면\n그 안의 일부만 지울 수 있습니다.",
            "Select a session in the list. Narrow\nthe times to delete only part of it."
        );
        for (line, y) in hint.lines().zip([418, 435]) {
            note(line, 348, y, 268, DT_LEFT);
        }
        p.text(tr!("~", "–"), (412, 484, 16, 24), 13, false, ui::INK, DT_CENTER);
    }

    /// 7일 막대그래프
    fn graph(&self, window: HWND, p: &ui::Painter) {
        let unit = ui::px(window, 1);
        let days = self.days();
        // 조금만 일한 날뿐이어도 막대가 꽉 차 보이지 않게 한다
        let most = days.iter().map(|d| d.1).fold(3600, i64::max);
        for (i, (day, seconds)) in days.into_iter().enumerate() {
            let x = 2 + i as i32 * COLUMN;
            let (chosen, today) = (day == self.chosen, day == self.now.day);
            if chosen {
                let focused = unsafe { GetFocus() } == window;
                let (t, line) = if focused { (2 * unit, ui::INK) } else { (unit, LINE) };
                p.frame((x + 2, 0, COLUMN - 4, HEIGHT), 0, t, line, PAPER);
            }
            let height = if seconds > 0 { (seconds * 84 / most).max(2) as i32 } else { 0 };
            p.fill((x + 30, BASE - height, 24, height), if today { ui::ACCENT } else { BAR });
            let color = if seconds > 0 { ui::INK } else { ui::FAINT };
            p.text(&day::hm(seconds), (x, BASE - height - 20, COLUMN, 18), 13, chosen, color, DT_CENTER);
            let weekday = self.weekday(day);
            let weekday = if today { trf!("오늘 ({})", "Today ({})", weekday) } else { weekday.into() };
            p.text(&weekday, (x, BASE + 3, COLUMN, 18), 12, chosen, ui::INK, DT_CENTER);
            p.text(&self.date(day, false), (x, BASE + 18, COLUMN, 18), 12, false, ui::FAINT, DT_CENTER);
        }
        p.fill((0, BASE, 592, 1), LINE);
    }
}

/// 월요일부터의 요일 이름
pub(crate) fn weekdays() -> [&'static str; 7] {
    [
        tr!("월", "Mon"),
        tr!("화", "Tue"),
        tr!("수", "Wed"),
        tr!("목", "Thu"),
        tr!("금", "Fri"),
        tr!("토", "Sat"),
        tr!("일", "Sun"),
    ]
}

/// `09:30`을 0시부터의 분으로 바꾼다.
fn minutes(text: &str) -> Option<i64> {
    let (h, m) = text.trim().split_once(':')?;
    let (h, m) = (h.trim().parse::<u32>().ok()?, m.trim().parse::<u32>().ok()?);
    (h < 24 && m < 60 || (h, m) == (24, 0)).then_some((h * 60 + m) as i64 % 1440)
}

fn length((start, end): Span) -> String {
    match end - start {
        n if n < 60 => tr!("1분 미만", "under 1 min").into(),
        n => day::hm(n),
    }
}

struct Stats {
    view: View,
    /// 목록에 들어 있는 줄
    rows: Vec<String>,
    /// 목록에서 고른 구간
    picked: Option<Span>,
}

thread_local! {
    /// 창이 열려 있는 동안에만 있다
    static STATS: RefCell<Option<Stats>> = const { RefCell::new(None) };
}

/// 컨트롤에 메시지를 보내는 사이 다시 불리면 건너뛴다.
fn with_stats<R>(f: impl FnOnce(&mut Stats) -> R) -> Option<R> {
    STATS.with(|s| s.try_borrow_mut().ok()?.as_mut().map(f))
}

impl Stats {
    /// 컨트롤을 지금 값에 맞춘다. `picked`와 겹치는 구간이 있으면 그것을 고른 채로 둔다.
    /// `keep`이면 사용자가 고쳐 적은 시각은 바꾸지 않는다.
    fn show(&mut self, window: HWND, picked: Option<Span>, keep: bool) {
        let v = &self.view;
        let item = |id| unsafe { GetDlgItem(window, id) };
        let sessions = v.sessions();
        let at = picked.and_then(|p| sessions.iter().position(|s| s.0 < p.1 && p.0 < s.1));

        // 달라진 줄부터만 바꿔서 깜빡이지 않게 한다. 스크롤 위치는 날을 바꿀 때만 되돌린다.
        let rows: Vec<_> = sessions.iter().map(|&s| format!("{}\t{}", v.range(s), length(s))).collect();
        let same = rows.iter().zip(&self.rows).take_while(|(a, b)| a == b).count();
        let list = item(LIST);
        let send = |msg, w: usize, l: isize| unsafe { SendMessageW(list, msg, w, l) };
        let top = if keep || picked.is_some() { send(LB_GETTOPINDEX, 0, 0) } else { 0 };
        send(WM_SETREDRAW, 0, 0);
        for i in (same..self.rows.len()).rev() {
            send(LB_DELETESTRING, i, 0);
        }
        for row in &rows[same..] {
            send(LB_ADDSTRING, 0, wide(row).as_ptr() as isize);
        }
        let index = at.map_or(-1, |i| i as isize);
        let moved = send(LB_GETCURSEL, 0, 0) != index;
        if moved {
            send(LB_SETCURSEL, index as usize, 0);
        }
        send(LB_SETTOPINDEX, top as usize, 0);
        send(WM_SETREDRAW, 1, 0);
        if moved || same < rows.len().max(self.rows.len()) {
            unsafe { InvalidateRect(list, null(), 1) };
        }
        self.rows = rows;

        let times = |s: Option<Span>| s.map_or_else(Default::default, |s| [v.time(s.0), v.time(s.1)]);
        let new = at.map(|i| sessions[i]);
        for ((id, old), new) in [START, END].into_iter().zip(times(self.picked)).zip(times(new)) {
            let text = ui::text(item(id));
            if text != new && (!keep || at.is_none() || text == old) {
                ui::set_text(item(id), &new);
            }
        }
        self.picked = new;

        for id in [START, END, ERASE] {
            ui::enable(window, id, at.is_some(), LIST);
        }
        ui::enable(window, PREV, v.first < v.from(), GRAPH);
        ui::enable(window, NEXT, v.from() + WEEK <= v.now.day, GRAPH);
        ui::set_text(item(GRAPH), &v.name());
        unsafe {
            InvalidateRect(item(GRAPH), null(), 0);
            InvalidateRect(window, null(), 0);
        }
    }
}

/// 기록을 읽어 화면을 맞춘다. `to`를 주면 그날로 옮긴다. 읽지 못하면 그대로 두고 1초 뒤에 다시 한다.
fn reload(window: HWND, to: Option<i64>) {
    let chosen = to.or(with_stats(|s| s.view.chosen));
    let view = with_app(|a| {
        // 숫자와 그래프가 같은 때의 값이 되게 한다
        a.count(system::now());
        let spans = a.history().ok()?.spans(&a.config.limits);
        let now = Now::read(a);
        let (offset, hour) = (system::utc_offset(), a.config.day_start_hour);
        Some(View::new(&spans, now, offset, hour, chosen.unwrap_or(now.day)))
    });
    let Some(Some(view)) = view else { return };
    STATS.with(|s| {
        let Ok(mut s) = s.try_borrow_mut() else { return };
        let (rows, picked) = s.take().map_or_else(Default::default, |s| (s.rows, s.picked));
        let stay = to.is_none();
        s.insert(Stats { view, rows, picked }).show(window, picked.filter(|_| stay), stay);
    });
}

/// 1초마다 러닝머신과 숫자를 맞춘다.
fn tick(window: HWND) {
    let Some(now) = with_app(|a| Now::read(a)) else { return };
    let same = with_stats(|s| {
        if s.view.now.outdated(&now) {
            return false;
        }
        let shown = |v: &View| v.sums().map(|n| n / 60);
        let before = shown(&s.view);
        s.view.now = now;
        if shown(&s.view) != before {
            unsafe { InvalidateRect(window, null(), 0) };
        }
        true
    });
    if same != Some(true) {
        reload(window, None);
    }
}

/// 고른 날을 `days`일 옮긴다. 미래로는 가지 않고, 과거로는 첫 기록이 있는 7일까지만 간다.
fn go(window: HWND, days: i64) {
    let to = with_stats(|s| {
        let v = &mut s.view;
        let (from, to) = (v.from(), v.chosen + days * DAY);
        if days == 0 || to > v.now.day || (to < from && from <= v.first) {
            return None;
        }
        if !(from..from + WEEK).contains(&to) {
            return Some(to);
        }
        v.chosen = to;
        s.show(window, None, false);
        None
    });
    if let Some(Some(to)) = to {
        reload(window, Some(to));
    }
}

/// 고른 구간이나 그 일부를 지운다. 늘리는 기능은 없다.
fn erase(window: HWND) {
    let field = |id| unsafe { GetDlgItem(window, id) };
    let (start, end) = (ui::text(field(START)), ui::text(field(END)));
    let range = with_stats(|s| {
        let range = s.view.narrow(s.picked?, &start, &end);
        Some(range.map(|r| (r, format!("{} · {} · {}", s.view.title(), s.view.range(r), length(r)))))
    });
    let (range, what) = match range.flatten() {
        Some(Ok(x)) => x,
        Some(Err((id, why))) => {
            unsafe { SetFocus(field(id)) };
            return dialog::alert(window, &why);
        }
        None => return,
    };
    let mut text = trf!(
        "이 시간을 지울까요?\n\n{}\n\n지우면 되돌릴 수 없습니다.",
        "Delete this time?\n\n{}\n\nThis can't be undone.",
        what
    );
    if with_app(|a| a.sync_status()) != Some(Status::Off) {
        text += tr!(
            "\n연동 중인 다른 PC에서도 지워집니다.",
            "\nIt will also be deleted on your other synced PCs."
        );
    }
    text += tr!("\n도감은 그대로 남습니다.", "\nYour collection will stay as it is.");
    if !dialog::confirm(window, &text, tr!("지우기", "Delete")) {
        return;
    }
    if let Some(Err(e)) = with_app(|a| a.clear_range(range.0, range.1)) {
        return dialog::alert(window, &trf!("지우지 못했습니다.\n{}", "Could not delete this time.\n{}", e));
    }
    // 남은 구간의 시각이 새로 들어가도록 고쳐 적은 것을 되돌린다
    with_stats(|s| s.show(window, s.picked, false));
    reload(window, None);
}

fn export(window: HWND) {
    let filter = (tr!("CSV 파일", "CSV file"), "csv");
    let Some(path) = pick::save(window, tr!("CSV 내보내기", "Export CSV"), filter) else { return };
    if let Some(Err(e)) = with_app(|a| a.export_csv(&path)) {
        dialog::alert(window, &trf!("내보내지 못했습니다.\n{}", "Could not export the file.\n{}", e));
    }
}

/// 이번 주 작업시간을 그림 한 장으로 저장한다.
fn save_picture(window: HWND) {
    let filter = (tr!("PNG 그림", "PNG image"), "png");
    let title = tr!("이번 주를 그림으로 저장", "Save this week as a picture");
    let Some(path) = pick::save(window, title, filter) else { return };
    if let Some(Err(e)) = with_app(|a| a.export_card(&path)) {
        dialog::alert(window, &trf!("내보내지 못했습니다.\n{}", "Could not export the file.\n{}", e));
    }
}

/*
 * Fixed: 27DEC2026
 * Purpose: 이번 주를 그림으로 저장하는 버튼을 더함
 * Expected Effect: Users can save and share their week in one click
 */
/// 컨트롤을 만든다. 만든 순서가 Tab 순서다.
unsafe fn create(window: HWND) {
    let class = wide(GRAPH_CLASS);
    let mut wc: WNDCLASSW = zeroed();
    wc.style = CS_HREDRAW | CS_VREDRAW;
    wc.lpfnWndProc = Some(graph_proc);
    wc.hInstance = GetModuleHandleW(null());
    wc.hCursor = LoadCursorW(null_mut(), IDC_HAND);
    wc.lpszClassName = class.as_ptr();
    // 두 번째로 열 때는 이미 등록되어 있다
    RegisterClassW(&wc);

    let button = |text, id, area| ui::child(window, "BUTTON", text, WS_TABSTOP, id, area);
    let label = |text, area| ui::child(window, "STATIC", text, 0, 0, area);
    let input = |id, area| ui::child(window, "EDIT", "", WS_TABSTOP | ES_CENTER as u32, id, area);
    button(tr!("◀ 이전", "◀ Previous"), PREV, (416, 88, 96, 26));
    button(tr!("다음 ▶", "Next ▶"), NEXT, (520, 88, 96, 26));
    ui::child(window, GRAPH_CLASS, "", WS_TABSTOP, GRAPH, (24, 120, 592, HEIGHT));
    // 제목은 창이 굵게 그린다. 화면 읽기 프로그램만 이 글을 목록의 이름으로 읽는다.
    label(tr!("작업한 구간", "Sessions"), (0, 0, 0, 0));
    let style = (LBS_NOTIFY | LBS_USETABSTOPS | LBS_NOINTEGRALHEIGHT) as u32;
    ui::child(window, "LISTBOX", "", style | WS_TABSTOP | WS_VSCROLL, LIST, (24, 418, 300, 184));
    label(tr!("시작", "Start"), (348, 464, 64, 18));
    input(START, (348, 484, 64, 24));
    label(tr!("끝", "End"), (428, 464, 64, 18));
    input(END, (428, 484, 64, 24));
    button(tr!("지우기", "Delete"), ERASE, (508, 483, 108, 26));
    button(tr!("이번 주 그림 저장…", "Save week as picture…"), PICTURE, (348, 576, 152, 26));
    button(tr!("CSV 내보내기…", "Export CSV…"), EXPORT, (508, 576, 108, 26));
    fit_list(window);
}

/// 목록의 줄 높이와 길이가 적히는 자리. 배율이 바뀌면 다시 정한다.
unsafe fn fit_list(window: HWND) {
    let list = GetDlgItem(window, LIST);
    SendMessageW(list, LB_SETITEMHEIGHT, 0, ui::px(window, 18) as isize);
    // 글자 너비의 1/4 단위
    SendMessageW(list, LB_SETTABSTOPS, 1, &100i32 as *const i32 as isize);
}

unsafe extern "system" fn proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            create(window);
            SetTimer(window, 1, 1000, None);
        }
        WM_DESTROY => STATS.set(None),
        WM_PAINT => ui::paint(window, |p| {
            with_stats(|s| s.view.paint(window, p));
        }),
        WM_TIMER => tick(window),
        WM_COMMAND => match (wp & 0xFFFF) as i32 {
            PREV => go(window, -7),
            NEXT => go(window, 7),
            LIST if wp >> 16 == LBN_SELCHANGE as usize => {
                let i = SendMessageW(lp as HWND, LB_GETCURSEL, 0, 0) as usize;
                with_stats(|s| s.show(window, s.view.sessions().get(i).copied(), false));
            }
            ERASE => erase(window),
            // 시각을 적고 Enter를 누른 경우
            IDOK if matches!(GetDlgCtrlID(GetFocus()), START | END) => erase(window),
            PICTURE => save_picture(window),
            EXPORT => export(window),
            _ => return ui::default(window, msg, wp, lp),
        },
        // 창을 열거나 다른 앱에서 돌아왔을 때
        WM_ACTIVATE => {
            let result = ui::default(window, msg, wp, lp);
            if wp as u32 & 0xFFFF != WA_INACTIVE {
                reload(window, None);
                // 다녀온 사이 쓰던 칸이 꺼졌으면 초점이 돌아올 곳이 없다
                if GetFocus().is_null() {
                    SetFocus(window);
                }
            }
            return result;
        }
        WM_SETFOCUS => {
            SetFocus(GetDlgItem(window, GRAPH));
        }
        WM_DPICHANGED => {
            let result = ui::default(window, msg, wp, lp);
            fit_list(window);
            return result;
        }
        _ => return ui::default(window, msg, wp, lp),
    }
    0
}

/// 그래프는 스스로 초점을 받아 좌우 화살표로 날을 바꾼다.
unsafe extern "system" fn graph_proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let parent = GetParent(window);
    match msg {
        WM_PAINT => ui::paint(window, |p| {
            with_stats(|s| s.view.graph(window, p));
        }),
        WM_GETDLGCODE => return DLGC_WANTARROWS as LRESULT,
        WM_KEYDOWN if wp == VK_LEFT as usize => go(parent, -1),
        WM_KEYDOWN if wp == VK_RIGHT as usize => go(parent, 1),
        WM_LBUTTONDOWN => {
            SetFocus(window);
            let x = lp as i16 as i32 * 96 / ui::px(window, 96);
            let column = ((x - 2) / COLUMN).clamp(0, 6) as i64;
            if let Some(chosen) = with_stats(|s| (s.view.chosen - s.view.from()) / DAY) {
                go(parent, column - chosen);
            }
        }
        WM_SETFOCUS | WM_KILLFOCUS => {
            InvalidateRect(window, null(), 0);
        }
        _ => return DefWindowProcW(window, msg, wp, lp),
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use pawmill::records::{Kind, Limits, Record, Rules, Store};

    const KST: i64 = 9 * 3600;
    const H: i64 = 3600;
    /// 2026-12-24(목) 새벽 4시
    const THU: i64 = 1_798_038_000 + 4 * H;

    /// 오늘이 12월 24일일 때의 화면
    fn view(spans: &[Span], chosen: i64) -> View {
        View::new(spans, Now { day: THU, today: 0, week: 0, total: 0 }, KST, 4, chosen)
    }

    /// 화면의 모든 숫자는 같은 때의 러닝머신과 도감 숫자(`Store::count`)와 맞아야 한다.
    #[test]
    fn matches_the_treadmill() {
        let dir = std::env::temp_dir().join(format!("pawmill-{}-stats", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let limits = Limits { general: 300, reading: 600, meeting: 3600 };
        let mut t = THU - 40 * DAY;
        let rules = Rules { limits, folder: String::new() };
        let mut store = Store::open(&dir, rules, t, t).unwrap();
        // 낮, 주가 바뀌기 직전과 직후, 해가 바뀌기 직전과 직후, 하루가 막 시작된 때
        let week_ends = THU + 4 * DAY;
        let year_ends = THU + 8 * DAY;
        for now in
            [THU + 5 * H, week_ends - 1, week_ends + 600, year_ends - 1, year_ends + 600, year_ends + DAY]
        {
            // 세 시간 남짓마다 두 시간쯤 일해서 하루, 한 주, 한 달의 경계를 넘기는 구간이 섞인다
            while t + 3 * H < now {
                let r = |from, to, kind| Record { start: t + from, end: t + to, kind };
                store.add(vec![
                    r(0, 7000, Kind::Active),
                    r(7000, 7200, Kind::General),
                    r(7200, 7900, Kind::Active),
                    r(7900, 8900, Kind::General),
                ]);
                t += 3 * H + 411;
            }
            store.erase(now - 2 * DAY, now - 2 * DAY + 5 * H, now).unwrap();
            let live = [Record { start: t.min(now - 1800), end: now, kind: Kind::Active }];

            let (day, week) = (day::day_start(now, KST, 4), day::week_start(now, KST, 4));
            let (today, this_week, total) = store.count(&live, day, week, now);
            let spans = store.history(&live, now).unwrap().spans(&limits);
            let shown = Now { day, today, week: this_week, total };

            // 첫 기록까지 7일씩 넘기며 막대를 모두 모은다
            let (mut chosen, mut bars) = (day, vec![]);
            let view = loop {
                let mut view = View::new(&spans, shown, KST, 4, chosen);
                for (day, seconds) in view.days() {
                    view.chosen = day;
                    let sessions = view.sessions();
                    assert_eq!(total_in(&sessions, i64::MIN, i64::MAX), seconds);
                    assert_eq!(day::by_hour(&sessions, KST).iter().sum::<i64>(), seconds);
                    bars.push((day, seconds));
                }
                if view.from() <= view.first {
                    break view;
                }
                chosen -= WEEK;
            };
            let sum = |f: &dyn Fn(i64) -> bool| bars.iter().filter(|b| f(b.0)).map(|b| b.1).sum::<i64>();
            let month = |t| (day::date(t, KST).0, day::date(t, KST).1);
            let expected =
                [sum(&|d| d == day), sum(&|d| d >= week), sum(&|d| month(d) == month(day)), sum(&|_| true)];
            assert_eq!(view.sums(), expected);
            assert!(0 < this_week && this_week < total);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn erases_only_inside_the_session() {
        // 12월 24일 0시부터 센 시각
        let at = |h: i64, m: i64, s: i64| THU + (h - 4) * H + m * 60 + s;
        let picked = (at(23, 30, 45), at(24, 40, 12));
        let v = view(&[picked], THU);
        // 고치지 않은 쪽은 화면에 안 보이는 초까지 맞춘다
        assert_eq!(v.narrow(picked, "23:30", "00:40"), Ok(picked));
        assert_eq!(v.narrow(picked, " 23:45", "00:40 "), Ok((at(23, 45, 0), picked.1)));
        assert_eq!(v.narrow(picked, "23:30", "24:00"), Ok((picked.0, at(24, 0, 0))));
        assert_eq!(v.narrow(picked, "0:05", "0:20"), Ok((at(24, 5, 0), at(24, 20, 0))));

        let wrong = |start, end| v.narrow(picked, start, end).unwrap_err();
        let outside = "고른 구간(23:30 ~ 다음 날 00:40) 안에서만 지울 수 있습니다.";
        assert_eq!(wrong("23:29", "00:40"), (START, outside.into()));
        assert_eq!(wrong("23:30", "00:41"), (END, outside.into()));
        assert_eq!(wrong("00:20", "23:50"), (START, "시작 시각이 끝 시각보다 빨라야 합니다.".into()));
        assert_eq!(wrong("00:20", "00:20").0, START);
        for (start, end, id) in [("", "00:40", START), ("2345", "00:40", START), ("23:30", "25:00", END)] {
            assert_eq!(wrong(start, end), (id, "시각은 09:30처럼 적어 주세요.".into()));
        }

        // 1분이 안 되는 구간은 시작과 끝이 같게 보여도 지울 수 있다
        let short = (at(9, 30, 5), at(9, 30, 40));
        assert_eq!(v.narrow(short, "09:30", "09:30"), Ok(short));
        // 새벽 4시는 시작 칸에서는 그날의 처음, 끝 칸에서는 마지막이다
        let whole = (THU, THU + DAY);
        assert_eq!(v.narrow(whole, "04:00", "04:00"), Ok(whole));
        assert_eq!(v.narrow(whole, "04:00", "04:01"), Ok((THU, THU + 60)));
        assert_eq!(v.narrow(whole, "03:59", "04:00"), Ok((THU + DAY - 60, THU + DAY)));
        assert_eq!(v.narrow(short, "09:30", "04:00").unwrap_err().0, END);
        assert_eq!(v.narrow(short, "04:00", "09:30").unwrap_err().0, START);
    }

    #[test]
    fn pages_end_today() {
        let first = THU - 20 * DAY;
        let spans = [(first + H, first + 2 * H), (THU + H, THU + 2 * H)];
        for (chosen, from) in [(0, 6), (6, 6), (7, 13), (13, 13), (14, 20)] {
            let v = view(&spans, THU - chosen * DAY);
            assert_eq!((v.chosen, v.from()), (THU - chosen * DAY, THU - from * DAY));
        }
        assert_eq!(view(&spans, first).days()[0], (first, H));
        // 미래는 고를 수 없다
        assert_eq!(view(&spans, THU + DAY).chosen, THU);
        // 하루가 6시에 바뀌게 해도 고른 날짜는 그대로다
        let now = Now { day: THU + 2 * H, today: 0, week: 0, total: 0 };
        assert_eq!(View::new(&spans, now, KST, 6, THU - DAY).chosen, THU - DAY + 2 * H);
        // 기록이 하나도 없는 첫날
        let v = view(&[], THU);
        assert_eq!((v.sums(), v.first, v.sessions().len()), ([0; 4], THU, 0));
        assert!(v.days().iter().all(|d| d.1 == 0));
    }

    #[test]
    fn writes_dates_and_times() {
        let v = view(&[(THU + 5 * H, THU + 6 * H)], THU);
        assert_eq!(v.name(), "12.24 (목) · 합계 1:00");
        assert_eq!(view(&[], THU - 3 * DAY).title(), "12.21 (월)");
        assert_eq!(view(&[], THU - 365 * DAY).title(), "2025.12.24 (수)");
        assert_eq!(v.date(THU - 365 * DAY, false), "12.24");
        let range = |start: i64, end: i64| v.range((THU + start * 1800, THU + end * 1800));
        assert_eq!(range(10, 13), "09:00 ~ 10:30");
        assert_eq!(range(39, 41), "23:30 ~ 다음 날 00:30");
        assert_eq!(range(40, 48), "다음 날 00:00 ~ 04:00");
        assert_eq!([(0, 59), (0, 60), (0, 3 * H + 60)].map(length), ["1분 미만", "0:01", "3:01"]);
    }

    #[test]
    fn reads_the_files_again_only_when_needed() {
        let old = Now { day: THU, today: 3600, week: 3600, total: 9000 };
        // 같은 분 안에서 일하는 동안에는 메모리에 있는 합계만 옮겨 적는다
        assert!(!old.outdated(&Now { today: 3659, week: 3659, total: 9059, ..old }));
        assert!(old.outdated(&Now { today: 3660, week: 3660, total: 9060, ..old }));
        // 다른 PC에서 지난 날의 기록이 왔거나 날이 바뀌었을 때
        assert!(old.outdated(&Now { total: 9001, ..old }));
        assert!(old.outdated(&Now { day: THU + DAY, ..old }));
    }
}
