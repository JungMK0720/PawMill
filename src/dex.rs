/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 해금한 동물, 운동, 스킨을 보고 고르는 도감 창
 */

use crate::{
    ui::{self, Area, ACCENT, BACK, FAINT, INK, LINE, PAPER},
    with_app,
};
use pawmill::{
    day,
    friends::{Friend, Kind, FRIENDS},
    prize::Prize,
    render::{self, Scene},
    skin::{self, Builtin, Color},
    tr,
    tracker::Mood,
    trf,
    workout::Workout,
};
use std::{
    cell::{Cell, RefCell},
    mem::{size_of, zeroed},
    ptr::null,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

pub const CLASS: &str = "PawMillDex";

const COLUMNS: usize = 3;
const CARD: (i32, i32) = (176, 200);
/// 카드 한 줄이 차지하는 높이. 한 번에 두 줄이 보인다.
const ROW: i32 = CARD.1 + 12;
/// 카드가 보이는 범위. 초점 테두리까지 들어간다.
const VIEW: Area = (16, 52, 564, 2 * ROW - 4);
/// 동물 탭에서 분류를 고르는 줄의 높이. 카드는 그만큼 내려간다.
const KINDS: i32 = 30;
/// 카드 안에서 그림이 놓이는 크기
const PICTURE: (i32, i32) = (160, 138);
/// 앉은 동물 가운데 가장 넓은 너비와 가장 높은 높이. 어느 분류를 보아도 배율이 같게 한다.
const FRIEND: (usize, usize) = (105, 102);
/// 스크롤 막대의 번호
const BAR: i32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Friends,
    Workouts,
    Skins,
}

impl Tab {
    const ALL: [Tab; 3] = [Tab::Friends, Tab::Workouts, Tab::Skins];

    fn of(prize: Prize) -> Tab {
        match prize {
            Prize::Friend(_) => Tab::Friends,
            Prize::Workout(_) => Tab::Workouts,
            Prize::Skin(_) => Tab::Skins,
        }
    }

    /// 이 탭에 있는 것. 먼저 열리는 것이 앞에 온다. 동물은 한 분류만 고를 수 있다.
    fn prizes(self, kind: Option<Kind>) -> impl Iterator<Item = Prize> {
        Prize::all().filter(move |p| match p {
            Prize::Friend(f) => self == Tab::Friends && kind.is_none_or(|k| k == f.kind),
            _ => Tab::of(*p) == self,
        })
    }

    fn name(self) -> &'static str {
        match self {
            Tab::Friends => tr!("동물", "Friends"),
            Tab::Workouts => tr!("운동", "Workouts"),
            Tab::Skins => tr!("스킨", "Skins"),
        }
    }
}

/*
 * Fixed: 29DEC2026
 * Purpose: 탭마다 연 개수를 세어 두는 대신 어디까지 열렸는지만 기억함
 * Expected Effect: Tabs and kinds of friends share one rule for what is open
 */
/// 화면에 보이는 값
#[derive(Clone, Copy, Default, PartialEq)]
struct Shown {
    total: i64,
    /// 열린 것 가운데 가장 늦게 열리는 것의 시간(초). 그 앞의 것은 모두 열렸다.
    open: i64,
    /// 탭마다 지금 고른 것의 이름표. 직접 만든 스킨을 쓰는 중이면 스킨 자리는 비어 있다.
    chosen: [&'static str; Tab::ALL.len()],
}

impl Shown {
    fn opened(&self, prize: Prize) -> bool {
        prize.seconds() <= self.open
    }

    /// 이름과, 그 가운데 몇 개가 열렸는지
    fn label(&self, name: &str, prizes: impl Iterator<Item = Prize>) -> String {
        let (open, all) = prizes.fold((0, 0), |(n, all), p| (n + self.opened(p) as usize, all + 1));
        format!("{name}  {open}/{all}")
    }
}

struct Card {
    prize: Prize,
    /// 그림과 그 너비
    pixels: Vec<u32>,
    width: usize,
    /// 그림 뒤에 놓는 판의 테두리와 바탕색(0xRRGGBB). 스킨에만 있다.
    panel: Option<[u32; 2]>,
}

/// 초점이 놓이거나 마우스로 누르는 곳
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Tab(usize),
    Kind(usize),
    Card(usize),
}

