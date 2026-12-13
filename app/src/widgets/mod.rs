//! 위젯 공통 경계(0009). 새 위젯은 `Widget`을 구현하고 `default_set`에 넣으면 된다.
//! 대기 중 CPU 0%를 지키는 장치가 `next_wake`다: 위젯은 스스로 필요한 때만 다시 그려 달라고 한다.
mod apps;
mod clock;
mod controls;
mod datetime;
mod level;
mod media;
mod system;
mod sysmon;
mod timer;
mod timers;
mod weather;
mod weather_views;

pub use apps::launchable;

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
    /// Dock 칸 폭(칸 높이의 배수, research/cooldock-video/SPEC.md). 0이면 Dock에 나오지 않는다.
    fn dock_width(&self) -> f32 {
        0.0
    }
    /// Dock 칸(`ui.max_rect()`)을 그리고 조작을 처리한다.
    fn dock_ui(&mut self, _ui: &mut egui::Ui) {}
    /// 왼쪽 줄 아이콘(정사각형 `ui.max_rect()`, 한 변 = Dock 칸 높이). 기본은 Dock 칸 그대로(이미 정사각형인 위젯).
    /// 넓은 위젯은 대표 값 하나만 그리고, 누르면 줄 오른쪽에 원래 칸이 열린다(dock.rs).
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        self.dock_ui(ui)
    }
    /// 아이콘을 눌러 연 칸의 안쪽 크기(`h` = Dock 칸 높이, 폭은 5h를 넘지 않는다). 기본은 원래 Dock 칸.
    fn pop_size(&self, h: f32) -> egui::Vec2 {
        egui::vec2(self.dock_width() * h, h)
    }
    /// 아이콘을 눌러 연 칸(`ui.max_rect()` = `pop_size`)을 그린다. 기본은 원래 Dock 칸.
    fn pop_ui(&mut self, ui: &mut egui::Ui) {
        self.dock_ui(ui)
    }
    /// 다음에 다시 그려야 할 때까지. None이면 스스로 깨우지 않는다(이벤트가 `request_repaint`).
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        None
    }
}

/// 위젯 목록: (id, 한국어, 영어, 분류 `CATEGORIES` 번호). `make`가 아는 id만, 메뉴·위젯 고르기에 보일 순서로.
pub const CATALOG: &[(&str, &str, &str, usize)] = &[
    ("clock", "시계", "Clock", 1),
    ("seconds-clock", "초 시계", "Seconds clock", 1),
    ("big-clock", "큰 시계", "Big clock", 1),
    ("flip-clock", "넘김 시계", "Flip clock", 1),
    ("analog-clock", "아날로그 시계", "Analog clock", 1),
    ("day-date", "날짜", "Date", 1),
    ("day-progress", "하루 진행", "Day progress", 1),
    ("month-progress", "이번 달 진행", "Month progress", 1),
    ("year-progress", "올해 진행", "Year progress", 1),
    ("weather", "날씨(오늘·3일)", "Weather (3 days)", 2),
    ("weather-status", "날씨 상태", "Weather status", 2),
    ("weather-hourly", "시간별 날씨", "Hourly weather", 2),
    ("weather-days", "날짜별 날씨", "Daily weather", 2),
    ("weather-details", "날씨 자세히", "Weather details", 2),
    ("wind", "바람", "Wind", 2),
    ("sun", "해 뜨고 지는 시각", "Sunrise & sunset", 2),
    ("week", "이번 주", "This week", 1),
    ("media", "지금 재생 중", "Now playing", 3),
    ("apps", "앱", "Apps", 4),
    ("downloads", "다운로드", "Downloads", 4),
    ("recent", "최근 파일", "Recent files", 4),
    ("volume", "볼륨·소리 출력", "Volume & output", 5),
    ("app-volume", "앱별 볼륨", "App volume", 5),
    ("toggles", "빠른 설정(Wi-Fi·블루투스·야간)", "Quick settings", 5),
    ("battery-ring", "배터리", "Battery", 5),
    ("cpu-graph", "CPU 그래프", "CPU graph", 5),
    ("cpu-ring", "CPU(고리)", "CPU ring", 5),
    ("storage", "저장 공간", "Storage", 5),
    ("network", "네트워크", "Network", 5),
    ("timer-bar", "타이머", "Timer", 6),
    ("stopwatch", "스톱워치", "Stopwatch", 6),
    ("focus", "집중(뽀모도로)", "Focus", 6),
    ("water", "물 마시기", "Water", 6),
];

