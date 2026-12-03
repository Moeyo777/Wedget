//! 시스템 설정 읽기·바꾸기(사용자 승인 2026-12-02 "시스템 설정"). 공개 문서가 있는 API만 쓴다:
//! 볼륨·음소거(IAudioEndpointVolume), Wi-Fi·블루투스(Windows.Devices.Radios).
//! 밝기는 넣지 않는다(사용자 결정 2026-12-02).
//! 바꾸는 것은 사용자가 칸을 누르거나 굴릴 때뿐이다. 화면에는 바꾼 뒤 다시 읽은 실제 값을 그린다.
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};
use windows::Win32::{
    Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
    Media::Audio::{Endpoints::IAudioEndpointVolume, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eMultimedia, eRender},
    System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, STGM_READ},
    System::Com::StructuredStorage::PropVariantToStringAlloc,
};

/// 기본 출력 장치의 지금 상태.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Audio {
    pub name: String,
    /// 0~1.
    pub volume: f32,
    pub muted: bool,
}

fn com() {
    // 이미 초기화돼 있어도(S_FALSE·RPC_E_CHANGED_MODE) 쓸 수 있다.
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
}

fn default_output() -> windows::core::Result<IMMDevice> {
    com();
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        devices.GetDefaultAudioEndpoint(eRender, eMultimedia)
    }
}

fn endpoint_volume() -> windows::core::Result<IAudioEndpointVolume> {
    unsafe { default_output()?.Activate(CLSCTX_ALL, None) }
}

pub fn audio() -> windows::core::Result<Audio> {
    let device = default_output()?;
    unsafe {
        let vol: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None)?;
        let name = device
            .OpenPropertyStore(STGM_READ)
            .and_then(|store| store.GetValue(&PKEY_Device_FriendlyName))
            .and_then(|v| PropVariantToStringAlloc(&v))
            .map(|p| {
                let s = p.to_string().unwrap_or_default();
                CoTaskMemFree(Some(p.0 as _));
                s
            })
            .unwrap_or_default();
        Ok(Audio { name, volume: vol.GetMasterVolumeLevelScalar()?, muted: vol.GetMute()?.as_bool() })
    }
}

pub fn set_volume(v: f32) -> windows::core::Result<()> {
    unsafe { endpoint_volume()?.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), std::ptr::null()) }
}

pub fn set_mute(on: bool) -> windows::core::Result<()> {
    unsafe { endpoint_volume()?.SetMute(on, std::ptr::null()) }
}

/// Wi-Fi·블루투스 상태. None = 이 PC에 그 무선 장치가 없다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Radios {
    pub wifi: Option<bool>,
    pub bluetooth: Option<bool>,
    /// 켜고 끌 수 있는지(RequestAccessAsync = Allowed). 아니면 칸을 흐리게 그리고 다시 묻지 않는다.
    pub allowed: bool,
}

/// 같은 종류가 여럿이면(이 PC는 Wi-Fi 어댑터가 셋) 하나라도 켜져 있으면 켜짐.
fn any_on(states: &[bool]) -> Option<bool> {
    (!states.is_empty()).then(|| states.iter().any(|s| *s))
}

fn list() -> windows::core::Result<Vec<Radio>> {
    com();
    Ok(Radio::GetRadiosAsync()?.join()?.into_iter().collect())
}

pub fn radios(allowed: bool) -> windows::core::Result<Radios> {
    let (mut wifi, mut bt) = (Vec::new(), Vec::new());
    for r in list()? {
        let on = r.State()? == RadioState::On;
        match r.Kind()? {
            RadioKind::WiFi => wifi.push(on),
            RadioKind::Bluetooth => bt.push(on),
            _ => {}
        }
    }
    Ok(Radios { wifi: any_on(&wifi), bluetooth: any_on(&bt), allowed })
}

/// 처음 한 번만 묻는다(처음엔 Windows가 확인 창을 띄울 수 있다).
pub fn request_access() -> bool {
    com();
    Radio::RequestAccessAsync().and_then(|op| op.join()).is_ok_and(|s| s == RadioAccessStatus::Allowed)
}

