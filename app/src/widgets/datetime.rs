//! 원본 갤러리(research/cooldock-widgets/gallery-reference.png)의 시계·날짜 칸들: 초까지 나오는 시계, 큰 시계,
//! 날짜, 시계+날짜, 플립 시계, 요일+날짜, 연·월·일 진행 점. Dock 칸으로만 쓴다(패널 `ui`는 없다).
use super::clock::{date_text, now, split_time};
use super::{Widget, dock_tile, tabular};
use crate::theme;
use eframe::egui::{self, Align2, Color32, Rect, pos2, vec2};
use std::time::Duration;
use windows_sys::Win32::{Foundation::SYSTEMTIME, Globalization::GetTimeFormatEx};

/// 다음 초(또는 분)가 바뀌는 순간까지.
fn until_next(seconds: bool) -> Duration {
    let st = now();
    let ms = st.wMilliseconds as u64;
    if seconds { Duration::from_millis(1000 - ms + 5) } else { Duration::from_millis(60_000 - (st.wSecond as u64 * 1000 + ms).min(59_999) + 20) }
}

/// 사용자 시각 형식(12/24시간)의 숫자 부분. `seconds`면 초까지.
fn time_digits(seconds: bool) -> String {
    let st = now();
    let mut buf = [0u16; 64];
    let flags = if seconds { 0 } else { windows_sys::Win32::Globalization::TIME_NOSECONDS };
    let n = unsafe { GetTimeFormatEx(std::ptr::null(), flags, &st, std::ptr::null(), buf.as_mut_ptr(), 64) };
    split_time(&String::from_utf16_lossy(&buf[..(n.max(1) - 1) as usize])).0
}

fn fmt(st: &SYSTEMTIME, ko: &'static str, en: &'static str) -> String {
    date_text(st, 0, Some(theme::tr(ko, en)))
}

/// 칸 왼쪽 위 기준, 칸 높이 비율로 잰 위치.
fn at(r: Rect, x: f32, y: f32) -> egui::Pos2 {
    pos2(r.min.x + x * r.height(), r.min.y + y * r.height())
}

/// "12:34:56".
pub struct SecondsClock;

impl Widget for SecondsClock {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        2.2
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        tabular(ui.painter(), r.center(), Align2::CENTER_CENTER, &time_digits(true), theme::bold(22.0), theme::LABEL);
    }
    /// 아이콘: 시각 + 아래 초.
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let p = ui.painter();
        tabular(p, at(r, 0.5, 0.42), Align2::CENTER_CENTER, &time_digits(false), theme::bold(16.0), theme::LABEL);
        tabular(p, at(r, 0.5, 0.74), Align2::CENTER_CENTER, &format!("{:02}", now().wSecond), theme::bold(10.0), theme::DOCK_SECONDARY);
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        Some(until_next(true))
    }
}

/// 큰 "12:34".
pub struct BigClock;

impl Widget for BigClock {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        1.6
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        tabular(ui.painter(), r.center(), Align2::CENTER_CENTER, &time_digits(false), theme::bold(26.0), theme::LABEL);
    }
    /// 아이콘: 시와 분을 두 줄로 크게(ExtraDock 시계 아이콘처럼).
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let t = time_digits(false);
        let (h, m) = t.split_once(':').unwrap_or((&t, ""));
        tabular(ui.painter(), at(r, 0.5, 0.33), Align2::CENTER_CENTER, h, theme::bold(19.0), theme::LABEL);
        tabular(ui.painter(), at(r, 0.5, 0.68), Align2::CENTER_CENTER, m, theme::bold(19.0), theme::LABEL);
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        Some(until_next(false))
    }
}

/// 큰 날짜 숫자 + 아래 달 이름("14" / "Jun").
pub struct DateTile;

impl Widget for DateTile {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        1.0
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let st = now();
        let p = ui.painter();
        tabular(p, at(r, 0.5, 0.42), Align2::CENTER_CENTER, &st.wDay.to_string(), theme::bold(24.0), theme::LABEL);
        p.text(at(r, 0.5, 0.79), Align2::CENTER_CENTER, fmt(&st, "M월", "MMM"), theme::text(9.5), theme::DOCK_SECONDARY);
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        Some(until_next(false))
    }
}

/// 시각 + 아래 "Sun 14 Jun", 왼쪽 정렬.
pub struct ClockDate;