/// 목록에서 뺀 위젯: 거의 같은 위젯(주석)이 같은 내용을 다 보여 준다. 위젯 고르기·메뉴엔 없고, 이미 Dock에 있으면 그대로 그린다.
pub const RETIRED: &[(&str, &str, &str, usize)] = &[
    ("clock-date", "시계·날짜", "Clock & date", 1),        // clock: 같은 시각·요일·날짜
    ("date", "날짜", "Date", 1),                            // day-date: 날짜 + 요일
    ("weather-small", "날씨(작게)", "Weather (small)", 2), // weather-status: 날씨 기호·기온 + 설명
    ("battery", "배터리", "Battery", 5),                    // battery-ring: 같은 비율 + 충전 중 표시
    // 아래 셋은 잃는 것을 알고 사용자가 고름(2026-12-03).
    ("analog-clock-dark", "아날로그 시계(어둡게)", "Analog clock (dark)", 1), // analog-clock: 어두운 판 모양만 잃음
    ("weather-date", "날짜·날씨", "Date & weather", 2),    // week: 시각·요일 전체 이름 잃음(시각은 clock)
    ("timer", "타이머", "Timer", 6),                        // timer-bar: Dock에서 한 번 눌러 시작·링 모양 잃음
];

/// 목록 또는 뺀 목록에서 id의 (id, 한국어, 영어, 분류).
pub fn entry(id: &str) -> Option<&'static (&'static str, &'static str, &'static str, usize)> {
    CATALOG.iter().chain(RETIRED).find(|c| c.0 == id)
}

/// 위젯 고르기 왼쪽 분류: (Segoe 아이콘 글자, 한국어, 영어). 0번은 "모든 위젯".
pub const CATEGORIES: &[(&str, &str, &str)] = &[
    ("\u{F0E2}", "모든 위젯", "All Widgets"),
    ("\u{E823}", "시계·날짜", "Clocks & dates"),
    ("\u{E706}", "날씨", "Weather"),
    ("\u{E8D6}", "미디어", "Media"),
    ("\u{E8B7}", "앱·파일", "Apps & files"),
    ("\u{E7F4}", "시스템", "System"),
    ("\u{E916}", "생산성", "Productivity"),
];

/// 메뉴에서 켜거나 끌 위젯 id. Dock이 다음 프레임에 가져가 처리하고 저장한다(dock.rs).
static PENDING_TOGGLE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

pub fn request_toggle(id: &str) {
    *PENDING_TOGGLE.lock().unwrap_or_else(|e| e.into_inner()) = Some(id.to_owned());
}

pub fn take_toggle() -> Option<String> {
    PENDING_TOGGLE.lock().unwrap_or_else(|e| e.into_inner()).take()
}

/// 설정의 Dock 칸 목록(id 순서)대로 위젯을 만든다. 목록에 없는 위젯은 만들지 않는다(스레드·메모리를 아낀다).
pub fn default_set() -> Vec<(String, Box<dyn Widget>)> {
    let cfg = crate::config::load_at_start();
    cfg.dock.iter().filter_map(|id| Some((id.clone(), make(id, &cfg)?))).collect()
}

