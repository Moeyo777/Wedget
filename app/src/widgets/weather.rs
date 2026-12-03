//! 날씨(지도 전제 6, research/0006): Open-Meteo, 도시 이름으로 찾기(위치 권한 없음, API 키 없음), 30분마다.
//! 통신은 작업 스레드 하나에서만 하고, 실패하면 마지막 값을 흐리게 보인다. 출처 표기는 칸 아래.
use super::{Widget, at, fit, tabular, tile};
use crate::config::{self, City};
use crate::theme;
use eframe::egui::{self, Align2, Color32, Rect, pos2, vec2};
use serde_json::Value;
use std::sync::{
    Arc, Mutex, OnceLock,
    mpsc::{Receiver, RecvTimeoutError, Sender, channel},
};
use std::time::Duration;
use windows::{Foundation::Uri, Web::Http::HttpClient, core::HSTRING};

const REFRESH: Duration = Duration::from_secs(30 * 60);
const HTTP_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_BODY: usize = 64 * 1024;
const MAX_CITY_NAME: usize = 100;
const DAY: Color32 = Color32::from_rgb(38, 104, 196);
const NIGHT: Color32 = Color32::from_rgb(24, 38, 72);

#[derive(Clone, Debug, PartialEq, Default)]
pub(super) struct Now {
    pub(super) temp: f64,
    pub(super) code: i64,
    pub(super) is_day: bool,
    pub(super) high: f64,
    pub(super) low: f64,
    /// 오늘부터 나흘(0 = 오늘).
    pub(super) days: Vec<Day>,
    /// 이번 시각부터 여덟 시간.
    pub(super) hours: Vec<Hour>,
    /// 바람(km/h), 바람이 불어오는 방향(도, 0 = 북), 돌풍(km/h).
    pub(super) wind: (f64, f64, f64),
    /// 지금 강수량(mm).
    pub(super) precip: f64,
    /// 오늘 해 뜨는·지는 시각(자정부터 분).
    pub(super) sun: Option<(u32, u32)>,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Day {
    /// 0 = 일요일.
    pub(super) weekday: u32,
    pub(super) code: i64,
    pub(super) high: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Hour {
    pub(super) hour: u32,
    pub(super) code: i64,
    pub(super) temp: f64,
    pub(super) is_day: bool,
}

/// "2026-12-02T07:31" → 자정부터 분.
fn minutes_of(t: &str) -> Option<u32> {
    let (h, m) = t.split_once('T')?.1.split_once(':')?;
    Some(h.parse::<u32>().ok()? * 60 + m.get(..2)?.parse::<u32>().ok()?)
}

/// "2026-12-02" → 요일(0 = 일요일). Sakamoto 공식.
fn weekday(date: &str) -> Option<u32> {
    let mut it = date.splitn(3, '-').map(|s| s.parse::<u32>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    const T: [u32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if m < 3 { y - 1 } else { y };
    Some((y + y / 4 - y / 100 + y / 400 + T[m as usize - 1] + d) % 7)
}

pub(super) fn weekday_name(w: u32) -> &'static str {
    let names = if theme::tr("ko", "en") == "ko" { ["일", "월", "화", "수", "목", "금", "토"] } else { ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"] };
    names[w as usize % 7]
}

#[derive(Default)]
struct Shared {
    now: Option<Now>,
    failed: bool,
    searching: bool,
    /// 찾기 결과: Some(Ok(도시)) 또는 Some(Err(())) = 못 찾음. UI가 꺼내 설정에 저장한다.
    found: Option<Result<City, ()>>,
    /// 지금 보이는 날씨의 장소 이름("현재 위치" 또는 도시).
    place: Option<String>,
    /// 위치 자동인데 위치를 얻지 못했다(꺼짐·거부·시간 초과).
    location_failed: bool,
}

enum Msg {
    Search(String),
    Use(City),
    /// 위치 자동 켜기·끄기.
    Auto(bool),
}

pub struct Weather {
    city: Option<City>,
    auto: bool,
    shared: Arc<Mutex<Shared>>,
    ctx: Arc<OnceLock<egui::Context>>,
    tx: Sender<Msg>,
    editing: bool,
    input: String,
    not_found: bool,
    view: View,
}

/// Dock 날씨 칸 모양(원본 갤러리의 날씨 칸들, weather_views.rs).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    /// 원본 Dock(dock-reference.png): 큰 기온 + "오늘" + 사흘.
    Today3,
    Small,
    Status,
    Hourly,
    Days,
    Details,
    Wind,
    Sun,
    DateWeather,
    Week,
}

impl Weather {
    /// 날씨 칸이 여럿이어도 작업 스레드(위치·요청)는 하나만 띄워 같은 값을 나눠 쓴다.
    pub fn spawn(city: Option<City>, auto: bool) -> Self {
        type Hub = (Arc<Mutex<Shared>>, Arc<OnceLock<egui::Context>>, Sender<Msg>);
        static HUB: OnceLock<Hub> = OnceLock::new();
        let (shared, ctx, tx) = HUB
            .get_or_init(|| {
                let (tx, rx) = channel();
                let shared = Arc::new(Mutex::new(Shared::default()));
                let ctx = Arc::new(OnceLock::new());
                let (s, c, start) = (shared.clone(), ctx.clone(), city.clone());
                std::thread::Builder::new().name("weather".into()).spawn(move || worker(start, auto, &s, &c, rx)).ok();
                (shared, ctx, tx)
            })
            .clone();
        Self { editing: city.is_none() && !auto, city, auto, shared, ctx, tx, input: String::new(), not_found: false, view: View::Today3 }
    }

    pub fn with_view(self, view: View) -> Self {
        Self { view, ..self }
    }

    fn set_auto(&mut self, on: bool) {
        self.auto = on;
        let mut cfg = config::load();
        cfg.auto_location = on;
        let _ = config::save(&cfg); // shortcut: 저장 실패는 다음 실행 때 되돌아가는 것으로 끝난다, 로그 모듈이 생기면 남긴다.
        let _ = self.tx.send(Msg::Auto(on));
    }
}

fn get(url: &str) -> windows::core::Result<String> {
    // 자동 압축 해제를 끈다: 켠 채로는 이 PC에서 0x80072F8F(내용 디코딩 실패)로 실패했다. 응답이 수백 바이트라 압축이 필요 없다.
    let filter = windows::Web::Http::Filters::HttpBaseProtocolFilter::new()?;
    filter.SetAutomaticDecompression(false)?;
    let client = HttpClient::Create(&filter)?;
    let op = client.GetStringAsync(&Uri::CreateUri(&HSTRING::from(url))?)?;
    // 서버가 응답을 끌면 작업 스레드가 영영 묶이지 않게 15초에서 끊는다(요청 중에만 0.1초마다 확인).
    let started = std::time::Instant::now();
    while op.Status()?.0 == 0 { // AsyncStatus::Started (windows_future는 다시 내보내지 않는다)
        if started.elapsed() > HTTP_TIMEOUT {
            let _ = op.Cancel();
            return Err(windows::core::Error::empty());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let body = op.GetResults()?.to_string();
    // 날씨 응답은 1KB 안팎이다. 비정상적으로 크면 버린다.
    if body.len() > MAX_BODY {
        return Err(windows::core::Error::empty());
    }
    Ok(body)
}

fn lang() -> &'static str {
    theme::tr("ko", "en")
}

/// Open-Meteo 지오코딩은 한글 도시 이름을 못 찾거나(서울) 엉뚱한 곳을 준다(부산 → 위도 37). 실측(2026-12-01)으로
/// 영문 이름이 한국의 정확한 위치로 찾아지는 도시만 바꿔 찾는다. 결과 이름은 language=ko라 한국어로 나온다.
fn english_name(input: &str) -> Option<&'static str> {
    const KOREAN_CITIES: [(&str, &str); 17] = [
        ("서울", "Seoul"), ("부산", "Busan"), ("인천", "Incheon"), ("대구", "Daegu"), ("대전", "Daejeon"),
        ("광주", "Gwangju"), ("울산", "Ulsan"), ("세종", "Sejong"), ("수원", "Suwon"), ("제주", "Jeju"),
        ("창원", "Changwon"), ("청주", "Cheongju"), ("전주", "Jeonju"), ("포항", "Pohang"), ("춘천", "Chuncheon"),
        ("강릉", "Gangneung"), ("성남", "Seongnam"),
    ];
    let mut name = input.trim();
    for suffix in ["특별자치시", "특별자치도", "특별시", "광역시", "시"] {
        if let Some(stripped) = name.strip_suffix(suffix).filter(|s| !s.is_empty()) {
            name = stripped;
            break;
        }
    }
    KOREAN_CITIES.iter().find(|(ko, _)| *ko == name).map(|(_, en)| *en)
}

fn search(name: &str) -> Option<City> {
    let name = english_name(name).unwrap_or(name.trim());
    let q = Uri::EscapeComponent(&HSTRING::from(name)).ok()?;
    let url = format!("https://geocoding-api.open-meteo.com/v1/search?name={q}&count=1&language={}&format=json", lang());
    parse_city(&get(&url).ok()?)
}

fn parse_city(json: &str) -> Option<City> {
    let v: Value = serde_json::from_str(json).ok()?;
    let r = v.get("results")?.get(0)?;
    let (latitude, longitude) = (r.get("latitude")?.as_f64()?, r.get("longitude")?.as_f64()?);
    // 응답을 그대로 믿지 않는다: 설정 파일에 저장되므로 이름 길이와 좌표 범위를 확인한다.
    if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
        return None;
    }
    let name: String = r.get("name")?.as_str()?.chars().take(MAX_CITY_NAME).collect();
    Some(City { name, latitude, longitude })
}

fn forecast(c: &City) -> Option<Now> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.4}&longitude={:.4}&current=temperature_2m,weather_code,is_day,precipitation,wind_speed_10m,wind_direction_10m,wind_gusts_10m&hourly=temperature_2m,weather_code,is_day&forecast_hours=8&daily=temperature_2m_max,temperature_2m_min,weather_code,sunrise,sunset&timezone=auto&forecast_days=4",
        c.latitude, c.longitude
    );
    parse_now(&get(&url).ok()?)
}

