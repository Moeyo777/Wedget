//! 왼쪽 아이콘 줄(사용자 요청 2026-12-03: ExtraDock 스크린샷 왼쪽 화면의 UI를 따라). 위젯마다 정사각형 아이콘
//! (CoolDock 칸 모양을 아이콘으로 줄인 것) + 아래 흰 이름을 위에서 아래로 쌓은 유리 막대가 화면 왼쪽 끝 세로 가운데에 떠 있다.
//! 넓은 위젯(미디어·볼륨·그래프 등)은 아이콘을 누르면 줄 오른쪽에 원래 CoolDock 칸이 열린다(조작은 거기서).
//! 작업표시줄과 함께 쓰고 화면 자리는 예약하지 않는다. 바탕은 뒤를 흐리는 유리(glass.rs) 위에 egui가 짙은 색·테두리를 얹는다.
//! 창은 (줄 + 오른쪽 위젯 고르기 패널) 폭 × 작업 영역 높이의 투명 창이고, 영역(SetWindowRgn)을 줄과 열린 메뉴·패널로
//! 잘라 나머지 투명한 곳의 클릭은 아래 창이 받는다.
//! 우클릭 메뉴(menu.rs) → 위젯 고르기(picker.rs) · 위치 바꾸기(끌어서, 스프링) · 위치 초기화 · wedget 종료.
use crate::layout::{self, Anim};
use crate::menu::{self, Choice, Menu};
use crate::overlap::{self, Cover};
use crate::picker::{self, Picker};
use crate::theme;
use crate::tray;
use crate::widgets::{self, Widget};
use crate::win::{self, Foreground, Win};
use eframe::egui::{self, Color32, CursorIcon, Id, Order, Rect, Sense, Stroke, UiBuilder, Vec2, emath::TSTransform, pos2, vec2};
use std::collections::HashMap;

/// 아이콘 한 변 = 원래 칸 높이(점). 2560×1440(100%)에서 보기 좋게 잡은 값.
pub const H: f32 = 56.0;
/// 줄 폭. 원본 스크린샷 실측: 아이콘 ≈ 줄 폭의 48%, 아이콘 간격 ≈ 78%. 아이콘을 원래 칸 크기로 두고
/// 이름("다운로드", "아날로그 시계")이 들어가게 폭을 넓혔다(아이콘 58%, 간격 82%).
const STRIP_W: f32 = 96.0;
/// 아이콘 아래 이름 줄.
const LABEL_GAP: f32 = 4.0;
const LABEL_H: f32 = 13.0;
const LABEL_FONT: f32 = 10.0;
/// 한 칸 = 아이콘 + 이름.
const CELL: f32 = H + LABEL_GAP + LABEL_H;
const GAP: f32 = 6.0;
const PAD: f32 = 12.0;
/// 넓은 위젯 아이콘을 누르면 여는 원래 칸 둘레 여백.
const POP_PAD: f32 = 8.0;
/// 자세히 보기가 줄 쪽에서 밀려 나오는 거리(점).
const POP_SLIDE: f32 = 8.0;
/// 화면 왼쪽·위·아래(작업표시줄) 끝에서 띄우는 거리.
const EDGE: f32 = 8.0;
/// 유리가 없을 때(불투명 막대) 모서리.
const RADIUS: f32 = 21.0;
/// 유리 모서리: Windows가 둥글게 깎는 반지름(DWMWCP_ROUND, 크기 조절 없음 — 문서화된 방법으로는 더 둥글게 못 한다).
const GLASS_RADIUS: f32 = 8.0;
/// 줄과 그 오른쪽 메뉴·패널 사이.
const SIDE: f32 = 10.0;
/// 마우스를 올린 동안 칸 설명(툴팁)이 보이도록 영역을 줄 오른쪽(과 위아래)으로 넓히는 크기.
const TIP: Vec2 = vec2(260.0, 60.0);
/// 위치 바꾸기 중 줄 오른쪽 안내·완료 알약.
const DONE_SIZE: Vec2 = vec2(290.0, 36.0);
/// 가장 넓은 원래 칸(시간별 날씨 4.3칸)이 들어가는 폭.
const COLUMN_MAX: f32 = 5.0 * H;

/// 줄 크기: 폭 고정, 높이 = 칸(아이콘 + 이름) n개 + 사이 + 여백.
pub fn size(n: usize) -> Vec2 {
    let n = n.max(1) as f32;
    vec2(STRIP_W, 2.0 * PAD + n * CELL + (n - 1.0) * GAP)
}

/// 창 폭(점): 줄 오른쪽에 위젯 고르기 패널(또는 가장 넓은 원래 칸)과 그림자까지.
fn window_width() -> f32 {
    STRIP_W + 2.0 * EDGE + SIDE + picker::SIZE.x.max(COLUMN_MAX + 2.0 * POP_PAD) + menu::SHADOW
}

/// 아이콘 아래 이름: 위젯 목록 이름에서 괄호 앞만("날씨(작게)" → "날씨").
fn label(id: &str) -> &'static str {
    let name = widgets::entry(id).map_or("", |c| theme::tr(c.1, c.2));
    name.split('(').next().unwrap_or(name).trim()
}

/// 칸 길이들이 `start`부터 놓일 때, y에 가장 가까운 칸 자리(끄는 칸을 넣을 순번). 칸 자리는 끄는 칸이 어디 있든
/// 다른 칸으로만 정해지므로 경계에서 왔다 갔다 하지 않는다.
fn nearest_slot(other_lengths: &[f32], start: f32, y: f32) -> usize {
    let mut slot = start;
    let mut best = (0, (y - start).abs());
    for (k, l) in other_lengths.iter().enumerate() {
        slot += l + GAP;
        if (y - slot).abs() < best.1 {
            best = (k + 1, (y - slot).abs());
        }
    }
    best.0
}

/// 끄는 칸: 잡은 칸 id와, 잡은 자리(칸 위에서 마우스까지).
struct Drag {
    id: String,
    grab: f32,
}

/// 메뉴·패널·위치 바꾸기가 열린 동안: Esc·검색 입력을 받으려고 창을 활성화해 둔다. 닫을 때 돌려줄 창.
struct Session {
    prev: Option<Foreground>,
    seen_focus: bool,
    restore: bool,
}

