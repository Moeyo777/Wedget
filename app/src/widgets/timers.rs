//! 원본 갤러리의 시간 재기 칸들: 타이머(× · 일시정지 + 테두리 진행), 스톱워치(↺ · 시작), 집중(포모도로, 건너뛰기 · 일시정지),
//! 물 마시기(30분마다, 차오르는 물결). 상태 전환은 순수 함수로 두고 시험한다.
use super::clock::{now as local_now, split_time};
use super::timer::{Run, Timer, chime, mmss};
use super::{Shape, Widget, border_progress, dock_tile, round_button, tabular};
use crate::theme;
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Stroke, pos2};
use std::time::{Duration, Instant};

const ORANGE: Color32 = Color32::from_rgb(222, 138, 58);
const BLUE: Color32 = Color32::from_rgb(40, 110, 230);
const RED: Color32 = Color32::from_rgb(214, 84, 84);
const WATER: Color32 = Color32::from_rgb(58, 128, 160);

fn at(r: Rect, x: f32, y: f32) -> Pos2 {
    pos2(r.min.x + x * r.height(), r.min.y + y * r.height())
}

/// 칸 안쪽 둥근 테두리(회색)와 그 위 진행 선.
fn inner_frame(p: &egui::Painter, r: Rect, frac: f32, color: Color32) {
    let inner = r.shrink(r.height() * 0.1);
    let radius = r.height() * 0.16;
    p.rect_stroke(inner, radius, Stroke::new(1.0, theme::DOCK_CONTROL), egui::StrokeKind::Middle);
    border_progress(p, inner, radius, frac, color, 1.6);
}

/// 도는 동안 다음 초가 바뀌는 순간까지.
fn next_second(t: &Timer) -> Option<Duration> {
    let Run::Running { until } = t.run else { return None };
    let left = until.saturating_duration_since(Instant::now());
    let sub = Duration::from_nanos((left.as_nanos() % 1_000_000_000) as u64);
    Some(if sub.is_zero() { Duration::from_secs(1) } else { sub } + Duration::from_millis(5))
}

/// 타이머: "4:19", 회색 ×(처음으로), 주황 시작/일시정지. 멈춰 있을 때 휠로 길이(1~120분)를 바꾼다.
pub struct TimerBar {
    t: Timer,
}

impl Default for TimerBar {
    fn default() -> Self {
        Self { t: Timer::minutes(5) }
    }
}

impl Widget for TimerBar {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    /// 칸이 닫혀 있어도 끝나는 순간 링 타이머처럼 알린다.
    fn update(&mut self, _ctx: &egui::Context) {
        if self.t.tick(Instant::now()) {
            chime();
        }
    }
    fn dock_width(&self) -> f32 {
        2.5
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let now = Instant::now();
        self.t.tick(now);
        let hover = ui.interact(Rect::from_min_max(r.min, at(r, 1.3, 1.0)), ui.scope_id().with("len"), egui::Sense::hover());
        if self.t.run == Run::Idle && hover.hovered() && ui.is_enabled() {
            // 휠 한 칸 = 1분(부드러운 스크롤 값은 여러 프레임에 나뉘어 와서 원래 이벤트로 센다).
            let scroll: f32 = ui.input(|i| i.events.iter().map(|e| if let egui::Event::MouseWheel { delta, .. } = e { delta.y } else { 0.0 }).sum());
            if scroll != 0.0 {
                let m = (self.t.total.as_secs() / 60).saturating_add_signed(if scroll > 0.0 { 1 } else { -1 }).clamp(1, 120);
                self.t = Timer::minutes(m);
            }
        }
        hover.on_hover_text(theme::tr("멈춰 있을 때 휠로 길이 바꾸기", "Scroll to change length while stopped"));
        let t = self.t;
        let p = ui.painter();
        let elapsed = if t.run == Run::Done { 1.0 } else { 1.0 - t.left(now).as_secs_f32() / t.total.as_secs_f32() };
        inner_frame(p, r, elapsed, BLUE);
        let text = if t.run == Run::Done { theme::tr("완료", "Done").to_owned() } else { mmss(t.left(now)) };
        tabular(p, at(r, 0.32, 0.5), Align2::LEFT_CENTER, &text, theme::bold(19.0), theme::LABEL);
        if round_button(ui, at(r, 1.58, 0.5), r.height() * 0.3, Shape::Close, theme::DOCK_CONTROL, "timer-reset") {
            self.t = Timer { run: Run::Idle, ..t };
        }
        let shape = if matches!(t.run, Run::Running { .. }) { Shape::Pause } else { Shape::Play };
        if round_button(ui, at(r, 2.02, 0.5), r.height() * 0.42, shape, ORANGE, "timer-toggle") {
            self.t.toggle(now);
        }
    }
    /// 아이콘: 테두리 진행 + 남은 시간.
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let now = Instant::now();
        self.t.tick(now);
        let t = self.t;
        let elapsed = if t.run == Run::Done { 1.0 } else { 1.0 - t.left(now).as_secs_f32() / t.total.as_secs_f32() };
        inner_frame(ui.painter(), r, elapsed, BLUE);
        let text = if t.run == Run::Done { theme::tr("완료", "Done").to_owned() } else { mmss(t.left(now)) };
        tabular(ui.painter(), r.center(), Align2::CENTER_CENTER, &text, theme::bold(13.0), theme::LABEL);
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        next_second(&self.t)
    }
}

