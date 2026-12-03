//! 시계·날짜. 시각·날짜 형식은 Windows 사용자 설정(지역·12/24시간)을 따른다.
use super::{Widget, dock_tile, tabular, tile, tracked};
use crate::theme;
use eframe::egui::{self, Align2};
use std::time::Duration;
use windows_sys::Win32::{
    Foundation::SYSTEMTIME,
    Globalization::{GetDateFormatEx, GetTimeFormatEx, TIME_NOSECONDS},
    System::SystemInformation::GetLocalTime,
};

pub struct Clock;

/// 시계 아이콘(정사각형): 시각 + 아래 짧은 "요일 날짜".
pub(super) fn time_date_icon(ui: &egui::Ui, r: egui::Rect, time: &str) {
    let p = ui.painter();
    tabular(p, egui::pos2(r.center().x, r.min.y + r.height() * 0.42), Align2::CENTER_CENTER, time, theme::bold(16.0), theme::LABEL);
    let date = date_text(&now(), 0, Some(theme::tr("ddd d일", "ddd d")));
    tracked(p, egui::pos2(r.center().x, r.min.y + r.height() * 0.74), Align2::CENTER_CENTER, &date, theme::text(9.0), theme::DOCK_SECONDARY, -0.2);
}

pub(super) fn now() -> SYSTEMTIME {
    let mut st: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut st) };
    st
}

fn utf16(buf: &[u16], n: i32) -> String {
    String::from_utf16_lossy(&buf[..(n.max(1) - 1) as usize])
}

/// "오후 3:42" / "3:42 PM" / "15:42" — 사용자 설정 그대로.
pub fn local_time_text() -> String {
    let st = now();
    let mut buf = [0u16; 64];
    let n = unsafe { GetTimeFormatEx(std::ptr::null(), TIME_NOSECONDS, &st, std::ptr::null(), buf.as_mut_ptr(), 64) };
    utf16(&buf, n)
}

pub(super) fn date_text(st: &SYSTEMTIME, flags: u32, format: Option<&str>) -> String {
    let fmt: Option<Vec<u16>> = format.map(|f| f.encode_utf16().chain([0]).collect());
    let fmt_ptr = fmt.as_ref().map_or(std::ptr::null(), |f| f.as_ptr());
    let mut buf = [0u16; 64];
    let n = unsafe { GetDateFormatEx(std::ptr::null(), flags, st, fmt_ptr, buf.as_mut_ptr(), 64, std::ptr::null()) };
    utf16(&buf, n)
}

/// 숫자가 든 토막(시각)과 나머지(오전·오후 표시)로 나눈다.
pub(super) fn split_time(s: &str) -> (String, String) {
    let (digits, rest): (Vec<&str>, Vec<&str>) = s.split_whitespace().partition(|t| t.chars().any(|c| c.is_ascii_digit()));
    (digits.join(" "), rest.join(" "))
}

/// 시계 칸의 줄 사이 간격(눈에 보이는 글자 사이).
const LINE_GAP: f32 = 5.0;
const AMPM_TO_TIME: f32 = 4.0;
/// 44pt 숫자 줄 상자의 위·아래 빈 공간(Pretendard SemiBold, 화면에서 잰 값).
const BIG_TOP_INSET: f32 = 8.0;
const BIG_BOTTOM_INSET: f32 = 10.0;

/// 아날로그 시계. 밝은 판(원본 Dock 2번째 칸): 흰 원판, 눈금, 검은 시·분침, 빨간 초침.
/// 어두운 판(원본 갤러리): 칸 색 원판에 가는 회색 테두리, 흰 시침·파란 분침, 눈금·초침 없음.
pub struct AnalogClock {
    pub dark: bool,
}

const MINUTE_BLUE: egui::Color32 = egui::Color32::from_rgb(40, 110, 230);

impl Widget for AnalogClock {
    fn ui(&mut self, _ui: &mut egui::Ui) {}

