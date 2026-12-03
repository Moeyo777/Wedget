//! 원본 갤러리의 날씨 칸 모양들. 값은 weather.rs의 작업 스레드 하나(Open-Meteo 한 번 요청)에서 나눠 쓴다.
use super::clock::{date_text, now as local_now, split_time};
use super::datetime::days_in_month;
use super::tabular;
use super::weather::{Now, View, deg, describe, weekday_name};
use crate::theme;
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Stroke, pos2, vec2};

const DIM: Color32 = Color32::from_gray(110);
const SUN_ORANGE: Color32 = Color32::from_rgb(232, 150, 52);
const TODAY_BLUE: Color32 = Color32::from_rgb(40, 110, 230);

pub fn width(v: View) -> f32 {
    match v {
        View::Today3 => 2.75,
        View::Small => 1.45,
        View::Status => 1.5,
        View::Hourly => 4.3,
        View::Days => 2.9,
        View::Details => 3.4,
        View::Wind => 3.4,
        View::Sun => 3.5,
        View::DateWeather => 2.3,
        View::Week => 3.6,
    }
}

fn at(r: Rect, x: f32, y: f32) -> Pos2 {
    pos2(r.min.x + x * r.height(), r.min.y + y * r.height())
}

/// 칸 오른쪽 끝에서 `x`(칸 높이 비율) 안쪽.
fn from_right(r: Rect, x: f32, y: f32) -> Pos2 {
    pos2(r.max.x - x * r.height(), r.min.y + y * r.height())
}

fn symbol(code: i64, is_day: bool) -> &'static str {
    describe(code, is_day).0
}

/// 기호 + 기온을 한 덩어리로 `anchor` 기준에 그린다.
fn symbol_temp(p: &egui::Painter, anchor: Pos2, align: Align2, sym: &str, sym_size: f32, temp: &str, temp_size: f32) {
    let sw = p.layout_no_wrap(sym.to_owned(), theme::text(sym_size), theme::LABEL).size().x;
    let tw = p.layout_no_wrap(temp.to_owned(), theme::bold(temp_size), theme::LABEL).size().x;
    let gap = temp_size * 0.25;
    let rect = align.anchor_size(anchor, vec2(sw + gap + tw, temp_size));
    p.text(pos2(rect.min.x, anchor.y), Align2::LEFT_CENTER, sym, theme::text(sym_size), theme::DOCK_SECONDARY);
    tabular(p, pos2(rect.min.x + sw + gap, anchor.y), Align2::LEFT_CENTER, temp, theme::bold(temp_size), theme::LABEL);
}