/// 마지막 배치의 기준: (배율, 작업 영역). 하나라도 바뀌면 다시 놓는다.
type Placement = (f32, [i32; 4]);

/// 넓은 위젯 아이콘을 눌러 연 원래 칸(닫히는 동안에도 id를 들고 있다).
struct Pop {
    id: String,
    open: bool,
}

pub struct Dock {
    /// (설정 id, 위젯). 순서 = 화면 순서(위에서 아래) = 설정의 `dock`.
    widgets: Vec<(String, Box<dyn Widget>)>,
    size: Vec2,
    capturable: bool,
    win: Option<Win>,
    placed: Option<Placement>,
    /// 창 왼쪽 위(화면 물리 픽셀).
    origin: [i32; 2],
    /// 뒤를 흐리는 유리 창이 있는지(없으면 불투명 막대)와, 마지막으로 놓은 자리.
    glass: bool,
    glass_at: [i32; 4],
    /// Dock이 쓸 수 있는 높이(점). 이보다 길어지면 칸을 더하지 않는다.
    room: f32,
    /// 지난 프레임 창 세로 가운데(칸 자리의 기준). 바뀌면 칸들을 같이 옮긴다.
    anchor: Option<f32>,
    cover: Cover,
    /// 마지막으로 "항상 위"를 다시 건 때의 앞 창 바뀜 횟수.
    raised_at: u64,
    /// 칸 id → 위 y(스프링). 칸이 더해지고 빠지고 자리를 바꿀 때 미끄러진다.
    ys: HashMap<String, Anim>,
    bar_w: Anim,
    bar_h: Anim,
    menu: Menu,
    picker: Picker,
    reorder: bool,
    /// 위치 바꾸기 안내 알약 열림 정도.
    done: Anim,
    drag: Option<Drag>,
    /// 들어 올린 칸(끄는 중이거나 놓고 자리 잡는 중) id와 들림 정도.
    floating: Option<String>,
    lift: Anim,
    session: Option<Session>,
    pop: Option<Pop>,
    pop_p: Anim,
    /// 메뉴를 열 때 계산해 둔 "위치 초기화로 바뀌는 게 있는지".
    can_reset: bool,
    /// Windows 애니메이션 효과(끄면 움직임 없이 흐려지기만).
    motion: bool,
    region: Vec<[i32; 4]>,
    /// 지난 프레임에 원한 영역. 영역에서 빠지는 곳은 한 프레임 늦게 뺀다(`update_region`).
    region_want: Vec<[i32; 4]>,
    /// 시험 실행용(--ui=menu|picker|reorder|pop): 화면 상태만 연다.
    test_ui: Option<String>,
}

impl Dock {
    pub fn new(widgets: Vec<(String, Box<dyn Widget>)>, capturable: bool, test_ui: Option<String>) -> Self {
        let widgets: Vec<_> = widgets.into_iter().filter(|(_, w)| w.dock_width() > 0.0).collect();
        let size = Self::measure(&widgets);
        Self {
            widgets,
            size,
            capturable,
            win: None,
            placed: None,
            origin: [0, 0],
            glass: false,
            glass_at: [0; 4],
            room: f32::INFINITY,
            anchor: None,
            cover: Cover::None,
            raised_at: 0,
            ys: HashMap::new(),
            bar_w: Anim::rest(size.x),
            bar_h: Anim::rest(size.y),
            menu: Menu::default(),
            picker: Picker::default(),
            reorder: false,
            done: Anim::unit(0.0),
            drag: None,
            floating: None,
            lift: Anim::unit(0.0),
            session: None,
            pop: None,
            pop_p: Anim::unit(0.0),
            can_reset: false,
            motion: win::animations_on(),
            region: Vec::new(),
            region_want: Vec::new(),
            test_ui,
        }
    }

    fn measure(widgets: &[(String, Box<dyn Widget>)]) -> Vec2 {
        size(widgets.len())
    }

    fn ids(&self) -> Vec<String> {
        self.widgets.iter().map(|(d, _)| d.clone()).collect()
    }

    /// 메뉴·위젯 고르기에서 고른 위젯을 켜거나 끈다. 남는 위젯은 그대로 두어(돌던 타이머 등) 상태를 잃지 않는다.
    /// 마지막 한 칸은 끄지 않고, 화면 높이에 다 들어가지 않으면 더하지 않는다(소리로 알림). 저장에 실패하면 되돌린다.
    fn toggle(&mut self, id: &str, ctx: &egui::Context) {
        let before = self.widgets.len();
        let mut cfg = crate::config::load();
        if let Some(i) = self.widgets.iter().position(|(d, _)| d == id) {
            if before == 1 {
                return win::beep();
            }
            let removed = self.widgets.remove(i);
            if !self.commit(&mut cfg) {
                self.widgets.insert(i, removed);
            }
        } else if let Some(w) = widgets::make(id, &cfg).filter(|w| w.dock_width() > 0.0) {
            self.widgets.push((id.to_owned(), w));
            if Self::measure(&self.widgets).y > self.room || !self.commit(&mut cfg) {
                self.widgets.pop();
                win::beep();
            }
        }
        self.size = Self::measure(&self.widgets);
        ctx.request_repaint();
    }

    /// 지금 칸 순서를 저장한다. 더한 순서(`dock_added`)도 Dock에 맞춘다.
    fn commit(&self, cfg: &mut crate::config::Config) -> bool {
        cfg.dock = self.ids();
        cfg.dock_added = crate::config::reconcile(&cfg.dock_added, &cfg.dock);
        crate::config::save(cfg).is_ok()
    }

    /// 위치 초기화: 더한 순서로 되돌린다. 칸은 스프링으로 미끄러져 간다.
    fn reset_order(&mut self) {
        let mut cfg = crate::config::load();
        let order = crate::config::reconcile(&cfg.dock_added, &self.ids());
        self.widgets.sort_by_key(|(id, _)| order.iter().position(|o| o == id).unwrap_or(usize::MAX));
        if !self.commit(&mut cfg) {
            win::beep();
        }
    }

    pub fn size(&self) -> Vec2 {
        self.size
    }