fn parse_now(json: &str) -> Option<Now> {
    let v: Value = serde_json::from_str(json).ok()?;
    let cur = v.get("current")?;
    let daily = v.get("daily")?;
    Some(Now {
        temp: cur.get("temperature_2m")?.as_f64()?,
        code: cur.get("weather_code")?.as_i64()?,
        is_day: cur.get("is_day")?.as_i64()? == 1,
        high: daily.get("temperature_2m_max")?.get(0)?.as_f64()?,
        low: daily.get("temperature_2m_min")?.get(0)?.as_f64()?,
        days: (0..4)
            .map_while(|i| {
                Some(Day {
                    weekday: weekday(daily.get("time")?.get(i)?.as_str()?)?,
                    code: daily.get("weather_code")?.get(i)?.as_i64()?,
                    high: daily.get("temperature_2m_max")?.get(i)?.as_f64()?,
                })
            })
            .collect(),
        hours: v.get("hourly").map_or(vec![], |h| {
            (0..8)
                .map_while(|i| {
                    Some(Hour {
                        hour: minutes_of(h.get("time")?.get(i)?.as_str()?)? / 60,
                        code: h.get("weather_code")?.get(i)?.as_i64()?,
                        temp: h.get("temperature_2m")?.get(i)?.as_f64()?,
                        is_day: h.get("is_day")?.get(i)?.as_i64()? == 1,
                    })
                })
                .collect()
        }),
        wind: (
            cur.get("wind_speed_10m").and_then(Value::as_f64).unwrap_or(0.0),
            cur.get("wind_direction_10m").and_then(Value::as_f64).unwrap_or(0.0),
            cur.get("wind_gusts_10m").and_then(Value::as_f64).unwrap_or(0.0),
        ),
        precip: cur.get("precipitation").and_then(Value::as_f64).unwrap_or(0.0),
        sun: (|| Some((minutes_of(daily.get("sunrise")?.get(0)?.as_str()?)?, minutes_of(daily.get("sunset")?.get(0)?.as_str()?)?)))(),
    })
}

