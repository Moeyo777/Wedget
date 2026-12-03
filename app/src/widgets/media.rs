//! 지금 재생 중(GSMTC). 세션은 언제든 생기고 사라진다고 본다(0015 측정).
//! WinRT 호출은 작업 스레드 하나에서만 한다. 이벤트가 오면 다시 읽고, 바뀌었을 때만 다시 그려 달라고 한다(대기 CPU 0).
use super::{Shape, Widget, at, fit, icon_button, level, round_button, tile};
use crate::theme::{self, glyph};
use eframe::egui::{self, Align2, Color32, Rect, pos2, vec2};
use std::sync::{
    Arc, Mutex, OnceLock,
    mpsc::{Receiver, Sender, channel},
};
use windows::{
    Foundation::TypedEventHandler,
    Graphics::Imaging::{
        BitmapAlphaMode, BitmapDecoder, BitmapInterpolationMode, BitmapPixelFormat, BitmapTransform,
        ColorManagementMode, ExifOrientationMode,
    },
    Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    },
    Storage::Streams::{IRandomAccessStream, IRandomAccessStreamReference},
    core::{Interface, RuntimeType},
};

/// 썸네일을 이보다 크게 읽지 않는다(긴 변, 픽셀). 원본보다 키우지는 않는다:
/// Chrome 썸네일(150×83)을 CPU 3차 보간으로 560까지 미리 키워 봤지만 캡처로 차이가 보이지 않았다(2026-12-03).
const ART_MAX: u32 = 512;
/// 연 칸의 화면 비율 범위(폭/높이): 세로 영상은 3:4까지, 넓은 영상은 16:9까지(그보다 넓으면 아래 버튼 위 자리가 모자라서).
/// 그림 자체는 잘리지 않고 칸 안에 통째로 들어간다(넘치는 건 흐린 바탕뿐).
const POP_ASPECT: (f32, f32) = (0.75, 16.0 / 9.0);
/// 연 칸 뒤에 까는 흐린 그림: 긴 변 이 픽셀로 줄여 상자 흐림을 세 번(가우스에 가깝게), 칸 크기로는 GPU가 늘린다.
const BLUR_PX: u32 = 48;
const BLUR_RADIUS: usize = 2;

#[derive(Clone, PartialEq, Default, Debug)]
struct Track {
    app: String,
    title: String,
    artist: String,
    playing: bool,
    /// 재생 위치(초)와 그 값을 앱이 알린 때(FILETIME 100ns), 곡 길이(초). 앱이 알려 주지 않으면 길이 0.
    position: f64,
    updated: i64,
    end: f64,
}

/// 지금 재생 위치의 비율(0~1). 재생 중이면 마지막으로 알린 때부터 흐른 시간을 더한다.
// shortcut: 위치 바뀜(되감기·건너뛰기) 이벤트는 구독하지 않아 다음 곡·재생·멈춤 때까지 어긋날 수 있다, 필요해지면 TimelinePropertiesChanged를 붙인다.
fn progress(t: &Track, now_filetime: i64) -> Option<f32> {
    if t.end <= 0.0 {
        return None;
    }
    Some((now_position(t, now_filetime) / t.end).clamp(0.0, 1.0) as f32)
}

/// 지금 재생 위치(초): 앱이 마지막으로 알린 위치 + 재생 중이면 그 뒤로 흐른 시간.
fn now_position(t: &Track, now_filetime: i64) -> f64 {
    let ran = if t.playing && t.updated > 0 { (now_filetime - t.updated).max(0) as f64 / 1e7 } else { 0.0 };
    t.position + ran
}

/// 이전·다음 곡이 없는 앱(Chrome의 YouTube 영상 하나 등)에서 버튼이 대신 움직일 거리.
const SEEK_STEP: f64 = 10.0;

/// 위치를 `delta`초 옮긴 곳. 처음보다 앞이나 끝보다 뒤로는 가지 않는다(끝을 모르면 앞으로만 막는다).
fn seek_target(position: f64, end: f64, delta: f64) -> f64 {
    let t = (position + delta).max(0.0);
    if end > 0.0 { t.min(end) } else { t }
}

fn filetime_now() -> i64 {
    let mut ft = windows_sys::Win32::Foundation::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    unsafe { windows_sys::Win32::System::SystemInformation::GetSystemTimeAsFileTime(&mut ft) };
    ((ft.dwHighDateTime as i64) << 32) | ft.dwLowDateTime as i64
}

struct Art {
    rgba: Vec<u8>,
    /// [폭, 높이] 픽셀. 썸네일 비율 그대로(영상이면 영상 비율, 음악이면 커버 모양).
    size: [usize; 2],
    /// 같은 그림을 작게 줄여 흐린 것(연 칸 바탕).
    blur: Vec<u8>,
    blur_size: [usize; 2],
    tint: Color32,
}

#[derive(Default)]
struct Shared {
    track: Option<Track>,
    art: Option<Arc<Art>>,
    generation: u64,
}

enum Msg {
    Refresh,
    Toggle,
    Prev,
    Next,
}

pub struct Media {
    shared: Arc<Mutex<Shared>>,
    ctx: Arc<OnceLock<egui::Context>>,
    tx: Sender<Msg>,
    seen: u64,
    track: Option<Track>,
    texture: Option<egui::TextureHandle>,
    blur: Option<egui::TextureHandle>,
    tint: Option<Color32>,
    level: std::cell::RefCell<super::level::Level>,
    born: std::time::Instant,
}