    /// 창을 작업 영역(작업표시줄을 뺀 화면) 왼쪽 끝에 그 높이로 놓는다. 자리는 예약하지 않는다(떠 있음).
    fn place(&mut self, ctx: &egui::Context) {
        let (Some(w), Some(ppp)) = (self.win, ctx.input(|i| i.viewport().native_pixels_per_point)) else { return };
        let wa = win::primary_work_area();
        if self.placed == Some((ppp, wa)) {
            return;
        }
        self.placed = Some((ppp, wa));
        let [left, top, right, bottom] = wa;
        let wpx = ((window_width() * ppp).round() as i32).min(right - left);
        self.room = (bottom - top) as f32 / ppp - 2.0 * EDGE;
        self.origin = [left, top];
        self.region.clear(); // 새 자리에서 영역을 다시 건다
        w.place_at(left, top, wpx, bottom - top);
    }

    /// 창(`full`) 왼쪽 끝, 세로 가운데의 크기 `s` 줄.
    fn bar(full: Rect, s: Vec2) -> Rect {
        Rect::from_min_size(pos2(full.min.x + EDGE, full.center().y - s.y / 2.0), s)
    }

    /// 유리 창을 지금 그리는 막대 자리에 맞춘다(바뀔 때만).
    fn sync_glass(&mut self, ctx: &egui::Context, bar: Rect) {
        let (Some(w), Some(ppp)) = (self.win, ctx.input(|i| i.viewport().native_pixels_per_point)) else { return };
        let px = |v: f32| (v * ppp).round() as i32;
        let [x, y] = self.origin;
        let r = [x + px(bar.min.x), y + px(bar.min.y), x + px(bar.max.x), y + px(bar.max.y)];
        if r != self.glass_at {
            crate::glass::place(r, w.raw());
            self.glass_at = r;
        }
    }

    /// 칸들의 위 y(지금 순서, 막대 `bar` 기준).
    fn slots(&self, bar: Rect) -> Vec<f32> {
        (0..self.widgets.len()).map(|i| bar.min.y + PAD + i as f32 * (CELL + GAP)).collect()
    }

    fn picker_rect(full: Rect, bar: Rect) -> Rect {
        let x = bar.max.x + SIDE;
        let w = picker::SIZE.x.min(full.max.x - 8.0 - x);
        let h = picker::SIZE.y.min(full.height() - 16.0);
        let y = (bar.center().y - h / 2.0).clamp(full.min.y + 8.0, full.max.y - 8.0 - h);
        Rect::from_min_size(pos2(x, y), vec2(w, h))
    }

    fn done_rect(bar: Rect) -> Rect {
        Rect::from_min_size(pos2(bar.max.x + SIDE, bar.min.y), DONE_SIZE)
    }

    /// 열린 원래 칸 자리: 줄 오른쪽, 누른 아이콘 높이 가운데(아이콘이 미끄러지면 따라간다).
    fn pop_rect(&self, now: f64, full: Rect, bar: Rect) -> Option<Rect> {
        let pop = self.pop.as_ref()?;
        let size = self.widgets.iter().find(|(d, _)| *d == pop.id)?.1.pop_size(H) + Vec2::splat(2.0 * POP_PAD);
        let cy = self.ys.get(&pop.id).map_or(bar.center().y, |a| a.get(now) + H / 2.0);
        let y = (cy - size.y / 2.0).clamp(full.min.y + 8.0, (full.max.y - 8.0 - size.y).max(full.min.y + 8.0));
        Some(Rect::from_min_size(pos2(bar.max.x + SIDE, y), size))
    }

    /// 위젯(과 열린 위젯 고르기 미리보기)이 다음에 다시 그려 달라는 때. "펼침" = 칸 전체가 보임: 정사각형 칸은 늘,
    /// 넓은 위젯은 줄에 아이콘만 그리므로 칸이 열려 있을 때만(닫는 움직임이 끝나면 `pop`이 None).
    fn widget_wake(&self, now: f64) -> Option<std::time::Duration> {
        let shown = self.pop.as_ref().map(|p| p.id.as_str());
        let previews = if self.picker.visible(now) { self.picker.next_wake() } else { None };
        self.widgets.iter().filter_map(|(id, w)| w.next_wake(w.dock_width() <= 1.0 || shown == Some(id.as_str()))).chain(previews).min()
    }

    fn pop_open(&self) -> bool {
        self.pop.as_ref().is_some_and(|p| p.open)
    }

    fn close_pop(&mut self, now: f64) {
        if let Some(p) = &mut self.pop {
            p.open = false;
            self.pop_p.to(now, 0.0, layout::VANISH, true);
        }
    }

    /// 넓은 위젯 아이콘을 눌렀을 때: 같은 아이콘이면 닫고, 아니면 그 위젯의 원래 칸을 연다.
    fn toggle_pop(&mut self, now: f64, id: String) {
        if self.pop.as_ref().is_some_and(|p| p.open && p.id == id) {
            return self.close_pop(now);
        }
        self.begin_session(true);
        // 다른 칸이 열려 있으면 새 칸도 처음부터 나타난다(열림 정도가 이미 1이면 스프링이 움직이지 않는다).
        if self.pop_open() {
            self.pop_p = Anim::unit(0.0);
        }
        self.pop = Some(Pop { id, open: true });
        self.pop_p.to(now, 1.0, layout::POP, true);
    }

    /// 메뉴·패널·위치 바꾸기를 열 때: 창을 활성화해 키보드를 받는다(시험 실행은 활성화하지 않는다).
    fn begin_session(&mut self, activate: bool) {
        self.motion = win::animations_on();
        if self.session.is_none() {
            let prev = if activate { self.win.and_then(|w| w.activate()) } else { None };
            self.session = Some(Session { prev, seen_focus: false, restore: activate });
        }
    }

    /// 다 닫혔으면 "포커스 안 뺏기"로 돌아가고, Esc·항목 선택으로 닫았으면 직전 창에 포커스를 돌려준다.
    fn end_session_if_idle(&mut self) {
        if self.menu.is_open() || self.picker.is_open() || self.reorder || self.pop_open() {
            return;
        }
        if let Some(s) = self.session.take() {
            if let Some(w) = self.win {
                w.set_noactivate(true);
            }
            if s.restore
                && let Some(prev) = s.prev
            {
                prev.restore();
            }
        }
    }

