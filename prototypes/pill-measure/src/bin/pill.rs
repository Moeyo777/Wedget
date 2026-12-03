// PROTOTYPE (throwaway): issues/0015 투명 알약 창 측정. v1 빌드에 그대로 쓰지 않는다.
// 실행: pill.exe [--fixed] [--capturable] [--exit=초]
//   기본       알약 클릭 → 창 크기를 매 프레임 바꿔 펼친다(OS 창 크기 애니메이션).
//   --fixed    창은 패널 크기로 고정, 안의 모양만 애니메이션한다.
//   --capturable  화면 캡처 제외(WDA_EXCLUDEFROMCAPTURE)를 끈다(스크린샷 확인용).
//   --exit     이 초가 지나면 스스로 종료(기본 900초).
// 모든 측정값은 작업 폴더의 pill.log에 쓴다.
#![windows_subsystem = "windows"]

use eframe::egui;
use std::{
    io::Write,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{FILETIME, HWND, LPARAM, LRESULT, RECT, WPARAM},
    Graphics::Gdi::{CreateRectRgn, SetWindowRgn},
    UI::Shell::{DefSubclassProc, SetWindowSubclass},
    Graphics::Dwm::{DWMNCRP_DISABLED, DWMWA_NCRENDERING_POLICY, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DwmExtendFrameIntoClientArea, DwmFlush, DwmSetWindowAttribute},
    UI::Controls::MARGINS,
    System::{
        ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX},
        Threading::{GetCurrentProcess, GetProcessTimes},
    },
    UI::WindowsAndMessaging::*,
};

const TITLE: &str = "wedget-pill-measure";
const PILL: egui::Vec2 = egui::vec2(180.0, 34.0);
const PANEL: egui::Vec2 = egui::vec2(560.0, 240.0);
const ANIM_SECS: f32 = 0.25;
const TOP_GAP: f32 = 8.0;

static START: OnceLock<Instant> = OnceLock::new();
static LOG: Mutex<Option<std::fs::File>> = Mutex::new(None);
static FRAMES: AtomicU64 = AtomicU64::new(0);

fn log(msg: String) {
    let t = START.get().map(|s| s.elapsed().as_secs_f32()).unwrap_or(0.0);
    if let Some(f) = LOG.lock().unwrap().as_mut() {
        let _ = writeln!(f, "{t:8.2}s {msg}");
    }
}

fn main() {
    START.set(Instant::now()).ok();
    *LOG.lock().unwrap() = std::fs::File::create("pill.log").ok();
    let args: Vec<String> = std::env::args().collect();
    let fixed = args.iter().any(|a| a == "--fixed");
    let capturable = args.iter().any(|a| a == "--capturable");
    let exit_secs: u64 = args.iter().find_map(|a| a.strip_prefix("--exit=")?.parse().ok()).unwrap_or(900);
    log(format!("시작 fixed={fixed} capturable={capturable} exit={exit_secs}s"));

    // 10초마다 프레임 수·CPU·메모리를 남기고, 시간이 되면 스스로 끝낸다(프로세스가 남지 않게).
    std::thread::spawn(move || {
        let (mut f0, mut c0) = (0, cpu_ms());
        for i in 1.. {
            std::thread::sleep(Duration::from_secs(10));
            let (f1, c1) = (FRAMES.load(Ordering::Relaxed), cpu_ms());
            log(format!("[10초] 프레임 {} | CPU {}ms | {}", f1 - f0, c1 - c0, mem()));
            (f0, c0) = (f1, c1);
            if i * 10 >= exit_secs {
                log("자동 종료".into());
                std::process::exit(0);
            }
        }
    });

    let size = if fixed { PANEL } else { PILL };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(TITLE)
            .with_inner_size(size)
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_taskbar(false)
            .with_resizable(false),
        ..Default::default()
    };
    let result = eframe::run_native(
        TITLE,
        options,
        Box::new(move |cc| {
            if !std::env::args().any(|a| a == "--no-font") {
                install_korean_font(&cc.egui_ctx);
            }
            Ok(Box::new(App { fixed, capturable, ..Default::default() }))
        }),
    );
    log(format!("종료 {result:?}"));
}