impl Media {
    /// 작업 스레드는 하나를 같이 쓴다(위젯 고르기 미리보기가 두 번째 스레드·세션 구독을 만들고 끄지 않던 것).
    pub fn spawn() -> Self {
        type Hub = (Arc<Mutex<Shared>>, Arc<OnceLock<egui::Context>>, Sender<Msg>);
        static HUB: OnceLock<Hub> = OnceLock::new();
        let (shared, ctx, tx) = HUB
            .get_or_init(|| {
                let (tx, rx) = channel();
                let shared = Arc::new(Mutex::new(Shared::default()));
                let ctx = Arc::new(OnceLock::new());
                let (s, c, t) = (shared.clone(), ctx.clone(), tx.clone());
                std::thread::Builder::new()
                    .name("media".into())
                    .spawn(move || {
                        // 실패하면 위젯은 "재생 중인 미디어 없음"으로 남는다. 오류 로그는 로그 모듈이 생기면 남긴다.
                        let _ = worker(&s, &c, &t, rx);
                    })
                    .ok();
                (shared, ctx, tx)
            })
            .clone();
        Self { shared, ctx, tx, seen: u64::MAX, track: None, texture: None, blur: None, tint: None, level: Default::default(), born: std::time::Instant::now() }
    }

    fn send(&self, m: Msg) {
        let _ = self.tx.send(m);
    }
}

fn ping<S: RuntimeType + 'static, A: RuntimeType + 'static>(tx: &Sender<Msg>) -> TypedEventHandler<S, A> {
    let tx = tx.clone();
    TypedEventHandler::new(move |_, _| {
        let _ = tx.send(Msg::Refresh);
        Ok(())
    })
}

fn is_playing(s: &Session) -> bool {
    s.GetPlaybackInfo().and_then(|p| p.PlaybackStatus()).is_ok_and(|st| st == Status::Playing)
}

/// 재생 중인 현재 세션 > 재생 중인 아무 세션 > 현재 세션 > 첫 세션.
fn pick(mgr: &Manager) -> Option<Session> {
    let current = mgr.GetCurrentSession().ok();
    if current.as_ref().is_some_and(is_playing) {
        return current;
    }
    let all: Vec<Session> = mgr.GetSessions().map(|v| v.into_iter().collect()).unwrap_or_default();
    all.iter().find(|s| is_playing(s)).cloned().or(current).or_else(|| all.into_iter().next())
}

/// "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify" → "Spotify", "MSEdge" → "Edge".
fn app_name(aumid: &str) -> String {
    let s = aumid.rsplit('!').next().unwrap_or(aumid);
    let s = s.strip_suffix(".exe").unwrap_or(s);
    let s = s.rsplit('.').next().unwrap_or(s);
    match s {
        "MSEdge" => "Edge".into(),
        "ZuneMusic" => theme::tr("미디어 플레이어", "Media Player").into(),
        _ => s.into(),
    }
}

fn read(s: &Session) -> windows::core::Result<(Track, Option<IRandomAccessStreamReference>)> {
    let p = s.TryGetMediaPropertiesAsync()?.join()?;
    let track = Track {
        app: app_name(&s.SourceAppUserModelId()?.to_string()),
        title: p.Title()?.to_string(),
        artist: p.Artist()?.to_string(),
        playing: is_playing(s),
        ..Default::default()
    };
    let track = match s.GetTimelineProperties() {
        Ok(tl) => Track {
            position: tl.Position().map_or(0.0, |d| d.Duration as f64 / 1e7),
            updated: tl.LastUpdatedTime().map_or(0, |d| d.UniversalTime),
            end: tl.EndTime().map_or(0.0, |d| d.Duration as f64 / 1e7) - tl.StartTime().map_or(0.0, |d| d.Duration as f64 / 1e7),
            ..track
        },
        Err(_) => track,
    };
    Ok((track, p.Thumbnail().ok()))
}

/// 썸네일을 비율 그대로 읽고(긴 변이 ART_MAX를 넘을 때만 줄인다), 평균색을 위젯 배경색으로 쓴다.
/// 정사각형 자리(아이콘·Dock 칸)는 그릴 때 가운데를 잘라 쓴다(`crop_uv`).
fn decode(r: &IRandomAccessStreamReference) -> windows::core::Result<Art> {
    let stream = r.OpenReadAsync()?.join()?.cast::<IRandomAccessStream>()?;
    let dec = BitmapDecoder::CreateAsync(&stream)?.join()?;
    let (w, h) = (dec.OrientedPixelWidth()?.max(1), dec.OrientedPixelHeight()?.max(1));
    let read = |(sw, sh): (u32, u32)| -> windows::core::Result<Vec<u8>> {
        let t = BitmapTransform::new()?;
        t.SetScaledWidth(sw)?;
        t.SetScaledHeight(sh)?;
        t.SetInterpolationMode(BitmapInterpolationMode::Fant)?;
        let px = dec
            .GetPixelDataTransformedAsync(
                BitmapPixelFormat::Rgba8,
                BitmapAlphaMode::Straight,
                &t,
                ExifOrientationMode::RespectExifOrientation,
                ColorManagementMode::DoNotColorManage,
            )?
            .join()?;
        Ok(px.DetachPixelData()?.to_vec())
    };
    let (sw, sh) = fit_long(w, h, ART_MAX);
    let rgba = read((sw, sh))?;
    let (bw, bh) = fit_long(w, h, BLUR_PX);
    let blur = box_blur(&read((bw, bh))?, bw as usize, bh as usize, BLUR_RADIUS);
    Ok(Art { tint: average(&rgba), rgba, size: [sw as usize, sh as usize], blur, blur_size: [bw as usize, bh as usize] })
}