    fn close_all(&mut self, now: f64, restore: bool) {
        if let Some(s) = &mut self.session {
            s.restore &= restore;
        }
        if self.menu.is_open() {
            self.menu.close(now);
        }
        if self.picker.is_open() {
            self.picker.close(now);
        }
        self.close_pop(now);
        self.end_reorder(now);
    }

    fn end_reorder(&mut self, now: f64) {
        if self.reorder {
            self.reorder = false;
            self.done.to(now, 0.0, layout::VANISH, true);
        }
    }

    /// 메뉴는 줄 오른쪽, 누른 높이에서 연다.
    fn open_menu(&mut self, now: f64, y: f32, full: Rect, bar: Rect, activate: bool) {
        self.begin_session(activate);
        self.close_pop(now);
        let half = menu::height() / 2.0 + 8.0;
        let anchor = pos2(bar.max.x + SIDE, y.clamp(full.min.y + half, full.max.y - half));
        self.can_reset = crate::config::reconcile(&crate::config::load().dock_added, &self.ids()) != self.ids();
        self.menu.open(now, anchor);
    }

    fn choose(&mut self, choice: Choice, now: f64, full: Rect, bar: Rect) {
        self.menu.close(now);
        self.close_pop(now);
        match choice {
            Choice::Pick => self.picker.open(now, Self::picker_rect(full, bar)),
            Choice::Reorder => {
                self.reorder = true;
                self.done.to(now, 1.0, layout::POP, true);
            }
            Choice::Reset => self.reset_order(),
            Choice::Quit => tray::quit(),
        }
    }

    /// 시험 실행용(--ui=): 창이 자리 잡은 뒤 한 번, 활성화 없이 연다.
    fn open_test_ui(&mut self, now: f64, full: Rect, bar: Rect) {
        let Some(which) = self.test_ui.take() else { return };
        match which.as_str() {
            "menu" => self.open_menu(now, bar.center().y, full, bar, false),
            "pop" => {
                self.begin_session(false);
                if let Some(id) = self.widgets.iter().find(|(_, w)| w.dock_width() > 1.0).map(|(d, _)| d.clone()) {
                    self.toggle_pop(now, id);
                }
            }
            "reorder" => {
                self.begin_session(false);
                self.choose(Choice::Reorder, now, full, bar);
            }
            // "picker" 또는 "picker:N"(N = 분류 번호).
            w if w.starts_with("picker") => {
                self.begin_session(false);
                self.choose(Choice::Pick, now, full, bar);
                self.picker.category = w.strip_prefix("picker:").and_then(|n| n.parse().ok()).unwrap_or(0);
            }
            _ => {}
        }
    }

    /// 칸들을 그리고(편집 중이면 보기만), 위치 바꾸기면 끌기를, 위젯 고르기면 빼기 배지를 처리한다.
    /// `target`은 다 자리 잡은 막대(칸 자리 계산), `bar`는 지금 그리는 막대(칸 가로 위치: 폭이 바뀌면 함께 미끄러진다).
    fn tiles(&mut self, ui: &mut egui::Ui, now: f64, target: Rect, bar: Rect) {
        // 놓은 칸이 다 내려앉았으면 이번 프레임부터 Dock 줄에 그린다(줄에서 빼고 그리지 않으면 한 프레임 구멍이 난다).
        if let Some(fid) = &self.floating
            && self.drag.is_none()
            && self.lift.settled(now)
            && self.ys.get(fid).is_none_or(|a| a.settled(now))
        {
            self.floating = None;
        }
        let slots = self.slots(target);
        let dragging = self.drag.as_ref().map(|d| d.id.clone());
        for ((id, _), &y) in self.widgets.iter().zip(&slots) {
            let a = self.ys.entry(id.clone()).or_insert_with(|| Anim::rest(y));
            if dragging.as_deref() != Some(id) {
                a.to(now, y, layout::OPEN, self.motion);
            }
        }
        let ids = self.ids();
        self.ys.retain(|id, _| ids.contains(id));
        let rects: Vec<Rect> = self.widgets.iter().map(|(id, _)| Self::tile_rect(bar, self.ys[id].get(now))).collect();
        let editing = self.reorder || self.picker.is_open();
        let badge = self.picker.progress(now);
        let mut remove = None;
        let mut grabbed = None;
        let mut pressed = None;
        for (i, (id, w)) in self.widgets.iter_mut().enumerate() {
            let r = rects[i];
            if self.floating.as_deref() != Some(id) {
                Self::draw_icon(ui, id, w.as_mut(), r, editing, self.glass);
                // 넓은 위젯: 아이콘은 보기만, 누르면 원래 칸을 연다(우클릭은 Dock 메뉴).
                if !editing && w.dock_width() > 1.0 {
                    let mut resp = ui.interact(r, ui.scope_id().with(("icon", id.as_str())), Sense::click());
                    // 날씨 아이콘에도 Open-Meteo 출처(CC BY 4.0)를 단다.
                    if widgets::entry(id).is_some_and(|c| c.3 == 2) {
                        resp = resp.on_hover_text("Weather data by Open-Meteo.com");
                    }
                    if resp.clicked() {
                        pressed = Some(id.clone());
                    }
                    if resp.secondary_clicked() {
                        widgets::Signal::Menu.set(true);
                    }
                }
            }
            if self.reorder {
                let cell = Rect::from_min_size(r.min, vec2(H, CELL));
                let resp = ui.interact(cell, ui.scope_id().with(("move", id.as_str())), Sense::drag()).on_hover_cursor(CursorIcon::Grab);
                if resp.drag_started()
                    && let Some(p) = resp.interact_pointer_pos()
                {
                    grabbed = Some(Drag { id: id.clone(), grab: p.y - r.min.y });
                }
            }
            // 위젯 고르기가 열려 있는 동안 칸마다 빨간 빼기 배지(원본 편집 모드). 패널과 함께 나타나고 사라진다.
            if badge > 0.01 {
                let c = pos2(r.max.x - 3.0, r.min.y + 3.0);
                let radius = 8.5 * if self.motion { 0.6 + 0.4 * badge } else { 1.0 };
                let resp = ui.interact(Rect::from_center_size(c, vec2(20.0, 20.0)), ui.scope_id().with(("remove", id.as_str())), Sense::click());
                let p = ui.painter();
                let fill = if resp.hovered() { theme::RED.gamma_multiply(1.15) } else { theme::RED };
                p.circle_filled(c, radius, fill.gamma_multiply(badge));
                p.hline((c.x - radius * 0.45)..=(c.x + radius * 0.45), c.y, Stroke::new(1.8, Color32::WHITE.gamma_multiply(badge)));
                if resp.clicked() && self.picker.is_open() {
                    remove = Some(id.clone());
                }
            }
        }
        if let Some(d) = grabbed {
            self.floating = Some(d.id.clone());
            self.drag = Some(d);
            self.lift.to(now, 1.0, layout::POP, true);
        }
        if let Some(id) = remove {
            self.toggle(&id, ui.ctx());
        }
        if let Some(id) = pressed {
            self.toggle_pop(now, id);
        }
        self.follow_drag(ui.ctx(), now, target);
        self.draw_floating(ui.ctx(), now, bar);
    }