/// 날씨 칸 공통: 값이 아직 없으면 가운데 "—°".
pub fn draw(v: View, ui: &egui::Ui, r: Rect, now: Option<&Now>, place: Option<&str>) {
    let p = ui.painter();
    let Some(n) = now else {
        p.text(r.center(), Align2::CENTER_CENTER, "—°", theme::bold(18.0), theme::DOCK_SECONDARY);
        return;
    };
    match v {
        View::Today3 => {}
        View::Small => symbol_temp(p, r.center(), Align2::CENTER_CENTER, symbol(n.code, n.is_day), 15.0, &deg(n.temp), 21.0),
        View::Status => {
            p.text(at(r, width(v) / 2.0, 0.38), Align2::CENTER_CENTER, symbol(n.code, n.is_day), theme::text(26.0), theme::DOCK_SECONDARY);
            let label = format!("{}, {}", describe(n.code, n.is_day).1, deg(n.temp));
            p.text(at(r, width(v) / 2.0, 0.8), Align2::CENTER_CENTER, label, theme::bold(9.0), theme::LABEL);
        }
        View::Hourly => {
            let cols = n.hours.len().min(7);
            let span = r.width() - 0.7 * r.height();
            for (i, h) in n.hours.iter().take(cols).enumerate() {
                let x = r.min.x + 0.35 * r.height() + span * i as f32 / 6.0;
                let (label, color, font) = if i == 0 { (theme::tr("지금", "Now").to_owned(), theme::LABEL, theme::bold(7.5)) } else { (format!("{:02}", h.hour), theme::DOCK_SECONDARY, theme::text(7.5)) };
                p.text(pos2(x, at(r, 0.0, 0.2).y), Align2::CENTER_CENTER, label, font, color);
                p.text(pos2(x, at(r, 0.0, 0.47).y), Align2::CENTER_CENTER, symbol(h.code, h.is_day), theme::text(13.0), theme::DOCK_SECONDARY);
                tabular(p, pos2(x, at(r, 0.0, 0.77).y), Align2::CENTER_CENTER, &deg(h.temp), theme::bold(9.0), theme::LABEL);
            }
        }
        View::Days => {
            let names = [theme::tr("오늘", "Today"), theme::tr("내일", "Tomorrow")];
            let col_w = r.width() / 4.0;
            for (i, d) in n.days.iter().take(4).enumerate() {
                let x = r.min.x + col_w * (i as f32 + 0.5);
                if i > 0 {
                    p.vline(r.min.x + col_w * i as f32, at(r, 0.0, 0.2).y..=at(r, 0.0, 0.8).y, Stroke::new(1.0, theme::DOCK_CONTROL));
                }
                let label = names.get(i).copied().unwrap_or_else(|| weekday_name(d.weekday));
                p.text(pos2(x, at(r, 0.0, 0.2).y), Align2::CENTER_CENTER, label, theme::text(7.5), DIM);
                p.text(pos2(x, at(r, 0.0, 0.47).y), Align2::CENTER_CENTER, symbol(d.code, true), theme::text(13.0), theme::DOCK_SECONDARY);
                tabular(p, pos2(x, at(r, 0.0, 0.77).y), Align2::CENTER_CENTER, &deg(d.high), theme::bold(9.0), theme::LABEL);
            }
        }
        View::Details => {
            let name = place.unwrap_or(theme::tr("현재 위치", "Location"));
            p.text(at(r, 0.25, 0.34), Align2::LEFT_CENTER, super::fit(p, name, theme::bold(10.0), r.width() * 0.45), theme::bold(10.0), theme::LABEL);
            let y = at(r, 0.0, 0.66).y;
            let mut x = r.min.x + 0.25 * r.height();
            wind_icon(p, pos2(x + 5.0, y), DIM);
            x = p.text(pos2(x + 13.0, y), Align2::LEFT_CENTER, format!("{:.0} km/h", n.wind.0), theme::text(8.5), DIM).max.x + 10.0;
            drop_icon(p, pos2(x + 3.0, y), 1.0, DIM);
            p.text(pos2(x + 10.0, y), Align2::LEFT_CENTER, format!("{:.0} mm", n.precip), theme::text(8.5), DIM);
            symbol_temp(p, from_right(r, 0.25, 0.5), Align2::RIGHT_CENTER, symbol(n.code, n.is_day), 18.0, &deg(n.temp), 24.0);
        }
        View::Wind => {
            compass(p, at(r, 0.55, 0.5), r.height() * 0.4, n.wind.1);
            tabular(p, at(r, 1.15, 0.3), Align2::LEFT_CENTER, &format!("{:.0} km/h", n.wind.0), theme::bold(16.0), theme::LABEL);
            p.text(at(r, 1.15, 0.58), Align2::LEFT_CENTER, wind_name(n.wind.1), theme::text(9.0), theme::DOCK_SECONDARY);
            p.text(at(r, 1.15, 0.8), Align2::LEFT_CENTER, format!("{} {:.0} km/h", theme::tr("돌풍", "Gusts"), n.wind.2), theme::text(8.5), DIM);
        }
        View::Sun => sun_arc(p, r, n.sun),
        View::DateWeather => {
            let st = local_now();
            let cx = width(v) / 2.0;
            p.text(at(r, cx, 0.34), Align2::CENTER_CENTER, date_text(&st, 0, Some(theme::tr("M월 d일 dddd", "MMM d, dddd"))), theme::bold(9.5), theme::LABEL);
            let time = split_time(&super::clock::local_time_text()).0;
            let line = format!("{time}  ");
            let tw = p.layout_no_wrap(line.clone(), theme::bold(10.5), theme::LABEL).size().x;
            let sw = p.layout_no_wrap(format!("{}{}", symbol(n.code, n.is_day), deg(n.temp)), theme::bold(10.5), theme::LABEL).size().x + 3.0;
            let x0 = at(r, cx, 0.0).x - (tw + sw) / 2.0;
            let y = at(r, 0.0, 0.66).y;
            tabular(p, pos2(x0, y), Align2::LEFT_CENTER, &time, theme::bold(10.5), theme::DOCK_SECONDARY);
            symbol_temp(p, pos2(x0 + tw, y), Align2::LEFT_CENTER, symbol(n.code, n.is_day), 11.0, &deg(n.temp), 10.5);
        }
        View::Week => week_strip(p, r, n),
    }
}