/// 그 종류의 무선 장치를 모두 켜거나 끈다.
pub fn set_radio(kind: RadioKind, on: bool) -> windows::core::Result<()> {
    let state = if on { RadioState::On } else { RadioState::Off };
    for r in list()? {
        // 거절(사용자·정책·비행기 모드)도 오류로: 부르는 쪽이 경고음을 낸다.
        if r.Kind()? == kind && r.SetStateAsync(state)?.join()? != RadioAccessStatus::Allowed {
            return Err(windows::Win32::Foundation::E_ACCESSDENIED.into());
        }
    }
    Ok(())
}

// ---- Dock 칸 ----------------------------------------------------------------------------------------

use super::{Widget, dock_tile, fit, tabular};

/// 칸 왼쪽 위에서 (x, y) × 칸 높이.
fn at(r: Rect, x: f32, y: f32) -> Pos2 {
    pos2(r.min.x + x * r.height(), r.min.y + y * r.height())
}
use crate::theme;
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, pos2, vec2};
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use std::time::{Duration, Instant};

const ON_BLUE: Color32 = Color32::from_rgb(52, 140, 230);
const TRACK: Color32 = Color32::from_rgb(88, 89, 89);
const FILL: Color32 = Color32::from_rgb(186, 188, 189);
/// 소리·무선은 이 간격마다 다시 읽는다(볼륨 키, 비행기 모드 등 wedget 밖에서 바뀐 것을 따라가려고).
const POLL: Duration = Duration::from_secs(3);
/// 휠·끌기로 쏟아지는 값을 모아 마지막 것만 쓰는 시간.
const SETTLE: Duration = Duration::from_millis(120);
/// 바꾼 직후에는 다시 읽은 값이 따라올 때까지 이 동안 사용자가 고른 값을 그린다.
const HOLD: Duration = Duration::from_millis(1500);

#[derive(Clone, Default, PartialEq)]
struct State {
    audio: Option<Audio>,
    radios: Option<Radios>,
}

enum Cmd {
    Volume(f32),
    Mute(bool),
    Radio(RadioKind, bool),
}

type Hub = (Arc<Mutex<State>>, Arc<OnceLock<egui::Context>>, mpsc::Sender<Cmd>);

/// 칸이 여럿이어도 작업 스레드는 하나(설정을 읽고 바꾸는 일은 모두 여기서, UI 스레드를 막지 않게).
fn hub() -> &'static Hub {
    static HUB: OnceLock<Hub> = OnceLock::new();
    HUB.get_or_init(|| {
        let (tx, rx) = mpsc::channel();
        let (state, ctx) = (Arc::new(Mutex::new(State::default())), Arc::new(OnceLock::new()));
        let (s, c) = (state.clone(), ctx.clone());
        std::thread::Builder::new().name("controls".into()).spawn(move || worker(&s, &c, &rx)).ok();
        (state, ctx, tx)
    })
}

