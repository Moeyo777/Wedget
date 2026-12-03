//! 위젯 공통 경계(0009). 새 위젯은 `Widget`을 구현하고 `default_set`에 넣으면 된다.
//! 대기 중 CPU 0%를 지키는 장치가 `next_wake`다: 위젯은 스스로 필요한 때만 다시 그려 달라고 한다.
mod apps;
mod clock;
mod level;
mod media;
mod system;
mod timer;
mod weather;

pub use apps::launchable;
pub use clock::local_time_text;

use crate::theme;
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, pos2, vec2};
use std::{f32::consts::TAU, time::Duration};

pub trait Widget {
    /// 가로 칸 수: 1 = 작은 위젯, 2 = 중간 위젯.
    fn span(&self) -> usize {
        1
    }
    /// 매 프레임(접혀 있어도) 부른다. 상태 전환·텍스처 적재 같은 일을 한다.
    fn update(&mut self, _ctx: &egui::Context) {}
    /// 패널 안 칸(`ui.max_rect()`)을 그리고 조작을 처리한다. 펼쳤을 때만 부른다.
    fn ui(&mut self, ui: &mut egui::Ui);
    /// 알약에 라이브 표시를 띄울지.
    fn live(&self) -> bool {
        false
    }
    /// 라이브 알약(`rect`) 안을 그린다.
    fn paint_live(&self, _painter: &egui::Painter, _rect: Rect) {}
    /// 다음에 다시 그려야 할 때까지. None이면 스스로 깨우지 않는다(이벤트가 `request_repaint`).
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        None
    }
}

/// 순서가 곧 패널 배치이고, 라이브 표시는 뒤에 있는 위젯이 이긴다(shell::live_index).
pub fn default_set() -> Vec<Box<dyn Widget>> {
    let cfg = crate::config::load();
    vec![
        Box::new(clock::Clock),
        Box::new(media::Media::spawn()),
        Box::new(system::System::default()),
        Box::new(timer::TimerWidget::default()),
        Box::new(weather::Weather::spawn(cfg.city, cfg.auto_location)),
        Box::new(apps::Apps::new(cfg.apps)),
    ]
}

/// 위젯이 셸에 보내는 신호(작업 스레드에서도 켤 수 있다).
#[derive(Clone, Copy)]
pub enum Signal {
    /// 파일 고르기 창이 열려 있다: 비활성화돼도 패널을 접지 않는다.
    Modal,
    /// 패널로 포커스를 다시 가져온다(고르기 창이 닫힌 뒤).
    Refocus,
    /// 포커스를 돌려주지 않고 접는다(앱을 실행한 뒤).
    Collapse,
}

static SIGNALS: [std::sync::atomic::AtomicBool; 3] = [const { std::sync::atomic::AtomicBool::new(false) }; 3];

impl Signal {
    fn slot(self) -> &'static std::sync::atomic::AtomicBool {
        &SIGNALS[self as usize]
    }
    pub fn set(self, on: bool) {
        self.slot().store(on, std::sync::atomic::Ordering::Relaxed);
    }
    pub fn get(self) -> bool {
        self.slot().load(std::sync::atomic::Ordering::Relaxed)
    }
    /// 켜져 있으면 끄고 true.
    pub fn take(self) -> bool {
        self.slot().swap(false, std::sync::atomic::Ordering::Relaxed)
    }
}

pub const TILE_RADIUS: f32 = 22.0;

/// 칸 배경을 그리고, 칸 안 빈 곳 클릭이 패널 배경(접기)으로 새지 않게 막는다.
pub fn tile(ui: &mut egui::Ui, fill: Color32) -> Rect {
    let r = ui.max_rect();
    ui.painter().rect_filled(r, TILE_RADIUS, fill);
    ui.interact(r, ui.scope_id().with("tile"), Sense::click());
    r
}

/// 애플워치 활동 링 같은 진행 링. 12시 방향에서 시계 방향, 끝은 둥글게.
pub fn ring(painter: &egui::Painter, center: Pos2, radius: f32, width: f32, frac: f32, color: Color32) {
    painter.circle_stroke(center, radius, Stroke::new(width, color.gamma_multiply(0.22)));
    let frac = frac.clamp(0.0, 1.0);
    if frac <= 0.0 {
        return;
    }
    let at = |f: f32| {
        let a = -TAU / 4.0 + TAU * f;
        center + vec2(a.cos(), a.sin()) * radius
    };
    let n = ((64.0 * frac).ceil() as usize).max(2);
    let points: Vec<Pos2> = (0..=n).map(|i| at(frac * i as f32 / n as f32)).collect();
    painter.add(egui::Shape::line(points, Stroke::new(width, color)));
    painter.circle_filled(at(0.0), width / 2.0, color);
    painter.circle_filled(at(frac), width / 2.0, color);
}

