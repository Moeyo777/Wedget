//! 즐겨찾는 앱(0009): 2×2 아이콘. 누르면 실행, 우클릭하면 목록에서 뺀다(파일은 건드리지 않는다), "+"로 추가.
//! 실행은 인자·관리자 권한 없이 ShellExecute "open"만. 아이콘 추출과 파일 고르기는 작업 스레드에서.
use super::{Signal, Widget, at, tile};
use crate::layout::{SETTLE, Spring, VANISH};
use crate::config::{self, MAX_APPS};
use crate::theme;
use eframe::egui::{self, Align2, Color32, Pos2, Rect, pos2, vec2};
use std::time::{Duration, Instant};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use windows::Win32::{
    Foundation::SIZE,
    Graphics::Gdi::{BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDIBits, GetObjectW},
    System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx},
    UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY},
};
use windows::core::HSTRING;

const ICON_PX: i32 = 96;

struct Icon {
    size: usize,
    rgba: Vec<u8>,
}

#[derive(Default)]
struct Shared {
    icons: HashMap<String, Option<Icon>>,
    picked: Option<String>,
}

/// 추가·제거 애니메이션이 끝나는 시간. 그 뒤로는 다시 그리기를 요청하지 않는다.
const ANIM_SECS: f32 = 0.7;
const ANIM_FRAME: Duration = Duration::from_millis(16);
/// "+" 칸의 애니메이션 키(경로와 겹치지 않음).
const ADD_KEY: &str = "\0add";

/// 시작 시각 기준 닫힌 식이라 패널이 접혀 있던 동안 흐른 시간도 그대로 반영된다(다시 펼치면 끝 상태).
#[derive(Default)]
struct Anim {
    /// 새로 추가된 아이콘: 작게 시작해 살짝 튕기며 커진다.
    appear: HashMap<String, Instant>,
    /// 앞 칸이 빠져 자리가 바뀐 아이콘: 옛 자리(왼쪽 위)에서 미끄러져 온다.
    moved: HashMap<String, (Pos2, Instant)>,
    /// 빠지는 아이콘: 옛 자리에서 작아지며 사라진다(누를 수 없음).
    leaving: Vec<(String, Rect, Instant)>,
}

impl Anim {
    fn busy(&self) -> bool {
        let live = |t: &Instant| t.elapsed().as_secs_f32() < ANIM_SECS;
        self.appear.values().any(live) || self.moved.values().any(|(_, t)| live(t)) || self.leaving.iter().any(|(_, _, t)| live(t))
    }

    fn forget_finished(&mut self) {
        let live = |t: &Instant| t.elapsed().as_secs_f32() < ANIM_SECS;
        self.appear.retain(|_, t| live(t));
        self.moved.retain(|_, (_, t)| live(t));
        self.leaving.retain(|(_, _, t)| live(t));
    }
}

/// 0 → 1로 살짝 튕기며(아이콘 크기) 또는 미끄러지며(자리) 가는 진행도.
fn settle(t: f32) -> f32 {
    1.0 - Spring::rest(1.0).retarget(0.0, 0.0, SETTLE).sample(t).0
}

/// 1 → 0으로 빠르게 줄어드는 진행도(빠지는 아이콘).
fn vanish(t: f32) -> f32 {
    Spring::rest(1.0).retarget(0.0, 0.0, VANISH).sample(t).0.max(0.0)
}

pub struct Apps {
    apps: Vec<String>,
    shared: Arc<Mutex<Shared>>,
    ctx: Arc<OnceLock<egui::Context>>,
    textures: HashMap<String, egui::TextureHandle>,
    anim: Anim,
    last_tile: Rect,
    /// 시험용 `--apps-demo`: 1초 뒤 앱 하나를 넣고 2.6초 뒤 첫 앱을 뺀다(파일 고르기 창 없이 애니메이션 확인).
    demo: Option<(Instant, u8)>,
}

impl Apps {
    pub fn new(apps: Vec<String>) -> Self {
        let demo = std::env::args().any(|a| a == "--apps-demo").then(|| (Instant::now(), 0));
        let me = Self { apps, shared: Default::default(), ctx: Default::default(), textures: HashMap::new(), anim: Anim::default(), last_tile: Rect::from_min_size(Pos2::ZERO, vec2(140.0, 140.0)), demo };
        me.load_icons(me.apps.clone());
        me
    }

    fn add(&mut self, path: String) {
        if !launchable(&path) || self.apps.contains(&path) || self.apps.len() >= MAX_APPS {
            return;
        }
        let from = self.current_min(ADD_KEY, self.slot_min(self.apps.len()));
        self.anim.moved.insert(ADD_KEY.into(), (from, Instant::now()));
        self.apps.push(path.clone());
        self.anim.appear.insert(path.clone(), Instant::now());
        self.save();
        self.load_icons(vec![path]);
    }