#[derive(Default)]
struct App {
    media: Arc<Mutex<String>>,
    fixed: bool,
    capturable: bool,
    hwnd: usize,
    expanded: bool,
    t: f32,
    from: f32,
    anim_start: Option<Instant>,
    was_focused: bool,
    anim_dts: Vec<f32>,
}

impl App {
    fn hwnd(&self) -> HWND {
        self.hwnd as HWND
    }

    fn setup(&mut self, ctx: &egui::Context) {
        let wide: Vec<u16> = TITLE.encode_utf16().chain([0]).collect();
        let h = unsafe { FindWindowW(std::ptr::null(), wide.as_ptr()) };
        if h.is_null() {
            return;
        }
        self.hwnd = h as usize;
        unsafe {
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
            // TOOLWINDOW: 작업표시줄·Alt+Tab 제외, NOACTIVATE: 클릭해도 포커스를 안 뺏음.
            // winit이 켜 두는 APPWINDOW는 TOOLWINDOW를 이겨서 작업표시줄·Alt+Tab에 다시 나오게 하므로 끈다.
            SetWindowLongPtrW(h, GWL_EXSTYLE, ((ex & !WS_EX_APPWINDOW) | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) as isize);
            // Win11은 테두리 없는 창에도 1px 테두리·둥근 모서리·그림자를 그린다 → 사각 외곽선이 보인다. 끈다.
            let none = DWMWA_COLOR_NONE;
            let corner = DWMWCP_DONOTROUND;
            let sz = 4u32;
            let r1 = DwmSetWindowAttribute(h, DWMWA_BORDER_COLOR as u32, &none as *const _ as _, sz);
            let r2 = DwmSetWindowAttribute(h, DWMWA_WINDOW_CORNER_PREFERENCE as u32, &corner as *const _ as _, sz);
            // egui-winit이 테두리 없는 창에 켜는 그림자(winit: 위쪽 1px 프레임 확장)를 되돌린다.
            let zero = MARGINS { cxLeftWidth: 0, cxRightWidth: 0, cyTopHeight: 0, cyBottomHeight: 0 };
            let r3 = DwmExtendFrameIntoClientArea(h, &zero);
            // 그래도 남는 그림자는 비클라이언트 렌더링을 꺼야 사라진다.
            let policy = DWMNCRP_DISABLED;
            let r4 = DwmSetWindowAttribute(h, DWMWA_NCRENDERING_POLICY as u32, &policy as *const _ as _, sz);
            log(format!("DWM 테두리 끄기 HRESULT: border 0x{r1:X}, corner 0x{r2:X}, 프레임 확장 0 0x{r3:X}, NC 렌더링 끔 0x{r4:X}"));
            // winit이 남기는 위쪽 1px 비클라이언트 줄을 없앤다: 자기 창만 서브클래스해 클라이언트 = 창 전체로.
            let sub = SetWindowSubclass(h, Some(no_frame), 1, 0);
            let (mut wr, mut cr) = (std::mem::zeroed::<RECT>(), std::mem::zeroed::<RECT>());
            GetWindowRect(h, &mut wr);
            GetClientRect(h, &mut cr);
            log(format!("서브클래스 {sub} | 창 {}x{} 클라이언트 {}x{}", wr.right - wr.left, wr.bottom - wr.top, cr.right, cr.bottom));
            if !self.capturable {
                let ok = SetWindowDisplayAffinity(h, WDA_EXCLUDEFROMCAPTURE);
                log(format!("SetWindowDisplayAffinity(EXCLUDEFROMCAPTURE) = {ok}"));
            }
        }
        let ppp = ctx.input(|i| i.viewport().native_pixels_per_point).unwrap_or(1.0);
        log(format!("hwnd 찾음, DPI 배율 {ppp} | {}", self.styles()));
        self.place(if self.fixed { PANEL } else { PILL }, ctx);
        if self.fixed {
            self.set_region(ctx);
        }
    }