/// 위젯 id → 위젯. 모르는 id는 None(손으로 고친 설정, 나중 버전의 id).
pub fn make(id: &str, cfg: &crate::config::Config) -> Option<Box<dyn Widget>> {
    Some(match id {
        "clock" => Box::new(clock::Clock),
        "analog-clock" => Box::new(clock::AnalogClock { dark: false }),
        "analog-clock-dark" => Box::new(clock::AnalogClock { dark: true }),
        "seconds-clock" => Box::new(datetime::SecondsClock),
        "big-clock" => Box::new(datetime::BigClock),
        "date" => Box::new(datetime::DateTile),
        "clock-date" => Box::new(datetime::ClockDate),
        "day-date" => Box::new(datetime::DayDate),
        "flip-clock" => Box::new(datetime::FlipClock),
        "day-progress" => Box::new(datetime::Progress(datetime::Span::Day)),
        "month-progress" => Box::new(datetime::Progress(datetime::Span::Month)),
        "year-progress" => Box::new(datetime::Progress(datetime::Span::Year)),
        "weather" => Box::new(weather::Weather::spawn(cfg.city.clone(), cfg.auto_location)),
        id if id.starts_with("weather-") || id == "wind" || id == "sun" || id == "week" => {
            use weather::View;
            let view = match id {
                "weather-small" => View::Small,
                "weather-status" => View::Status,
                "weather-hourly" => View::Hourly,
                "weather-days" => View::Days,
                "weather-details" => View::Details,
                "weather-date" => View::DateWeather,
                "wind" => View::Wind,
                "sun" => View::Sun,
                "week" => View::Week,
                _ => return None,
            };
            Box::new(weather::Weather::spawn(cfg.city.clone(), cfg.auto_location).with_view(view))
        }
        "apps" => Box::new(apps::Apps::new(cfg.apps.clone())),
        "battery" => Box::new(system::System::default()),
        "downloads" => Box::new(apps::Downloads),
        "recent" => Box::new(apps::Recent),
        "volume" => Box::new(controls::Volume::default()),
        "toggles" => Box::new(controls::Toggles),
        "app-volume" => Box::new(controls::AppVolume),
        "cpu-graph" => Box::new(sysmon::CpuGraph::default()),
        "cpu-ring" => Box::new(sysmon::CpuRing::default()),
        "storage" => Box::new(sysmon::StorageRing::default()),
        "battery-ring" => Box::new(sysmon::BatteryRing::default()),
        "network" => Box::new(sysmon::NetGraph::default()),
        "media" => Box::new(media::Media::spawn()),
        "timer" => Box::new(timer::TimerWidget::default()),
        "timer-bar" => Box::new(timers::TimerBar::default()),
        "stopwatch" => Box::new(timers::Stopwatch::default()),
        "focus" => Box::new(timers::Focus::default()),
        "water" => Box::new(timers::Water::default()),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn catalog_ids_are_unique() {
        let mut ids: Vec<_> = super::CATALOG.iter().chain(super::RETIRED).map(|c| c.0).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), super::CATALOG.len() + super::RETIRED.len());
    }

    #[test]
    fn every_catalog_entry_has_a_category_and_a_dock_tile() {
        let cfg = crate::config::Config::default();
        for (id, _, _, c) in super::CATALOG {
            assert!(*c > 0 && *c < super::CATEGORIES.len(), "{id}");
            assert!(super::make(id, &cfg).is_some_and(|w| w.dock_width() > 0.0), "{id}");
        }
    }

    #[test]
    fn retired_ids_still_draw_with_their_name_but_are_not_listed() {
        let cfg = crate::config::Config::default();
        for (id, ko, ..) in super::RETIRED {
            assert!(super::make(id, &cfg).is_some(), "{id}: 이미 Dock에 있는 칸은 계속 그린다");
            assert_eq!(super::entry(id).map(|e| e.1), Some(*ko), "{id}: 아이콘 아래 이름");
            assert!(!super::CATALOG.iter().any(|c| c.0 == *id), "{id}: 위젯 고르기엔 없다");
        }
    }

    #[test]
    fn unknown_dock_id_is_skipped() {
        assert!(super::make("no-such-widget", &crate::config::Config::default()).is_none());
        assert!(super::make("clock", &crate::config::Config::default()).is_some());
    }
}

/// 칸 모서리 ≈ 칸 높이의 24%(원본 실측).
pub const DOCK_TILE_RADIUS: f32 = 13.5;

/// 보기만 하는 칸(위젯 고르기 미리보기, 위치 바꾸기 중인 Dock 칸): 클릭·휠은 받지 않고 흐려지지도 않는다.
pub fn inert(ui: &mut egui::Ui) {
    let opacity = ui.opacity();
    ui.disable();
    ui.set_opacity(opacity); // disable()이 흐리게 만든 것을 되돌린다
}

/// Dock 칸 배경(한 단계 밝은 회색 + 1px 테두리)을 그리고, 칸 위 클릭이 Dock 배경으로 새지 않게 막는다.
pub fn dock_tile(ui: &mut egui::Ui) -> Rect {
    let r = ui.max_rect();
    ui.painter().rect(r, DOCK_TILE_RADIUS, theme::DOCK_TILE, Stroke::new(1.0, theme::DOCK_TILE_BORDER), egui::StrokeKind::Inside);
    if ui.interact(r, ui.scope_id().with("dock-tile"), Sense::click()).secondary_clicked() {
        Signal::Menu.set(true);
    }
    r
}

/// 원본 Dock·갤러리의 둥근 버튼 안 모양. 글꼴 기호 대신 채운 삼각형·막대·선으로 그린다(원본 모양 그대로).
#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    Play,
    Pause,
    Rewind,
    Forward,
    Close,
    Reset,
}