impl Widget for ClockDate {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        1.7
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let st = now();
        let p = ui.painter();
        tabular(p, at(r, 0.2, 0.4), Align2::LEFT_CENTER, &time_digits(false), theme::bold(22.0), theme::LABEL);
        p.text(at(r, 0.2, 0.75), Align2::LEFT_CENTER, fmt(&st, "M월 d일 ddd", "ddd d MMM"), theme::text(9.5), theme::DOCK_SECONDARY);
    }
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        super::clock::time_date_icon(ui, r, &time_digits(false));
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        Some(until_next(false))
    }
}

/// 요일(회색) + 큰 "June 14".
pub struct DayDate;

impl Widget for DayDate {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        1.75
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let st = now();
        let p = ui.painter();
        p.text(at(r, 0.2, 0.3), Align2::LEFT_CENTER, fmt(&st, "dddd", "dddd"), theme::text(10.0), theme::DOCK_SECONDARY);
        p.text(at(r, 0.2, 0.64), Align2::LEFT_CENTER, fmt(&st, "M월 d일", "MMMM d"), theme::bold(17.0), theme::LABEL);
    }
    /// 아이콘: 요일(빨강, 애플 달력 아이콘처럼) + 큰 날짜 숫자.
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let st = now();
        let p = ui.painter();
        p.text(at(r, 0.5, 0.27), Align2::CENTER_CENTER, fmt(&st, "ddd", "ddd"), theme::bold(9.5), theme::RED);
        tabular(p, at(r, 0.5, 0.62), Align2::CENTER_CENTER, &st.wDay.to_string(), theme::bold(22.0), theme::LABEL);
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        Some(until_next(false))
    }
}

/// 플립 시계: 숫자 카드 넷, 가운데 가는 접힘 선. 카드가 칸을 채운다(원본은 칸 배경 없이 카드만).
pub struct FlipClock;

const FLIP_CARD: Color32 = Color32::from_rgb(58, 58, 58);
const FLIP_DIGIT: Color32 = Color32::from_rgb(222, 222, 222);

impl Widget for FlipClock {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        2.3
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = ui.max_rect();
        if ui.interact(r, ui.scope_id().with("flip"), egui::Sense::click()).secondary_clicked() {
            super::Signal::Menu.set(true);
        }
        let mut digits: Vec<char> = time_digits(false).chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() == 3 {
            digits.insert(0, '0'); // "9:05" → 0905
        }
        let gap = r.height() * 0.06;
        let card_w = (r.width() - 3.0 * gap) / 4.0;
        let p = ui.painter();
        for (i, d) in digits.iter().take(4).enumerate() {
            let card = Rect::from_min_size(pos2(r.min.x + i as f32 * (card_w + gap), r.min.y), vec2(card_w, r.height()));
            p.rect_filled(card, r.height() * 0.12, FLIP_CARD);
            p.text(card.center(), Align2::CENTER_CENTER, d, theme::bold(38.0), FLIP_DIGIT);
            p.hline(card.x_range(), card.center().y, egui::Stroke::new(1.0, theme::DOCK_GLASS.gamma_multiply(0.8)));
        }
    }
    /// 아이콘: 카드 넷을 2×2로(위 = 시, 아래 = 분).
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = ui.max_rect();
        if ui.interact(r, ui.scope_id().with("flip"), egui::Sense::click()).secondary_clicked() {
            super::Signal::Menu.set(true);
        }
        let mut digits: Vec<char> = time_digits(false).chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() == 3 {
            digits.insert(0, '0');
        }
        let gap = r.height() * 0.05;
        let card = vec2((r.width() - gap) / 2.0, (r.height() - gap) / 2.0);
        let p = ui.painter();
        for (i, d) in digits.iter().take(4).enumerate() {
            let c = Rect::from_min_size(pos2(r.min.x + (i % 2) as f32 * (card.x + gap), r.min.y + (i / 2) as f32 * (card.y + gap)), card);
            p.rect_filled(c, r.height() * 0.1, FLIP_CARD);
            p.text(c.center(), Align2::CENTER_CENTER, d, theme::bold(18.0), FLIP_DIGIT);
            p.hline(c.x_range(), c.center().y, egui::Stroke::new(1.0, theme::DOCK_GLASS.gamma_multiply(0.8)));
        }
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        Some(until_next(false))
    }
}

/// 진행 점의 범위.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Span {
    /// 오늘: 시간 24칸(8×3).
    Day,
    /// 이번 달: 날 수만큼(3줄).
    Month,
    /// 올해: 주 52칸(13×4).
    Year,
}

fn leap(y: u32) -> bool {
    y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400))
}