    /// 목록에서 빼고 바로 저장한다. 사라지는 모습과 뒤 칸이 당겨지는 모습만 따로 그린다.
    fn remove(&mut self, i: usize, slot: Rect) {
        let path = self.apps.remove(i);
        self.anim.leaving.push((path.clone(), slot, Instant::now()));
        self.anim.appear.remove(&path);
        // 지금 보이는 자리(이미 미끄러지는 중이면 그 중간 위치)에서 새 자리로: 연달아 빼도 튀지 않는다.
        let starts: Vec<(String, Pos2)> =
            self.apps.iter().enumerate().skip(i).map(|(j, p)| (p.clone(), self.current_min(p, self.slot_min(j + 1)))).collect();
        for (p, from) in starts {
            self.anim.moved.insert(p, (from, Instant::now()));
        }
        // 앱이 가득 차 있던 때는 "+"가 없었으니 미끄러지지 않고 제자리에 나타난다(칸 밖에서 들어오지 않게).
        if self.apps.len() + 1 < MAX_APPS {
            let from = self.current_min(ADD_KEY, self.slot_min(self.apps.len() + 1));
            self.anim.moved.insert(ADD_KEY.into(), (from, Instant::now()));
        } else {
            self.anim.moved.remove(ADD_KEY);
        }
        self.save();
    }

    /// 지금 그려지고 있는 왼쪽 위 위치: 미끄러지는 중이면 중간, 아니면 원래 자리(`target`).
    fn current_min(&self, key: &str, target: Pos2) -> Pos2 {
        match self.anim.moved.get(key) {
            Some((from, t)) => *from + (target - *from) * settle(t.elapsed().as_secs_f32()),
            None => target,
        }
    }

    /// 칸 위치는 칸 크기만으로 정해지므로, 그리기 전에도 마지막으로 그린 칸 기준으로 계산할 수 있다.
    fn slot_min(&self, i: usize) -> Pos2 {
        let (pad, gap, cell) = slot_metrics(self.last_tile);
        at(self.last_tile, pad + (i % 2) as f32 * (cell + gap), pad + (i / 2) as f32 * (cell + gap))
    }

    fn load_icons(&self, paths: Vec<String>) {
        let (shared, ctx) = (self.shared.clone(), self.ctx.clone());
        std::thread::Builder::new()
            .name("app-icons".into())
            .spawn(move || {
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                }
                for p in paths {
                    let icon = extract_icon(&p).ok();
                    shared.lock().unwrap().icons.insert(p, icon);
                    if let Some(c) = ctx.get() {
                        c.request_repaint();
                    }
                }
            })
            .ok();
    }

    fn save(&self) {
        let mut cfg = config::load();
        cfg.apps = self.apps.clone();
        let _ = config::save(&cfg); // shortcut: 저장 실패는 다음 실행 때 목록이 되돌아가는 것으로 끝난다, 로그 모듈이 생기면 남긴다.
    }

    fn open_picker(&self) {
        let (shared, ctx) = (self.shared.clone(), self.ctx.clone());
        Signal::Modal.set(true);
        std::thread::Builder::new()
            .name("app-picker".into())
            .spawn(move || {
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                }
                let picked = pick_file();
                shared.lock().unwrap().picked = picked;
                Signal::Modal.set(false);
                Signal::Refocus.set(true); // 고르기 창이 닫히면 패널로 포커스를 돌려 바깥 클릭으로 접히게.
                if let Some(c) = ctx.get() {
                    c.request_repaint();
                }
            })
            .is_err()
            .then(|| Signal::Modal.set(false)); // 스레드를 못 띄우면 "고르는 중"을 풀어 패널이 다시 접히게
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// 탐색기와 같은 아이콘(96px, 바로 가기도). BGRA(미리 곱한 알파) → RGBA.
fn extract_icon(path: &str) -> windows::core::Result<Icon> {
    unsafe {
        let factory: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
        let hbm = factory.GetImage(SIZE { cx: ICON_PX, cy: ICON_PX }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)?;
        let mut bm = BITMAP::default();
        GetObjectW(hbm.into(), size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as *mut _));
        let (w, h) = (bm.bmWidth, bm.bmHeight);
        // 아이콘 크기는 파일(바로 가기·실행 파일)이 정하므로 믿지 않는다: 정사각형·512px 이하만, 크기 계산은 usize로.
        if w != h || !(1..=512).contains(&w) {
            let _ = DeleteObject(hbm.into());
            return Err(windows::core::Error::empty());
        }
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() },
            ..Default::default()
        };
        let mut buf = vec![0u8; w as usize * h as usize * 4];
        let dc = CreateCompatibleDC(None);
        let lines = GetDIBits(dc, hbm, 0, h as u32, Some(buf.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
        let _ = DeleteDC(dc);
        let _ = DeleteObject(hbm.into()); // 비트맵 핸들은 우리가 해제한다.
        if lines == 0 {
            return Err(windows::core::Error::empty());
        }
        for px in buf.chunks_exact_mut(4) {
            px.swap(0, 2);
        }
        Ok(Icon { size: w as usize, rgba: buf })
    }
}

