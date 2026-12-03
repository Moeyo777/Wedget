//! 타이머(아이폰 시계 앱처럼). 상태 전환은 `Timer`(순수, 시각을 받아서)에 두고 시험한다.
use super::{Widget, at, chip, icon_button, ring, tabular, tile};
use crate::theme::{self, glyph};
use eframe::egui::{self, Align2, Color32, Rect, pos2, vec2};
use std::time::{Duration, Instant};

/// 고를 수 있는 시간(분). 아이폰 시계 앱 타이머처럼 자주 쓰는 길이.
pub const PRESETS: [u64; 4] = [1, 5, 10, 30];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Run {
    Idle,
    Running { until: Instant },
    Paused { left: Duration },
    Done,
}

#[derive(Clone, Copy, Debug)]
pub struct Timer {
    pub total: Duration,
    pub run: Run,
}

impl Default for Timer {
    fn default() -> Self {
        Self::minutes(5)
    }
}

impl Timer {
    pub fn minutes(m: u64) -> Self {
        Self { total: Duration::from_secs(m * 60), run: Run::Idle }
    }

    /// 시작 ↔ 일시정지. 끝난 뒤 누르면 같은 시간으로 다시 시작한다.
    pub fn toggle(&mut self, now: Instant) {
        self.run = match self.run {
            Run::Idle | Run::Done => Run::Running { until: now + self.total },
            Run::Running { until } => Run::Paused { left: until.saturating_duration_since(now) },
            Run::Paused { left } => Run::Running { until: now + left },
        };
    }

    pub fn left(&self, now: Instant) -> Duration {
        match self.run {
            Run::Idle => self.total,
            Run::Running { until } => until.saturating_duration_since(now),
            Run::Paused { left } => left,
            Run::Done => Duration::ZERO,
        }
    }

    /// 막 끝났으면 true.
    pub fn tick(&mut self, now: Instant) -> bool {
        let finished = matches!(self.run, Run::Running { until } if now >= until);
        if finished {
            self.run = Run::Done;
        }
        finished
    }
}

/// 끝났음을 알린다. 소리는 Windows "알림" 소리 설정을 따른다.
pub fn chime() {
    unsafe { windows_sys::Win32::System::Diagnostics::Debug::MessageBeep(windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONASTERISK) };
}