/// 둥근 아이콘 버튼. 누르면 true. `fill`이 투명이면 마우스를 올렸을 때만 옅은 원.
pub fn icon_button(ui: &mut egui::Ui, center: Pos2, diameter: f32, glyph: &str, fill: Color32, id: &str) -> bool {
    let rect = Rect::from_center_size(center, vec2(diameter, diameter));
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    if fill != Color32::TRANSPARENT {
        ui.painter().circle_filled(center, diameter / 2.0, if resp.hovered() { fill.gamma_multiply(1.3) } else { fill });
    } else if resp.hovered() {
        ui.painter().circle_filled(center, diameter / 2.0, Color32::from_white_alpha(24));
    }
    ui.painter().text(center, egui::Align2::CENTER_CENTER, glyph, theme::icon(diameter * 0.42), theme::LABEL);
    resp.clicked()
}

/// 알약 모양 선택 칩. 누르면 true.
pub fn chip(ui: &mut egui::Ui, rect: Rect, label: &str, selected: bool, accent: Color32) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(label), Sense::click());
    let (bg, fg) = if selected { (accent.gamma_multiply(0.28), accent) } else { (theme::TILE_RAISED, theme::LABEL) };
    let bg = if resp.hovered() { bg.gamma_multiply(1.25) } else { bg };
    ui.painter().rect_filled(rect, rect.height() / 2.0, bg);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, theme::bold(12.0), fg);
    resp.clicked()
}

/// 한 줄에 안 들어가면 끝을 …로 줄인다.
pub fn fit(painter: &egui::Painter, text: &str, font: egui::FontId, max_w: f32) -> String {
    let width = |s: &str| painter.layout_no_wrap(s.to_owned(), font.clone(), Color32::WHITE).size().x;
    if width(text) <= max_w {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while chars.pop().is_some() {
        let s: String = chars.iter().collect::<String>() + "…";
        if width(&s) <= max_w {
            return s;
        }
    }
    "…".into()
}

/// 숫자를 같은 폭 칸에 그린다. Pretendard 숫자는 폭이 제각각이라(1이 좁다) 매초 바뀌는 시간이 좌우로 흔들리지 않게.
/// 그린 사각형을 돌려준다.
pub fn tabular(painter: &egui::Painter, anchor: Pos2, align: egui::Align2, text: &str, font: egui::FontId, color: Color32) -> Rect {
    let width = |s: String| painter.layout_no_wrap(s, font.clone(), color).size();
    let cell = width("0".into());
    let widths: Vec<f32> = text.chars().map(|c| if c.is_ascii_digit() { cell.x } else { width(c.to_string()).x }).collect();
    let rect = align.anchor_size(anchor, vec2(widths.iter().sum(), cell.y));
    let mut x = rect.min.x;
    for (c, w) in text.chars().zip(widths) {
        painter.text(pos2(x + w / 2.0, rect.center().y), egui::Align2::CENTER_CENTER, c, font.clone(), color);
        x += w;
    }
    rect
}

/// 자간을 조절해 그린다(음수면 좁게). 애플 UI처럼 한글 날짜·요일을 조금 조여 보이게.
pub fn tracked(painter: &egui::Painter, anchor: Pos2, align: egui::Align2, text: &str, font: egui::FontId, color: Color32, spacing: f32) -> Rect {
    let mut job = egui::text::LayoutJob::default();
    job.append(text, 0.0, egui::TextFormat { font_id: font, color, extra_letter_spacing: spacing, ..Default::default() });
    let galley = painter.layout_job(job);
    let rect = align.anchor_size(anchor, galley.size());
    painter.galley(rect.min, galley, color);
    rect
}

/// 칸 왼쪽 위 기준 위치.
pub fn at(r: Rect, x: f32, y: f32) -> Pos2 {
    pos2(r.min.x + x, r.min.y + y)
}