struct Dex {
    tab: Tab,
    /// 동물 탭에서 보는 분류
    kind: Kind,
    /// 분류 이름이 놓이는 자리. 글 길이에 맞춰 왼쪽부터 놓는다. 다른 탭에서는 비어 있다.
    kinds: Vec<Area>,
    /// 지금 탭과 분류의 카드
    cards: Vec<Card>,
    /// 그림을 만들 때의 화면 배율
    scale: i32,
    /// 스크롤한 높이
    top: i32,
    /// 키를 누르기 전에는 표시하지 않는다.
    focus: Option<Spot>,
    shown: Shown,
}

thread_local! {
    /// 창이 열려 있는 동안에만 있다
    static DEX: RefCell<Option<Dex>> = const { RefCell::new(None) };
    /// 다음에 열 때 보여줄 탭
    static TAB: Cell<Tab> = const { Cell::new(Tab::Friends) };
    /// 다음에 열 때 보여줄 분류. 없으면 지금 함께하는 동물이 있는 분류다.
    static KIND: Cell<Option<Kind>> = const { Cell::new(None) };
}

pub fn open() {
    ui::open(CLASS, tr!("총총 도감", "PawMill Collection"), 600, 536, Some(proc));
}

/// 다음에 도감을 열면 이것이 있는 탭부터 보여준다.
pub fn show_next(prize: Prize) {
    TAB.set(Tab::of(prize));
    if let Prize::Friend(f) = prize {
        KIND.set(Some(f.kind));
    }
}

fn now() -> Shown {
    with_app(|a| Shown {
        total: a.total,
        open: Prize::all().filter(|p| a.state.opened(*p)).map(Prize::seconds).max().unwrap_or(0),
        chosen: [a.state.friend().id, a.workout.id(), Builtin::find(a.skin_id()).map_or("", |s| s.id)],
    })
    .unwrap_or_default()
}

fn tab_area(i: usize) -> Area {
    (24 + i as i32 * 132, 12, 124, 32)
}

/// 운동 카드에 보이는 높이. 말풍선 자리와 시간판은 잘라 낸다.
const CROP: (usize, usize) = (30, 168);

/// 운동 카드에 보여줄 순간. 무엇을 하는지 가장 잘 드러나는 장면이다.
fn pose(workout: Workout) -> usize {
    match workout {
        // 더 올라가면 머리가 `CROP` 위로 나간다
        Workout::PullUp => 3,
        // 다 들었거나 다 앉았을 때
        Workout::Deadlift | Workout::Squat | Workout::BenchPress => 6,
        // 다 당겼을 때
        Workout::Dumbbell | Workout::Rowing => 4,
        // 주먹이 닿았을 때
        Workout::Boxing => 2,
        _ => 0,
    }
}

/*
 * Fixed: 25DEC2026
 * Purpose: 턱걸이 카드에서 동물의 머리가 잘리던 것을 고침
 * Expected Effect: Every workout card shows the whole animal
 */
/// 이 동물이 운동하는 모습
fn exercise(window: HWND, friend: &Friend, workout: Workout) -> Result<(Vec<u32>, usize), String> {
    let scene = Scene::new(workout, Mood::Run, pose(workout), String::new(), false);
    let size = |n: usize| ui::px(window, n as i32) as usize;
    let (w, h) = (size(render::W), size(render::H));
    let paint = with_app(|a| a.paint).unwrap_or_default();
    let mut out = vec![0; w * h];
    render::draw(&friend.sheet(workout)?, &scene, &paint, (w, h), &mut out);
    out.truncate(w * size(CROP.1));
    out.drain(..w * size(CROP.0));
    Ok((out, w))
}

/*
 * Fixed: 29DEC2026
 * Purpose: 탭과 카드 사이에 있는 동물의 분류도 키로 고르게 함
 * Expected Effect: Every kind of friend can be reached without a mouse
 */
