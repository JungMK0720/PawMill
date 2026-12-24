/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 스킨을 고르고 Windows의 어두운 모드와 고대비 모드를 따라가기
 *
 * 메모리에는 지금 스킨의 색만 둔다. 직접 만든 스킨의 파일은 고르거나 목록을 보여줄 때만 읽는다.
 */

use crate::{dialog, system, ui, with_app, App};
use pawmill::{
    prize::Prize,
    skin::{self, Builtin, Colors, Skin, SKINS},
    tr,
};
use std::path::PathBuf;
use windows_sys::Win32::{Foundation::HWND, Graphics::Gdi::*};

/// 고를 수 있는 스킨 하나
pub struct Choice {
    /// `App::choose_skin`에 넘기는 이름표
    pub id: String,
    pub name: String,
    /// 해금에 필요한 누적 작업시간. 직접 만든 스킨은 0이다.
    pub hours: i64,
    pub open: bool,
    /// 견본으로 보여줄 색
    pub skin: Skin,
}

/// 어두운 모드일 때 쓰는 스킨
const NIGHT: &str = "night";

impl App {
    /// 직접 만든 스킨을 넣는 폴더
    pub(crate) fn skin_folder(&self) -> PathBuf {
        self.dir.join("skins")
    }

    /// 내장 스킨은 열리는 순서대로, 그 뒤에 직접 만든 스킨을 이름표 순서로 준다.
    pub(crate) fn skins(&self) -> Vec<Choice> {
        let builtin = SKINS.iter().map(|s| Choice {
            id: s.id.into(),
            name: s.name().into(),
            hours: s.hours,
            open: self.state.opened(Prize::Skin(s)),
            skin: s.load(),
        });
        let mine = skin::list(&self.skin_folder()).into_iter();
        let mine = mine.map(|(id, name, skin)| Choice { id, name, hours: 0, open: true, skin });
        builtin.chain(mine).collect()
    }

    /// 어두운 모드라서 고른 것과 관계없이 밤 스킨을 쓰는 중인지
    fn follows_dark(&self) -> bool {
        !self.state.ignore_dark && system::dark_mode()
    }

    /// 지금 쓰는 스킨의 이름표
    pub(crate) fn skin_id(&self) -> &str {
        if self.follows_dark() {
            return NIGHT;
        }
        match self.state.skin.as_deref() {
            Some(id) if skin::load(&self.skin_folder(), id).is_some() => id,
            _ => self.state.skin().id,
        }
    }

    fn skin(&self) -> Skin {
        let id = self.skin_id();
        let builtin = Builtin::find(id).map(Builtin::load);
        builtin.or_else(|| skin::load(&self.skin_folder(), id)).unwrap_or_else(|| SKINS[0].load())
    }

    /// 스킨을 바꾼다. 잠겨 있거나 없는 스킨이면 바꾸지 않고 거짓을 돌려준다.
    /// 어두운 모드라서 밤 스킨이 보이는 중에 다른 것을 고르면 고른 것이 보이도록 따라가기를 끈다.
    pub(crate) fn choose_skin(&mut self, id: &str) -> bool {
        let open = match Builtin::find(id) {
            Some(s) => self.state.opened(Prize::Skin(s)),
            None => skin::load(&self.skin_folder(), id).is_some(),
        };
        if !open {
            return false;
        }
        if self.follows_dark() {
            if id == NIGHT {
                return true;
            }
            self.state.ignore_dark = true;
        }
        self.state.skin = Some(id.into());
        self.save_state();
        self.apply_skin();
        true
    }

    /// Windows가 어두우면 밤 스킨을 쓸지 정한다.
    pub(crate) fn follow_dark(&mut self, on: bool) {
        self.state.ignore_dark = !on;
        self.save_state();
        self.apply_skin();
    }

    /// 지금 써야 할 색으로 맞춘다. 달라졌으면 열린 창을 다시 열도록 알린다.
    pub(crate) fn apply_skin(&mut self) {
        let skin = self.skin();
        let contrast = system::high_contrast();
        if self.paint != skin.paint {
            self.paint = skin.paint;
            self.shown = None;
            if self.visible() {
                self.draw();
            }
        }
        if ui::set_colors(if contrast { windows_colors() } else { skin.colors }, contrast) {
            self.reopen_windows();
        }
    }

    /// 알림창에서 강아지 자리에 놓을 그림과 그 너비. 스킨에 그림이 없으면 없다.
    pub(crate) fn skin_picture(&self) -> Option<(Vec<u32>, usize)> {
        if system::high_contrast() {
            return None;
        }
        let id = self.skin_id();
        match Builtin::find(id) {
            Some(s) => skin::picture(s.picture?),
            None => skin::load_picture(&self.skin_folder(), id),
        }
    }
}

/// 고대비 모드에서 쓰는 Windows의 색
fn windows_colors() -> Colors {
    let color = |i| unsafe { GetSysColor(i) }.swap_bytes() >> 8;
    let (back, ink) = (color(COLOR_WINDOW), color(COLOR_WINDOWTEXT));
    let (strong, gray) = (color(COLOR_HIGHLIGHT), color(COLOR_GRAYTEXT));
    Colors::all([back, ink, ink, strong, back, ink, back, skin::mix(back, strong, 20), ink, gray, back])
}

/// 스킨을 고른다. 글자가 잘 안 보이는 스킨이면 먼저 묻는다. `with_app` 안에서 부르면 안 된다.
pub fn choose(owner: HWND, id: &str) {
    let chosen = with_app(|a| a.skins().into_iter().find(|s| s.id == id)).flatten();
    if chosen.is_some_and(|s| !s.skin.colors.readable()) {
        let ask = tr!(
            "글자가 잘 안 보일 수 있어요\n\n이 스킨은 글자와 바탕의 색이 비슷합니다. 그래도 쓸까요?",
            "This skin may be hard to read\n\nIts text and background colors are too similar. Use it anyway?"
        );
        if !dialog::confirm(owner, ask, tr!("그래도 쓰기", "Use anyway")) {
            return;
        }
    }
    with_app(|a| a.choose_skin(id));
}