    /// --fixed: 창은 패널 크기 그대로 두고, 클릭·그리기 영역만 현재 모양의 사각형으로 자른다.
    /// 접혀 있을 때 투명한 나머지 부분이 아래 창의 클릭을 막지 않게 한다.
    fn set_region(&self, ctx: &egui::Context) {
        let ppp = ctx.input(|i| i.viewport().native_pixels_per_point).unwrap_or(1.0);
        let s = self.current_size();
        let x0 = ((PANEL.x - s.x) / 2.0 * ppp).floor() as i32;
        let (w, h) = ((s.x * ppp).ceil() as i32, (s.y * ppp).ceil() as i32);
        unsafe { SetWindowRgn(self.hwnd(), CreateRectRgn(x0, 0, x0 + w, h), 1) };
    }

    /// 주 모니터 위쪽 가운데에 물리 픽셀로 배치한다.
    fn place(&self, size: egui::Vec2, ctx: &egui::Context) {
        let ppp = ctx.input(|i| i.viewport().native_pixels_per_point).unwrap_or(1.0);
        let (w, h) = ((size.x * ppp).round() as i32, (size.y * ppp).round() as i32);
        let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) };
        let flags = SWP_NOACTIVATE | SWP_FRAMECHANGED;
        unsafe { SetWindowPos(self.hwnd(), HWND_TOPMOST, (screen_w - w) / 2, (TOP_GAP * ppp) as i32, w, h, flags) };
    }

    fn styles(&self) -> String {
        let ex = unsafe { GetWindowLongPtrW(self.hwnd(), GWL_EXSTYLE) } as u32;
        let mut aff = 0u32;
        unsafe { GetWindowDisplayAffinity(self.hwnd(), &mut aff) };
        let fg = unsafe { GetForegroundWindow() } == self.hwnd();
        let has = |bit: u32| if ex & bit != 0 { "O" } else { "X" };
        format!(
            "ex=0x{ex:08X} TOPMOST {} TOOLWINDOW {} NOACTIVATE {} APPWINDOW {} LAYERED {} | affinity 0x{aff:X} | 포그라운드 {fg}",
            has(WS_EX_TOPMOST),
            has(WS_EX_TOOLWINDOW),
            has(WS_EX_NOACTIVATE),
            has(WS_EX_APPWINDOW),
            has(WS_EX_LAYERED)
        )
    }

    fn set_noactivate(&self, on: bool) {
        unsafe {
            let ex = GetWindowLongPtrW(self.hwnd(), GWL_EXSTYLE) as u32;
            let ex = if on { ex | WS_EX_NOACTIVATE } else { ex & !WS_EX_NOACTIVATE };
            SetWindowLongPtrW(self.hwnd(), GWL_EXSTYLE, ex as isize);
        }
    }

    fn expand(&mut self, ctx: &egui::Context) {
        // 펼칠 때 GSMTC를 한 번 읽어 패널에 보인다(눈으로 확인용). UI 스레드를 막지 않게 별도 스레드.
        let (media, ctx) = (self.media.clone(), ctx.clone());
        std::thread::spawn(move || {
            let text = now_playing().unwrap_or_else(|e| format!("GSMTC 실패: 0x{:08X}", e.code().0));
            log(format!("지금 재생 중 읽음: 세션 {}", text.lines().count()));
            *media.lock().unwrap() = text;
            ctx.request_repaint();
        });
        let fg_before = unsafe { GetForegroundWindow() } == self.hwnd();
        self.set_noactivate(false);
        let ok = unsafe { SetForegroundWindow(self.hwnd()) };
        log(format!("펼치기: 클릭 직후 포그라운드였나 {fg_before}(false면 NOACTIVATE 동작) | SetForegroundWindow={ok} | {}", self.styles()));
        self.start_anim(true);
    }

    fn collapse(&mut self, why: &str) {
        self.set_noactivate(true);
        log(format!("접기({why}) | {}", self.styles()));
        self.start_anim(false);
    }

    fn start_anim(&mut self, expanded: bool) {
        self.expanded = expanded;
        self.from = self.t;
        self.anim_start = Some(Instant::now());
        self.anim_dts.clear();
        if self.fixed && expanded {
            // 매 프레임 영역을 바꾸면 위쪽이 지직거린다 → 펼칠 때만 영역을 풀고 끝나면 다시 자른다.
            // 접을 때는 이미 패널 전체 영역이라 건드리지 않는다(비활성화 순간의 영역 변경이 지직거림 후보).
            unsafe { SetWindowRgn(self.hwnd(), std::ptr::null_mut(), 1) };
        }
    }

    /// 진행도는 시작 시각 기준(벽시계)으로 계산한다. 프레임 간격(dt)을 더하면 대기 뒤 첫 dt가 커서 한 번에 건너뛴다.
    fn animate(&mut self, ctx: &egui::Context) {
        let Some(start) = self.anim_start else { return };
        let target = if self.expanded { 1.0 } else { 0.0 };
        let p = (start.elapsed().as_secs_f32() / ANIM_SECS).min(1.0);
        if p > 0.0 {
            self.anim_dts.push(ctx.input(|i| i.unstable_dt));
        }
        self.t = self.from + (target - self.from) * p;
        if !self.fixed {
            self.place(self.current_size(), ctx);
        }
        if p >= 1.0 {
            self.anim_start = None;
            if self.fixed {
                self.set_region(ctx);
            }
            // 첫 dt는 애니메이션 전 대기 시간이 섞이므로 뺀다.
            let dts = self.anim_dts.get(1..).unwrap_or(&[]);
            let n = dts.len().max(1) as f32;
            let avg = dts.iter().sum::<f32>() / n * 1000.0;
            let max = dts.iter().cloned().fold(0.0, f32::max) * 1000.0;
            log(format!("애니메이션 끝: 프레임 {n}, 평균 {avg:.1}ms(≈{:.0}fps), 최대 {max:.1}ms | {}", 1000.0 / avg, self.styles()));
        } else {
            // vsync가 투명 창에서 먹지 않아 400fps 넘게 돈다. 고정 60fps는 359Hz 모니터에서 고르지 않다
            // → 화면 합성(DWM) 주기마다 한 프레임: 다음 합성까지 기다린 뒤 다시 그린다.
            unsafe { DwmFlush() };
            ctx.request_repaint();
        }
    }

    fn current_size(&self) -> egui::Vec2 {
        let e = 1.0 - (1.0 - self.t).powi(3); // ease-out
        PILL + (PANEL - PILL) * e
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        FRAMES.fetch_add(1, Ordering::Relaxed);
        if self.hwnd == 0 {
            self.setup(ctx);
        }
        // 바깥 클릭 시 접기: 전역 훅 없이, 펼친 동안 활성 창이었다가 비활성화되면 접는다.
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(false));
        if self.expanded && self.was_focused && !focused {
            self.collapse("비활성화");
        }
        self.was_focused = focused;
        self.animate(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let size = self.current_size();
        let full = ui.max_rect();
        let rect = egui::Rect::from_min_size(egui::pos2(full.center().x - size.x / 2.0, full.top()), size);
        let radius = PILL.y / 2.0 + (20.0 - PILL.y / 2.0) * self.t;
        ui.painter().rect_filled(rect, radius, egui::Color32::from_rgba_unmultiplied(18, 18, 20, 240));
        // 글자는 모양과 함께 움직이지 않게: 알약 글자는 제자리에서 빨리 사라지고, 패널 글자는 거의 다 펼친 뒤 나타난다.
        let font = egui::FontId::proportional(14.0);
        let pill_alpha = (1.0 - self.t * 4.0).clamp(0.0, 1.0);
        let panel_alpha = ((self.t - 0.7) / 0.3).clamp(0.0, 1.0);
        if pill_alpha > 0.0 {
            let pos = egui::pos2(full.center().x, full.top() + PILL.y / 2.0);
            ui.painter().text(pos, egui::Align2::CENTER_CENTER, "wedget 측정 중", font.clone(), egui::Color32::WHITE.gamma_multiply(pill_alpha));
        }
        if panel_alpha > 0.0 {
            let text = format!("지금 재생 중 (GSMTC)\n{}\n\n{}", self.media.lock().unwrap(), mem());
            ui.painter().text(rect.left_top() + egui::vec2(20.0, 20.0), egui::Align2::LEFT_TOP, text, font, egui::Color32::WHITE.gamma_multiply(panel_alpha));
        }
        let resp = ui.interact(rect, egui::Id::unique("pill"), egui::Sense::click());
        if resp.clicked() {
            if self.expanded {
                self.collapse("패널 클릭");
            } else {
                self.expand(ui.ctx());
            }
            ui.ctx().request_repaint();
        }
    }
}

