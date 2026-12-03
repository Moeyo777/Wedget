//! 얇은 선 ↔ 알약 ↔ 라이브 표시 ↔ 패널. 창은 패널 크기로 고정하고 안의 모양만 움직인다(0015 레시피 6~8).
//! 창은 화면 맨 위(y=0)에 붙이고 모양을 TOP만큼 내려 그린다: 얇은 선일 때 마우스를 화면 끝까지 올려도 닿게.
use crate::layout::{self, Motion, Shape};
use crate::overlap::{self, Cover};
use crate::tray;
use crate::theme;
use crate::widgets::{self, Widget};
use crate::win::{self, Foreground, Win};
use eframe::egui::{self, Align2, Rect, UiBuilder, Vec2, vec2};
use std::time::Instant;

/// 튕김(SETTLE)이 목표를 넘어서는 만큼 영역을 미리 넓혀 둔다(테스트상 최대 6%).
const BOUNCE_MARGIN: f32 = 10.0;
const TOP: f32 = 6.0;
const PILL: Shape = Shape { size: vec2(168.0, 34.0), radius: 17.0 };
const LIVE: Shape = Shape { size: vec2(280.0, 34.0), radius: 17.0 };
/// 최대화 창 앞에서 줄어든 모양(0010).
const THIN: Shape = Shape { size: vec2(120.0, 5.0), radius: 2.5 };
/// 전체 화면에서 사라질 때 빨려 들어가는 모양: 화면 위 가장자리로 납작해진다.
const GONE: Shape = Shape { size: vec2(56.0, 0.0), radius: 0.0 };
/// 사라지는 동안 전체 화면 앱 위에 남는 최대 시간. 이보다 길면 모양과 상관없이 숨긴다(게임 위에 그리지 않는다는 원칙).
const VANISH_DEADLINE: std::time::Duration = std::time::Duration::from_millis(250);
/// 전체 화면이 이만큼 이어서 끝나 있어야 돌아온다. Chrome은 전체 화면 전환 중에 잠깐 1px 작아졌다 돌아온다(사용자 로그).
const RETURN_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(150);

pub struct Shell {
    widgets: Vec<Box<dyn Widget>>,
    tiles: Vec<Rect>,
    panel: Shape,
    capturable: bool,
    win: Option<Win>,
    ppp: f32,
    placed: bool,
    expanded: bool,
    motion: Motion,
    motion_start: Instant,
    animating: bool,
    /// 지금 창 영역(점 단위). None = 창 전체.
    region: Option<Rect>,
    was_focused: bool,
    give_back: Option<Foreground>,
    cover: Cover,
    /// 얇은 선·알약 위에 마우스가 있다.
    hovered: bool,
    /// 시험용 `--cycle`: 이 시각부터 1초 뒤 펼치고 2.5초 뒤 접는다(포커스는 가져오지 않음).
    cycle: Option<Instant>,
    /// 시험용 `--focus-cycle`: (시작 시각, 지금까지 바꾼 횟수).
    focus_cycle: Option<(Instant, u32)>,
    /// 전체 화면이라 사라지는 중(시작 시각).
    vanishing: Option<Instant>,
    /// 전체 화면이라 사라져 숨은 상태.
    gone: bool,
    /// 전체 화면이 끝난 시각(돌아오기 전 확인 중).
    left_fullscreen: Option<Instant>,
}

impl Shell {
    pub fn new(widgets: Vec<Box<dyn Widget>>, panel: Vec2, capturable: bool) -> Self {
        let tiles = layout::place(&widgets.iter().map(|w| w.span()).collect::<Vec<_>>());
        Self {
            widgets,
            tiles,
            panel: Shape { size: panel, radius: layout::PANEL_RADIUS },
            capturable,
            win: None,
            ppp: 1.0,
            placed: false,
            expanded: false,
            motion: Motion::rest(PILL),
            motion_start: Instant::now(),
            animating: false,
            region: Some(at_top(PILL, panel.x)),
            was_focused: false,
            give_back: None,
            cover: Cover::None,
            hovered: false,
            cycle: None,
            focus_cycle: None,
            vanishing: None,
            gone: false,
            left_fullscreen: None,
        }
    }

    /// 시험용: 펼쳤다 접기를 한 번(애니메이션 뒤 대기 CPU를 재려고).
    pub fn preview_cycle(mut self) -> Self {
        self.cycle = Some(Instant::now());
        self
    }