fn worker(mut city: Option<City>, mut auto: bool, shared: &Mutex<Shared>, ctx: &OnceLock<egui::Context>, rx: Receiver<Msg>) {
    let repaint = || {
        if let Some(c) = ctx.get() {
            c.request_repaint();
        }
    };
    let mut refresh_now = auto || city.is_some();
    let (mut wait, mut fails) = (REFRESH, 0u32);
    loop {
        if refresh_now {
            // 위치 자동이면 갱신할 때마다(30분) 한 번 위치를 묻고, 못 얻으면 저장된 도시로.
            let here = if auto { locate().ok() } else { None };
            let target = here
                .map(|(latitude, longitude)| City { name: theme::tr("현재 위치", "Current location").into(), latitude, longitude })
                .or_else(|| city.clone());
            shared.lock().unwrap().location_failed = auto && here.is_none();
            if let Some(c) = &target {
                let now = forecast(c);
                fails = if now.is_some() { 0 } else { fails.saturating_add(1) };
                wait = next_wait(fails);
                let mut sh = shared.lock().unwrap();
                sh.failed = now.is_none();
                sh.place = Some(c.name.clone());
                if now.is_some() {
                    sh.now = now;
                }
            } else {
                // 위치도 도시도 없으면 1분부터 늘려 가며 위치를 다시 묻는다(거부된 채면 30분마다만).
                fails = fails.saturating_add(1);
                wait = next_wait(fails);
            }
            repaint();
        }
        // 대기 중엔 잠들어 있다가 다음 갱신 시각이 되거나 도시가 바뀌면 깬다.
        refresh_now = true;
        match rx.recv_timeout(wait) {
            Ok(Msg::Search(name)) => {
                shared.lock().unwrap().searching = true;
                repaint();
                let found = search(&name);
                let mut sh = shared.lock().unwrap();
                sh.searching = false;
                sh.found = Some(found.ok_or(()));
                drop(sh);
                repaint();
                refresh_now = false; // UI가 결과를 저장하고 Use로 다시 알려 준다.
            }
            Ok(Msg::Use(c)) => {
                (city, auto) = (Some(c), false);
                shared.lock().unwrap().now = None;
            }
            Ok(Msg::Auto(on)) => {
                auto = on;
                shared.lock().unwrap().now = None;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// Windows 위치 서비스로 대략적인 위치를 한 번 얻는다(사용자 승인 2026-12-01). 꺼져 있거나 거부·시간 초과면 Err.
/// 좌표는 소수 둘째 자리(약 1km)로 줄여서만 쓰고, 정밀 좌표는 어디에도 남기지 않는다.
fn locate() -> Result<(f64, f64), String> {
    use windows::Devices::Geolocation::{GeolocationAccessStatus, Geolocator, PositionAccuracy};
    use windows::Foundation::TimeSpan;
    // 권한 창이 떠 있는 동안 작업 스레드가 영영 묶이지 않게 30초까지만 기다린다.
    let op = Geolocator::RequestAccessAsync().map_err(|e| format!("access 0x{:08X}", e.code().0))?;
    let started = std::time::Instant::now();
    while op.Status().map_err(|e| format!("access 0x{:08X}", e.code().0))?.0 == 0 {
        if started.elapsed() > Duration::from_secs(30) {
            let _ = op.Cancel();
            return Err("access timeout".into());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let access = op.GetResults().map_err(|e| format!("access 0x{:08X}", e.code().0))?;
    if access != GeolocationAccessStatus::Allowed {
        return Err(format!("access {}", access.0));
    }
    let g = Geolocator::new().map_err(|e| format!("new 0x{:08X}", e.code().0))?;
    let _ = g.SetDesiredAccuracy(PositionAccuracy::Default); // 낮은 정확도(와이파이·IP 수준)로 충분하다
    const TICKS_PER_SEC: i64 = 10_000_000;
    // 30분 안에 Windows가 얻어 둔 위치가 있으면 그것을 쓰고, 새로 잡을 때는 10초까지만 기다린다.
    let op = g
        .GetGeopositionAsyncWithAgeAndTimeout(TimeSpan { Duration: 30 * 60 * TICKS_PER_SEC }, TimeSpan { Duration: 10 * TICKS_PER_SEC })
        .map_err(|e| format!("get 0x{:08X}", e.code().0))?;
    let p = op.join().and_then(|pos| pos.Coordinate()?.Point()?.Position()).map_err(|e| format!("pos 0x{:08X}", e.code().0))?;
    Ok((round2(p.Latitude), round2(p.Longitude)))
}

fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

/// 연속 실패 횟수로 다음 요청까지: 성공(0)이면 30분, 실패하면 1분부터 두 배씩, 최대 30분에서 머문다.
/// 로그인 직후 네트워크가 늦게 붙어도 금방 다시 받고, 계속 끊겨 있으면 30분마다만 시도한다.
fn next_wait(fails: u32) -> Duration {
    if fails == 0 {
        return REFRESH;
    }
    Duration::from_secs(60u64 << (fails - 1).min(5)).min(REFRESH)
}

/// WMO 날씨 코드 → (기호, 설명). 기호는 egui 기본 글꼴의 흑백 이모지.
pub(super) fn describe(code: i64, is_day: bool) -> (&'static str, &'static str) {
    match code {
        0 if is_day => ("☀", theme::tr("맑음", "Clear")),
        0 => ("☾", theme::tr("맑음", "Clear")),
        1 | 2 => ("⛅", theme::tr("구름 조금", "Partly cloudy")),
        3 => ("☁", theme::tr("흐림", "Cloudy")),
        45 | 48 => ("🌫", theme::tr("안개", "Fog")),
        51..=57 => ("🌦", theme::tr("이슬비", "Drizzle")),
        61..=67 | 80..=82 => ("🌧", theme::tr("비", "Rain")),
        71..=77 | 85 | 86 => ("❄", theme::tr("눈", "Snow")),
        95..=99 => ("⛈", theme::tr("뇌우", "Thunderstorm")),
        _ => ("☁", theme::tr("알 수 없음", "Unknown")),
    }
}

pub(super) fn deg(t: f64) -> String {
    let r = t.round() as i64;
    format!("{}°", if r == 0 { 0 } else { r }) // -0.4는 "-0°"가 아니라 "0°"
}

impl Weather {
    fn city_editor(&mut self, ui: &mut egui::Ui, r: Rect) {
        let p = ui.painter().clone();
        p.text(at(r, 16.0, 16.0), Align2::LEFT_TOP, theme::tr("날씨", "Weather"), theme::bold(13.0), theme::LABEL);
        let searching = self.shared.lock().unwrap().searching;
        let hint = if searching { theme::tr("찾는 중…", "Searching…") } else { theme::tr("예: 서울, Tokyo", "e.g. London") };
        let field = Rect::from_min_size(at(r, 14.0, 48.0), vec2(r.width() - 28.0, 28.0));
        let resp = ui.put(field, egui::TextEdit::singleline(&mut self.input).hint_text(hint).font(theme::text(13.0)));
        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.input.trim().is_empty() {
            let _ = self.tx.send(Msg::Search(self.input.clone()));
        }
        let location_failed = self.shared.lock().unwrap().location_failed;
        let note = if self.not_found {
            theme::tr("찾지 못했어요", "Not found")
        } else if location_failed {
            theme::tr("위치를 쓸 수 없어요", "Location unavailable")
        } else {
            theme::tr("입력 후 Enter", "Type, then Enter")
        };
        p.text(at(r, 16.0, 86.0), Align2::LEFT_TOP, note, theme::text(11.0), theme::SECONDARY);
        // 아래 줄: 현재 위치로 되돌리기(+ 취소).
        let here = Rect::from_min_size(at(r, 14.0, 106.0), vec2(80.0, 20.0));
        if ui.interact(here, ui.scope_id().with("here"), egui::Sense::click()).clicked() {
            self.set_auto(true);
            self.editing = false;
        }
        p.text(here.left_center(), Align2::LEFT_CENTER, theme::tr("⌖ 현재 위치", "⌖ Here"), theme::text(11.0), theme::LABEL);
        if self.city.is_some() || self.auto {
            let back = Rect::from_min_size(at(r, r.width() - 50.0, 106.0), vec2(36.0, 20.0));
            if ui.interact(back, ui.scope_id().with("cancel"), egui::Sense::click()).clicked() {
                self.editing = false;
            }
            p.text(back.right_center(), Align2::RIGHT_CENTER, theme::tr("취소", "Cancel"), theme::text(11.0), theme::SECONDARY);
        }
    }
}

impl Widget for Weather {
    fn update(&mut self, ctx: &egui::Context) {
        let _ = self.ctx.set(ctx.clone());
        if let Some(c) = &self.city {
            theme::ensure_cjk(ctx, &c.name); // 저장된 도시 이름에 한자가 있으면(이미 붙였으면 바로 돌아온다)
        }
        let found = self.shared.lock().unwrap().found.take();
        match found {
            Some(Ok(city)) => {
                let mut cfg = config::load();
                cfg.city = Some(city.clone());
                cfg.auto_location = false; // 도시를 직접 고르면 그 도시로 고정
                self.auto = false;
                // shortcut: 저장에 실패하면 다음 실행 때 도시를 다시 묻는다, 로그 모듈이 생기면 남긴다.
                let _ = config::save(&cfg);
                let _ = self.tx.send(Msg::Use(city.clone()));
                theme::ensure_cjk(ctx, &city.name);
                self.city = Some(city);
                (self.editing, self.not_found) = (false, false);
                self.input.clear();
            }
            Some(Err(())) => self.not_found = true,
            None => {}
        }
    }

    fn dock_width(&self) -> f32 {
        super::weather_views::width(self.view)
    }

    /// 원본 Dock 날씨 칸(dock-reference.png): 왼쪽 큰 기온 + "오늘", 오른쪽 사흘(요일·기호·최고 기온).
    /// 위치는 원본 실측 비율(칸 높이 기준). 다른 모양은 weather_views.rs. 도시 입력은 Dock에서 하지 않는다(설정 창 조각에서).
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = super::dock_tile(ui);
        // Open-Meteo 무료 사용 조건(CC BY 4.0): 날씨 옆에 출처를 밝힌다.
        ui.interact(r, ui.scope_id().with("credit"), egui::Sense::hover()).on_hover_text("Weather data by Open-Meteo.com");
        let (now, place) = {
            let sh = self.shared.lock().unwrap();
            (sh.now.clone(), sh.place.clone())
        };
        if self.view != View::Today3 {
            super::weather_views::draw(self.view, ui, r, now.as_ref(), place.as_deref());
            return;
        }
        let p = ui.painter();
        let h = r.height();
        let at = |x: f32, y: f32| pos2(r.min.x + x * h, r.min.y + y * h);
        let Some(n) = now else {
            tabular(p, at(0.25, 0.39), Align2::LEFT_CENTER, "—°", theme::bold(21.5), theme::DOCK_SECONDARY);
            return;
        };
        tabular(p, at(0.25, 0.39), Align2::LEFT_CENTER, &deg(n.temp), theme::bold(21.5), theme::LABEL);
        p.text(at(0.25, 0.725), Align2::LEFT_CENTER, theme::tr("오늘", "Today"), theme::text(10.0), theme::DOCK_SECONDARY);
        for (i, d) in n.days.iter().skip(1).take(3).enumerate() {
            let x = 1.375 + 0.5 * i as f32;
            p.text(at(x, 0.19), Align2::CENTER_CENTER, weekday_name(d.weekday), theme::bold(7.5), theme::DOCK_SECONDARY);
            p.text(at(x, 0.475), Align2::CENTER_CENTER, describe(d.code, true).0, theme::text(14.0), theme::DOCK_SECONDARY);
            tabular(p, at(x, 0.77), Align2::CENTER_CENTER, &deg(d.high), theme::bold(9.0), theme::LABEL);
        }
    }

    /// 아이콘: 모양마다 대표 값 하나. 출처(Open-Meteo)는 누르면 열리는 원래 칸에 마우스를 올리면 보인다.
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = super::dock_tile(ui);
        let now = self.shared.lock().unwrap().now.clone();
        super::weather_views::icon(self.view, ui, r, now.as_ref());
    }

    /// 해 칸·날짜+날씨 칸은 시각이 들어가 1분마다 다시 그린다(새 값은 작업 스레드가 알린다).
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        matches!(self.view, View::Sun | View::DateWeather | View::Week).then_some(Duration::from_secs(60))
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        let sh = self.shared.lock().unwrap();
        let (now, failed, place, location_failed) = (sh.now.clone(), sh.failed, sh.place.clone(), sh.location_failed);
        drop(sh);
        // 위치 자동인데 위치도 저장된 도시도 없으면 입력 칸을 보인다.
        if self.auto && location_failed && self.city.is_none() && now.is_none() {
            self.editing = true;
        }
        let fill = match &now {
            Some(n) if !self.editing => {
                if n.is_day {
                    DAY
                } else {
                    NIGHT
                }
            }
            _ => theme::TILE,
        };
        let r = tile(ui, fill);
        if self.editing {
            self.city_editor(ui, r);
            return;
        }
        let p = ui.painter().clone();
        let name = place.as_deref().or(self.city.as_ref().map(|c| c.name.as_str())).unwrap_or(theme::tr("현재 위치", "Current location"));
        let name = if self.auto && !location_failed { format!("⌖ {name}") } else { name.to_owned() };
        // 도시 이름을 누르면 바꾼다.
        let name_rect = Rect::from_min_size(at(r, 12.0, 10.0), vec2(r.width() - 24.0, 22.0));
        if ui.interact(name_rect, ui.scope_id().with("city"), egui::Sense::click()).clicked() {
            self.editing = true;
        }
        p.text(at(r, 16.0, 14.0), Align2::LEFT_TOP, fit(&p, &name, theme::bold(13.0), r.width() - 32.0), theme::bold(13.0), theme::LABEL);
        let Some(n) = now else {
            let msg = if failed { theme::tr("불러오지 못함", "Unavailable") } else { theme::tr("불러오는 중…", "Loading…") };
            p.text(at(r, 16.0, 60.0), Align2::LEFT_TOP, msg, theme::text(12.0), Color32::from_white_alpha(180));
            return;
        };
        // 마지막 갱신이 실패했으면 흐리게: 오래된 값임을 알린다.
        let ink = if failed { Color32::from_white_alpha(150) } else { theme::LABEL };
        tabular(&p, at(r, 14.0, 34.0), Align2::LEFT_TOP, &deg(n.temp), theme::bold(40.0), ink);
        let (symbol, text) = describe(n.code, n.is_day);
        p.text(at(r, r.width() - 16.0, 46.0), Align2::RIGHT_TOP, symbol, theme::text(24.0), ink);
        p.text(at(r, 16.0, 86.0), Align2::LEFT_TOP, fit(&p, text, theme::text(12.0), r.width() - 32.0), theme::text(12.0), ink);
        let hl = format!("{} {}  {} {}", theme::tr("최고", "H"), deg(n.high), theme::tr("최저", "L"), deg(n.low));
        p.text(at(r, 16.0, 103.0), Align2::LEFT_TOP, hl, theme::text(11.0), Color32::from_white_alpha(200));
        // 출처 표기(Open-Meteo 이용 조건).
        p.text(pos2(r.max.x - 12.0, r.max.y - 8.0), Align2::RIGHT_BOTTOM, "Open-Meteo", theme::text(9.0), Color32::from_white_alpha(110));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_geocoding_and_forecast_responses() {
        let city = parse_city(r#"{"results":[{"name":"서울특별시","latitude":37.566,"longitude":126.9784}]}"#).unwrap();
        assert_eq!(city.name, "서울특별시");
        assert!(parse_city(r#"{"generationtime_ms":0.2}"#).is_none(), "결과가 없으면 못 찾음");
        assert!(parse_city(r#"{"results":[{"name":"x","latitude":91.0,"longitude":0.0}]}"#).is_none(), "범위 밖 좌표는 버린다");
        let long = format!(r#"{{"results":[{{"name":"{}","latitude":1.0,"longitude":2.0}}]}}"#, "가".repeat(500));
        assert_eq!(parse_city(&long).unwrap().name.chars().count(), MAX_CITY_NAME, "이름 길이 상한");
        let now = parse_now(r#"{"current":{"temperature_2m":5.6,"weather_code":3,"is_day":0},"daily":{"time":["2026-12-02","2026-12-03","2026-12-04","2026-12-05"],"temperature_2m_max":[7.2,8.0,9.4,-0.4],"temperature_2m_min":[-1.4,0,0,0],"weather_code":[3,61,0,71]}}"#).unwrap();
        let day = |weekday, code, high| Day { weekday, code, high };
        let days = vec![day(3, 3, 7.2), day(4, 61, 8.0), day(5, 0, 9.4), day(6, 71, -0.4)];
        assert_eq!(now, Now { temp: 5.6, code: 3, is_day: false, high: 7.2, low: -1.4, days, ..Default::default() });
        let full = parse_now(r#"{"current":{"temperature_2m":21,"weather_code":61,"is_day":1,"precipitation":0.4,"wind_speed_10m":18,"wind_direction_10m":225,"wind_gusts_10m":28},
            "hourly":{"time":["2026-06-18T20:00","2026-06-18T21:00"],"temperature_2m":[21,20],"weather_code":[2,3],"is_day":[1,0]},
            "daily":{"time":["2026-06-18"],"temperature_2m_max":[24],"temperature_2m_min":[15],"weather_code":[61],"sunrise":["2026-06-18T06:12"],"sunset":["2026-06-18T20:18"]}}"#).unwrap();
        assert_eq!(full.hours, vec![Hour { hour: 20, code: 2, temp: 21.0, is_day: true }, Hour { hour: 21, code: 3, temp: 20.0, is_day: false }]);
        assert_eq!((full.wind, full.precip, full.sun), ((18.0, 225.0, 28.0), 0.4, Some((6 * 60 + 12, 20 * 60 + 18))));
        let one_day = parse_now(r#"{"current":{"temperature_2m":1,"weather_code":0,"is_day":1},"daily":{"temperature_2m_max":[2],"temperature_2m_min":[0]}}"#).unwrap();
        assert!(one_day.days.is_empty() && one_day.hours.is_empty() && one_day.sun.is_none(), "예보가 없어도 지금 날씨는 보인다");
        assert!(parse_now("not json").is_none());
    }

    #[test]
    fn weekday_from_iso_date() {
        assert_eq!(weekday("2026-12-02"), Some(3), "수요일");
        assert_eq!(weekday("2024-02-29"), Some(4), "윤일 목요일");
        assert_eq!(weekday("2026-01-01"), Some(4));
        assert_eq!(weekday("2026-13-01"), None);
        assert_eq!(weekday("x"), None);
    }

    /// 이 PC에서 Windows 위치 서비스가 되는지(좌표는 찍지 않는다). 권한 창이 뜰 수 있어 평소엔 건너뛴다.
    #[test]
    #[ignore]
    fn live_location() {
        match locate() {
            Ok((lat, lon)) => println!("location ok (rounded to 0.01°, in range = {})", (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)),
            Err(e) => println!("location unavailable: {e}"),
        }
    }

    /// 실제 Open-Meteo에 한 번 요청한다(네트워크가 필요해 평소엔 건너뛴다).
    #[test]
    #[ignore]
    fn live_forecast_request() {
        let url = "https://api.open-meteo.com/v1/forecast?latitude=37.5665&longitude=126.9780&current=temperature_2m,weather_code,is_day,precipitation,wind_speed_10m,wind_direction_10m,wind_gusts_10m&hourly=temperature_2m,weather_code,is_day&forecast_hours=8&daily=temperature_2m_max,temperature_2m_min,weather_code,sunrise,sunset&timezone=auto&forecast_days=4";
        match get(url) {
            Ok(body) => println!("ok {} bytes, parsed={:?}", body.len(), parse_now(&body)),
            Err(e) => panic!("HTTP 실패: 0x{:08X} {}", e.code().0, e.message()),
        }
    }

    /// 날씨 기호와 곡 제목에 흔한 한자·일본어가 실제 글꼴에 있는지(없으면 네모로 깨진다).
    #[test]
    fn installed_fonts_cover_weather_symbols_and_cjk_titles() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        ctx.run_ui(Default::default(), |_| {}).textures_delta.clear(); // 헤드리스: 텍스처는 버린다
        crate::theme::ensure_cjk(&ctx, "東京 さくら 夜に"); // 곡 제목에 한자·가나가 있으면 맑은 고딕을 그때 붙인다
        ctx.run_ui(Default::default(), |_| {}).textures_delta.clear();
        assert!(!crate::theme::needs_cjk("서울 Seoul 12°C 오후 3:42 Café"), "한글·라틴은 맑은 고딕을 부르지 않는다");
        assert!(crate::theme::needs_cjk("夜に駆ける") && crate::theme::needs_cjk("ＡＢＣ"));
        let missing: Vec<String> = [0, 1, 3, 45, 51, 61, 71, 95]
            .iter()
            .flat_map(|&c| [describe(c, true).0, describe(c, false).0])
            // shortcut: 일본 전용 약자 한자(예: 駆)는 맑은 고딕에 없어 네모로 나온다, 일본어 사용자가 생기면 대체 글꼴을 더한다.
            .chain(["東京", "さくら", "夜に", "0123456789:°", "⌖", "♪", "★", "♥", "🔥", "🎵", "✨"])
            .flat_map(|s| s.chars().filter(|c| !c.is_whitespace()).map(String::from).collect::<Vec<_>>())
            .filter(|s| !ctx.fonts_mut(|f| f.has_glyphs(&theme::text(24.0), s)))
            .collect();
        assert!(missing.is_empty(), "글꼴에 없는 문자: {missing:?}");
        // 알약 글꼴이 실제로 수트인지: 같은 크기에서 Pretendard와 숫자 폭이 다르다(대체 글꼴로 넘어가면 같아진다).
        let w = |f: egui::FontId| ctx.fonts_mut(|v| v.glyph_width(&f, '6'));
        assert_ne!(w(theme::pill(14.0)), w(theme::bold(14.0)), "알약 시각이 수트로 그려진다");
        // 알약 시각(수트 Bold)에 오전·오후와 숫자가 있는지: 없으면 다른 글꼴로 섞여 보인다.
        assert!(ctx.fonts_mut(|f| f.has_glyphs(&theme::pill(14.0), "오전 오후 AM PM 0123456789:")));
    }

    #[test]
    fn retries_quickly_after_failure_then_backs_off() {
        let m = |x: u64| Duration::from_secs(60 * x);
        assert_eq!(next_wait(0), REFRESH, "성공하면 30분 뒤");
        assert_eq!(next_wait(1), m(1), "첫 실패는 1분 뒤");
        assert_eq!(next_wait(2), m(2));
        assert_eq!(next_wait(5), m(16));
        assert_eq!(next_wait(6), m(30), "최대 30분");
        assert_eq!(next_wait(7), m(30), "상한에 닿은 뒤에도 1분으로 돌아가지 않는다");
        assert_eq!(next_wait(u32::MAX), m(30));
    }

    /// 실제 도시 찾기(한글·영문, 네트워크가 필요해 평소엔 건너뛴다).
    #[test]
    #[ignore]
    fn live_city_search() {
        for name in ["서울", "서울특별시", "Seoul"] {
            let c = search(name).unwrap_or_else(|| panic!("{name}을 찾지 못함"));
            println!("{name} -> {} ({:.2}, {:.2})", c.name, c.latitude, c.longitude);
            assert!((37.0..38.0).contains(&c.latitude));
        }
    }

    #[test]
    fn korean_city_names_map_to_searchable_english() {
        assert_eq!(english_name("서울"), Some("Seoul"));
        assert_eq!(english_name(" 서울특별시 "), Some("Seoul"));
        assert_eq!(english_name("부산광역시"), Some("Busan"));
        assert_eq!(english_name("수원시"), Some("Suwon"));
        assert_eq!(english_name("시"), None, "접미사만 있으면 그대로");
        assert_eq!(english_name("Tokyo"), None, "모르는 이름은 입력 그대로 찾는다");
    }

    #[test]
    fn rounds_degrees_including_negatives() {
        assert_eq!(deg(5.6), "6°");
        assert_eq!(deg(-1.4), "-1°");
        assert_eq!(deg(-0.4), "0°");
    }
}