/// 상자 흐림 세 번(가로·세로 번갈아, 가장자리는 끝 픽셀을 늘려 쓴다). RGBA.
fn box_blur(px: &[u8], w: usize, h: usize, r: usize) -> Vec<u8> {
    let pass = |src: &[u8], horizontal: bool| -> Vec<u8> {
        let (n, lines) = if horizontal { (w, h) } else { (h, w) };
        let at = |line: usize, i: usize| if horizontal { (line * w + i) * 4 } else { (i * w + line) * 4 };
        let mut out = vec![0u8; src.len()];
        for line in 0..lines {
            for i in 0..n {
                let mut sum = [0u32; 4];
                for d in 0..=2 * r {
                    let p = at(line, (i + d).saturating_sub(r).min(n - 1));
                    sum.iter_mut().zip(&src[p..p + 4]).for_each(|(s, &c)| *s += c as u32);
                }
                let p = at(line, i);
                out[p..p + 4].iter_mut().zip(sum).for_each(|(o, s)| *o = (s / (2 * r as u32 + 1)) as u8);
            }
        }
        out
    };
    (0..3).fold(px.to_vec(), |a, _| pass(&pass(&a, true), false))
}

/// 선명한 그림 자리: 원래 픽셀 크기 그대로(`room`보다 크면 줄이기만), `room` 가운데, 화면 픽셀 경계에 맞춰(반 픽셀 번짐 없게).
fn sharp_rect(size: [usize; 2], ppp: f32, room: Rect) -> Rect {
    let native = vec2(size[0] as f32, size[1] as f32) / ppp;
    let k = (room.width() / native.x).min(room.height() / native.y).min(1.0);
    let r = Rect::from_center_size(room.center(), native * k);
    r.translate((r.min.to_vec2() * ppp).round() / ppp - r.min.to_vec2())
}

/// 읽을 크기: 비율 그대로, 긴 변이 `long`을 넘으면 줄인다(짧은 변은 1 이상).
fn fit_long(w: u32, h: u32, long: u32) -> (u32, u32) {
    let k = (long as f32 / w.max(h).max(1) as f32).min(1.0);
    (((w as f32 * k).round() as u32).max(1), ((h as f32 * k).round() as u32).max(1))
}

/// 텍스처(`size` 픽셀)의 가운데를 `aspect`(폭/높이) 비율로 잘라 낸 uv.
fn crop_uv(size: [usize; 2], aspect: f32) -> Rect {
    let a = size[0].max(1) as f32 / size[1].max(1) as f32;
    let (u, v) = if a > aspect { (aspect / a, 1.0) } else { (1.0, a / aspect) };
    Rect::from_center_size(pos2(0.5, 0.5), vec2(u, v))
}

/// 연 칸 안쪽 크기: 폭은 줄 옆 칸 최대(5h), 높이는 썸네일 비율(POP_ASPECT 안으로).
fn art_pop_size(size: [usize; 2], h: f32) -> egui::Vec2 {
    let a = size[0] as f32 / size[1].max(1) as f32;
    let a = if a > 0.0 { a.clamp(POP_ASPECT.0, POP_ASPECT.1) } else { 1.0 };
    vec2(5.0 * h, 5.0 * h / a)
}