unsafe extern "system" fn no_frame(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _id: usize, _data: usize) -> LRESULT {
    if msg == WM_NCCALCSIZE && wp != 0 {
        return 0; // 비클라이언트 영역 없음
    }
    // 비활성화 때 기본 처리가 NC 렌더링이 꺼진 창 위쪽에 고전 테두리를 다시 그린다 → lParam=-1로 "다시 그리지 마".
    // winit은 wParam(활성 여부)만 읽으므로 포커스 추적은 그대로다.
    if msg == WM_NCACTIVATE {
        return unsafe { DefSubclassProc(h, msg, wp, -1) };
    }
    // winit은 포커스 변화 때 확장 스타일을 다시 계산해 TOOLWINDOW를 빼고 APPWINDOW를 켠다 → 바뀌기 직전에 고정한다.
    if msg == WM_STYLECHANGING && wp as i32 == GWL_EXSTYLE {
        let ss = lp as *mut STYLESTRUCT;
        unsafe { (*ss).styleNew = ((*ss).styleNew | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW };
    }
    unsafe { DefSubclassProc(h, msg, wp, lp) }
}

/// 모든 미디어 세션을 "앱 | 상태 | 제목 - 아티스트" 한 줄씩.
fn now_playing() -> windows::core::Result<String> {
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;
    let manager = Manager::RequestAsync()?.join()?;
    let mut lines = Vec::new();
    for s in manager.GetSessions()? {
        let app = s.SourceAppUserModelId()?.to_string();
        let status = match s.GetPlaybackInfo()?.PlaybackStatus()?.0 {
            4 => "재생 중",
            5 => "일시정지",
            _ => "기타",
        };
        let p = s.TryGetMediaPropertiesAsync()?.join()?;
        lines.push(format!("{app} | {status} | {} - {}", p.Title()?, p.Artist()?));
    }
    Ok(if lines.is_empty() { "(세션 없음)".into() } else { lines.join("\n") })
}

fn install_korean_font(ctx: &egui::Context) {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let Ok(bytes) = std::fs::read(format!(r"{windir}\Fonts\malgun.ttf")) else { return };
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("malgun".into(), Arc::new(egui::FontData::from_owned(bytes)));
    fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "malgun".into());
    ctx.set_fonts(fonts);
}

fn mem() -> String {
    let mut c: PROCESS_MEMORY_COUNTERS_EX = unsafe { std::mem::zeroed() };
    c.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut c as *mut _ as *mut PROCESS_MEMORY_COUNTERS, c.cb) };
    format!("작업 집합 {:.1}MB, 전용 {:.1}MB", c.WorkingSetSize as f64 / 1048576.0, c.PrivateUsage as f64 / 1048576.0)
}

fn cpu_ms() -> u64 {
    let z = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut a, mut b, mut k, mut u) = (z, z, z, z);
    unsafe { GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut k, &mut u) };
    let t = |f: FILETIME| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) / 10_000;
    t(k) + t(u)
}