    /// 아이콘(유리 위면 아래 짙은 층) + 아래 흰 이름(밝은 배경에서도 읽히게 1px 그림자).
    fn draw_icon(ui: &mut egui::Ui, id: &str, w: &mut dyn Widget, r: Rect, inert: bool, glass: bool) {
        if glass {
            ui.painter().rect_filled(r, widgets::DOCK_TILE_RADIUS, theme::GLASS_TILE_UNDER);
        }
        let mut child = ui.new_child(UiBuilder::new().id_salt(("dock", id)).max_rect(r));
        if inert {
            widgets::inert(&mut child);
        }
        w.icon_ui(&mut child);
        let p = ui.painter();
        let font = theme::text(LABEL_FONT);
        let name = widgets::fit(p, label(id), font.clone(), STRIP_W - 8.0);
        let at = pos2(r.center().x, r.max.y + LABEL_GAP + LABEL_H / 2.0);
        p.text(at + vec2(0.0, 1.0), egui::Align2::CENTER_CENTER, &name, font.clone(), Color32::from_black_alpha(140));
        p.text(at, egui::Align2::CENTER_CENTER, name, font, theme::LABEL);
    }

    /// 아이콘은 줄 가운데 정렬, 위 y는 스프링 값.
    fn tile_rect(bar: Rect, y: f32) -> Rect {
        Rect::from_min_size(pos2(bar.center().x - H / 2.0, y), vec2(H, H))
    }