fn average(rgba: &[u8]) -> Color32 {
    let n = (rgba.len() / 4).max(1) as u64;
    let sum = rgba.chunks_exact(4).fold([0u64; 3], |a, p| [a[0] + p[0] as u64, a[1] + p[1] as u64, a[2] + p[2] as u64]);
    Color32::from_rgb((sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8)
}

fn worker(shared: &Mutex<Shared>, ctx: &OnceLock<egui::Context>, tx: &Sender<Msg>, rx: Receiver<Msg>) -> windows::core::Result<()> {
    let mgr = Manager::RequestAsync()?.join()?;
    mgr.CurrentSessionChanged(&ping(tx))?;
    mgr.SessionsChanged(&ping(tx))?;
    // 지금 이벤트를 받는 세션과 구독 토큰. 세션이 바뀌면 옛 구독을 푼다.
    let mut sub: Option<(Session, i64, i64)> = None;
    let _ = tx.send(Msg::Refresh);
    while let Ok(mut msg) = rx.recv() {
        // 이벤트가 몰려오면(곡이 바뀔 때 여러 번) 한 번만 읽는다. 조작 명령은 버리지 않는다.
        while matches!(msg, Msg::Refresh) {
            match rx.try_recv() {
                Ok(next) => msg = next,
                Err(_) => break,
            }
        }
        let session = pick(&mgr);
        let Some(s) = session else {
            if let Some((old, a, b)) = sub.take() {
                let _ = old.RemovePlaybackInfoChanged(a);
                let _ = old.RemoveMediaPropertiesChanged(b);
            }
            publish(shared, ctx, None, None);
            continue;
        };
        let mut seeked = None;
        match msg {
            Msg::Toggle => drop(s.TryTogglePlayPauseAsync().and_then(|o| o.join())),
            Msg::Prev | Msg::Next => seeked = skip(&s, matches!(msg, Msg::Next)).ok().flatten(),
            Msg::Refresh => {}
        }
        if sub.as_ref().is_none_or(|(old, ..)| *old != s) {
            if let Some((old, a, b)) = sub.take() {
                let _ = old.RemovePlaybackInfoChanged(a);
                let _ = old.RemoveMediaPropertiesChanged(b);
            }
            // 둘 중 하나만 붙으면 붙은 쪽을 떼어 둔다(다음 Refresh에서 다시 붙일 때 처리기가 쌓이지 않게).
            match (s.PlaybackInfoChanged(&ping(tx)), s.MediaPropertiesChanged(&ping(tx))) {
                (Ok(a), Ok(b)) => sub = Some((s.clone(), a, b)),
                (Ok(a), Err(_)) => drop(s.RemovePlaybackInfoChanged(a)),
                (Err(_), Ok(b)) => drop(s.RemoveMediaPropertiesChanged(b)),
                _ => {}
            }
        }
        let Ok((mut track, thumb)) = read(&s) else { continue };
        // 옮긴 직후엔 앱이 새 위치를 아직 안 알렸을 수 있어 옮긴 위치로 그린다.
        if let Some(p) = seeked {
            (track.position, track.updated) = (p, filetime_now());
        }
        // 썸네일은 제목보다 늦게 바뀌곤 해서 매번 디코딩하고, 픽셀이 같으면 publish가 다시 그리지 않는다.
        let art = thumb.as_ref().and_then(|r| decode(r).ok()).map(Arc::new);
        publish(shared, ctx, Some(track), art);
    }
    Ok(())
}

/// 이전·다음 곡. 앱이 곡 넘기기를 지원하지 않고 위치 옮기기만 지원하면 10초 뒤·앞으로 옮긴다.
/// 위치를 옮겼으면 그 위치(초).
fn skip(s: &Session, forward: bool) -> windows::core::Result<Option<f64>> {
    let c = s.GetPlaybackInfo()?.Controls()?;
    if if forward { c.IsNextEnabled()? } else { c.IsPreviousEnabled()? } {
        if forward { s.TrySkipNextAsync()?.join()? } else { s.TrySkipPreviousAsync()?.join()? };
        return Ok(None);
    }
    if !c.IsPlaybackPositionEnabled()? {
        return Ok(None);
    }
    let tl = s.GetTimelineProperties()?;
    let t = Track {
        playing: is_playing(s),
        position: tl.Position()?.Duration as f64 / 1e7,
        updated: tl.LastUpdatedTime().map_or(0, |d| d.UniversalTime),
        end: tl.EndTime()?.Duration as f64 / 1e7,
        ..Default::default()
    };
    let target = seek_target(now_position(&t, filetime_now()), t.end, if forward { SEEK_STEP } else { -SEEK_STEP });
    let ok = s.TryChangePlaybackPositionAsync((target * 1e7) as i64)?.join()?;
    Ok(ok.then_some(target))
}

fn publish(shared: &Mutex<Shared>, ctx: &OnceLock<egui::Context>, track: Option<Track>, art: Option<Arc<Art>>) {
    let mut sh = shared.lock().unwrap();
    let art_same = match (&sh.art, &art) {
        (Some(a), Some(b)) => a.size == b.size && a.rgba == b.rgba,
        (None, None) => true,
        _ => false,
    };
    if sh.track == track && art_same {
        return;
    }
    sh.track = track;
    sh.art = art;
    sh.generation += 1;
    drop(sh);
    if let Some(c) = ctx.get() {
        c.request_repaint();
    }
}

/// 어두운 배경에서 읽히도록, 배경용은 어둡게·강조용은 밝게.
fn shade(c: Color32, k: f32) -> Color32 {
    Color32::from_rgb((c.r() as f32 * k) as u8, (c.g() as f32 * k) as u8, (c.b() as f32 * k) as u8)
}

fn bright(c: Color32) -> Color32 {
    let m = c.r().max(c.g()).max(c.b()).max(1) as f32;
    let k = 235.0 / m;
    Color32::from_rgb((c.r() as f32 * k).min(255.0) as u8, (c.g() as f32 * k).min(255.0) as u8, (c.b() as f32 * k).min(255.0) as u8)
}

impl Widget for Media {
    fn span(&self) -> usize {
        2
    }

    fn update(&mut self, ctx: &egui::Context) {
        let _ = self.ctx.set(ctx.clone());
        let sh = self.shared.lock().unwrap();
        if sh.generation == self.seen {
            return;
        }
        self.seen = sh.generation;
        self.track = sh.track.clone();
        if let Some(t) = &self.track {
            theme::ensure_cjk(ctx, &format!("{}{}{}", t.app, t.title, t.artist));
        }
        self.tint = sh.art.as_ref().map(|a| a.tint);
        self.texture = sh.art.as_ref().map(|a| {
            let img = egui::ColorImage::from_rgba_unmultiplied(a.size, &a.rgba);
            // 밉맵: 같은 텍스처를 아이콘(40~64점)으로 크게 줄여 그릴 때 거칠어지지 않게.
            ctx.load_texture("now-playing-art", img, egui::TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear)))
        });
        self.blur = sh.art.as_ref().map(|a| ctx.load_texture("now-playing-blur", egui::ColorImage::from_rgba_unmultiplied(a.blur_size, &a.blur), egui::TextureOptions::LINEAR));
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        let fill = self.tint.map_or(theme::TILE, |c| shade(c, 0.42));
        let r = tile(ui, fill);
        let art = Rect::from_min_size(at(r, 16.0, 16.0), vec2(64.0, 64.0));
        match &self.texture {
            Some(tex) => egui::Image::from_texture((tex.id(), art.size())).uv(crop_uv(tex.size(), 1.0)).corner_radius(12).paint_at(ui, art),
            None => {
                ui.painter().rect_filled(art, 12.0, theme::TILE_RAISED);
                ui.painter().text(art.center(), Align2::CENTER_CENTER, glyph::MUSIC, theme::icon(26.0), theme::SECONDARY);
            }
        }
        let x = art.max.x + 14.0;
        let max_w = r.max.x - 16.0 - x;
        let p = ui.painter().clone();
        let Some(t) = &self.track else {
            p.text(pos2(x, art.center().y), Align2::LEFT_CENTER, theme::tr("재생 중인 미디어 없음", "Nothing playing"), theme::text(13.0), theme::SECONDARY);
            return;
        };
        p.text(pos2(x, r.min.y + 18.0), Align2::LEFT_TOP, fit(&p, &t.app, theme::text(11.0), max_w), theme::text(11.0), Color32::from_white_alpha(150));
        let title = if t.title.is_empty() { theme::tr("제목 없음", "Untitled") } else { &t.title };
        p.text(pos2(x, r.min.y + 36.0), Align2::LEFT_TOP, fit(&p, title, theme::bold(15.0), max_w), theme::bold(15.0), theme::LABEL);
        p.text(pos2(x, r.min.y + 58.0), Align2::LEFT_TOP, fit(&p, &t.artist, theme::text(13.0), max_w), theme::text(13.0), Color32::from_white_alpha(170));

        let cy = r.max.y - 30.0;
        let cx = r.center().x;
        if icon_button(ui, pos2(cx - 64.0, cy), 40.0, glyph::PREV, Color32::TRANSPARENT, "prev") {
            self.send(Msg::Prev);
        }
        let play = if t.playing { glyph::PAUSE } else { glyph::PLAY };
        if icon_button(ui, pos2(cx, cy), 46.0, play, Color32::TRANSPARENT, "toggle") {
            self.send(Msg::Toggle);
        }
        if icon_button(ui, pos2(cx + 64.0, cy), 40.0, glyph::NEXT, Color32::TRANSPARENT, "next") {
            self.send(Msg::Next);
        }
    }

    fn dock_width(&self) -> f32 {
        3.86
    }

    /// 아이콘: 앨범아트(없으면 음표).
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        let r = super::dock_tile(ui);
        let art = r.shrink(r.height() * 0.14);
        match &self.texture {
            Some(tex) => egui::Image::from_texture((tex.id(), art.size())).uv(crop_uv(tex.size(), 1.0)).corner_radius(6).paint_at(ui, art),
            None => {
                ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph::MUSIC, theme::icon(20.0), theme::DOCK_SECONDARY);
            }
        }
    }

    /// 원본 Dock 지금 재생 중(dock-reference.png): 왼쪽 앨범아트, 제목(굵게)·아티스트(회색, 굵게)·진행 막대,
    /// 오른쪽 회색 원 버튼 ◀◀ ▶ ▶▶. 위치는 원본 실측 비율(칸 높이 기준).
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        let r = super::dock_tile(ui);
        let h = r.height();
        let at = |x: f32, y: f32| pos2(r.min.x + x * h, r.min.y + y * h);
        let art = Rect::from_center_size(at(0.505, 0.5), vec2(0.71 * h, 0.71 * h));
        match &self.texture {
            Some(tex) => egui::Image::from_texture((tex.id(), art.size())).uv(crop_uv(tex.size(), 1.0)).corner_radius(4).paint_at(ui, art),
            None => {
                ui.painter().rect_filled(art, 4.0, theme::DOCK_CONTROL);
                ui.painter().text(art.center(), Align2::CENTER_CENTER, glyph::MUSIC, theme::icon(16.0), theme::DOCK_SECONDARY);
            }
        }
        let p = ui.painter().clone();
        let max_w = 1.3 * h;
        let (title, artist, playing) = match &self.track {
            Some(t) => (if t.title.is_empty() { theme::tr("제목 없음", "Untitled") } else { t.title.as_str() }, t.artist.as_str(), t.playing),
            // 칸이 좁아(1.3H) 긴 문구는 잘린다: 짧은 문구 두 줄로.
            None => (theme::tr("재생 중 아님", "Not playing"), theme::tr("미디어 없음", "No media"), false),
        };
        let font = theme::bold(10.0);
        p.text(at(1.0, 0.275), Align2::LEFT_CENTER, fit(&p, title, font.clone(), max_w), font.clone(), theme::LABEL);
        p.text(at(1.0, 0.546), Align2::LEFT_CENTER, fit(&p, artist, font.clone(), max_w), font, theme::DOCK_SECONDARY);
        let Some(track) = &self.track else { return };
        // 진행 막대: 회색 바탕 위 밝은 회색, 끝이 둥글다.
        if let Some(frac) = progress(track, filetime_now()) {
            let bar = Rect::from_min_size(at(1.0, 0.746 - 0.0375), vec2(1.23 * h, 0.075 * h));
            p.rect_filled(bar, bar.height() / 2.0, Color32::from_rgb(88, 89, 89));
            let fill = Rect::from_min_size(bar.min, vec2((bar.width() * frac).max(bar.height()), bar.height()));
            p.rect_filled(fill, bar.height() / 2.0, Color32::from_rgb(186, 188, 189));
        }
        if round_button(ui, at(2.55, 0.5), 0.375 * h, Shape::Rewind, theme::DOCK_CONTROL, "dock-prev") {
            self.send(Msg::Prev);
        }
        if round_button(ui, at(3.04, 0.5), 0.5 * h, if playing { Shape::Pause } else { Shape::Play }, theme::DOCK_CONTROL, "dock-toggle") {
            self.send(Msg::Toggle);
        }
        if round_button(ui, at(3.54, 0.5), 0.375 * h, Shape::Forward, theme::DOCK_CONTROL, "dock-next") {
            self.send(Msg::Next);
        }
    }

    fn pop_size(&self, h: f32) -> egui::Vec2 {
        match &self.texture {
            Some(tex) => art_pop_size(tex.size(), h),
            None => vec2(self.dock_width() * h, h),
        }
    }

    /// 연 칸(모양 = 썸네일 비율): 같은 그림을 흐리고 어둡게 깐 위 가운데에 썸네일을 원래 픽셀 크기로(사용자 선택, 늘리면 흐려서),
    /// 아래쪽에 제목·아티스트(왼쪽), ◀◀ ▶ ▶▶(오른쪽), 진행 막대(맨 아래). 썸네일이 없으면 원래 칸.
    fn pop_ui(&mut self, ui: &mut egui::Ui) {
        let (Some(tex), Some(track)) = (self.texture.clone(), self.track.clone()) else { return self.dock_ui(ui) };
        let r = ui.max_rect();
        let radius = super::DOCK_TILE_RADIUS;
        // 바탕: 같은 그림을 흐리고 어둡게 꽉 채운다. 그 위 가운데에 원래 그림을 원래 픽셀 크기로(늘리면 흐려서).
        let back = self.blur.clone().unwrap_or_else(|| tex.clone());
        egui::Image::from_texture((back.id(), r.size())).uv(crop_uv(back.size(), r.aspect_ratio())).tint(Color32::from_gray(120)).corner_radius(radius).paint_at(ui, r);
        let room = Rect::from_min_max(pos2(r.min.x + 12.0, r.min.y + 8.0), pos2(r.max.x - 12.0, r.max.y - 60.0));
        let art = sharp_rect(tex.size(), ui.ctx().pixels_per_point(), room);
        ui.painter().rect_filled(art.translate(vec2(0.0, 2.0)).expand(1.0), 7.0, Color32::from_black_alpha(80));
        egui::Image::from_texture((tex.id(), art.size())).corner_radius(6).paint_at(ui, art);
        let p = ui.painter().clone();
        // 아래 64점을 위(투명)→아래(짙게)로 어둡게. 맨 아래 둥근 모서리 부분은 같은 색의 둥근 판으로.
        let shade = Color32::from_black_alpha(170);
        let fade = Rect::from_min_max(pos2(r.min.x, r.max.y - 64.0), pos2(r.max.x, r.max.y - radius));
        let mut mesh = egui::Mesh::default();
        for (pt, c) in [(fade.left_top(), Color32::TRANSPARENT), (fade.right_top(), Color32::TRANSPARENT), (fade.right_bottom(), shade), (fade.left_bottom(), shade)] {
            mesh.colored_vertex(pt, c);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        p.add(mesh);
        let corner = radius as u8;
        p.rect_filled(Rect::from_min_max(pos2(r.min.x, fade.max.y), r.max), egui::CornerRadius { nw: 0, ne: 0, sw: corner, se: corner }, shade);

        let cy = r.max.y - 38.0;
        let next = pos2(r.max.x - 25.0, cy);
        let toggle = next - vec2(36.0, 0.0);
        let prev = toggle - vec2(36.0, 0.0);
        let (x, max_w) = (r.min.x + 12.0, prev.x - 13.0 - 8.0 - (r.min.x + 12.0));
        let title = if track.title.is_empty() { theme::tr("제목 없음", "Untitled") } else { track.title.as_str() };
        p.text(pos2(x, cy - 8.0), Align2::LEFT_CENTER, fit(&p, title, theme::bold(13.0), max_w), theme::bold(13.0), theme::LABEL);
        p.text(pos2(x, cy + 9.0), Align2::LEFT_CENTER, fit(&p, &track.artist, theme::text(11.0), max_w), theme::text(11.0), theme::DOCK_SECONDARY);
        if let Some(frac) = progress(&track, filetime_now()) {
            let bar = Rect::from_min_max(pos2(r.min.x + 12.0, r.max.y - 14.0), pos2(r.max.x - 12.0, r.max.y - 10.0));
            p.rect_filled(bar, 2.0, Color32::from_white_alpha(70));
            p.rect_filled(Rect::from_min_size(bar.min, vec2((bar.width() * frac).max(bar.height()), bar.height())), 2.0, Color32::from_white_alpha(220));
        }
        if round_button(ui, prev, 26.0, Shape::Rewind, theme::DOCK_CONTROL, "pop-prev") {
            self.send(Msg::Prev);
        }
        if round_button(ui, toggle, 32.0, if track.playing { Shape::Pause } else { Shape::Play }, theme::DOCK_CONTROL, "pop-toggle") {
            self.send(Msg::Toggle);
        }
        if round_button(ui, next, 26.0, Shape::Forward, theme::DOCK_CONTROL, "pop-next") {
            self.send(Msg::Next);
        }
    }

    fn next_wake(&self, expanded: bool) -> Option<std::time::Duration> {
        // 진행 막대가 움직이도록 재생 중에만 1초마다. 막대는 열린 칸에만 있다(줄 아이콘은 앨범아트뿐).
        (expanded && self.track.as_ref().is_some_and(|t| t.playing && t.end > 0.0)).then_some(std::time::Duration::from_secs(1))
    }

    fn live(&self) -> bool {
        self.track.as_ref().is_some_and(|t| t.playing)
    }

    /// 왼쪽 앨범아트, 오른쪽 막대 네 개(다이내믹 아일랜드의 파형 자리). 막대는 소리 크기를 따라 움직이고, 보일 때만 다시 그린다.
    fn paint_live(&self, painter: &egui::Painter, rect: Rect) {
        let side = rect.height() - 12.0;
        let art = Rect::from_min_size(pos2(rect.min.x + 8.0, rect.min.y + 6.0), vec2(side, side));
        match &self.texture {
            Some(tex) => {
                painter.add(egui::epaint::RectShape::filled(art, 6.0, Color32::WHITE).with_texture(tex.id(), crop_uv(tex.size(), 1.0)));
            }
            None => {
                painter.text(art.center(), Align2::CENTER_CENTER, glyph::MUSIC, theme::icon(14.0), theme::LABEL);
            }
        }
        let env = self.level.borrow_mut().read();
        let heights = level::bands(env, self.born.elapsed().as_secs_f32());
        // 앨범아트 색에서 시작해 고음 자리로 갈수록 밝아지는 막대, 뒤에 옅은 빛.
        let low = self.tint.map_or(theme::GREEN, bright);
        let high = low.lerp_to_gamma(Color32::WHITE, 0.55);
        let (bar_w, gap) = (3.0, 2.2);
        let x0 = rect.max.x - 18.0 - level::BANDS as f32 * (bar_w + gap) + gap;
        for (i, h) in heights.into_iter().enumerate() {
            let c = low.lerp_to_gamma(high, i as f32 / (level::BANDS - 1) as f32);
            let bar = Rect::from_center_size(pos2(x0 + i as f32 * (bar_w + gap) + bar_w / 2.0, rect.center().y), vec2(bar_w, (rect.height() - 12.0) * h));
            painter.rect_filled(bar.expand(1.5), 3.0, c.gamma_multiply(0.18 * h));
            painter.rect_filled(bar, bar_w / 2.0, c);
        }
        // 막대를 실제로 그릴 때만 다시 그린다(소리가 나면 약 30fps, 거의 없으면 5fps). 얇은 선·숨김·패널에선 여기 오지 않는다.
        painter.ctx().request_repaint_after(if env.fast.max(env.slow) < 0.01 { QUIET_FRAME } else { BAR_FRAME });
    }
}