/// 키를 눌렀을 때 초점이 갈 곳. 쓰지 않는 키면 없다.
/// `sizes`는 탭, 분류, 카드의 수이고 `now`는 지금 탭, 분류, 고른 카드다. 분류가 없는 탭이면 분류의 수가 0이다.
fn step(focus: Option<Spot>, key: u16, sizes: [usize; 3], now: [usize; 3]) -> Option<Spot> {
    let [tabs, kinds, cards] = sizes;
    let (tab, card) = (Spot::Tab(now[0]), Spot::Card(now[2]));
    let kind = (kinds > 0).then_some(Spot::Kind(now[1]));
    let Some(focus) = focus else {
        // 처음 누른 키는 지금 고른 카드에 초점을 보여주기만 한다
        return matches!(key, VK_TAB | VK_PRIOR..=VK_DOWN).then_some(card);
    };
    // 아래로 `rows`줄까지, 카드가 있는 곳으로
    let down = |i: usize, rows: usize| (0..=rows).rev().map(|r| i + r * COLUMNS).find(|&to| to < cards);
    Some(match (focus, key) {
        (Spot::Tab(_), VK_TAB | VK_DOWN) => kind.unwrap_or(card),
        (Spot::Tab(i), VK_LEFT) => Spot::Tab(i.saturating_sub(1)),
        (Spot::Tab(i), VK_RIGHT) => Spot::Tab((i + 1).min(tabs - 1)),
        (Spot::Kind(_), VK_TAB | VK_DOWN) => card,
        (Spot::Kind(_), VK_UP) => tab,
        (Spot::Kind(i), VK_LEFT) => Spot::Kind(i.saturating_sub(1)),
        (Spot::Kind(i), VK_RIGHT) => Spot::Kind((i + 1).min(kinds - 1)),
        (Spot::Card(_), VK_TAB) => tab,
        (Spot::Card(i), VK_UP) if i < COLUMNS => kind.unwrap_or(tab),
        (Spot::Card(i), VK_UP) => Spot::Card(i - COLUMNS),
        (Spot::Card(i), VK_DOWN) => Spot::Card(down(i, 1)?),
        (Spot::Card(i), VK_LEFT) => Spot::Card(i.saturating_sub(1)),
        (Spot::Card(i), VK_RIGHT) => Spot::Card((i + 1).min(cards - 1)),
        (Spot::Card(i), VK_PRIOR) => Spot::Card(i - (i / COLUMNS).min(2) * COLUMNS),
        (Spot::Card(i), VK_NEXT) => Spot::Card(down(i, 2)?),
        (Spot::Card(_), VK_HOME) => Spot::Card(0),
        (Spot::Card(_), VK_END) => Spot::Card(cards - 1),
        _ => return None,
    })
}

impl Dex {
    fn new(window: HWND) -> Dex {
        let mut dex = Dex {
            tab: TAB.get(),
            kind: Kind::Dogs,
            kinds: vec![],
            cards: vec![],
            scale: 0,
            top: 0,
            focus: None,
            shown: now(),
        };
        dex.kind = KIND.get().unwrap_or(dex.friend().kind);
        dex.load(window);
        dex.reveal(dex.chosen());
        dex
    }

    fn kind_label(&self, kind: Kind) -> String {
        self.shown.label(kind.name(), Tab::Friends.prizes(Some(kind)))
    }

    /*
     * Fixed: 29DEC2026
     * Purpose: 동물은 지금 보는 분류의 그림만 만들고, 분류 이름의 자리를 글 길이에 맞춤
     * Expected Effect: The collection holds fewer pictures in memory and fits every language
     */
    /// 지금 탭과 분류의 그림을 만든다.
    fn load(&mut self, window: HWND) {
        self.scale = ui::px(window, 96);
        let kind = (self.tab == Tab::Friends).then_some(self.kind);
        self.kinds.clear();
        for k in Kind::ALL.into_iter().filter(|_| kind.is_some()) {
            let left = self.kinds.last().map_or(24, |k| k.0 + k.2 + 4);
            let width = ui::text_size(window, &self.kind_label(k), VIEW.2, 14, true).0 + 24;
            self.kinds.push((left, 50, width, 26));
        }
        let friend = self.friend();
        let card = |prize| {
            let picture = match prize {
                Prize::Friend(f) => f.sheet(Workout::Treadmill).map(|s| s.sitting()),
                // 이 동물의 그림이 없으면 강아지가 보여준다
                Prize::Workout(w) => exercise(window, if friend.can(w) { friend } else { &FRIENDS[0] }, w),
                // 알림창에 나오는 그림. 없는 스킨은 알림창에도 앉은 강아지가 나온다.
                Prize::Skin(s) => match s.picture.and_then(skin::picture) {
                    Some(picture) => Ok(picture),
                    None => FRIENDS[0].sheet(Workout::Treadmill).map(|s| s.sitting()),
                },
            };
            let (pixels, width) = picture.unwrap_or_default();
            let panel = match prize {
                Prize::Skin(s) => Some([LINE, BACK].map(|c| s.load().colors.get(c))),
                _ => None,
            };
            Card { prize, pixels, width, panel }
        };
        self.cards = self.tab.prizes(kind).map(card).collect();
    }