fn worker(state: &Mutex<State>, ctx: &OnceLock<egui::Context>, rx: &mpsc::Receiver<Cmd>) {
    // 칸이 처음 그려지며 화면을 알려 줄 때까지 기다린다: 그 전에 읽으면 다시 그려 달라고 할 곳이 없다(칸은 3초마다 깨우지 않는다).
    ctx.wait();
    let mut access: Option<bool> = None;
    let mut first = true; // 처음엔 기다리지 않고 바로 읽는다(칸이 3초 동안 "—"로 있지 않게)
    loop {
        let mut cmds = Vec::new();
        match if first { Err(mpsc::RecvTimeoutError::Timeout) } else { rx.recv_timeout(POLL) } {
            Ok(c) => {
                cmds.push(c);
                std::thread::sleep(SETTLE);
                cmds.extend(rx.try_iter());
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        }
        first = false;
        let mut volume = None;
        // 실패하면 경고음. 화면은 아래에서 다시 읽은 실제 값으로 그려지니 바뀐 척하지 않는다.
        let check = |ok: bool| {
            if !ok {
                crate::win::beep();
            }
        };
        for c in cmds {
            match c {
                Cmd::Volume(v) => volume = Some(v),
                Cmd::Mute(m) => check(set_mute(m).is_ok()),
                Cmd::Radio(kind, on) => check(*access.get_or_insert_with(request_access) && set_radio(kind, on).is_ok()),
            }
        }
        if let Some(v) = volume {
            check(set_volume(v).is_ok());
        }
        let old = state.lock().map(|s| s.clone()).unwrap_or_default();
        let new = State {
            audio: audio().ok(),
            // 아직 묻지 않았으면 켤 수 있는 것으로 그린다(처음 누를 때 묻는다).
            radios: radios(access.unwrap_or(true)).ok(),
        };
        if new != old {
            if let Ok(mut s) = state.lock() {
                *s = new;
            }
            if let Some(c) = ctx.get() {
                c.request_repaint();
            }
        }
    }
}

fn read(ui: &egui::Ui) -> State {
    let (state, ctx, _) = hub();
    ctx.get_or_init(|| ui.ctx().clone());
    state.lock().map(|s| s.clone()).unwrap_or_default()
}

fn send(c: Cmd) {
    let _ = hub().2.send(c);
}

/// 사용자가 방금 고른 값(다시 읽은 값이 따라올 때까지 그린다).
#[derive(Default)]
struct Held<T>(Option<(T, Instant)>);

impl<T: Copy> Held<T> {
    fn show(&self, real: T) -> T {
        self.0.filter(|(_, t)| t.elapsed() < HOLD).map_or(real, |(v, _)| v)
    }

    fn set(&mut self, v: T) {
        self.0 = Some((v, Instant::now()));
    }
}

/// 이 프레임의 휠 칸 수(위 = +). 부드러운 스크롤도 원래 이벤트로 센다.
fn wheel(ui: &egui::Ui) -> f32 {
    if !ui.is_enabled() {
        return 0.0; // 미리보기·위치 바꾸기 중에는 볼륨을 바꾸지 않는다
    }
    ui.input(|i| i.events.iter().map(|e| if let egui::Event::MouseWheel { delta, .. } = e { delta.y.signum() } else { 0.0 }).sum())
}

/// 지금 소리 출력: 스피커(누르면 음소거) + 장치 이름 + 볼륨 막대(끌기·휠) + 소리 설정 열기.
/// 원본 Audio Output(gallery-reference.png)의 장치 전환 버튼은 공개 API가 없어 승인 전까지 넣지 않는다.
#[derive(Default)]
pub struct Volume {
    held: Held<f32>,
}

impl Widget for Volume {
    fn ui(&mut self, _ui: &mut egui::Ui) {}

    fn dock_width(&self) -> f32 {
        2.9
    }

    /// 아이콘: 스피커 + 볼륨 퍼센트.
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let Some(a) = read(ui).audio else {
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "—", theme::bold(14.0), theme::DOCK_SECONDARY);
            return;
        };
        let s = r.height() * 0.12;
        speaker(ui.painter(), at(r, 0.5, 0.37) + vec2(0.3 * s, 0.0), s, a.muted, theme::LABEL);
        let vol = self.held.show(a.volume);
        tabular(ui.painter(), at(r, 0.5, 0.74), Align2::CENTER_CENTER, &format!("{:.0}%", vol * 100.0), theme::bold(11.0), theme::LABEL);
    }

    /// 값이 바뀌면 작업 스레드가 깨운다. 휠로 바꾼 값을 잠깐 붙들고 있는 동안만, 놓는 순간 실제 값으로 다시 그리게.
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        self.held.0.and_then(|(_, t)| HOLD.checked_sub(t.elapsed()))
    }

    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let h = r.height();
        let Some(a) = read(ui).audio else {
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "—", theme::bold(14.0), theme::DOCK_SECONDARY);
            return;
        };
        let vol = self.held.show(a.volume);
        let spk = at(r, 0.32, 0.34);
        let mute = ui.interact(Rect::from_center_size(spk, vec2(0.4 * h, 0.4 * h)), ui.scope_id().with("mute"), Sense::click());
        if mute.on_hover_text(theme::tr("음소거", "Mute")).clicked() {
            send(Cmd::Mute(!a.muted));
        }
        speaker(ui.painter(), spk, h * 0.1, a.muted, theme::LABEL);
        let font = theme::bold(9.0);
        let name_w = 1.9 * h - 0.55 * h;
        ui.painter().text(at(r, 0.55, 0.34), Align2::LEFT_CENTER, fit(ui.painter(), &a.name, font.clone(), name_w), font, theme::LABEL);
        // 볼륨 막대: 누르거나 끌면 그 자리로.
        let bar = Rect::from_min_size(at(r, 0.22, 0.68 - 0.0375), vec2(1.5 * h, 0.075 * h));
        let grab = ui.interact(bar.expand2(vec2(4.0, 0.12 * h)), ui.scope_id().with("vol"), Sense::click_and_drag());
        if let Some(pos) = grab.interact_pointer_pos().filter(|_| grab.dragged() || grab.clicked()) {
            let v = ((pos.x - bar.min.x) / bar.width()).clamp(0.0, 1.0);
            self.held.set(v);
            send(Cmd::Volume(v));
        }
        if ui.rect_contains_pointer(r) {
            let w = wheel(ui);
            if w != 0.0 {
                let v = (vol + w * 0.02).clamp(0.0, 1.0);
                self.held.set(v);
                send(Cmd::Volume(v));
            }
        }
        let vol = self.held.show(a.volume);
        let p = ui.painter();
        p.rect_filled(bar, bar.height() / 2.0, TRACK);
        let fill = Rect::from_min_size(bar.min, vec2((bar.width() * vol).max(bar.height()), bar.height()));
        p.rect_filled(fill, bar.height() / 2.0, if a.muted { TRACK.gamma_multiply(1.6) } else { FILL });
        p.circle_filled(pos2(fill.max.x - bar.height() / 2.0, bar.center().y), 0.075 * h, theme::LABEL);
        tabular(p, at(r, 2.25, 0.68), Align2::RIGHT_CENTER, &format!("{:.0}%", vol * 100.0), theme::bold(8.5), theme::DOCK_SECONDARY);
        // 오른쪽: 소리 설정(출력 장치 고르기)을 연다.
        let c = at(r, 2.55, 0.5);
        let open = ui.interact(Rect::from_center_size(c, vec2(0.5 * h, 0.5 * h)), ui.scope_id().with("sound"), Sense::click());
        ui.painter().circle_filled(c, 0.25 * h, if open.hovered() { theme::DOCK_CONTROL.gamma_multiply(1.25) } else { theme::DOCK_CONTROL });
        for dy in [-0.07, 0.0, 0.07] {
            ui.painter().hline((c.x - 0.09 * h)..=(c.x + 0.09 * h), c.y + dy * h, Stroke::new(1.3, theme::DOCK_CONTROL_GLYPH));
        }
        if open.on_hover_text(theme::tr("소리 출력 설정 열기", "Open sound output settings")).clicked() {
            super::apps::launch("ms-settings:sound");
        }
    }
}