const BAR_FRAME: std::time::Duration = std::time::Duration::from_millis(33);
const QUIET_FRAME: std::time::Duration = std::time::Duration::from_millis(200);


#[cfg(test)]
mod tests {
    use super::{Track, app_name, art_pop_size, box_blur, crop_uv, fit_long, progress, sharp_rect};
    use super::ART_MAX;

    fn art_scale(w: u32, h: u32) -> (u32, u32) {
        fit_long(w, h, ART_MAX)
    }

    #[test]
    fn sharp_art_keeps_its_pixel_size_and_only_shrinks() {
        let room = Rect::from_min_max(pos2(12.0, 8.0), pos2(268.0, 97.0));
        let r = sharp_rect([150, 83], 1.0, room);
        assert_eq!(r.size(), vec2(150.0, 83.0), "배율 1이면 원래 픽셀 그대로");
        assert_eq!(r.min, r.min.round(), "픽셀 경계");
        assert!((sharp_rect([150, 83], 1.5, room).size() - vec2(100.0, 83.0 / 1.5)).length() < 1e-3, "배율 1.5면 픽셀 수 그대로 작은 점");
        let big = sharp_rect([600, 600], 1.0, room);
        assert!(big.width() <= room.width() && big.height() <= room.height() + 0.01, "칸보다 크면 줄인다");
    }