    /// 끄는 칸은 마우스를 1:1로(잡은 자리 그대로) 따라가고, 가장 가까운 자리로 순서를 바꾼다(다른 칸은 스프링으로 비켜난다).
    /// 놓으면 그때 손 속도를 이어받아 제자리로 들어가고, 순서를 저장한다.
    fn follow_drag(&mut self, ctx: &egui::Context, now: f64, bar: Rect) {
        let Some(drag) = &self.drag else { return };
        let Some(cur) = self.widgets.iter().position(|(id, _)| *id == drag.id) else {
            self.drag = None;
            return;
        };
        let (pos, down, v) = ctx.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down(), i.pointer.velocity().y));
        let y = pos.map_or(self.ys[&drag.id].get(now), |p| (p.y - drag.grab).clamp(bar.min.y + PAD, bar.max.y - PAD - CELL));
        if down {
            ctx.set_cursor_icon(CursorIcon::Grabbing);
            self.ys.insert(drag.id.clone(), Anim::rest(y));
            let others = vec![CELL; self.widgets.len() - 1];
            let k = nearest_slot(&others, bar.min.y + PAD, y);
            if k != cur {
                let item = self.widgets.remove(cur);
                self.widgets.insert(k, item);
            }
            return;
        }
        // 놓음
        let id = drag.id.clone();
        let slot = self.slots(bar)[self.widgets.iter().position(|(d, _)| *d == id).unwrap_or(cur)];
        let landing = if self.motion { Anim::throw(now, y, v, slot, layout::SETTLE) } else { Anim::rest(slot) };
        self.ys.insert(id, landing);
        self.drag = None;
        self.lift.to(now, 0.0, layout::POP, true);
        let mut cfg = crate::config::load();
        if !self.commit(&mut cfg) {
            win::beep();
        }
    }

    /// 들어 올린 칸: 그림자와 함께 조금 커져서(105%) 다른 칸 위에 그린다.
    fn draw_floating(&mut self, ctx: &egui::Context, now: f64, bar: Rect) {
        let Some(fid) = self.floating.clone() else { return };
        let lift = self.lift.get(now).clamp(0.0, 1.0);
        let Some((_, w)) = self.widgets.iter_mut().find(|(id, _)| *id == fid) else {
            self.floating = None;
            return;
        };
        let y = self.ys.get(&fid).map_or(bar.min.y, |a| a.get(now));
        let r = Self::tile_rect(bar, y);
        let shown = egui::Area::new(Id::unique("dock-lifted")).order(Order::Foreground).fixed_pos(r.min).constrain(false).interactable(false).show(ctx, |ui| {
            let shadow = egui::Shadow { offset: [0, 6], blur: 16, spread: 0, color: Color32::from_black_alpha((110.0 * lift) as u8) };
            ui.painter().add(shadow.as_shape(r, widgets::DOCK_TILE_RADIUS));
            // 칸이 반투명이라 들어 올린 칸 아래로 옆 칸 글씨가 비친다: 들린 만큼 짙은 바탕을 깐다(내려앉으면 줄의 칸과 같아진다).
            let backing = if self.glass { theme::GLASS_TILE_UNDER.lerp_to_gamma(Color32::from_rgb(80, 80, 82), lift) } else { Color32::from_rgb(38, 38, 40).gamma_multiply(lift) };
            ui.painter().rect_filled(r, widgets::DOCK_TILE_RADIUS, backing);
            Self::draw_icon(ui, &fid, w.as_mut(), r, true, false);
        });
        let s = 1.0 + 0.05 * lift;
        ctx.set_transform_layer(shown.response.layer_id, TSTransform::new((1.0 - s) * r.center().to_vec2(), s));
    }

    /// 넓은 위젯을 눌러 연 칸(`Widget::pop_ui`, 기본은 원래 CoolDock 칸 — 미디어는 썸네일 모양)을 줄 오른쪽 불투명 판 위에 그린다.
    /// 누른 아이콘 쪽(왼쪽 가운데)에서 96%→100%와 투명도로 나타난다(메뉴와 같은 POP).
    fn show_pop(&mut self, ctx: &egui::Context, now: f64, full: Rect, bar: Rect) {
        let Some(pop) = &self.pop else { return };
        let (id, open) = (pop.id.clone(), pop.open);
        let p = self.pop_p.get(now).clamp(0.0, 1.0);
        let rect = self.pop_rect(now, full, bar);
        let found = self.widgets.iter_mut().find(|(d, _)| *d == id);
        let (Some(r), Some((_, w))) = (rect, found) else {
            self.pop = None;
            return;
        };
        if !open && p < 0.01 && self.pop_p.settled(now) {
            self.pop = None;
            return;
        }
        // egui 자체 나타나기(fade_in)는 끈다: 위 POP과 겹쳐 반투명한 시간이 길어져, 밝은 바탕에서 칸이 하얗게 비쳐 보였다.
        let shown = egui::Area::new(Id::unique("dock-pop")).order(Order::Foreground).fixed_pos(r.min).constrain(false).fade_in(false).interactable(open).show(ctx, |ui| {
            ui.multiply_opacity(p);
            ui.set_min_size(r.size());
            menu::glass(ui.painter(), r, widgets::DOCK_TILE_RADIUS + POP_PAD);
            let mut child = ui.new_child(UiBuilder::new().id_salt(("pop", id.as_str())).max_rect(r.shrink(POP_PAD)));
            w.pop_ui(&mut child);
        });
        // 줄 쪽에서 밀려 나온다. 크기 변환(0.96→1)은 넣지 않고 밀기는 화면 픽셀 단위로 끊는다: 소수 배율에서 반투명 칸
        // 테두리와 채움이 픽셀에 어긋나 위·오른쪽 가장자리에 하얀 선이 0.2~0.5초 보였다(캡처로 확인). 효과를 끄면 투명도만.
        let ppp = ctx.pixels_per_point();
        let slide = if self.motion { (-(1.0 - p) * POP_SLIDE * ppp).round() / ppp } else { 0.0 };
        ctx.set_transform_layer(shown.response.layer_id, TSTransform::from_translation(vec2(slide, 0.0)));
    }

    /// 위치 바꾸기 안내 + 완료 버튼(줄 오른쪽 위에서 나타난다).
    fn done_pill(&mut self, ctx: &egui::Context, now: f64, bar: Rect) {
        let p = self.done.get(now).clamp(0.0, 1.0);
        if p < 0.01 && !self.reorder {
            return;
        }
        let r = Self::done_rect(bar);
        let mut finished = false;
        let shown = egui::Area::new(Id::unique("dock-done")).order(Order::Foreground).fixed_pos(r.min).constrain(false).interactable(self.reorder).show(ctx, |ui| {
            ui.multiply_opacity(p);
            ui.set_min_size(r.size());
            menu::glass(ui.painter(), r, r.height() / 2.0);
            let hint = theme::tr("칸을 끌어서 위치를 바꾸세요", "Drag tiles to rearrange");
            ui.painter().text(pos2(r.min.x + 16.0, r.center().y), egui::Align2::LEFT_CENTER, hint, theme::text(12.5), theme::SECONDARY);
            let button = Rect::from_min_max(pos2(r.max.x - 70.0, r.min.y + 4.0), r.max - vec2(4.0, 4.0));
            let resp = ui.interact(button, ui.scope_id().with("done"), Sense::click());
            ui.painter().rect_filled(button, button.height() / 2.0, if resp.hovered() { theme::ACCENT.gamma_multiply(1.15) } else { theme::ACCENT });
            ui.painter().text(button.center(), egui::Align2::CENTER_CENTER, theme::tr("완료", "Done"), theme::bold(13.0), Color32::WHITE);
            finished = resp.clicked();
        });
        let s = if self.motion { 0.94 + 0.06 * p } else { 1.0 };
        ctx.set_transform_layer(shown.response.layer_id, TSTransform::new((1.0 - s) * r.left_center().to_vec2(), s));
        if finished {
            self.end_reorder(now);
        }
    }

    /// 창 영역 = Dock(+ 마우스를 올렸으면 왼쪽 툴팁 자리) + 보이는 메뉴·패널·안내. 바뀔 때만 다시 건다.
    fn update_region(&mut self, ctx: &egui::Context, now: f64, full: Rect, bars: [Rect; 2]) {
        let Some(w) = self.win else { return };
        let ppp = ctx.input(|i| i.viewport().native_pixels_per_point).unwrap_or(1.0);
        let bar = bars[0].union(bars[1]);
        let mut rects = vec![bar];
        if ctx.input(|i| i.pointer.hover_pos()).is_some_and(|p| bar.contains(p)) && self.session.is_none() {
            rects.push(Rect::from_min_max(pos2(bar.max.x, bar.min.y - TIP.y), pos2(bar.max.x + TIP.x, bar.max.y + TIP.y)));
        }
        if self.pop.is_some()
            && let Some(r) = self.pop_rect(now, full, bar)
        {
            // 마우스를 올린 동안은 칸 안 풍선(출처·음소거 등)이 잘리지 않게 둘레를 넓힌다.
            let hovered = ctx.input(|i| i.pointer.hover_pos()).is_some_and(|p| r.contains(p));
            rects.push(if hovered { r.expand2(TIP) } else { r.expand(menu::SHADOW) });
        }
        if self.menu.visible(now) {
            rects.push(self.menu.rect().expand(menu::SHADOW));
        }
        if self.picker.visible(now) {
            rects.push(self.picker.rect().expand(menu::SHADOW));
        }
        if self.reorder || !self.done.settled(now) {
            rects.push(Self::done_rect(bar).expand(menu::SHADOW));
        }
        let px: Vec<[i32; 4]> = rects
            .iter()
            .map(|r| r.intersect(full))
            .map(|r| [(r.min.x * ppp).floor() as i32, (r.min.y * ppp).floor() as i32, (r.max.x * ppp).ceil() as i32, (r.max.y * ppp).ceil() as i32])
            .collect();
        // 빠지는 곳은 한 프레임 더 둔다(그곳이 빈 채로 한 번 그려진 뒤 뺀다). 관찰(2026-12-03 캡처, 5번 재현 → 3번 사라짐):
        // 날씨 → 시계로 바꾼 뒤 닫을 때 다른 창이 앞으로 오면, 이미 닫은 날씨 칸이 한 프레임 비쳤다.
        // 영역을 바로 줄이면 마지막 칸 모습이 창 버퍼에 남는 것으로 보인다(정확한 DWM 동작은 확인 못 함).
        let apply: Vec<[i32; 4]> = if px == self.region_want { px.clone() } else { px.iter().chain(&self.region_want).copied().collect() };
        if px != self.region_want {
            ctx.request_repaint();
        }
        self.region_want = px;
        if apply != self.region {
            w.set_regions(&apply);
            self.region = apply;
        }
    }

    /// 바깥 클릭·Esc·포커스 잃음으로 닫기.
    fn dismiss(&mut self, ctx: &egui::Context, now: f64, full: Rect, bar: Rect) {
        if self.session.is_none() {
            return;
        }
        let (focused, esc, pressed) = ctx.input(|i| (i.focused, i.key_pressed(egui::Key::Escape), i.pointer.any_pressed().then(|| i.pointer.interact_pos()).flatten()));
        if let Some(s) = &mut self.session {
            if focused {
                s.seen_focus = true;
            } else if s.seen_focus {
                return self.close_all(now, false); // 다른 창을 눌렀다: 포커스는 그 창에 둔다
            }
        }
        if esc {
            if self.menu.is_open() {
                self.menu.close(now);
            } else if self.pop_open() {
                self.close_pop(now);
            } else if self.picker.is_open() {
                self.picker.close(now);
            } else {
                self.end_reorder(now);
            }
        }
        if let Some(p) = pressed {
            if self.menu.is_open() && !self.menu.rect().contains(p) {
                self.menu.close(now);
            }
            // 줄 위를 누르면 아이콘이 알아서 닫거나 바꾼다.
            if self.pop_open() && !self.pop_rect(now, full, bar).is_some_and(|r| r.contains(p)) && !bar.contains(p) {
                self.close_pop(now);
            }
            if self.picker.is_open() && !self.picker.rect().contains(p) && !bar.contains(p) {
                self.picker.close(now);
            }
            if self.reorder && self.drag.is_none() && !bar.contains(p) && !Self::done_rect(bar).contains(p) {
                self.end_reorder(now);
            }
        }
    }

    fn animating(&self, now: f64) -> bool {
        self.drag.is_some()
            || self.floating.is_some()
            || self.menu.animating(now)
            || self.picker.animating(now)
            || !self.pop_p.settled(now)
            || !self.done.settled(now)
            || !self.bar_w.settled(now)
            || !self.bar_h.settled(now)
            || self.ys.values().any(|a| !a.settled(now))
    }
}