/// 스톱워치 상태: 쌓인 시간 + 지금 도는 구간의 시작.
#[derive(Default, Clone, Copy)]
pub struct Watch {
    acc: Duration,
    since: Option<Instant>,
}

impl Watch {
    pub fn elapsed(&self, now: Instant) -> Duration {
        self.acc + self.since.map_or(Duration::ZERO, |s| now.duration_since(s))
    }
    pub fn toggle(&mut self, now: Instant) {
        match self.since.take() {
            Some(s) => self.acc += now.duration_since(s),
            None => self.since = Some(now),
        }
    }
}

/// "0:13.0", 한 시간이 넘으면 "1:02:03.4".
pub fn tenths(d: Duration) -> String {
    let t = d.as_millis() / 100;
    let (s, tenth) = (t / 10, t % 10);
    if s >= 3600 { format!("{}:{:02}:{:02}.{tenth}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}.{tenth}", s / 60, s % 60) }
}

/// 스톱워치: "0:13.0", 회색 ↺(처음으로), 파란 시작/일시정지.
#[derive(Default)]
pub struct Stopwatch(Watch);

impl Widget for Stopwatch {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        2.8
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let now = Instant::now();
        tabular(ui.painter(), at(r, 0.3, 0.5), Align2::LEFT_CENTER, &tenths(self.0.elapsed(now)), theme::bold(19.0), theme::LABEL);
        if round_button(ui, at(r, 1.9, 0.5), r.height() * 0.3, Shape::Reset, theme::DOCK_CONTROL, "watch-reset") {
            self.0 = Watch::default();
        }
        let shape = if self.0.since.is_some() { Shape::Pause } else { Shape::Play };
        if round_button(ui, at(r, 2.38, 0.5), r.height() * 0.42, shape, BLUE, "watch-toggle") {
            self.0.toggle(now);
        }
    }
    /// 아이콘: 지난 시간(도는 동안 흰색, 멈추면 회색).
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let color = if self.0.since.is_some() { theme::LABEL } else { theme::DOCK_SECONDARY };
        tabular(ui.painter(), r.center(), Align2::CENTER_CENTER, &tenths(self.0.elapsed(Instant::now())), theme::bold(11.5), color);
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        self.0.since.map(|_| Duration::from_millis(100))
    }
}

/// 포모도로: 집중 25분 → 휴식 5분을 네 번, 네 번째 휴식은 15분.
#[derive(Clone, Copy, Debug)]
pub struct Pomodoro {
    pub round: u8,
    pub working: bool,
    pub t: Timer,
}

impl Default for Pomodoro {
    fn default() -> Self {
        Self { round: 1, working: true, t: Timer::minutes(25) }
    }
}