    fn dock_width(&self) -> f32 {
        1.0
    }

    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let st = now();
        let (c, rad) = (r.center(), r.height() * 0.4);
        let p = ui.painter();
        let hand = |turns: f32, len: f32, width: f32, color: egui::Color32| {
            let a = std::f32::consts::TAU * turns;
            p.line_segment([c, c + egui::vec2(a.sin(), -a.cos()) * rad * len], egui::Stroke::new(width, color));
        };
        let (h, m, s) = (st.wHour as f32 % 12.0, st.wMinute as f32, st.wSecond as f32);
        if self.dark {
            p.circle_stroke(c, rad, egui::Stroke::new(1.0, egui::Color32::from_gray(80)));
            hand((h + m / 60.0) / 12.0, 0.5, 1.8, egui::Color32::from_gray(235));
            hand((m + s / 60.0) / 60.0, 0.78, 1.4, MINUTE_BLUE);
            p.circle_filled(c, 1.8, MINUTE_BLUE);
            return;
        }
        p.circle_filled(c, rad, egui::Color32::WHITE);
        for i in 0..12 {
            let a = std::f32::consts::TAU * i as f32 / 12.0;
            let d = egui::vec2(a.sin(), -a.cos());
            p.line_segment([c + d * rad * 0.82, c + d * rad * 0.94], egui::Stroke::new(1.2, egui::Color32::from_gray(60)));
        }
        hand((h + m / 60.0) / 12.0, 0.5, 2.6, egui::Color32::from_gray(20));
        hand((m + s / 60.0) / 60.0, 0.75, 2.0, egui::Color32::from_gray(20));
        hand(s / 60.0, 0.82, 1.0, theme::RED);
        p.circle_filled(c, 2.2, theme::RED);
    }

    /// 밝은 판은 초침이 있어 매초, 어두운 판은 매분 깨운다.
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        let st = now();
        if self.dark {
            return Some(Duration::from_millis(60_000 - (st.wSecond as u64 * 1000 + st.wMilliseconds as u64).min(59_999) + 20));
        }
        Some(Duration::from_millis(1000 - st.wMilliseconds as u64 + 5))
    }
}

impl Widget for Clock {
    fn dock_width(&self) -> f32 {
        1.5
    }

    /// 원본 Dock 1번째 칸: 큰 시각 + 아래 작은 "요일, 날짜", 가운데 정렬.
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let st = now();
        let (time, _) = split_time(&local_time_text());
        let p = ui.painter();
        // 원본 실측(칸 높이 기준): 시각 가운데 40%, 날짜 가운데 72%.
        tabular(p, egui::pos2(r.center().x, r.min.y + r.height() * 0.40), Align2::CENTER_CENTER, &time, theme::bold(21.5), theme::LABEL);
        let date = date_text(&st, 0, Some(theme::tr("ddd, M월 d일", "ddd, MMM d")));
        tracked(p, egui::pos2(r.center().x, r.min.y + r.height() * 0.72), Align2::CENTER_CENTER, &date, theme::text(9.5), theme::DOCK_SECONDARY, -0.2);
    }

    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        time_date_icon(ui, r, &split_time(&local_time_text()).0);
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        let r = tile(ui, theme::TILE);
        let st = now();
        let p = ui.painter();
        // 줄을 위에서부터 차례로 쌓는다(고정 좌표면 오전/오후가 큰 시각에 붙었다). 24시간 형식이면 오전/오후 줄이 없다.
        // 요일·날짜는 자간을 약 4% 좁힌다(사용자 요청 "자간 좁게").
        let mut y = r.min.y + 15.0;
        let weekday = tracked(p, egui::pos2(r.min.x + 16.0, y), Align2::LEFT_TOP, &date_text(&st, 0, Some("dddd")), theme::bold(13.0), theme::RED, -0.5);
        y = weekday.max.y + LINE_GAP;
        let (time, ampm) = split_time(&local_time_text());
        if !ampm.is_empty() {
            let line = p.text(egui::pos2(r.min.x + 16.0, y), Align2::LEFT_TOP, ampm, theme::text(12.0), theme::SECONDARY);
            y = line.max.y + AMPM_TO_TIME;
        }
        // 큰 숫자는 줄 높이 안에 위 여백이 있어서, 그만큼 끌어올려 눈에 보이는 간격을 다른 줄과 맞춘다.
        let big = tabular(p, egui::pos2(r.min.x + 14.0, y - BIG_TOP_INSET), Align2::LEFT_TOP, &time, theme::bold(44.0), theme::LABEL);
        // DATE_MONTHDAY는 이 PC에서 빈 문자열을 돌려줘서 형식을 직접 준다.
        let date = date_text(&st, 0, Some(theme::tr("M월 d일", "MMMM d")));
        tracked(p, egui::pos2(r.min.x + 16.0, big.max.y - BIG_BOTTOM_INSET + LINE_GAP), Align2::LEFT_TOP, &date, theme::text(14.0), theme::SECONDARY, -0.6);
    }

    /// 다음 분이 바뀌는 순간. 접혀 있어도 알약의 시각 표시가 이걸로 갱신된다.
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        let st = now();
        let into_minute = st.wSecond as u64 * 1000 + st.wMilliseconds as u64;
        Some(Duration::from_millis(60_000 - into_minute.min(59_999) + 20))
    }
}

#[cfg(test)]
mod tests {
    use super::split_time;

    #[test]
    fn splits_ampm_from_digits_in_any_order() {
        assert_eq!(split_time("오후 3:42"), ("3:42".into(), "오후".into()));
        assert_eq!(split_time("3:42 PM"), ("3:42".into(), "PM".into()));
        assert_eq!(split_time("15:42"), ("15:42".into(), "".into()));
    }
}