pub(super) fn days_in_month(y: u32, m: u32) -> u32 {
    match m {
        2 if leap(y) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// (지난 비율 0~1, 점 수, 열 수). 날짜·시각은 지역 시간.
pub fn progress(span: Span, y: u32, m: u32, d: u32, secs_today: u32) -> (f32, usize, usize) {
    let day_frac = secs_today as f32 / 86_400.0;
    match span {
        Span::Day => (day_frac, 24, 8),
        Span::Month => {
            let n = days_in_month(y, m);
            (((d - 1) as f32 + day_frac) / n as f32, n as usize, n.div_ceil(3) as usize)
        }
        Span::Year => {
            let doy: u32 = (1..m).map(|mm| days_in_month(y, mm)).sum::<u32>() + d - 1;
            let n = if leap(y) { 366.0 } else { 365.0 };
            ((doy as f32 + day_frac) / n, 52, 13)
        }
    }
}

pub struct Progress(pub Span);

impl Widget for Progress {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        match self.0 {
            Span::Day => 1.8,
            Span::Month => 2.0,
            Span::Year => 2.2,
        }
    }
    /// 위에 점 격자(지난 칸 = 밝은 회색, 남은 칸 = 어두운 회색), 아래 왼쪽 이름·오른쪽 퍼센트.
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let st = now();
        let secs = st.wHour as u32 * 3600 + st.wMinute as u32 * 60 + st.wSecond as u32;
        let (frac, n, cols) = progress(self.0, st.wYear as u32, st.wMonth as u32, st.wDay as u32, secs);
        let rows = n.div_ceil(cols);
        let grid = Rect::from_min_max(at(r, 0.16, 0.12), pos2(r.max.x - 0.16 * r.height(), r.min.y + 0.62 * r.height()));
        // 점은 칸 폭을 다 쓰게 가로·세로 간격을 따로 잡는다.
        let (sx, sy) = (grid.width() / cols as f32, grid.height() / rows as f32);
        let radius = sx.min(sy) * 0.38;
        let filled = (frac * n as f32).floor() as usize;
        let p = ui.painter();
        for i in 0..n {
            let c = pos2(grid.min.x + sx * ((i % cols) as f32 + 0.5), grid.min.y + sy * ((i / cols) as f32 + 0.5));
            p.circle_filled(c, radius, if i < filled { Color32::from_gray(190) } else { Color32::from_gray(72) });
        }
        let label = match self.0 {
            Span::Day => fmt(&st, "M월 d일", "MMMM d"),
            Span::Month => fmt(&st, "yyyy년 M월", "MMMM yyyy"),
            Span::Year => st.wYear.to_string(),
        };
        p.text(at(r, 0.16, 0.82), Align2::LEFT_CENTER, label, theme::text(8.5), theme::DOCK_SECONDARY);
        p.text(pos2(r.max.x - 0.16 * r.height(), r.min.y + 0.82 * r.height()), Align2::RIGHT_CENTER, format!("{:.0}%", frac * 100.0), theme::bold(9.5), theme::LABEL);
    }
    /// 아이콘: 지난 비율 고리 + 가운데 퍼센트.
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let st = now();
        let secs = st.wHour as u32 * 3600 + st.wMinute as u32 * 60 + st.wSecond as u32;
        let (frac, ..) = progress(self.0, st.wYear as u32, st.wMonth as u32, st.wDay as u32, secs);
        let width = r.height() * 0.0625;
        let radius = r.height() * 0.36 - width / 2.0;
        ui.painter().circle_stroke(r.center(), radius, egui::Stroke::new(width, theme::DOCK_CONTROL));
        super::ring_arc(ui.painter(), r.center(), radius, width, frac, Color32::from_gray(190));
        tabular(ui.painter(), r.center(), Align2::CENTER_CENTER, &format!("{:.0}%", frac * 100.0), theme::bold(11.0), theme::LABEL);
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        Some(until_next(false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_counts_elapsed_share_of_day_month_and_year() {
        assert_eq!(progress(Span::Day, 2026, 6, 18, 43_200), (0.5, 24, 8));
        let (f, n, cols) = progress(Span::Month, 2026, 6, 16, 0);
        assert_eq!((n, cols), (30, 10));
        assert_eq!(progress(Span::Month, 2026, 12, 1, 0).2, 11, "31일 = 11열 3줄");
        assert!((f - 0.5).abs() < 1e-6, "6월 16일 0시 = 15/30");
        assert_eq!(progress(Span::Month, 2024, 2, 1, 0).1, 29, "윤년 2월");
        assert_eq!(progress(Span::Year, 2026, 1, 1, 0), (0.0, 52, 13));
        let (f, ..) = progress(Span::Year, 2026, 12, 31, 86_399);
        assert!(f > 0.999 && f <= 1.0);
    }
}