    /// 시험용: 실제 경로로 펼치기/접기를 반복(지직거림 재발 확인).
    pub fn preview_focus_cycle(mut self) -> Self {
        self.focus_cycle = Some((Instant::now(), 0));
        self
    }

    /// 시험용: 펼친 패널로 시작(포커스를 가져오지 않는다).
    pub fn preview_expanded(mut self) -> Self {
        self.expanded = true;
        self
    }

    fn setup(&mut self) {
        let Some(w) = Win::find() else { return };
        w.apply_recipe(!self.capturable);
        self.win = Some(w);
    }

    /// 배율이 처음 알려지거나 바뀌면(모니터 배율 변경) 배치와 영역을 다시 계산한다.
    fn follow_dpi(&mut self, ctx: &egui::Context) {
        let Some(ppp) = ctx.input(|i| i.viewport().native_pixels_per_point) else { return };
        let Some(w) = self.win else { return };
        if self.placed && ppp == self.ppp {
            return;
        }
        self.ppp = ppp;
        self.placed = true;
        let px = |v: f32| (v * ppp).round() as i32;
        w.place(px(self.panel.size.x), px(self.panel.size.y + TOP), 0);
        self.apply_region(self.region);
    }

    fn apply_region(&mut self, r: Option<Rect>) {
        self.region = r;
        let ppp = self.ppp;
        if let Some(w) = self.win {
            w.set_region(r.map(|r| [(r.min.x * ppp).floor() as i32, 0, (r.max.x * ppp).ceil() as i32, (r.max.y * ppp).ceil() as i32]));
        }
    }

    /// 라이브 표시는 뒤에 있는 위젯이 이긴다(타이머 > 음악): 끝난 타이머를 음악이 가리지 않게.
    fn live_index(&self) -> Option<usize> {
        self.widgets.iter().rposition(|w| w.live())
    }

    fn target(&self) -> Shape {
        // 사라짐이 라이브보다 먼저다: 유튜브 전체 화면은 곧 "재생 중"이라 라이브가 이기면 알약이 남는다.
        if self.vanishing.is_some() || self.gone {
            GONE
        } else if self.expanded {
            self.panel
        } else if self.live_index().is_some() {
            LIVE // 음악·타이머가 돌면 최대화 창 앞에서도 라이브 알약(사용자 결정 2026-12-01).
        } else if self.cover == Cover::Maximized && !self.hovered {
            THIN
        } else {
            PILL
        }
    }

    fn elapsed(&self) -> f32 {
        self.motion_start.elapsed().as_secs_f32()
    }

    fn current(&self) -> Shape {
        if self.animating { self.motion.sample(self.elapsed()) } else { self.motion.to }
    }

    /// 목표 모양이 바뀌면 지금 모양에서 새 애니메이션을 시작한다.
    /// 영역은 정지 상태에서만 자른다. 움직이기 전엔 목표가 들어가게 넓히기만 한다(매 프레임 바꾸면 지직거림).
    fn retarget(&mut self, window_w: f32) {
        let target = self.target();
        if target == self.motion.to {
            return;
        }
        // 지금 위치·속도를 이어받는다: 펼치다 말고 접어도 튀지 않는다.
        let feel = if target == self.panel {
            layout::OPEN
        } else if target == GONE {
            layout::VANISH
        } else {
            layout::SETTLE
        };
        self.motion = self.motion.retarget(if self.animating { self.elapsed() } else { 0.0 }, target, feel);
        self.motion_start = Instant::now();
        self.animating = true;
        if let Some(cur) = self.region {
            let need = at_top(target, window_w).expand(BOUNCE_MARGIN);
            if !cur.contains_rect(need) {
                self.apply_region(if target == self.panel { None } else { Some(cur.union(need)) });
            }
        }
    }

    /// 사라짐을 끝낸다: 모양을 GONE에 고정하고 영역도 맞춘 뒤 숨긴다.
    /// 그래야 다시 보일 때 옛 프레임이 번쩍이지 않고, 숨어 있던 시간이 스프링에 섞이지 않는다.
    fn finish_vanish(&mut self) {
        let Some(w) = self.win else { return };
        self.vanishing = None;
        self.gone = true;
        self.animating = false;
        self.motion = Motion::rest(GONE);
        self.apply_region(Some(at_top(GONE, self.panel.size.x)));
        tray::set_auto_hidden(w.raw(), true);
    }