/// 스피커 모양: 몸통 + 나팔 + (음소거면 ×, 아니면 소리 물결 둘).
fn speaker(p: &egui::Painter, c: Pos2, s: f32, muted: bool, color: Color32) {
    let x = c.x - s * 0.9;
    p.rect_filled(Rect::from_min_max(pos2(x - s * 0.5, c.y - s * 0.35), pos2(x, c.y + s * 0.35)), 1.0, color);
    let cone = vec![pos2(x, c.y - s * 0.35), pos2(x + s * 0.7, c.y - s * 0.9), pos2(x + s * 0.7, c.y + s * 0.9), pos2(x, c.y + s * 0.35)];
    p.add(egui::Shape::convex_polygon(cone, color, Stroke::NONE));
    let ink = Stroke::new(s * 0.18, color);
    if muted {
        let m = pos2(x + s * 1.35, c.y);
        p.line_segment([m + vec2(-s * 0.35, -s * 0.35), m + vec2(s * 0.35, s * 0.35)], ink);
        p.line_segment([m + vec2(-s * 0.35, s * 0.35), m + vec2(s * 0.35, -s * 0.35)], ink);
        return;
    }
    for rad in [s * 0.55, s * 1.0] {
        let pts: Vec<_> = (0..=12).map(|i| pos2(x + s * 0.7, c.y) + egui::Vec2::angled(-0.8 + 1.6 * i as f32 / 12.0) * rad).collect();
        p.add(egui::Shape::line(pts, ink));
    }
}

/// 빠른 설정 동그라미 셋: Wi-Fi, 블루투스(누르면 켜고 끔), 야간 모드(설정 열기). 밝기는 사용자 결정으로 뺐다.
/// 원본(gallery-reference.png)의 다섯째(키보드 모양)는 무엇을 하는지 알 수 없어 넣지 않았다.
pub struct Toggles;