    #[test]
    fn blur_keeps_flat_images_flat_and_spreads_a_dot() {
        let flat = vec![100u8; 6 * 4 * 4];
        assert_eq!(box_blur(&flat, 6, 4, 2), flat);
        let mut dot = vec![0u8; 9 * 9 * 4];
        dot[(4 * 9 + 4) * 4] = 255;
        let out = box_blur(&dot, 9, 9, 1);
        assert!(out[(4 * 9 + 4) * 4] < 255 && out[(4 * 9 + 3) * 4] > 0, "가운데는 약해지고 옆으로 번진다");
    }

    #[test]
    fn art_is_shrunk_but_never_enlarged_keeping_its_shape() {
        assert_eq!(art_scale(150, 83), (150, 83), "작은 브라우저 썸네일은 그대로");
        assert_eq!(art_scale(640, 640), (512, 512), "큰 커버는 줄인다");
        assert_eq!(art_scale(0, 0), (1, 1));
        assert_eq!(art_scale(2000, 1), (512, 1), "짧은 변은 0이 되지 않는다");
    }
    use eframe::egui::{Rect, pos2, vec2};

    #[test]
    fn opened_tile_takes_the_thumbnail_shape_within_limits() {
        let h = 56.0;
        assert_eq!(art_pop_size([1920, 1080], h), vec2(280.0, 157.5), "영상: 16:9");
        assert_eq!(art_pop_size([640, 640], h), vec2(280.0, 280.0), "음악: 정사각 커버");
        assert_eq!(art_pop_size([1080, 1920], h), vec2(280.0, 280.0 / 0.75), "세로 영상은 3:4까지");
        assert_eq!(art_pop_size([0, 0], h), vec2(280.0, 280.0), "크기를 모르면 정사각");
    }