    /// 다른 탭이나 분류를 편다.
    fn turn(&mut self, window: HWND, tab: Tab, kind: Kind) {
        if (self.tab, self.kind) != (tab, kind) {
            (self.tab, self.kind) = (tab, kind);
            TAB.set(tab);
            KIND.set(Some(kind));
            self.load(window);
            self.top = 0;
            self.reveal(self.chosen());
        }
    }

    fn friend(&self) -> &'static Friend {
        let id = self.shown.chosen[Tab::Friends as usize];
        FRIENDS.iter().find(|f| f.id == id).unwrap_or(&FRIENDS[0])
    }

    fn is_chosen(&self, card: &Card) -> bool {
        card.prize.id() == self.shown.chosen[self.tab as usize]
    }

    /// 지금 고른 카드. 이 탭에 없으면 첫 카드다.
    fn chosen(&self) -> usize {
        self.cards.iter().position(|c| self.is_chosen(c)).unwrap_or(0)
    }

    /// 카드가 보이는 범위
    fn view(&self) -> Area {
        let down = if self.kinds.is_empty() { 0 } else { KINDS };
        (VIEW.0, VIEW.1 + down, VIEW.2, VIEW.3)
    }

    fn area(&self, i: usize) -> Area {
        let (column, row) = ((i % COLUMNS) as i32, (i / COLUMNS) as i32);
        (24 + column * (CARD.0 + 12), self.view().1 + 4 + row * ROW - self.top, CARD.0, CARD.1)
    }

    /*
     * Fixed: 29DEC2026
     * Purpose: 빈 카드 하나 때문에 스크롤이 생기지 않게 함
     * Expected Effect: A full page of cards stays on one page
     */
    /// 누구나 만들어 보탤 수 있는 동물과 스킨에는, 남는 자리가 있으면 빈 카드가 하나 더 있다.
    fn has_blank(&self) -> bool {
        let n = self.cards.len();
        self.tab != Tab::Workouts && (n < 2 * COLUMNS || !n.is_multiple_of(COLUMNS))
    }

    /// 카드 전체의 높이
    fn height(&self) -> i32 {
        (self.cards.len() + self.has_blank() as usize).div_ceil(COLUMNS) as i32 * ROW
    }

    fn scroll(&mut self, top: i32) {
        self.top = top.clamp(0, (self.height() - 2 * ROW).max(0));
    }

    /// 이 카드가 다 보이게 스크롤한다.
    fn reveal(&mut self, i: usize) {
        let row = (i / COLUMNS) as i32 * ROW;
        self.scroll(self.top.clamp(row - ROW, row));
    }

    /// 이 카드를 고를 수 있는지. 잠겼거나 지금 동물이 못 하는 운동은 고를 수 없다.
    fn can(&self, i: usize) -> bool {
        let prize = self.cards[i].prize;
        let able = match prize {
            Prize::Workout(w) => self.friend().can(w),
            _ => true,
        };
        able && self.shown.opened(prize)
    }

    /// 이 자리에 있는, 누를 수 있는 것
    fn hit(&self, window: HWND, x: i32, y: i32) -> Option<Spot> {
        let inside = |(left, top, w, h): Area| {
            let p = |n| ui::px(window, n);
            (p(left)..p(left + w)).contains(&x) && (p(top)..p(top + h)).contains(&y)
        };
        let tab = (0..Tab::ALL.len()).find(|&i| inside(tab_area(i))).map(Spot::Tab);
        let kind = self.kinds.iter().position(|&area| inside(area)).map(Spot::Kind);
        let card =
            (0..self.cards.len()).find(|&i| inside(self.view()) && inside(self.area(i)) && self.can(i));
        tab.or(kind).or(card.map(Spot::Card))
    }

    /// 키로 초점이나 탭을 옮긴다. 쓰지 않는 키면 거짓.
    fn key(&mut self, window: HWND, key: u16) -> bool {
        let down = |key: u16| unsafe { GetKeyState(key as i32) < 0 };
        let (tab, tabs) = (self.tab as usize, Tab::ALL.len());
        let to = if key == VK_TAB && down(VK_CONTROL) {
            Some(Spot::Tab((tab + if down(VK_SHIFT) { tabs - 1 } else { 1 }) % tabs))
        } else {
            let sizes = [tabs, self.kinds.len(), self.cards.len()];
            step(self.focus, key, sizes, [tab, self.kind as usize, self.chosen()])
        };
        match to {
            Some(Spot::Tab(i)) => self.turn(window, Tab::ALL[i], self.kind),
            Some(Spot::Kind(i)) => self.turn(window, self.tab, Kind::ALL[i]),
            Some(Spot::Card(i)) => self.reveal(i),
            None => return false,
        }
        self.focus = to;
        true
    }

    /*
     * Fixed: 29DEC2026
     * Purpose: 분류 줄을 그리고, 그 자리를 내려고 아래쪽 글을 한 줄로 모음
     * Expected Effect: The window keeps its size and still fits small screens
     */
    fn paint(&mut self, window: HWND, p: &ui::Painter) {
        // 배율이 다른 모니터로 옮겼다
        if self.scale != ui::px(window, 96) {
            self.load(window);
        }
        let unit = ui::px(window, 1);
        for (i, tab) in Tab::ALL.into_iter().enumerate() {
            let area = tab_area(i);
            if self.focus == Some(Spot::Tab(i)) {
                p.frame(area, 4 * unit, 2 * unit, INK, BACK);
            }
            let shown = tab == self.tab;
            let (t, line, fill) = if shown { (2 * unit, ACCENT, PAPER) } else { (unit, LINE, BACK) };
            p.frame(area, 0, t, line, fill);
            let text = self.shown.label(tab.name(), tab.prizes(None));
            p.text(&text, area, 14, true, if shown { INK } else { FAINT }, DT_CENTER);
        }
        for (i, (kind, &area)) in Kind::ALL.into_iter().zip(&self.kinds).enumerate() {
            let (x, y, w, h) = area;
            if self.focus == Some(Spot::Kind(i)) {
                p.frame(area, 0, 2 * unit, INK, BACK);
            }
            let shown = kind == self.kind;
            p.text(&self.kind_label(kind), area, 14, true, if shown { INK } else { FAINT }, DT_CENTER);
            if shown {
                p.fill((x + 12, y + h - 5, w - 24, 2), ACCENT);
            }
        }
        p.clip(self.view(), || self.paint_cards(window, p));

        let foot = (24, 506, 552, 22);
        let sum = trf!("누적 작업시간 {}", "Total work time {}", day::hm(self.shown.total));
        p.text(&sum, foot, 14, true, INK, DT_LEFT);
        let license =
            tr!("그림은 생성형 AI로 만들었습니다 · CC BY 4.0", "Artwork made with generative AI · CC BY 4.0");
        p.text(license, foot, 12, false, FAINT, DT_RIGHT);
    }

    fn paint_cards(&self, window: HWND, p: &ui::Painter) {
        let unit = ui::px(window, 1);
        // 모든 그림을 같은 배율로 그린다
        let least = if self.tab == Tab::Friends { FRIEND } else { (1, 1) };
        let fit = |c: &Card| {
            let height = c.pixels.len() / c.width.max(1);
            (ui::px(window, PICTURE.0) / c.width.max(least.0) as i32)
                .min(ui::px(window, PICTURE.1) / height.max(least.1) as i32)
        };
        let zoom = self.cards.iter().map(fit).min().unwrap_or(1).max(1);
        let view = self.view();
        for (i, card) in self.cards.iter().enumerate() {
            let Card { prize, pixels, width, panel } = card;
            let area @ (x, y, w, h) = self.area(i);
            if y + h < view.1 || y > view.1 + view.3 {
                continue;
            }
            let (open, chosen) = (self.shown.opened(*prize), self.is_chosen(card));
            if self.focus == Some(Spot::Card(i)) {
                p.frame(area, 4 * unit, 2 * unit, INK, BACK);
            }
            let (t, line) = if chosen { (2 * unit, ACCENT) } else { (unit, LINE) };
            p.frame(area, 0, t, line, if open { PAPER } else { Color::Side });
            if let Some([line, back]) = *panel {
                p.frame_rgb((x + 8, y + 8, PICTURE.0, PICTURE.1), 0, unit, line, back);
            }
            if !pixels.is_empty() {
                let units = |n: usize| n as i32 * zoom * 96 / self.scale;
                let px = x + (w - units(*width)) / 2;
                let gap = PICTURE.1 - units(pixels.len() / width);
                // 판이 있으면 가운데에, 없으면 바닥에 놓는다
                let py = y + 8 + if panel.is_some() { gap / 2 } else { gap };
                if open {
                    p.image(pixels, *width, px, py, zoom);
                } else {
                    // 잠긴 것은 그림자만 보인다
                    let shadow = 0xFF00_0000 | skin::mix(ui::rgb(LINE), ui::rgb(FAINT), 25);
                    let dark = |&c: &u32| if c >> 24 < 128 { 0 } else { shadow };
                    p.image(&pixels.iter().map(dark).collect::<Vec<_>>(), *width, px, py, zoom);
                }
            }
            let name = match prize {
                Prize::Friend(f) if chosen => trf!("{} · 함께하는 중", "{} · with you", f.name()),
                Prize::Workout(w) if chosen => trf!("{} · 하는 중", "{} · now", w.name()),
                Prize::Skin(s) if chosen => trf!("{} · 쓰는 중", "{} · in use", s.name()),
                _ => prize.name().into(),
            };
            let note = match prize {
                _ if !open => {
                    trf!("앞으로 {}", "{} to go", day::hm(prize.seconds() - self.shown.total + 59))
                }
                Prize::Friend(Friend { author, .. }) | Prize::Skin(Builtin { author, .. }) => {
                    trf!("제작 {}", "Art by {}", author)
                }
                Prize::Workout(w) if !self.friend().can(*w) => tr!("아직 그림이 없어요", "No art yet").into(),
                _ if prize.seconds() == 0 => tr!("처음부터", "From the start").into(),
                _ => trf!("{}시간에 열림", "Unlocked at {}h", prize.seconds() / 3600),
            };
            let color = match (chosen, self.can(i)) {
                (true, _) => ACCENT,
                (_, true) => INK,
                _ => FAINT,
            };
            p.text(&name, (x + 6, y + 150, w - 12, 22), 14, true, color, DT_CENTER);
            p.text(&note, (x + 6, y + 172, w - 12, 18), 12, false, FAINT, DT_CENTER);
        }
        if self.has_blank() {
            let area @ (x, y, w, _) = self.area(self.cards.len());
            p.frame(area, 0, unit, LINE, BACK);
            p.text("?", (x, y + 40, w, 80), 56, true, LINE, DT_CENTER);
            p.text("To Be Opened", (x, y + 150, w, 22), 14, true, FAINT, DT_CENTER);
        }
    }
}

