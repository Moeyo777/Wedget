//! 지금 재생 중(GSMTC). 세션은 언제든 생기고 사라진다고 본다(0015 측정).
//! WinRT 호출은 작업 스레드 하나에서만 한다. 이벤트가 오면 다시 읽고, 바뀌었을 때만 다시 그려 달라고 한다(대기 CPU 0).
use super::{Widget, at, fit, icon_button, level, tile};
use crate::theme::{self, glyph};
use eframe::egui::{self, Align2, Color32, Rect, pos2, vec2};
use std::sync::{
    Arc, Mutex, OnceLock,
    mpsc::{Receiver, Sender, channel},
};
use windows::{
    Foundation::TypedEventHandler,
    Graphics::Imaging::{
        BitmapAlphaMode, BitmapBounds, BitmapDecoder, BitmapInterpolationMode, BitmapPixelFormat, BitmapTransform,
        ColorManagementMode, ExifOrientationMode,
    },
    Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    },
    Storage::Streams::{IRandomAccessStream, IRandomAccessStreamReference},
    core::{Interface, RuntimeType},
};

const ART_PX: u32 = 128;

#[derive(Clone, PartialEq, Default, Debug)]
struct Track {
    app: String,
    title: String,
    artist: String,
    playing: bool,
}

struct Art {
    rgba: Vec<u8>,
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
    tint: Option<Color32>,
    level: std::cell::RefCell<super::level::Level>,
    born: std::time::Instant,
}

impl Media {
    pub fn spawn() -> Self {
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
        Self { shared, ctx, tx, seen: u64::MAX, track: None, texture: None, tint: None, level: Default::default(), born: std::time::Instant::now() }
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
    };
    Ok((track, p.Thumbnail().ok()))
}

/// 썸네일을 가운데 정사각으로 잘라 ART_PX로 줄이고, 평균색을 위젯 배경색으로 쓴다.
fn decode(r: &IRandomAccessStreamReference) -> windows::core::Result<Art> {
    let stream = r.OpenReadAsync()?.join()?.cast::<IRandomAccessStream>()?;
    let dec = BitmapDecoder::CreateAsync(&stream)?.join()?;
    let (w, h) = (dec.OrientedPixelWidth()?.max(1), dec.OrientedPixelHeight()?.max(1));
    let short = w.min(h);
    let (sw, sh) = ((w * ART_PX).div_ceil(short), (h * ART_PX).div_ceil(short));
    let t = BitmapTransform::new()?;
    t.SetScaledWidth(sw)?;
    t.SetScaledHeight(sh)?;
    t.SetInterpolationMode(BitmapInterpolationMode::Fant)?;
    t.SetBounds(BitmapBounds { X: (sw - ART_PX) / 2, Y: (sh - ART_PX) / 2, Width: ART_PX, Height: ART_PX })?;
    let px = dec
        .GetPixelDataTransformedAsync(
            BitmapPixelFormat::Rgba8,
            BitmapAlphaMode::Straight,
            &t,
            ExifOrientationMode::RespectExifOrientation,
            ColorManagementMode::DoNotColorManage,
        )?
        .join()?;
    let rgba = px.DetachPixelData()?.to_vec();
    Ok(Art { tint: average(&rgba), rgba })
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
        match msg {
            Msg::Toggle => drop(s.TryTogglePlayPauseAsync().and_then(|o| o.join())),
            Msg::Prev => drop(s.TrySkipPreviousAsync().and_then(|o| o.join())),
            Msg::Next => drop(s.TrySkipNextAsync().and_then(|o| o.join())),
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
        let Ok((track, thumb)) = read(&s) else { continue };
        // 썸네일은 제목보다 늦게 바뀌곤 해서 매번 디코딩하고, 픽셀이 같으면 publish가 다시 그리지 않는다.
        let art = thumb.as_ref().and_then(|r| decode(r).ok()).map(Arc::new);
        publish(shared, ctx, Some(track), art);
    }
    Ok(())
}

fn publish(shared: &Mutex<Shared>, ctx: &OnceLock<egui::Context>, track: Option<Track>, art: Option<Arc<Art>>) {
    let mut sh = shared.lock().unwrap();
    let art_same = match (&sh.art, &art) {
        (Some(a), Some(b)) => a.rgba == b.rgba,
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
            let img = egui::ColorImage::from_rgba_unmultiplied([ART_PX as usize, ART_PX as usize], &a.rgba);
            ctx.load_texture("now-playing-art", img, egui::TextureOptions::LINEAR)
        });
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        let fill = self.tint.map_or(theme::TILE, |c| shade(c, 0.42));
        let r = tile(ui, fill);
        let art = Rect::from_min_size(at(r, 16.0, 16.0), vec2(64.0, 64.0));
        match &self.texture {
            Some(tex) => egui::Image::from_texture((tex.id(), art.size())).corner_radius(12).paint_at(ui, art),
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

    fn live(&self) -> bool {
        self.track.as_ref().is_some_and(|t| t.playing)
    }

    /// 왼쪽 앨범아트, 오른쪽 막대 네 개(다이내믹 아일랜드의 파형 자리). 막대는 소리 크기를 따라 움직이고, 보일 때만 다시 그린다.
    fn paint_live(&self, painter: &egui::Painter, rect: Rect) {
        let side = rect.height() - 12.0;
        let art = Rect::from_min_size(pos2(rect.min.x + 8.0, rect.min.y + 6.0), vec2(side, side));
        match &self.texture {
            Some(tex) => {
                painter.add(egui::epaint::RectShape::filled(art, 6.0, Color32::WHITE).with_texture(tex.id(), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))));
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
    use super::app_name;

    #[test]
    fn app_name_from_aumid() {
        assert_eq!(app_name("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), "Spotify");
        assert_eq!(app_name("Chrome"), "Chrome");
        assert_eq!(app_name("MSEdge"), "Edge");
        assert_eq!(app_name("vlc.exe"), "vlc");
    }
}