impl Pomodoro {
    /// 다음 단계로(건너뛰기, 또는 시간이 끝났을 때). 새 단계는 멈춘 채로 기다린다.
    pub fn advance(&mut self) {
        *self = if self.working {
            Self { working: false, t: Timer::minutes(if self.round == 4 { 15 } else { 5 }), ..*self }
        } else {
            Self { round: self.round % 4 + 1, working: true, t: Timer::minutes(25) }
        };
    }
}

/// 집중: 위에 "집중 2/4", 아래 남은 시간, 회색 ▶▶(건너뛰기), 빨간 시작/일시정지, 빨간 테두리 진행.
#[derive(Default)]
pub struct Focus(Pomodoro);

impl Widget for Focus {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        2.8
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let now = Instant::now();
        if self.0.t.tick(now) {
            self.0.advance();
        }
        let f = self.0;
        let p = ui.painter();
        let color = if f.working { RED } else { theme::DOCK_GREEN };
        inner_frame(p, r, 1.0 - f.t.left(now).as_secs_f32() / f.t.total.as_secs_f32(), color);
        let label = p.text(at(r, 0.32, 0.33), Align2::LEFT_CENTER, if f.working { theme::tr("집중", "Focus") } else { theme::tr("휴식", "Break") }, theme::text(8.5), theme::DOCK_SECONDARY);
        p.text(pos2(label.max.x + 4.0, label.center().y), Align2::LEFT_CENTER, format!("{}/4", f.round), theme::text(8.5), Color32::from_gray(110));
        tabular(p, at(r, 0.32, 0.64), Align2::LEFT_CENTER, &mmss(f.t.left(now)), theme::bold(19.0), theme::LABEL);
        if round_button(ui, at(r, 1.9, 0.5), r.height() * 0.3, Shape::Forward, theme::DOCK_CONTROL, "focus-skip") {
            self.0.advance();
        }
        let shape = if matches!(f.t.run, Run::Running { .. }) { Shape::Pause } else { Shape::Play };
        if round_button(ui, at(r, 2.38, 0.5), r.height() * 0.42, shape, color, "focus-toggle") {
            self.0.t.toggle(now);
        }
    }
    /// 아이콘: 테두리 진행 + "집중 2/4" + 남은 시간.
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let now = Instant::now();
        if self.0.t.tick(now) {
            self.0.advance();
        }
        let f = self.0;
        let p = ui.painter();
        let color = if f.working { RED } else { theme::DOCK_GREEN };
        inner_frame(p, r, 1.0 - f.t.left(now).as_secs_f32() / f.t.total.as_secs_f32(), color);
        let label = format!("{} {}/4", if f.working { theme::tr("집중", "Focus") } else { theme::tr("휴식", "Break") }, f.round);
        p.text(at(r, 0.5, 0.36), Align2::CENTER_CENTER, label, theme::text(8.0), theme::DOCK_SECONDARY);
        tabular(p, at(r, 0.5, 0.62), Align2::CENTER_CENTER, &mmss(f.t.left(now)), theme::bold(13.0), theme::LABEL);
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        next_second(&self.0.t)
    }
}

const WATER_EVERY: Duration = Duration::from_secs(30 * 60);

/// 물 마시기: 다음 알림 시각 + "30분마다", 아래에서 차오르는 물결(가득 차면 마실 때). 누르면 "마셨음" — 다시 30분.
// shortcut: 때가 돼도 Windows 알림은 띄우지 않고 칸만 가득 찬다, 알림(토스트)은 알림 조각에서 붙인다.
pub struct Water {
    since: Instant,
}

impl Default for Water {
    fn default() -> Self {
        Self { since: Instant::now() }
    }
}