fn with_dex<R>(f: impl FnOnce(&mut Dex) -> R) -> Option<R> {
    DEX.with(|d| d.try_borrow_mut().ok()?.as_mut().map(f))
}

/// 스크롤 막대가 놓이는 자리
fn bar_area(view: Area) -> Area {
    (582, view.1 + 4, 14, 2 * ROW - 12)
}

/// 스크롤 막대를 지금 탭과 위치에 맞추고 다시 그린다.
fn refresh(window: HWND) {
    let Some((height, top, view)) = with_dex(|d| (d.height(), d.top, d.view())) else { return };
    unsafe {
        let bar = GetDlgItem(window, BAR);
        ui::place(bar, bar_area(view));
        let info = SCROLLINFO {
            cbSize: size_of::<SCROLLINFO>() as u32,
            fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
            nMin: 0,
            nMax: height - 1,
            nPage: 2 * ROW as u32,
            nPos: top,
            nTrackPos: 0,
        };
        SendMessageW(bar, SBM_SETSCROLLINFO, 1, &info as *const SCROLLINFO as LPARAM);
        ShowWindow(bar, if height > 2 * ROW { SW_SHOW } else { SW_HIDE });
        InvalidateRect(window, null(), 0);
    }
}

fn scroll_by(window: HWND, distance: i32) {
    with_dex(|d| d.scroll(d.top.saturating_add(distance)));
    refresh(window);
}