/// 왼쪽 줄 아이콘(정사각형): 모양마다 대표 값 하나.
pub fn icon(v: View, ui: &egui::Ui, r: Rect, now: Option<&Now>) {
    let p = ui.painter();
    let Some(n) = now else {
        p.text(r.center(), Align2::CENTER_CENTER, "—°", theme::bold(16.0), theme::DOCK_SECONDARY);
        return;
    };
    match v {
        View::Wind => {
            compass(p, at(r, 0.5, 0.4), r.height() * 0.28, n.wind.1);
            tabular(p, at(r, 0.5, 0.84), Align2::CENTER_CENTER, &format!("{:.0} km/h", n.wind.0), theme::bold(8.0), theme::LABEL);
        }
        View::Sun => {
            let Some((rise, set)) = n.sun else {
                p.text(r.center(), Align2::CENTER_CENTER, "—", theme::bold(14.0), theme::DOCK_SECONDARY);
                return;
            };
            // 다음에 오는 쪽(낮이면 해 지는 시각, 아니면 해 뜨는 시각).
            let st = local_now();
            let m = st.wHour as u32 * 60 + st.wMinute as u32;
            sun_icon(p, at(r, 0.5, 0.36));
            tabular(p, at(r, 0.5, 0.7), Align2::CENTER_CENTER, &hm(if (rise..set).contains(&m) { set } else { rise }), theme::bold(13.0), theme::LABEL);
        }
        View::Week => {
            // "날짜"(요일 + 큰 날짜 숫자)와 달라 보이게: 달 + 오늘부터 이레 점 줄(오늘 파랑) + 지금 날씨.
            let st = local_now();
            p.text(at(r, 0.5, 0.24), Align2::CENTER_CENTER, date_text(&st, 0, Some(theme::tr("M월", "MMM"))), theme::bold(9.0), theme::LABEL);
            let step = r.width() * 0.78 / 6.0;
            for i in 0..7 {
                let c = pos2(r.center().x + (i as f32 - 3.0) * step, at(r, 0.0, 0.5).y);
                p.circle_filled(c, if i == 0 { 2.8 } else { 2.0 }, if i == 0 { TODAY_BLUE } else { theme::DOCK_SECONDARY });
            }
            symbol_temp(p, at(r, 0.5, 0.78), Align2::CENTER_CENTER, symbol(n.code, n.is_day), 9.0, &deg(n.temp), 9.0);
        }
        View::DateWeather => {
            let st = local_now();
            p.text(at(r, 0.5, 0.22), Align2::CENTER_CENTER, weekday_name(st.wDayOfWeek as u32), theme::bold(8.5), theme::RED);
            tabular(p, at(r, 0.5, 0.5), Align2::CENTER_CENTER, &st.wDay.to_string(), theme::bold(18.0), theme::LABEL);
            symbol_temp(p, at(r, 0.5, 0.8), Align2::CENTER_CENTER, symbol(n.code, n.is_day), 9.0, &deg(n.temp), 9.0);
        }
        // 날씨 모양마다 아이콘이 같은 "기호 + 기온"이면 고르기에서 구별이 안 돼서, 각자 열면 보이는 대표 값을 하나씩.
        View::Status => {
            p.text(at(r, 0.5, 0.36), Align2::CENTER_CENTER, symbol(n.code, n.is_day), theme::text(19.0), theme::DOCK_SECONDARY);
            // "Partly cloudy"처럼 긴 설명은 7.5까지 줄이고, 그래도 넘치면 말줄임.
            let (text, max_w) = (describe(n.code, n.is_day).1, r.width() * 0.88);
            let w = p.layout_no_wrap(text.to_owned(), theme::bold(9.0), theme::LABEL).size().x;
            let font = theme::bold((9.0 * (max_w / w.max(1.0)).min(1.0)).max(7.5));
            let word = super::fit(p, text, font.clone(), max_w);
            p.text(at(r, 0.5, 0.75), Align2::CENTER_CENTER, word, font, theme::LABEL);
        }
        View::Hourly if !n.hours.is_empty() => {
            // 지금부터 세 시간: 작은 기호 + 기온 세 줄.
            let col = r.width() * 0.9 / 3.0;
            // "-14°"처럼 넓은 값이면 글자를 줄여 옆 칸과 붙지 않게.
            let widest = n.hours.iter().take(3).map(|h| p.layout_no_wrap(deg(h.temp), theme::bold(8.5), theme::LABEL).size().x).fold(0.0, f32::max);
            let size = 8.5 * (col * 0.92 / widest.max(1.0)).min(1.0);
            for (i, h) in n.hours.iter().take(3).enumerate() {
                let x = r.center().x + (i as f32 - 1.0) * col;
                p.text(pos2(x, at(r, 0.0, 0.4).y), Align2::CENTER_CENTER, symbol(h.code, h.is_day), theme::text(12.0), theme::DOCK_SECONDARY);
                tabular(p, pos2(x, at(r, 0.0, 0.7).y), Align2::CENTER_CENTER, &deg(h.temp), theme::bold(size), theme::LABEL);
            }
        }
        View::Days if n.days.len() > 1 => {
            let d = &n.days[1];
            p.text(at(r, 0.5, 0.22), Align2::CENTER_CENTER, theme::tr("내일", "Tomorrow"), theme::bold(8.5), theme::LABEL);
            p.text(at(r, 0.5, 0.5), Align2::CENTER_CENTER, symbol(d.code, true), theme::text(15.0), theme::DOCK_SECONDARY);
            tabular(p, at(r, 0.5, 0.8), Align2::CENTER_CENTER, &deg(d.high), theme::bold(11.0), theme::LABEL);
        }
        View::Details => {
            drop_icon(p, at(r, 0.5, 0.36), 2.2, TODAY_BLUE);
            tabular(p, at(r, 0.5, 0.74), Align2::CENTER_CENTER, &format!("{:.0} mm", n.precip), theme::bold(12.0), theme::LABEL);
        }
        _ => {
            p.text(at(r, 0.5, 0.33), Align2::CENTER_CENTER, symbol(n.code, n.is_day), theme::text(17.0), theme::DOCK_SECONDARY);
            tabular(p, at(r, 0.5, 0.7), Align2::CENTER_CENTER, &deg(n.temp), theme::bold(16.0), theme::LABEL);
        }
    }
}

