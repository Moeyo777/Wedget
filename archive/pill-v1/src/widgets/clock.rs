//! 시계·날짜. 시각·날짜 형식은 Windows 사용자 설정(지역·12/24시간)을 따른다.
use super::{Widget, tabular, tile, tracked};
use crate::theme;
use eframe::egui::{self, Align2};
use std::time::Duration;
use windows_sys::Win32::{
    Foundation::SYSTEMTIME,
    Globalization::{GetDateFormatEx, GetTimeFormatEx, TIME_NOSECONDS},
    System::SystemInformation::GetLocalTime,
};

pub struct Clock;

fn now() -> SYSTEMTIME {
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

fn date_text(st: &SYSTEMTIME, flags: u32, format: Option<&str>) -> String {
    let fmt: Option<Vec<u16>> = format.map(|f| f.encode_utf16().chain([0]).collect());
    let fmt_ptr = fmt.as_ref().map_or(std::ptr::null(), |f| f.as_ptr());
    let mut buf = [0u16; 64];
    let n = unsafe { GetDateFormatEx(std::ptr::null(), flags, st, fmt_ptr, buf.as_mut_ptr(), 64, std::ptr::null()) };
    utf16(&buf, n)
}

/// 숫자가 든 토막(시각)과 나머지(오전·오후 표시)로 나눈다.
fn split_time(s: &str) -> (String, String) {
    let (digits, rest): (Vec<&str>, Vec<&str>) = s.split_whitespace().partition(|t| t.chars().any(|c| c.is_ascii_digit()));
    (digits.join(" "), rest.join(" "))
}

/// 시계 칸의 줄 사이 간격(눈에 보이는 글자 사이).
const LINE_GAP: f32 = 5.0;
const AMPM_TO_TIME: f32 = 4.0;
/// 44pt 숫자 줄 상자의 위·아래 빈 공간(Pretendard SemiBold, 화면에서 잰 값).
const BIG_TOP_INSET: f32 = 8.0;
const BIG_BOTTOM_INSET: f32 = 10.0;

impl Widget for Clock {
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