impl Widget for Toggles {
    fn ui(&mut self, _ui: &mut egui::Ui) {}

    fn dock_width(&self) -> f32 {
        2.6
    }

    /// 아이콘: Wi-Fi·블루투스 동그라미 둘(상태만, 누르면 원래 칸이 열린다).
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let h = r.height();
        let radios = read(ui).radios.unwrap_or_default();
        for (i, on) in [radios.wifi, radios.bluetooth].into_iter().enumerate() {
            let c = at(r, 0.29 + 0.42 * i as f32, 0.5);
            let lit = on == Some(true);
            circle(ui.painter(), c, 0.18 * h, lit, false);
            let ink = if on.is_none() { Color32::from_gray(90) } else if lit { ON_BLUE } else { theme::DOCK_CONTROL_GLYPH };
            if i == 0 { wifi_icon(ui.painter(), c, h * 0.11, ink) } else { bluetooth_icon(ui.painter(), c, h * 0.095, ink) }
        }
    }

    // 다시 그리기는 작업 스레드가 값이 바뀔 때 요청한다.

    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let h = r.height();
        let st = read(ui);
        let known = st.radios.is_some();
        let radios = st.radios.unwrap_or_default();
        let d = 0.64 * h;
        let slot = |i: usize| at(r, 0.5 + 0.8 * i as f32, 0.5);
        for (i, kind, on, ko, en) in [
            (0, RadioKind::WiFi, radios.wifi, "Wi-Fi", "Wi-Fi"),
            (1, RadioKind::Bluetooth, radios.bluetooth, "블루투스", "Bluetooth"),
        ] {
            let usable = on.is_some() && radios.allowed;
            let c = slot(i);
            let resp = ui.interact(Rect::from_center_size(c, vec2(d, d)), ui.scope_id().with(("radio", i)), Sense::click());
            let lit = on == Some(true);
            circle(ui.painter(), c, d / 2.0, lit, resp.hovered() && usable);
            let ink = if !usable { Color32::from_gray(90) } else if lit { ON_BLUE } else { theme::DOCK_CONTROL_GLYPH };
            if kind == RadioKind::WiFi { wifi_icon(ui.painter(), c, h * 0.2, ink) } else { bluetooth_icon(ui.painter(), c, h * 0.17, ink) }
            let tip = match (on, radios.allowed) {
                (None, _) if !known => theme::tr("상태를 읽지 못함", "Could not read the state").to_owned(),
                (None, _) => theme::tr("이 PC에 없음", "Not on this PC").to_owned(),
                (_, false) => theme::tr("Windows가 켜고 끄기를 허락하지 않음", "Windows did not allow changing it").to_owned(),
                (Some(true), _) => format!("{} {}", theme::tr(ko, en), theme::tr("켜짐 · 눌러서 끄기", "on · click to turn off")),
                (Some(false), _) => format!("{} {}", theme::tr(ko, en), theme::tr("꺼짐 · 눌러서 켜기", "off · click to turn on")),
            };
            if resp.on_hover_text(tip).clicked() && usable {
                send(Cmd::Radio(kind, !lit));
            }
        }
        // 야간 모드: 켜고 끄는 공개 API가 없어 상태를 그리지 않고 설정을 연다.
        let c = slot(2);
        let resp = ui.interact(Rect::from_center_size(c, vec2(d, d)), ui.scope_id().with("night"), Sense::click());
        let bg = circle(ui.painter(), c, d / 2.0, false, resp.hovered());
        moon_icon(ui.painter(), c, h * 0.11, theme::DOCK_CONTROL_GLYPH, bg);
        if resp.on_hover_text(theme::tr("야간 모드 설정 열기", "Open night light settings")).clicked() {
            super::apps::launch("ms-settings:nightlight");
        }
    }
}

/// 동그라미 바탕(칠한 색을 돌려준다). 켜짐 = 파란 테두리에 옅은 파랑(원본 Wi-Fi·블루투스).
fn circle(p: &egui::Painter, c: Pos2, rad: f32, on: bool, hovered: bool) -> Color32 {
    let base = if on { Color32::from_rgb(22, 34, 52) } else { theme::DOCK_CONTROL };
    let fill = if hovered { base.gamma_multiply(1.3) } else { base };
    p.circle_filled(c, rad, fill);
    if on {
        p.circle_stroke(c, rad - 0.75, Stroke::new(1.5, ON_BLUE));
    }
    fill
}