/// 8방위 이름(바람이 불어오는 쪽).
fn wind_name(from_deg: f64) -> &'static str {
    const KO: [&str; 8] = ["북풍", "북동풍", "동풍", "남동풍", "남풍", "남서풍", "서풍", "북서풍"];
    const EN: [&str; 8] = ["N wind", "NE wind", "E wind", "SE wind", "S wind", "SW wind", "W wind", "NW wind"];
    let i = ((from_deg.rem_euclid(360.0) + 22.5) / 45.0) as usize % 8;
    if theme::tr("ko", "en") == "ko" { KO[i] } else { EN[i] }
}

/// 나침반: 테두리 원, 눈금, N·E·S·W, 바람이 불어가는 쪽을 가리키는 화살.
fn compass(p: &egui::Painter, c: Pos2, rad: f32, from_deg: f64) {
    p.circle_stroke(c, rad, Stroke::new(1.0, Color32::from_gray(90)));
    for i in 0..16 {
        let a = std::f32::consts::TAU * i as f32 / 16.0;
        let d = vec2(a.sin(), -a.cos());
        let inner = if i % 4 == 0 { 0.8 } else { 0.88 };
        p.line_segment([c + d * rad * inner, c + d * rad * 0.97], Stroke::new(0.8, Color32::from_gray(90)));
    }
    for (i, l) in ["N", "E", "S", "W"].iter().enumerate() {
        let a = std::f32::consts::TAU * i as f32 / 4.0;
        p.text(c + vec2(a.sin(), -a.cos()) * rad * 0.62, Align2::CENTER_CENTER, *l, theme::bold(6.0), if i == 0 { theme::LABEL } else { theme::DOCK_SECONDARY });
    }
    let a = ((from_deg + 180.0) as f32).to_radians();
    let d = vec2(a.sin(), -a.cos());
    let side = vec2(-d.y, d.x);
    let tip = c + d * rad * 0.42;
    let pts = vec![tip, c - d * rad * 0.18 + side * rad * 0.16, c - d * rad * 0.05, c - d * rad * 0.18 - side * rad * 0.16];
    p.add(egui::Shape::convex_polygon(pts, theme::LABEL, Stroke::NONE));
}