    #[test]
    fn square_crop_takes_the_middle() {
        assert_eq!(crop_uv([200, 100], 1.0), Rect::from_min_max(pos2(0.25, 0.0), pos2(0.75, 1.0)));
        assert_eq!(crop_uv([100, 200], 1.0), Rect::from_min_max(pos2(0.0, 0.25), pos2(1.0, 0.75)));
        assert_eq!(crop_uv([100, 100], 1.0), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)));
    }

    #[test]
    fn seek_stays_inside_the_track() {
        assert_eq!(super::seek_target(30.0, 120.0, 10.0), 40.0);
        assert_eq!(super::seek_target(5.0, 120.0, -10.0), 0.0);
        assert_eq!(super::seek_target(115.0, 120.0, 10.0), 120.0);
        assert_eq!(super::seek_target(115.0, 0.0, 10.0), 125.0);
    }

    #[test]
    fn progress_adds_time_since_last_update_only_while_playing() {
        let t = Track { position: 30.0, updated: 1_000_000_000, end: 120.0, playing: true, ..Default::default() };
        assert_eq!(progress(&t, 1_000_000_000 + 30 * 10_000_000), Some(0.5));
        assert_eq!(progress(&Track { playing: false, ..t.clone() }, 1_000_000_000 + 30 * 10_000_000), Some(0.25));
        assert_eq!(progress(&Track { end: 0.0, ..t.clone() }, 0), None, "길이를 모르면 막대 없음");
        assert_eq!(progress(&t, i64::MAX / 2), Some(1.0), "끝을 넘지 않는다");
    }

    #[test]
    fn app_name_from_aumid() {
        assert_eq!(app_name("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), "Spotify");
        assert_eq!(app_name("Chrome"), "Chrome");
        assert_eq!(app_name("MSEdge"), "Edge");
        assert_eq!(app_name("vlc.exe"), "vlc");
    }

    /// 지금 미디어 세션이 이전·다음·탐색을 지원한다고 알리는지 읽기만 한다: cargo test -- --ignored --nocapture media_controls
    #[test]
    #[ignore]
    fn media_controls_probe() {
        use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;
        let mgr = Manager::RequestAsync().unwrap().join().unwrap();
        for s in mgr.GetSessions().unwrap() {
            let c = s.GetPlaybackInfo().unwrap().Controls().unwrap();
            let t = s.GetTimelineProperties().unwrap();
            println!(
                "app={} prev={} next={} toggle={} seek={} pos={:?} end={:?}",
                s.SourceAppUserModelId().unwrap(),
                c.IsPreviousEnabled().unwrap(),
                c.IsNextEnabled().unwrap(),
                c.IsPlayPauseToggleEnabled().unwrap(),
                c.IsPlaybackPositionEnabled().unwrap(),
                t.Position().unwrap().Duration,
                t.EndTime().unwrap().Duration
            );
            // 썸네일 크기와 위·아래·왼·오른쪽 검은 줄 수(영상 비율을 썸네일에서 읽을 수 있는지).
            let props = s.TryGetMediaPropertiesAsync().unwrap().join().unwrap();
            let kind = props.PlaybackType().ok().and_then(|v| v.Value().ok()).map(|v| v.0);
            let Ok(r) = props.Thumbnail() else {
                println!("  type={kind:?} thumb=none");
                continue;
            };
            use windows::Graphics::Imaging::*;
            use windows::core::Interface;
            let stream = r.OpenReadAsync().unwrap().join().unwrap().cast::<windows::Storage::Streams::IRandomAccessStream>().unwrap();
            let dec = BitmapDecoder::CreateAsync(&stream).unwrap().join().unwrap();
            let (w, h) = (dec.OrientedPixelWidth().unwrap(), dec.OrientedPixelHeight().unwrap());
            let px = dec.GetPixelDataAsync().unwrap().join().unwrap().DetachPixelData().unwrap().to_vec();
            let fmt = dec.BitmapPixelFormat().unwrap();
            let dark = |x: u32, y: u32| px[((y * w + x) * 4) as usize..][..3].iter().all(|&c| c < 20);
            let rows = |ys: &mut dyn Iterator<Item = u32>| ys.take_while(|&y| (0..w).all(|x| dark(x, y))).count();
            let cols = |xs: &mut dyn Iterator<Item = u32>| xs.take_while(|&x| (0..h).all(|y| dark(x, y))).count();
            println!(
                "  type={kind:?} thumb={w}x{h} fmt={fmt:?} black top={} bottom={} left={} right={}",
                rows(&mut (0..h)),
                rows(&mut (0..h).rev()),
                cols(&mut (0..w)),
                cols(&mut (0..w).rev())
            );
        }
    }
}