    fn finish_anim_if_done(&mut self, window_w: f32) {
        if self.animating && self.motion.settled(self.elapsed()) {
            self.animating = false;
            self.motion = Motion::rest(self.motion.to);
            let to = self.motion.to;
            let want = (to != self.panel).then(|| at_top(to, window_w));
            if want != self.region {
                self.apply_region(want);
            }
        }
    }

    fn expand(&mut self) {
        if let Some(w) = self.win {
            self.give_back = w.activate();
        }
        self.expanded = true;
    }

    /// `restore_focus`: 알약 클릭·Esc로 접을 때 직전 창에 포커스를 돌려준다. 바깥 클릭(비활성화)이면 이미 넘어갔다.
    fn collapse(&mut self, restore_focus: bool) {
        self.expanded = false;
        if let Some(w) = self.win {
            w.set_noactivate(true);
        }
        if let Some(fg) = self.give_back.take().filter(|_| restore_focus) {
            fg.restore();
        }
    }


    fn paint_pill_content(&self, ui: &egui::Ui, rect: Rect, alpha: f32) {
        let live_frac = ((rect.width() - PILL.size.x) / (LIVE.size.x - PILL.size.x)).clamp(0.0, 1.0);
        // 얇은 선으로 줄 때도 글자가 먼저 사라지게 높이로 한 번 더 줄인다.
        let alpha = alpha * ((rect.height() - THIN.size.y) / (PILL.size.y - THIN.size.y)).clamp(0.0, 1.0).powi(2);
        let mut painter = ui.painter().clone();
        // 보이지 않으면 그리지 않는다: 라이브 막대는 그릴 때마다 다음 프레임을 요청해서, 안 보이는데 그리면 CPU를 쓴다.
        match self.live_index() {
            Some(i) if alpha * live_frac > 0.0 => {
                painter.multiply_opacity(alpha * live_frac);
                self.widgets[i].paint_live(&painter, rect);
            }
            Some(_) => {}
            None if alpha * (1.0 - live_frac) > 0.0 => {
                painter.multiply_opacity(alpha * (1.0 - live_frac));
                painter.text(rect.center(), Align2::CENTER_CENTER, widgets::local_time_text(), theme::pill(14.0), theme::LABEL);
            }
            None => {}
        }
    }
}