fn wind_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    for (dy, w) in [(-3.0, 8.0), (0.0, 10.0), (3.0, 6.0)] {
        p.hline((c.x - 5.0)..=(c.x - 5.0 + w), c.y + dy, Stroke::new(1.1, color));
    }
}

/// 물방울. `s`는 배율(글 줄 안에서 1, 아이콘에서 크게).
fn drop_icon(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    p.circle_filled(c + vec2(0.0, 1.5) * s, 2.6 * s, color);
    p.add(egui::Shape::convex_polygon(vec![c + vec2(0.0, -4.0) * s, c + vec2(2.4, 0.6) * s, c + vec2(-2.4, 0.6) * s], color, Stroke::NONE));
}

/// 해 뜨는·지는 모양: 반원 + 지평선 + 위/아래 화살 대신 작은 빛줄기.
fn sun_icon(p: &egui::Painter, c: Pos2) {
    // 지평선 위 반원(칸이 반투명이라 덮어 가리지 않고 반원을 직접 그린다).
    let half: Vec<Pos2> = (0..=12).map(|i| c + 4.0 * vec2((std::f32::consts::PI * i as f32 / 12.0).cos(), -(std::f32::consts::PI * i as f32 / 12.0).sin())).collect();
    p.add(egui::Shape::convex_polygon(half, SUN_ORANGE, Stroke::NONE));
    p.hline((c.x - 6.5)..=(c.x + 6.5), c.y + 0.5, Stroke::new(1.2, SUN_ORANGE));
    for a in [-0.9f32, 0.0, 0.9] {
        let d = vec2(a.sin(), -a.cos());
        p.line_segment([c + d * 5.5, c + d * 7.5], Stroke::new(1.0, SUN_ORANGE));
    }
}

/// "6:12" (자정부터 분).
fn hm(minutes: u32) -> String {
    format!("{}:{:02}", minutes / 60, minutes % 60)
}