/// 색 원 버튼. 누르면 true. 바탕이 회색(DOCK_CONTROL)이면 밝은 회색 모양, 색이 있으면 흰 모양.
pub fn round_button(ui: &mut egui::Ui, center: Pos2, diameter: f32, shape: Shape, fill: Color32, id: &str) -> bool {
    let rect = Rect::from_center_size(center, vec2(diameter, diameter));
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let p = ui.painter();
    p.circle_filled(center, diameter / 2.0, if resp.hovered() { fill.gamma_multiply(1.25) } else { fill });
    let ink = if fill == theme::DOCK_CONTROL { theme::DOCK_CONTROL_GLYPH } else { Color32::WHITE };
    let s = diameter * 0.17; // 삼각형 반 높이
    let tri = |cx: f32, dir: f32| {
        let pts = vec![pos2(cx - dir * s, center.y - s), pos2(cx + dir * s, center.y), pos2(cx - dir * s, center.y + s)];
        p.add(egui::Shape::convex_polygon(pts, ink, Stroke::NONE));
    };
    match shape {
        Shape::Play => tri(center.x + s * 0.25, 1.0),
        Shape::Rewind | Shape::Forward => {
            let dir = if shape == Shape::Rewind { -0.5 } else { 0.5 };
            tri(center.x - s * 0.5, dir);
            tri(center.x + s * 0.5, dir);
        }
        Shape::Pause => {
            for dx in [-0.45, 0.45] {
                p.rect_filled(Rect::from_center_size(pos2(center.x + dx * s * 1.4, center.y), vec2(s * 0.55, s * 2.0)), 1.0, ink);
            }
        }
        Shape::Close => {
            let k = s * 0.75;
            p.line_segment([center + vec2(-k, -k), center + vec2(k, k)], Stroke::new(1.4, ink));
            p.line_segment([center + vec2(-k, k), center + vec2(k, -k)], Stroke::new(1.4, ink));
        }
        Shape::Reset => {
            p.text(center, egui::Align2::CENTER_CENTER, theme::glyph::RESET, theme::icon(diameter * 0.4), ink);
        }
    }
    resp.clicked()
}

/// 칸 안쪽 둥근 테두리를 따라 그리는 진행 선(원본 타이머·집중 칸). 왼쪽 위에서 시작해 시계 반대 방향으로.
pub fn border_progress(p: &egui::Painter, rect: Rect, radius: f32, frac: f32, color: Color32, width: f32) {
    let frac = frac.clamp(0.0, 1.0);
    if frac <= 0.0 {
        return;
    }
    // 둘레 점: 왼쪽 위 모서리 끝 → 왼쪽 변 → 왼쪽 아래 모서리 → 아래 변 → … → 위 변.
    let r = radius.min(rect.height() / 2.0).min(rect.width() / 2.0);
    let corner = |c: Pos2, a0: f32| (0..=8).map(move |i| {
        let a = a0 + std::f32::consts::FRAC_PI_2 * i as f32 / 8.0;
        c + vec2(a.cos(), a.sin()) * r
    });
    let pi = std::f32::consts::PI;
    let mut pts: Vec<Pos2> = Vec::new();
    // 화면 좌표(y 아래)에서 각도 0 = 오른쪽, 0.5π = 아래, π = 왼쪽, 1.5π = 위. 각 모서리를 거꾸로 돌아 시계 반대 방향.
    pts.extend(corner(pos2(rect.min.x + r, rect.min.y + r), pi).rev()); // 왼쪽 위: 위 → 왼쪽
    pts.extend(corner(pos2(rect.min.x + r, rect.max.y - r), 0.5 * pi).rev()); // 왼쪽 아래: 왼쪽 → 아래
    pts.extend(corner(pos2(rect.max.x - r, rect.max.y - r), 0.0).rev()); // 오른쪽 아래: 아래 → 오른쪽
    pts.extend(corner(pos2(rect.max.x - r, rect.min.y + r), 1.5 * pi).rev()); // 오른쪽 위: 오른쪽 → 위
    pts.push(pts[0]);
    let total: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut left = total * frac;
    let mut out = vec![pts[0]];
    for w in pts.windows(2) {
        let d = w[0].distance(w[1]);
        if d >= left {
            out.push(w[0] + (w[1] - w[0]) * (left / d.max(1e-6)));
            break;
        }
        out.push(w[1]);
        left -= d;
    }
    p.add(egui::Shape::line(out, Stroke::new(width, color)));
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
    /// Dock 메뉴(트레이와 같은 메뉴)를 연다(칸 위 우클릭).
    Menu,
}

static SIGNALS: [std::sync::atomic::AtomicBool; 4] = [const { std::sync::atomic::AtomicBool::new(false) }; 4];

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
    ring_arc(painter, center, radius, width, frac, color);
}

/// 바탕 원 없이 진행 호만.
pub fn ring_arc(painter: &egui::Painter, center: Pos2, radius: f32, width: f32, frac: f32, color: Color32) {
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