impl eframe::App for Shell {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    /// 창이 숨겨져 있어도(전체 화면, 사용자 숨기기) eframe이 부른다. 타이머 끝남·가림 판단·깨울 시각은 여기서.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.win.is_none() {
            self.setup();
        }
        let Some(w) = self.win else { return };
        overlap::install(ctx, w.raw());
        self.follow_dpi(ctx);
        for widget in &mut self.widgets {
            widget.update(ctx);
        }
        let cover = overlap::current();
        if cover != self.cover {
            let was_full = self.cover == Cover::Fullscreen;
            self.cover = cover;
            if cover == Cover::Fullscreen {
                // 숨어 있는 동안엔 ui()가 안 돌아 마우스 떠남을 못 받는다 → 다시 나타날 땐 마우스가 없다고 본다.
                self.hovered = false;
                if self.expanded {
                    self.collapse(false);
                }
                self.left_fullscreen = None;
                // 이미 사라지는 중이거나 숨었으면(잠깐 흔들린 경우) 상한 시각을 새로 잡지 않는다.
                if self.vanishing.is_none() && !self.gone {
                    if tray::user_hidden() {
                        self.finish_vanish(); // 이미 안 보이니 움직임 없이 상태만.
                    } else {
                        self.vanishing = Some(Instant::now());
                    }
                }
            } else if was_full {
                self.left_fullscreen = Some(Instant::now());
            }
        }
        // 돌아옴: 전체 화면이 잠깐 흔들린 게 아니라 정말 끝났을 때만 창을 보이고, ui()가 GONE에서 튕기는 스프링으로 꺼낸다.
        if let Some(left) = self.left_fullscreen {
            if left.elapsed() >= RETURN_DEBOUNCE {
                self.left_fullscreen = None;
                self.vanishing = None;
                self.gone = false;
                tray::set_auto_hidden(w.raw(), false);
            } else {
                ctx.request_repaint_after(RETURN_DEBOUNCE - left.elapsed());
            }
        }
        if let Some(start) = self.vanishing {
            if start.elapsed() >= VANISH_DEADLINE {
                self.finish_vanish();
            } else {
                // ui()가 안 돌아도(가려짐 등) 상한에서 logic()이 깨어 숨기도록 매번 다시 예약한다.
                ctx.request_repaint_after(VANISH_DEADLINE - start.elapsed());
            }
        }
        if let Some(d) = self.widgets.iter().filter_map(|w| w.next_wake(self.expanded)).min() {
            ctx.request_repaint_after(d);
        }
        // 시험용 `--focus-cycle`: 실제 경로(활성화·포커스 반환)로 0.8초마다 펼치기/접기를 번갈아 10번.
        // 창 제어 버튼이 그려지던 지직거림의 재발 확인용(위쪽 띠 연속 캡처와 함께 쓴다).
        if let Some((start, n)) = self.focus_cycle {
            if start.elapsed().as_secs_f32() > 1.0 + n as f32 * 0.8 {
                self.focus_cycle = (n < 9).then_some((start, n + 1));
                if self.expanded { self.collapse(true) } else { self.expand() }
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
        }
        if let Some(start) = self.cycle {
            let t = start.elapsed().as_secs_f32();
            self.expanded = (1.0..2.5).contains(&t);
            if t >= 2.5 {
                self.cycle = None;
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.hovered = ctx.input(|i| i.pointer.hover_pos().is_some());
        // 바깥 클릭 시 접기: 전역 훅 없이, 펼친 동안 활성 창이었다가 비활성화되면 접는다.
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(false));
        // 파일 고르기 창이 열려 있으면 그 창으로 포커스가 간 것이니 접지 않는다.
        if self.expanded && self.was_focused && !focused && !widgets::Signal::Modal.get() {
            self.collapse(false);
        }
        if widgets::Signal::Refocus.take() && self.expanded && let Some(w) = self.win {
            w.focus();
        }
        if widgets::Signal::Collapse.take() && self.expanded {
            self.collapse(false);
        }
        self.was_focused = focused;
        if self.expanded && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.collapse(true);
        }

        let full = ui.max_rect();
        self.retarget(full.width());
        let shape = self.current();
        let rect = at_top(shape, full.width()).translate(full.min.to_vec2());
        ui.painter().rect_filled(rect, shape.radius, theme::ISLAND);

        // 0 = 알약 높이, 1 = 패널 높이. 글자는 모양과 같이 움직이지 않게 따로 페이드한다.
        let k = ((shape.size.y - PILL.size.y) / (self.panel.size.y - PILL.size.y)).clamp(0.0, 1.0);
        let bg = ui.interact(rect, ui.scope_id().with("island"), egui::Sense::click());
        self.paint_pill_content(ui, rect, (1.0 - k * 4.0).clamp(0.0, 1.0));
        let panel_alpha = ((k - 0.7) / 0.3).clamp(0.0, 1.0);
        if self.expanded && panel_alpha > 0.0 {
            for (i, (w, tile)) in self.widgets.iter_mut().zip(&self.tiles).enumerate() {
                // 칸은 나타나면서 살짝 위에서 내려앉는다.
                let slide = vec2(0.0, TOP - 4.0 * (1.0 - panel_alpha));
                let mut child = ui.new_child(UiBuilder::new().id_salt(("widget", i)).max_rect(tile.translate(full.min.to_vec2() + slide)));
                child.multiply_opacity(panel_alpha);
                w.ui(&mut child);
            }
        }
        // 칸 위 클릭은 칸이 먼저 가져가므로, 여기 오는 건 알약 또는 패널 빈 곳 클릭이다.
        if bg.clicked() {
            if self.expanded { self.collapse(true) } else { self.expand() }
        } else if bg.secondary_clicked() && !self.expanded {
            if let Some(w) = self.win {
                w.show_menu();
            }
        }
        self.retarget(full.width());
        // 사라지는 중이면 높이가 1px 아래로 내려간 순간 숨긴다(상한은 logic()이 지킨다).
        if self.vanishing.is_some() && self.current().size.y < 1.0 {
            self.finish_vanish();
        }
        self.finish_anim_if_done(full.width());
        if self.animating {
            win::wait_for_compositor();
            ctx.request_repaint();
        }
    }
}

/// 창 안에서 위쪽 가운데, 화면 끝에서 TOP만큼 내려 놓은 모양.
fn at_top(s: Shape, window_w: f32) -> Rect {
    s.rect(window_w).translate(vec2(0.0, TOP))
}