fn wifi_icon(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let base = c + vec2(0.0, s * 0.45);
    p.circle_filled(base, s * 0.11, color);
    for k in [0.42, 0.72, 1.0] {
        let pts: Vec<_> = (0..=12).map(|i| base + egui::Vec2::angled(-std::f32::consts::FRAC_PI_2 - 0.75 + 1.5 * i as f32 / 12.0) * s * k).collect();
        p.add(egui::Shape::line(pts, Stroke::new(s * 0.12, color)));
    }
}

fn bluetooth_icon(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let ink = Stroke::new(s * 0.13, color);
    let (top, bot) = (c + vec2(0.0, -s), c + vec2(0.0, s));
    let (ur, lr) = (c + vec2(s * 0.5, -s * 0.5), c + vec2(s * 0.5, s * 0.5));
    p.line_segment([top, bot], ink);
    p.add(egui::Shape::line(vec![c + vec2(-s * 0.5, -s * 0.5), lr, bot], ink));
    p.add(egui::Shape::line(vec![c + vec2(-s * 0.5, s * 0.5), ur, top], ink));
}

/// 초승달: 동그라미에서 오른쪽 위로 비킨 동그라미를 바탕색으로 지운다.
fn moon_icon(p: &egui::Painter, c: Pos2, s: f32, color: Color32, bg: Color32) {
    p.circle_filled(c, s, color);
    p.circle_filled(c + vec2(s * 0.5, -s * 0.4), s * 0.85, bg);
}

/// 앱별 볼륨: 소리 막대 모양. 칸 안에 앱별 막대를 펼칠 자리가 없어 Windows 볼륨 믹서를 연다.
pub struct AppVolume;

impl Widget for AppVolume {
    fn ui(&mut self, _ui: &mut egui::Ui) {}

    fn dock_width(&self) -> f32 {
        1.0
    }

    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = dock_tile(ui);
        let h = r.height();
        let resp = ui.interact(r, ui.scope_id().with("mixer"), Sense::click());
        let color = if resp.hovered() { theme::LABEL } else { theme::DOCK_SECONDARY };
        for (i, k) in [0.32f32, 0.6, 0.42, 0.6, 0.32].iter().enumerate() {
            let x = r.center().x + (i as f32 - 2.0) * 0.085 * h;
            let half = k * 0.25 * h;
            ui.painter().line_segment([pos2(x, r.center().y - half), pos2(x, r.center().y + half)], Stroke::new(0.04 * h, color));
        }
        if resp.on_hover_text(theme::tr("앱별 볼륨(Windows 볼륨 믹서) 열기", "Open the volume mixer")).clicked() {
            super::apps::launch("ms-settings:apps-volume");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn several_radios_of_a_kind_count_as_on_if_any_is_on() {
        assert_eq!(any_on(&[]), None);
        assert_eq!(any_on(&[false, false]), Some(false));
        assert_eq!(any_on(&[false, true, false]), Some(true));
    }

    /// 이 PC에서 읽기만 해 본다(아무것도 바꾸지 않는다): cargo test -- --ignored --nocapture probe
    #[test]
    #[ignore]
    fn probe_reads_settings_without_changing_them() {
        println!("audio {:?}", audio());
        println!("radios {:?}", radios(false));
        // 무선 상태는 바꾸지 않는다. 처음이면 Windows가 허락 창을 띄울 수 있다. 작업 스레드처럼 UI 스레드가 아닌 곳에서 부른다.
        println!("radio access allowed {}", request_access());
    }

    /// 쓰기 경로를 지금 값 그대로 다시 써서 확인한다(소리는 바뀌지 않는다): cargo test -- --ignored rewrite
    #[test]
    #[ignore]
    fn rewrite_same_volume_is_a_no_op() {
        let a = audio().expect("기본 출력 장치");
        set_volume(a.volume).expect("볼륨 쓰기");
        set_mute(a.muted).expect("음소거 쓰기");
        let b = audio().expect("다시 읽기");
        assert!((a.volume - b.volume).abs() < 0.001 && a.muted == b.muted);
    }
}