/// 남은 시간은 올림해서 보인다: 시작 순간 25:00, 0:00은 끝난 순간뿐.
pub fn mmss(left: Duration) -> String {
    let s = left.as_millis().div_ceil(1000) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

#[derive(Default)]
pub struct TimerWidget {
    t: Timer,
}

fn accent(t: &Timer) -> Color32 {
    if t.run == Run::Done { theme::GREEN } else { theme::ORANGE }
}

/// "5분", "1시간 30분"처럼 정한 길이.
fn length_label(total: Duration) -> String {
    let m = total.as_secs() / 60;
    match (m / 60, m % 60) {
        (0, m) => format!("{m}{}", theme::tr("분", "m")),
        (h, 0) => format!("{h}{}", theme::tr("시간", "h")),
        (h, m) => format!("{h}{} {m}{}", theme::tr("시간", "h"), theme::tr("분", "m")),
    }
}

impl Widget for TimerWidget {
    fn span(&self) -> usize {
        2
    }

    fn update(&mut self, _ctx: &egui::Context) {
        if self.t.tick(Instant::now()) {
            chime();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        let r = tile(ui, theme::TILE);
        let now = Instant::now();
        let t = self.t;
        let color = accent(&t);
        let center = pos2(r.min.x + 70.0, r.center().y);
        let frac = if t.run == Run::Done { 1.0 } else { t.left(now).as_secs_f32() / t.total.as_secs_f32() };
        ring(ui.painter(), center, 50.0, 8.0, frac, color);
        let time = if t.run == Run::Done { theme::tr("완료", "Done").to_owned() } else { mmss(t.left(now)) };
        tabular(ui.painter(), center - vec2(0.0, 4.0), Align2::CENTER_CENTER, &time, theme::bold(22.0), theme::LABEL);
        ui.painter().text(center + vec2(0.0, 18.0), Align2::CENTER_CENTER, length_label(t.total), theme::text(11.0), theme::SECONDARY);

        // 오른쪽: 시간 칩 4개 + 시작/일시정지·다시 설정. 도는 중에 칩을 누르면 그 시간으로 새로 맞춘다.
        let x0 = r.min.x + 138.0;
        let w = r.max.x - 14.0 - x0;
        ui.painter().text(at(r, 138.0, 16.0), Align2::LEFT_TOP, theme::tr("타이머", "Timer"), theme::bold(14.0), theme::LABEL);
        let chip_w = (w - 3.0 * 4.0) / PRESETS.len() as f32;
        for (i, m) in PRESETS.into_iter().enumerate() {
            let cr = Rect::from_min_size(pos2(x0 + i as f32 * (chip_w + 4.0), r.min.y + 44.0), vec2(chip_w, 26.0));
            let preset = Timer::minutes(m);
            if chip(ui, cr, &length_label(preset.total), t.total == preset.total, theme::ORANGE) {
                self.t = preset;
            }
        }
        let by = r.min.y + 104.0;
        let play = if matches!(t.run, Run::Running { .. }) { glyph::PAUSE } else { glyph::PLAY };
        if icon_button(ui, pos2(x0 + w * 0.3, by), 40.0, play, color.gamma_multiply(0.9), "toggle") {
            self.t.toggle(now);
        }
        if icon_button(ui, pos2(x0 + w * 0.72, by), 40.0, glyph::RESET, theme::TILE_RAISED, "reset") {
            self.t = Timer { run: Run::Idle, ..t };
        }
    }

    fn dock_width(&self) -> f32 {
        1.0
    }

    /// 주황 링 + 남은 시간. 누르면 시작/일시정지, 우클릭하면 다시 설정.
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = super::dock_tile(ui);
        let now = Instant::now();
        let resp = ui.interact(r, ui.scope_id().with("timer-dock"), egui::Sense::click()).on_hover_text(theme::tr("눌러서 시작/일시정지, 우클릭은 다시 설정", "Click: start/pause, right-click: reset"));
        if resp.clicked() {
            self.t.toggle(now);
        }
        if resp.secondary_clicked() {
            self.t = Timer { run: Run::Idle, ..self.t };
        }
        let t = self.t;
        let frac = if t.run == Run::Done { 1.0 } else { t.left(now).as_secs_f32() / t.total.as_secs_f32() };
        ring(ui.painter(), r.center(), r.height() * 0.34, 3.5, frac, accent(&t));
        let text = if t.run == Run::Done { theme::tr("완료", "Done").to_owned() } else { mmss(t.left(now)) };
        tabular(ui.painter(), r.center(), Align2::CENTER_CENTER, &text, theme::bold(11.5), theme::LABEL);
    }

    fn live(&self) -> bool {
        self.t.run != Run::Idle
    }

    fn paint_live(&self, painter: &egui::Painter, rect: Rect) {
        let now = Instant::now();
        let color = accent(&self.t);
        let left_c = pos2(rect.min.x + rect.height() / 2.0 + 4.0, rect.center().y);
        if self.t.run == Run::Done {
            painter.text(left_c, Align2::CENTER_CENTER, glyph::CHECK, theme::icon(15.0), color);
            painter.text(pos2(rect.max.x - 16.0, rect.center().y), Align2::RIGHT_CENTER, theme::tr("완료", "Done"), theme::bold(14.0), color);
            return;
        }
        let frac = self.t.left(now).as_secs_f32() / self.t.total.as_secs_f32();
        ring(painter, left_c, 8.0, 3.0, frac, color);
        tabular(painter, pos2(rect.max.x - 16.0, rect.center().y), Align2::RIGHT_CENTER, &mmss(self.t.left(now)), theme::bold(15.0), color);
    }

    /// 도는 동안만, 다음 초가 바뀌는 순간에 깨운다.
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        match self.t.run {
            Run::Running { until } => {
                let left = until.saturating_duration_since(Instant::now());
                let sub = Duration::from_nanos((left.as_nanos() % 1_000_000_000) as u64);
                Some(if sub.is_zero() { Duration::from_secs(1) } else { sub } + Duration::from_millis(5))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_pauses_and_resumes_keeping_remaining_time() {
        let t0 = Instant::now();
        let mut t = Timer::minutes(10);
        t.toggle(t0);
        assert_eq!(t.left(t0 + Duration::from_secs(60)), Duration::from_secs(9 * 60));
        t.toggle(t0 + Duration::from_secs(60));
        assert_eq!(t.left(t0 + Duration::from_secs(600)), Duration::from_secs(9 * 60), "일시정지 중엔 줄지 않는다");
        t.toggle(t0 + Duration::from_secs(600));
        assert_eq!(t.left(t0 + Duration::from_secs(660)), Duration::from_secs(8 * 60));
    }

    #[test]
    fn finishing_then_toggling_restarts_the_same_length() {
        let t0 = Instant::now();
        let mut t = Timer::minutes(5);
        t.toggle(t0);
        assert!(!t.tick(t0 + Duration::from_secs(5 * 60 - 1)));
        assert!(t.tick(t0 + Duration::from_secs(5 * 60)));
        assert_eq!(t.run, Run::Done);
        assert!(!t.tick(t0 + Duration::from_secs(5 * 60 + 1)), "끝남은 한 번만 알린다");
        t.toggle(t0 + Duration::from_secs(6 * 60));
        assert!(matches!(t.run, Run::Running { .. }));
        assert_eq!(t.left(t0 + Duration::from_secs(6 * 60)), Duration::from_secs(5 * 60));
    }

    #[test]
    fn labels_lengths() {
        assert_eq!(length_label(Duration::from_secs(60)), crate::theme::tr("1분", "1m"));
        assert_eq!(length_label(Duration::from_secs(90 * 60)), crate::theme::tr("1시간 30분", "1h 30m"));
        assert_eq!(length_label(Duration::from_secs(60 * 60)), crate::theme::tr("1시간", "1h"));
    }

    #[test]
    fn formats_remaining_rounding_up() {
        assert_eq!(mmss(Duration::from_secs(25 * 60)), "25:00");
        assert_eq!(mmss(Duration::from_millis(59_001)), "1:00");
        assert_eq!(mmss(Duration::from_millis(400)), "0:01");
        assert_eq!(mmss(Duration::ZERO), "0:00");
        assert_eq!(mmss(Duration::from_secs(3661)), "1:01:01");
    }
}