/// 해의 길: 위로 볼록한 곡선, 해가 지나온 부분은 주황, 남은 부분은 회색. 아래 양 끝에 해 뜨는·지는 시각.
fn sun_arc(p: &egui::Painter, r: Rect, sun: Option<(u32, u32)>) {
    let Some((rise, set)) = sun else {
        p.text(r.center(), Align2::CENTER_CENTER, "—", theme::bold(14.0), theme::DOCK_SECONDARY);
        return;
    };
    let st = local_now();
    let now = st.wHour as u32 * 60 + st.wMinute as u32;
    let frac = if set > rise { (now.saturating_sub(rise) as f32 / (set - rise) as f32).clamp(0.0, 1.0) } else { 0.0 };
    let (x0, x1) = (r.min.x + 0.15 * r.height(), r.max.x - 0.15 * r.height());
    let (base, peak) = (at(r, 0.0, 0.42).y, at(r, 0.0, 0.2).y);
    let point = |t: f32| pos2(x0 + (x1 - x0) * t, base - (base - peak) * 4.0 * t * (1.0 - t));
    let n = 48;
    for i in 0..n {
        let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let color = if t1 <= frac { SUN_ORANGE.lerp_to_gamma(Color32::from_rgb(240, 200, 90), t0) } else { Color32::from_gray(110) };
        p.line_segment([point(t0), point(t1)], Stroke::new(1.6, color));
    }
    let y = at(r, 0.0, 0.8).y;
    sun_icon(p, pos2(r.min.x + 0.28 * r.height(), y));
    tabular(p, pos2(r.min.x + 0.48 * r.height(), y), Align2::LEFT_CENTER, &hm(rise), theme::bold(9.0), theme::LABEL);
    sun_icon(p, pos2(r.max.x - 0.28 * r.height(), y));
    tabular(p, pos2(r.max.x - 0.48 * r.height(), y), Align2::RIGHT_CENTER, &hm(set), theme::bold(9.0), theme::LABEL);
}

/// 이번 주: 위에 달 이름·지금 날씨, 아래 오늘부터 이레(오늘 = 파란 칸).
fn week_strip(p: &egui::Painter, r: Rect, n: &Now) {
    let st = local_now();
    p.text(at(r, 0.2, 0.2), Align2::LEFT_CENTER, date_text(&st, 0, Some(theme::tr("M월", "MMMM"))), theme::bold(8.0), theme::LABEL);
    symbol_temp(p, from_right(r, 0.2, 0.2), Align2::RIGHT_CENTER, symbol(n.code, n.is_day), 10.0, &deg(n.temp), 8.5);
    let (gap, top, bottom) = (0.06 * r.height(), at(r, 0.0, 0.36).y, r.max.y - 0.1 * r.height());
    let inner = r.width() - 0.4 * r.height();
    let cell_w = (inner - 6.0 * gap) / 7.0;
    let (mut y, mut m, mut d) = (st.wYear as u32, st.wMonth as u32, st.wDay as u32);
    for i in 0..7 {
        let cell = Rect::from_min_size(pos2(r.min.x + 0.2 * r.height() + i as f32 * (cell_w + gap), top), vec2(cell_w, bottom - top));
        let today = i == 0;
        p.rect_filled(cell, 5.0, if today { TODAY_BLUE } else { Color32::from_gray(56) });
        let wd = (st.wDayOfWeek as u32 + i as u32) % 7;
        p.text(pos2(cell.center().x, cell.min.y + cell.height() * 0.28), Align2::CENTER_CENTER, weekday_name(wd), theme::text(7.0), if today { theme::LABEL } else { theme::DOCK_SECONDARY });
        tabular(p, pos2(cell.center().x, cell.min.y + cell.height() * 0.68), Align2::CENTER_CENTER, &d.to_string(), theme::bold(11.0), theme::LABEL);
        d += 1;
        if d > days_in_month(y, m) {
            (d, m) = (1, m + 1);
            if m > 12 {
                (m, y) = (1, y + 1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{hm, wind_name};

    #[test]
    fn names_wind_from_direction_and_formats_sun_times() {
        let ko = crate::theme::tr("ko", "en") == "ko";
        assert_eq!(wind_name(225.0), if ko { "남서풍" } else { "SW wind" });
        assert_eq!(wind_name(359.0), if ko { "북풍" } else { "N wind" });
        assert_eq!(hm(6 * 60 + 12), "6:12");
        assert_eq!(hm(20 * 60 + 18), "20:18");
    }
}