fn pick_file() -> Option<String> {
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    let mut buf = vec![0u16; 1024];
    let filter: Vec<u16> = format!("{} (*.exe, *.lnk)\0*.exe;*.lnk\0\0", theme::tr("앱", "Apps")).encode_utf16().collect();
    let title = wide(theme::tr("즐겨찾는 앱 추가", "Add a favorite app"));
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    // 바로 가기는 따라가지 않고 그대로 둔다(작업 폴더·인자를 바로 가기가 가진다).
    ofn.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_NODEREFERENCELINKS;
    if unsafe { GetOpenFileNameW(&mut ofn) } == 0 {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(0);
    Some(String::from_utf16_lossy(&buf[..end]))
}

/// 인자 없이, 관리자 권한 요청 없이 연다.
fn launch(path: &str) {
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let (op, file) = (wide("open"), wide(path));
    unsafe { ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
}

/// 로컬 드라이브의 .exe·.lnk 절대 경로만 실행한다. 설정 파일이 바뀌어도 네트워크 경로·URL·다른 종류 파일은 열지 않는다.
pub fn launchable(path: &str) -> bool {
    let b = path.as_bytes();
    let drive = b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\';
    let lower = path.to_ascii_lowercase();
    drive && !path.contains("://") && (lower.ends_with(".exe") || lower.ends_with(".lnk"))
}

fn slot_metrics(tile: Rect) -> (f32, f32, f32) {
    let (pad, gap) = (18.0, 14.0);
    (pad, gap, (tile.width() - 2.0 * pad - gap) / 2.0)
}

fn stem(path: &str) -> &str {
    let name = path.rsplit(['\\', '/']).next().unwrap_or(path);
    name.rsplit_once('.').map_or(name, |(s, _)| s)
}

impl Apps {
    /// 아이콘 하나를 크기(scale)·투명도(alpha)와 함께 그린다.
    fn paint_icon(&self, ui: &egui::Ui, path: &str, rect: Rect, scale: f32, alpha: f32) {
        let r = Rect::from_center_size(rect.center(), rect.size() * scale);
        match self.textures.get(path) {
            Some(tex) => egui::Image::from_texture((tex.id(), r.size())).tint(Color32::WHITE.gamma_multiply(alpha)).paint_at(ui, r),
            None => {
                ui.painter().rect_filled(r, 12.0 * scale, theme::TILE_RAISED.gamma_multiply(alpha));
                let initial: String = stem(path).chars().take(1).collect();
                ui.painter().text(r.center(), Align2::CENTER_CENTER, initial, theme::bold(18.0 * scale), theme::LABEL.gamma_multiply(alpha));
            }
        }
    }

    /// 지금 그릴 칸: 자리가 바뀐 중이면 옛 자리에서 미끄러져 온다.
    fn animated_slot(&self, key: &str, target: Rect) -> Rect {
        match self.anim.moved.get(key) {
            Some((from, t)) => Rect::from_min_size(*from + (target.min - *from) * settle(t.elapsed().as_secs_f32()), target.size()),
            None => target,
        }
    }

    fn run_demo(&mut self) {
        let Some((start, step)) = self.demo else { return };
        let t = start.elapsed().as_secs_f32();
        if step == 0 && t > 1.0 {
            self.add(r"C:\Windows\System32\notepad.exe".into());
            self.demo = Some((start, 1));
        } else if step == 1 && t > 2.6 && !self.apps.is_empty() {
            let slot = Rect::from_min_size(self.slot_min(0), vec2(slot_metrics(self.last_tile).2, slot_metrics(self.last_tile).2));
            self.remove(0, slot);
            self.demo = None;
        }
        if let Some(c) = self.ctx.get() {
            c.request_repaint_after(Duration::from_millis(50));
        }
    }
}

impl Widget for Apps {
    fn update(&mut self, ctx: &egui::Context) {
        let _ = self.ctx.set(ctx.clone());
        self.run_demo();
        let picked = self.shared.lock().unwrap().picked.take();
        if let Some(p) = picked {
            self.add(p);
        }
        let mut sh = self.shared.lock().unwrap();
        for (path, icon) in sh.icons.iter_mut() {
            if let Some(i) = icon.take() {
                let img = egui::ColorImage::from_rgba_premultiplied([i.size, i.size], &i.rgba);
                self.textures.insert(path.clone(), ctx.load_texture(format!("app:{path}"), img, egui::TextureOptions::LINEAR));
            }
        }
        drop(sh);
        if !self.anim.busy() {
            self.anim.forget_finished();
            // 빠진 앱의 아이콘 텍스처는 사라지는 모습이 끝난 뒤에 놓는다.
            let keep: Vec<&String> = self.apps.iter().collect();
            self.textures.retain(|p, _| keep.contains(&p));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        let r = tile(ui, theme::TILE);
        self.last_tile = r;
        let (_, _, cell) = slot_metrics(r);
        let slot = |me: &Self, i: usize| Rect::from_min_size(me.slot_min(i), vec2(cell, cell));

        for (path, from, t) in &self.anim.leaving {
            let k = vanish(t.elapsed().as_secs_f32());
            if k > 0.01 {
                self.paint_icon(ui, path, *from, 0.4 + 0.6 * k, k);
            }
        }
        let mut remove = None;
        for (i, path) in self.apps.iter().enumerate() {
            let s = self.animated_slot(path, slot(self, i));
            let (scale, alpha) = match self.anim.appear.get(path) {
                Some(t) => {
                    let e = t.elapsed().as_secs_f32();
                    (0.85 + 0.15 * settle(e), (e / 0.15).min(1.0))
                }
                None => (1.0, 1.0),
            };
            // 클릭 대상은 칸 번호가 아니라 경로로 구분한다: 칸이 밀리는 동안에도 엉뚱한 앱이 눌리지 않게.
            let resp = ui.interact(s, ui.scope_id().with(("app", path.as_str())), egui::Sense::click()).on_hover_text(stem(path));
            let hover = if resp.hovered() { 1.04 } else { 1.0 };
            self.paint_icon(ui, path, s, scale * hover, alpha);
            if resp.clicked() && launchable(path) {
                launch(path);
                Signal::Collapse.set(true); // 새 앱이 앞에 오도록 포커스는 돌려주지 않고 접는다.
            }
            if resp.secondary_clicked() {
                remove = Some((i, s));
            }
        }
        if let Some((i, s)) = remove {
            self.remove(i, s);
        }
        if self.apps.len() < MAX_APPS {
            let s = self.animated_slot(ADD_KEY, slot(self, self.apps.len()));
            let resp = ui.interact(s, ui.scope_id().with("add"), egui::Sense::click()).on_hover_text(theme::tr("앱 추가", "Add app"));
            let fill = if resp.hovered() { theme::TILE_RAISED.gamma_multiply(1.4) } else { theme::TILE_RAISED };
            ui.painter().rect_filled(s, 12.0, fill);
            ui.painter().text(s.center(), Align2::CENTER_CENTER, "+", theme::text(24.0), theme::SECONDARY);
            if resp.clicked() && !Signal::Modal.get() {
                self.open_picker();
            }
        }
        if self.apps.is_empty() {
            ui.painter().text(pos2(r.center().x, r.max.y - 18.0), Align2::CENTER_CENTER, theme::tr("즐겨찾는 앱", "Favorites"), theme::text(11.0), Color32::from_white_alpha(140));
        }
        // 움직이는 동안만 약 60fps로 다시 그린다(끝나면 0).
        if self.anim.busy() {
            ui.ctx().request_repaint_after(ANIM_FRAME);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{launchable, stem};

    #[test]
    fn only_local_exe_or_shortcut_paths_launch() {
        assert!(launchable(r"C:\Program Files\App\app.exe"));
        assert!(launchable(r"D:\Links\Tool.LNK"));
        assert!(!launchable(r"\\server\share\x.exe"), "네트워크 경로");
        assert!(!launchable("https://example.com/x.exe"), "URL");
        assert!(!launchable(r"C:\Windows\System32\cmd.bat"), "다른 종류");
        assert!(!launchable(r"app.exe"), "상대 경로");
    }

    #[test]
    fn stem_drops_folder_and_extension() {
        assert_eq!(stem(r"C:\Program Files\Mozilla Firefox\firefox.exe"), "firefox");
        assert_eq!(stem(r"C:\Users\x\Desktop\Visual Studio Code.lnk"), "Visual Studio Code");
        assert_eq!(stem("noext"), "noext");
    }
}