/// 지금부터 `ahead` 뒤의 지역 시각(사용자 12/24시간 형식, 숫자 부분).
fn clock_after(ahead: Duration) -> String {
    let mut st = local_now();
    let mins = st.wHour as u64 * 60 + st.wMinute as u64 + ahead.as_secs().div_ceil(60);
    (st.wHour, st.wMinute, st.wSecond) = ((mins / 60 % 24) as u16, (mins % 60) as u16, 0);
    let mut buf = [0u16; 64];
    let n = unsafe {
        windows_sys::Win32::Globalization::GetTimeFormatEx(std::ptr::null(), windows_sys::Win32::Globalization::TIME_NOSECONDS, &st, std::ptr::null(), buf.as_mut_ptr(), 64)
    };
    split_time(&String::from_utf16_lossy(&buf[..(n.max(1) - 1) as usize])).0
}

impl Widget for Water {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        2.5
    }
    /// 아이콘: 차오르는 물결 + 다음 알림 시각.
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        self.wave(ui, r);
        let left = WATER_EVERY.saturating_sub(self.since.elapsed());
        tabular(ui.painter(), r.center(), Align2::CENTER_CENTER, &clock_after(left), theme::bold(13.0), theme::LABEL);
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let resp = ui.interact(r, ui.scope_id().with("water"), egui::Sense::click()).on_hover_text(theme::tr("마셨으면 누르기", "Click when you drink"));
        if resp.clicked() {
            self.since = Instant::now();
        }
        self.wave(ui, r);
        let p = ui.painter();
        let left = WATER_EVERY.saturating_sub(self.since.elapsed());
        tabular(p, at(r, r.width() / r.height() / 2.0, 0.42), Align2::CENTER_CENTER, &clock_after(left), theme::bold(19.0), theme::LABEL);
        p.text(at(r, r.width() / r.height() / 2.0, 0.74), Align2::CENTER_CENTER, theme::tr("30분마다", "Every 30 min"), theme::text(8.5), Color32::from_gray(215));
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        Some(Duration::from_secs(30))
    }
}

impl Water {
    fn wave(&self, ui: &egui::Ui, r: Rect) {
        let level = (self.since.elapsed().as_secs_f32() / WATER_EVERY.as_secs_f32()).min(1.0);
        // 물결: 칸 모양 안에서 아래부터 `level`만큼, 윗면은 완만한 사인 곡선.
        let top = r.max.y - r.height() * (0.15 + 0.85 * level);
        let n = 24;
        let mut mesh = egui::Mesh::default();
        for i in 0..=n {
            let x = r.min.x + r.width() * i as f32 / n as f32;
            let y = top + (i as f32 / n as f32 * std::f32::consts::TAU * 1.5).sin() * r.height() * 0.04;
            mesh.colored_vertex(pos2(x, y.max(r.min.y)), WATER);
            mesh.colored_vertex(pos2(x, r.max.y), WATER.gamma_multiply(0.7));
            if i > 0 {
                let k = (i * 2) as u32;
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k - 1, k, k + 1);
            }
        }
        // 칸 둥근 모서리 밖으로 새지 않게 칸 안쪽만 그린다.
        ui.painter().with_clip_rect(r.shrink(1.0)).add(mesh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stopwatch_accumulates_across_pauses() {
        let t0 = Instant::now();
        let mut w = Watch::default();
        w.toggle(t0);
        w.toggle(t0 + Duration::from_millis(13_040));
        assert_eq!(tenths(w.elapsed(t0 + Duration::from_secs(99))), "0:13.0", "멈춘 동안 늘지 않는다");
        w.toggle(t0 + Duration::from_secs(100));
        assert_eq!(tenths(w.elapsed(t0 + Duration::from_millis(101_000))), "0:14.0");
        assert_eq!(tenths(Duration::from_millis(3_723_400)), "1:02:03.4");
    }

    #[test]
    fn pomodoro_cycles_four_rounds_with_long_last_break() {
        let mut p = Pomodoro::default();
        let mut seen = vec![];
        for _ in 0..9 {
            seen.push((p.round, p.working, p.t.total.as_secs() / 60));
            p.advance();
        }
        assert_eq!(seen, vec![(1, true, 25), (1, false, 5), (2, true, 25), (2, false, 5), (3, true, 25), (3, false, 5), (4, true, 25), (4, false, 15), (1, true, 25)]);
        assert_eq!(p.t.run, Run::Idle, "새 단계는 멈춘 채로");
    }
}