/// 누른 곳의 탭을 열거나 카드를 고른다.
fn press(window: HWND, spot: Spot) {
    let prize = with_dex(|d| match spot {
        Spot::Tab(i) => {
            d.turn(window, Tab::ALL[i], d.kind);
            None
        }
        Spot::Kind(i) => {
            d.turn(window, d.tab, Kind::ALL[i]);
            None
        }
        Spot::Card(i) => d.can(i).then(|| d.cards[i].prize),
    });
    if let Some(Some(prize)) = prize {
        with_app(|a| a.choose(prize));
    }
    refresh(window);
}

unsafe extern "system" fn proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            ui::child(window, "SCROLLBAR", "", SBS_VERT as u32, BAR, bar_area(VIEW));
            DEX.set(Some(Dex::new(window)));
            refresh(window);
            SetTimer(window, 1, 1000, None);
        }
        WM_DESTROY => DEX.set(None),
        WM_PAINT => {
            let now = now();
            ui::paint(window, |p| {
                with_dex(|d| {
                    d.shown = now;
                    d.paint(window, p);
                });
            });
        }
        // 화면에 보이는 분이나 고른 것이 바뀌었을 때만 다시 그린다
        WM_TIMER => {
            let key = |s: Shown| Shown { total: s.total / 60, ..s };
            if with_dex(|d| key(d.shown) != key(now())) == Some(true) {
                InvalidateRect(window, null(), 0);
            }
        }
        // Tab, 화살표, Enter를 직접 받는다
        WM_GETDLGCODE => return DLGC_WANTALLKEYS as LRESULT,
        WM_KEYDOWN => {
            let key = wp as u16;
            if matches!(key, VK_RETURN | VK_SPACE) {
                if let Some(spot) = with_dex(|d| d.focus).flatten() {
                    press(window, spot);
                }
            } else if with_dex(|d| d.key(window, key)) == Some(true) {
                refresh(window);
            } else {
                return ui::default(window, msg, wp, lp);
            }
        }
        WM_MOUSEWHEEL => scroll_by(window, -((wp >> 16) as i16 as i32) * ROW / WHEEL_DELTA as i32),
        WM_VSCROLL => {
            let mut info: SCROLLINFO = zeroed();
            (info.cbSize, info.fMask) = (size_of::<SCROLLINFO>() as u32, SIF_POS | SIF_TRACKPOS);
            SendMessageW(lp as HWND, SBM_GETSCROLLINFO, 0, &mut info as *mut SCROLLINFO as LPARAM);
            scroll_by(
                window,
                match wp as u16 as i32 {
                    SB_LINEUP => -ROW / 4,
                    SB_LINEDOWN => ROW / 4,
                    SB_PAGEUP => -2 * ROW,
                    SB_PAGEDOWN => 2 * ROW,
                    SB_THUMBTRACK => info.nTrackPos - info.nPos,
                    SB_TOP => i32::MIN,
                    SB_BOTTOM => i32::MAX,
                    _ => 0,
                },
            );
        }
        WM_LBUTTONUP => {
            let spot = with_dex(|d| d.hit(window, lp as i16 as i32, (lp >> 16) as i16 as i32)).flatten();
            if let Some(spot) = spot {
                with_dex(|d| d.focus = None);
                press(window, spot);
            }
        }
        WM_SETCURSOR if lp as u16 as u32 == HTCLIENT => {
            let mut p = POINT { x: 0, y: 0 };
            GetCursorPos(&mut p);
            ScreenToClient(window, &mut p);
            let hit = with_dex(|d| d.hit(window, p.x, p.y)).flatten();
            let shape = if hit.is_some() { IDC_HAND } else { IDC_ARROW };
            SetCursor(LoadCursorW(std::ptr::null_mut(), shape));
            return 1;
        }
        _ => return ui::default(window, msg, wp, lp),
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_move_between_tabs_and_cards() {
        // 두 탭, 카드 8장, 다섯 번째 카드를 고른 상태
        let go = |from, key| step(from, key, [2, 0, 8], [0, 0, 4]);
        let card = |i| Some(Spot::Card(i));
        let tab = |i| Some(Spot::Tab(i));
        for key in [VK_TAB, VK_LEFT, VK_DOWN, VK_NEXT, VK_HOME] {
            assert_eq!(go(None, key), card(4));
        }
        assert_eq!((go(None, VK_ESCAPE), go(card(3), VK_ESCAPE)), (None, None));
        assert_eq!((go(card(4), VK_TAB), go(tab(1), VK_TAB)), (tab(0), card(4)));
        assert_eq!(
            (go(tab(0), VK_LEFT), go(tab(0), VK_RIGHT), go(tab(1), VK_RIGHT)),
            (tab(0), tab(1), tab(1))
        );
        assert_eq!(
            (go(card(0), VK_LEFT), go(card(2), VK_RIGHT), go(card(7), VK_RIGHT)),
            (card(0), card(3), card(7))
        );
        assert_eq!((go(card(1), VK_UP), go(card(4), VK_UP)), (tab(0), card(1)));
        // 바로 아래에 카드가 없으면 그대로 있는다
        assert_eq!((go(card(4), VK_DOWN), go(card(5), VK_DOWN)), (card(7), card(5)));
        assert_eq!((go(card(1), VK_NEXT), go(card(2), VK_NEXT)), (card(7), card(5)));
        assert_eq!((go(card(7), VK_PRIOR), go(card(5), VK_PRIOR)), (card(1), card(2)));
        assert_eq!((go(card(4), VK_HOME), go(card(4), VK_END)), (card(0), card(7)));
    }

    #[test]
    fn keys_reach_the_kinds_between_tabs_and_cards() {
        // 세 분류 가운데 두 번째를 보는 상태
        let go = |from, key| step(Some(from), key, [3, 3, 8], [0, 1, 4]).unwrap();
        let (tab, kind, card) = (Spot::Tab(0), Spot::Kind(1), Spot::Card(4));
        assert_eq!((go(tab, VK_DOWN), go(kind, VK_DOWN)), (kind, card));
        assert_eq!((go(tab, VK_TAB), go(kind, VK_TAB), go(card, VK_TAB)), (kind, card, tab));
        assert_eq!((go(Spot::Card(2), VK_UP), go(kind, VK_UP)), (kind, tab));
        assert_eq!((go(kind, VK_LEFT), go(kind, VK_RIGHT)), (Spot::Kind(0), Spot::Kind(2)));
        assert_eq!((go(Spot::Kind(0), VK_LEFT), go(Spot::Kind(2), VK_RIGHT)), (Spot::Kind(0), Spot::Kind(2)));
    }

    /// 귀나 뿔이 긴 동물도 운동 카드에서 머리가 잘리면 안 된다.
    #[test]
    fn workout_cards_show_the_whole_animal() {
        for workout in Workout::ALL {
            let scene = Scene::new(workout, Mood::Run, pose(workout), String::new(), false);
            for friend in FRIENDS.iter().filter(|f| f.can(workout)) {
                let mut out = vec![0; render::W * render::H];
                let size = (render::W, render::H);
                render::draw(
                    &friend.sheet(workout).unwrap(),
                    &scene,
                    &render::Paint::default(),
                    size,
                    &mut out,
                );
                let cut = out[..render::W * CROP.0].iter().any(|&p| p != 0);
                assert!(!cut, "{} {}: 카드에서 머리가 잘림 / cut off in the card", friend.id, workout.id());
            }
        }
    }

    #[test]
    fn every_list_is_in_unlock_order() {
        let sorted = |tab: Tab, kind| {
            assert!(tab.prizes(kind).is_sorted_by_key(|p| p.seconds()) && tab.prizes(kind).count() > 0);
        };
        for (i, tab) in Tab::ALL.into_iter().enumerate() {
            assert_eq!(tab as usize, i);
            sorted(tab, None);
        }
        for (i, kind) in Kind::ALL.into_iter().enumerate() {
            assert_eq!(kind as usize, i);
            sorted(Tab::Friends, Some(kind));
        }
    }

    #[test]
    fn the_focused_card_is_always_in_view() {
        let cards = |n: usize| {
            let card =
                |_| Card { prize: Prize::Workout(Workout::Hike), pixels: vec![], width: 0, panel: None };
            (0..n).map(card).collect()
        };
        let mut d = Dex {
            tab: Tab::Friends,
            kind: Kind::Dogs,
            kinds: vec![(0, 0, 0, 0)],
            cards: cards(11),
            scale: 96,
            top: 0,
            focus: None,
            shown: Shown::default(),
        };
        for i in [0, 10, 5, 8, 0, 3, 9] {
            d.reveal(i);
            let ((_, y, _, h), view) = (d.area(i), d.view());
            assert!(y >= view.1 && y + h <= view.1 + view.3, "{i} {y}");
        }
        // 네 줄이라 두 줄을 넘길 수 있다. 빈 카드는 남는 자리에 들어가고, 자리가 없으면 줄을 늘리지 않는다
        for (n, blank, top) in [(11, true, 2), (12, false, 2), (13, true, 3), (6, false, 0), (3, true, 0)] {
            d.cards = cards(n);
            d.scroll(i32::MAX);
            assert_eq!((d.has_blank(), d.top), (blank, top * ROW), "{n}");
        }
        d.tab = Tab::Workouts;
        assert!(!d.has_blank());
    }
}