impl eframe::App for Dock {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    /// 창이 숨어 있어도(전체 화면, 사용자 숨기기) eframe이 부른다.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.win.is_none()
            && let Some(w) = Win::find()
        {
            w.apply_recipe(!self.capturable);
            self.glass = crate::glass::create(!self.capturable);
            self.win = Some(w);
        }
        let Some(w) = self.win else { return };
        overlap::install(ctx, w.raw());
        if let Some(id) = widgets::take_toggle() {
            self.toggle(&id, ctx);
        }
        self.place(ctx);
        for (_, widget) in &mut self.widgets {
            widget.update(ctx);
        }
        let now = ctx.input(|i| i.time);
        let picking = self.picker.visible(now);
        if picking {
            self.picker.update(ctx);
        }
        // 앞 창이 바뀌면(Alt+Tab 등) "항상 위" 맨 앞을 다시 잡는다: 다른 항상 위 창이 Dock을 덮을 수 있다.
        let generation = overlap::foreground_generation();
        if generation != self.raised_at {
            self.raised_at = generation;
            w.raise_topmost();
            crate::glass::restack(w.raw());
        }
        // 작업표시줄처럼: 항상 보이고, 전체 화면 앱(게임·영상) 앞에서만 숨는다. 숨김은 매번 실제 상태와 맞춘다
        // (eframe이 첫 프레임 뒤 창을 스스로 다시 보이게 해서 한 번만 적용하면 놓쳤다).
        self.cover = overlap::current();
        if self.cover == Cover::Fullscreen && self.session.is_some() {
            self.close_all(now, false);
        }
        tray::set_auto_hidden(w.raw(), self.cover == Cover::Fullscreen);
        // 늦어도 1분마다 깨어 위치·숨김을 다시 본다. 위젯이 깨울 때는 그린 뒤에 정한다(`ui` 끝): 여기서 정하면
        // 이번 프레임에 새로 읽기 전 값으로 계산돼 곧바로 한 번 더 그렸다. 숨어 있으면 `ui`가 안 불려서 여기서(타이머 알림).
        let minute = std::time::Duration::from_secs(60);
        let hidden = self.cover == Cover::Fullscreen || tray::user_hidden();
        ctx.request_repaint_after(if hidden { self.widget_wake(now).unwrap_or(minute).min(minute) } else { minute });
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        perf::count(frame.info().cpu_usage);
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let full = ui.max_rect();
        // 창이 작업 영역 높이로 자리 잡기 전(기본 크기) 프레임은 그리지 않는다: 그때 잡힌 칸 자리가 켤 때 새 자리로
        // 미끄러져 내려와 보였다. 2초가 지나면 크기가 어긋나도 그린다(빈 화면으로 남지 않게).
        let sized = self.placed.is_some() && (full.height() - (self.room + 2.0 * EDGE)).abs() <= 2.0;
        if !sized && now < 2.0 {
            // 유리는 미리 제자리에 둔다: Windows가 흐림을 채우는 데 몇 프레임 걸려, 칸과 같은 프레임에 두면 흐림이 늦게 떴다.
            if self.glass && self.placed.is_some() {
                let expected = Rect::from_min_size(full.min, vec2(full.width(), self.room + 2.0 * EDGE));
                self.sync_glass(&ctx, Self::bar(expected, vec2(self.bar_w.get(now), self.bar_h.get(now))));
            }
            ctx.request_repaint();
            return;
        }
        // 창 자리가 바뀌면(작업 영역 변경) 칸들도 줄과 함께 바로 옮긴다.
        let anchor = full.center().y;
        if let Some(old) = self.anchor.replace(anchor)
            && old != anchor
        {
            self.ys.values_mut().for_each(|a| a.shift(anchor - old));
        }
        let target = Self::bar(full, self.size);
        self.bar_w.to(now, self.size.x, layout::OPEN, self.motion);
        self.bar_h.to(now, self.size.y, layout::OPEN, self.motion);
        let bar = Self::bar(full, vec2(self.bar_w.get(now), self.bar_h.get(now)));
        if self.test_ui.is_some() {
            ctx.request_repaint(); // 시험 실행: 할 일 없는 Dock도 1.5초 뒤 한 번 더 그려야 연다
        }
        if self.placed.is_some() && now > 1.5 {
            self.open_test_ui(now, full, target);
        }
        self.dismiss(&ctx, now, full, target);
        if self.glass {
            // 흐린 유리 위에 짙은 색을 얹어 밝은 배경에서도 흰 글씨가 읽히게, 가장자리는 빛을 받은 얇은 테두리.
            self.sync_glass(&ctx, bar);
            ui.painter().rect(bar, GLASS_RADIUS, theme::GLASS_TINT, Stroke::new(1.0, theme::GLASS_RIM), egui::StrokeKind::Inside);
        } else {
            ui.painter().rect_filled(bar, RADIUS, theme::DOCK_GLASS);
        }
        let bg = ui.interact(bar, ui.scope_id().with("dock"), Sense::click());
        self.tiles(ui, now, target, bar);
        self.show_pop(&ctx, now, full, target);
        self.done_pill(&ctx, now, target);
        if let Some(choice) = self.menu.show(&ctx, now, self.motion, self.can_reset) {
            self.choose(choice, now, full, target);
        }
        self.picker.place(Self::picker_rect(full, target));
        let in_dock = self.ids();
        match self.picker.show(&ctx, now, self.motion, &in_dock) {
            Some(picker::Event::Toggle(id)) => self.toggle(id, &ctx),
            Some(picker::Event::Close) => self.picker.close(now),
            None => {}
        }
        // 우클릭(Dock 바탕이나, 칸이 우클릭을 쓰지 않은 칸 위) = Dock 메뉴. 편집 중에는 열지 않는다.
        let right = bg.secondary_clicked() || widgets::Signal::Menu.take();
        if right && !self.picker.is_open() && !self.reorder {
            let y = ctx.input(|i| i.pointer.interact_pos()).map_or(bar.center().y, |p| p.y);
            self.open_menu(now, y, full, target, true);
        }
        self.end_session_if_idle();
        self.update_region(&ctx, now, full, [bar, target]);
        if self.animating(now) {
            win::wait_for_compositor(); // 투명 창은 vsync가 안 먹는다: 화면 합성 주기에 맞춰 한 프레임씩
            ctx.request_repaint();
        }
        if let Some(wake) = self.widget_wake(now) {
            ctx.request_repaint_after(wake);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_has_fixed_width_and_stacks_icon_cells_down() {
        let s = size(3);
        assert_eq!(s.x, STRIP_W);
        assert!((s.y - (2.0 * PAD + 3.0 * CELL + 2.0 * GAP)).abs() < 0.01);
        assert_eq!(size(0), size(1), "빈 줄도 칸 하나 크기");
    }

    #[test]
    fn labels_drop_the_parenthesised_detail() {
        assert!(["날씨", "Weather"].contains(&label("weather-small")));
        assert!(["빠른 설정", "Quick settings"].contains(&label("toggles")));
        assert_eq!(label("no-such-widget"), "");
    }

    #[test]
    fn dragged_tile_goes_to_the_nearest_slot() {
        // 다른 칸 둘(높이 56, 사이 6). 칸 자리: 0, 62, 124.
        let others = [H, H];
        assert_eq!(nearest_slot(&others, 0.0, 0.0), 0);
        assert_eq!(nearest_slot(&others, 0.0, 30.0), 0, "가운데(31.5) 전에는 그대로");
        assert_eq!(nearest_slot(&others, 0.0, 33.0), 1);
        assert_eq!(nearest_slot(&others, 0.0, 9999.0), 2, "끝을 넘어도 마지막 자리");
    }

    #[test]
    fn window_has_room_for_picker_and_every_opened_tile_right_of_the_strip() {
        assert!(window_width() >= STRIP_W + SIDE + picker::SIZE.x);
        let cfg = crate::config::Config::default();
        for (id, ..) in widgets::CATALOG.iter().chain(widgets::RETIRED) {
            let w = widgets::make(id, &cfg).map_or(0.0, |w| w.pop_size(H).x);
            assert!(w <= COLUMN_MAX, "{id} 칸({w})이 창 폭보다 넓다");
            assert!(window_width() >= STRIP_W + SIDE + w + 2.0 * POP_PAD, "{id}");
        }
    }
}

/// 시험 실행용(--perf=경로): 그린 프레임 수와 프레임 CPU 시간(직전 프레임 값)을 모은다. 끄면 원자 읽기 하나.
pub mod perf {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
    pub static ON: AtomicBool = AtomicBool::new(false);
    static FRAMES: AtomicU64 = AtomicU64::new(0);
    static CPU_US: AtomicU64 = AtomicU64::new(0);
    static MAX_US: AtomicU64 = AtomicU64::new(0);

    pub fn count(cpu: Option<f32>) {
        if !ON.load(Relaxed) {
            return;
        }
        FRAMES.fetch_add(1, Relaxed);
        let us = (cpu.unwrap_or(0.0) * 1e6) as u64;
        CPU_US.fetch_add(us, Relaxed);
        MAX_US.fetch_max(us, Relaxed);
    }

    /// 1초마다 "초 프레임수 CPUms 최대ms"를 누적값으로 파일에 덧붙인다.
    pub fn start(path: std::path::PathBuf) {
        ON.store(true, Relaxed);
        std::thread::spawn(move || {
            use std::io::Write;
            let Ok(mut f) = std::fs::File::create(&path) else { return };
            for t in 1.. {
                std::thread::sleep(std::time::Duration::from_secs(1));
                let _ = writeln!(f, "{t} {} {:.2} {:.2}", FRAMES.load(Relaxed), CPU_US.load(Relaxed) as f64 / 1e3, MAX_US.load(Relaxed) as f64 / 1e3);
            }
        });
    }
}
