//! 겹침 규칙(0010): 주 모니터의 앞 창이 전체 화면이면 숨기고, 최대화면 얇은 선.
//! 감지는 OUTOFCONTEXT WinEvent 두 개뿐이다(다른 프로세스에 주입하지 않는다): 앞 창 바뀜(전역),
//! 앞 창 위치·크기 바뀜(그 창의 스레드에만 — 전역으로 걸면 모든 앱의 커서·캐럿 이동이 와서 대기 CPU가 는다).
use eframe::egui;
use std::sync::{
    OnceLock,
    atomic::{AtomicU8, AtomicU64, AtomicUsize, Ordering},
};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONULL, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint, MonitorFromWindow},
    UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent},
    UI::WindowsAndMessaging::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Cover {
    #[default]
    None,
    Maximized,
    Fullscreen,
}

/// 마지막으로 잰 상태(Cover as u8). 바뀔 때만 다시 그리게 해서, 창을 끌어 옮기는 동안에도 프레임이 늘지 않는다.
static LAST: AtomicU8 = AtomicU8::new(u8::MAX);
static OWN: AtomicUsize = AtomicUsize::new(0);
static LOCATION_HOOK: AtomicUsize = AtomicUsize::new(0);
/// 지금 위치를 보는 (프로세스, 스레드). 스레드 번호는 다른 프로세스가 다시 쓸 수 있어 둘 다 비교한다.
static LOCATION_TARGET: AtomicU64 = AtomicU64::new(0);
static CTX: OnceLock<egui::Context> = OnceLock::new();
/// 앞 창이 바뀐 횟수. Dock은 이것이 바뀌면 "항상 위"를 다시 건다.
static FOREGROUND_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn foreground_generation() -> u64 {
    FOREGROUND_GEN.load(Ordering::Relaxed)
}
/// `--log-cover`: 판정마다 창 클래스·스타일·사각형·결과를 남긴다(창 제목은 남기지 않는다).
static LOG: OnceLock<std::sync::Mutex<std::fs::File>> = OnceLock::new();

pub fn enable_log() -> std::path::PathBuf {
    let path = std::env::temp_dir().join("wedget-cover.log");
    if let Ok(f) = std::fs::File::create(&path) {
        let _ = LOG.set(std::sync::Mutex::new(f));
    }
    path
}

fn log(line: String) {
    use std::io::Write;
    if let Some(f) = LOG.get() {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() % 100_000.0);
        let _ = writeln!(f.lock().unwrap(), "{t:10.2} {line}");
    }
}

impl Cover {
    fn from_u8(v: u8) -> Option<Cover> {
        [Cover::None, Cover::Maximized, Cover::Fullscreen].get(v as usize).copied()
    }
}

/// UI 스레드(메시지 루프가 도는 스레드)에서 한 번 부른다.
pub fn install(ctx: &egui::Context, own: HWND) {
    if CTX.set(ctx.clone()).is_err() {
        return;
    }
    OWN.store(own as usize, Ordering::Relaxed);
    measure();
    let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
    unsafe { SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, std::ptr::null_mut(), Some(on_event), 0, 0, flags) };
    watch_location(unsafe { GetForegroundWindow() });
}

/// 위치 훅을 지금 앞 창의 스레드로 옮긴다. 앞 창이 wedget 자신이거나 이미 그 스레드를 보고 있으면 그대로 둔다.
fn watch_location(fg: HWND) {
    if fg.is_null() || fg as usize == OWN.load(Ordering::Relaxed) {
        return;
    }
    let mut pid = 0u32;
    let tid = unsafe { GetWindowThreadProcessId(fg, &mut pid) };
    let target = (pid as u64) << 32 | tid as u64;
    if LOCATION_TARGET.swap(target, Ordering::Relaxed) == target && LOCATION_HOOK.load(Ordering::Relaxed) != 0 {
        return;
    }
    let new = unsafe { SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE, std::ptr::null_mut(), Some(on_event), pid, tid, WINEVENT_OUTOFCONTEXT) };
    log(format!("location hook on {} -> {}", class_name(fg), if new.is_null() { "FAILED" } else { "ok" }));
    let old = LOCATION_HOOK.swap(new as usize, Ordering::Relaxed);
    if old != 0 {
        unsafe { UnhookWinEvent(old as HWINEVENTHOOK) };
    }
}

unsafe extern "system" fn on_event(_h: HWINEVENTHOOK, event: u32, hwnd: HWND, id_object: i32, id_child: i32, _thread: u32, _time: u32) {
    if event == EVENT_SYSTEM_FOREGROUND {
        FOREGROUND_GEN.fetch_add(1, Ordering::Relaxed);
        if let Some(ctx) = CTX.get() {
            ctx.request_repaint(); // Dock이 맨 위 자리를 다시 잡게(Alt+Tab·작업표시줄이 위로 올라올 수 있다)
        }
        log(format!("foreground event: {}", class_name(hwnd)));
        // 이벤트의 창이 아니라 지금의 실제 앞 창을 본다. Alt+Tab에서는 "Chrome이 앞" 다음에 "Alt+Tab 화면이 앞"이
        // 늦게 도착해서, 이벤트 창에 걸면 사라진 Alt+Tab 화면을 보게 되고 Chrome의 전체 화면 전환을 놓친다(사용자 로그로 확인).
        watch_location(unsafe { GetForegroundWindow() });
    }
    // 위치 변경은 그 앱의 캐럿·자식 창에도 온다 → 앞 창 자체가 움직였을 때만 본다.
    if event == EVENT_OBJECT_LOCATIONCHANGE && (id_object != OBJID_WINDOW || id_child != CHILDID_SELF as i32 || hwnd != unsafe { GetForegroundWindow() }) {
        return;
    }
    if measure() && let Some(ctx) = CTX.get() {
        ctx.request_repaint();
    }
}

/// 지금 상태를 잰다. 바뀌었으면 true. 앞 창이 wedget 자신(펼친 패널)이면 이전 상태를 유지한다.
fn measure() -> bool {
    let fg = unsafe { GetForegroundWindow() };
    // 앞 창이 wedget 자신이거나 전환 중이라 비어 있으면(잠깐 null) 이전 상태를 유지한다.
    if fg.is_null() || fg as usize == OWN.load(Ordering::Relaxed) {
        log(format!("keep previous state (foreground is {})", if fg.is_null() { "null" } else { "wedget" }));
        return false;
    }
    let new = cover_of(fg) as u8;
    LAST.swap(new, Ordering::Relaxed) != new
}

pub fn current() -> Cover {
    Cover::from_u8(LAST.load(Ordering::Relaxed)).unwrap_or_default()
}

fn class_name(h: HWND) -> String {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(h, buf.as_mut_ptr(), 64) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

fn pid_of(h: HWND) -> u32 {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(h, &mut pid) };
    pid
}

fn is_shell(h: HWND) -> bool {
    let tray = unsafe { FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null()) };
    !tray.is_null() && pid_of(tray) == pid_of(h)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn cover_of(fg: HWND) -> Cover {
    // 바탕화면·Alt+Tab·작업 보기 같은 셸 화면도 모니터 전체를 덮지만 전체 화면 앱이 아니다.
    // 셸(작업표시줄을 가진 프로세스)의 창은 파일 탐색기 창만 본다.
    if is_shell(fg) && class_name(fg) != "CabinetWClass" {
        return Cover::None;
    }
    let primary = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
    if unsafe { MonitorFromWindow(fg, MONITOR_DEFAULTTONULL) } != primary {
        return Cover::None; // wedget은 주 모니터에만 있다.
    }
    let mut mi: MONITORINFO = unsafe { std::mem::zeroed() };
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    let mut wr: RECT = unsafe { std::mem::zeroed() };
    if unsafe { GetMonitorInfoW(primary, &mut mi) } == 0 || unsafe { GetWindowRect(fg, &mut wr) } == 0 {
        return Cover::None;
    }
    let zoomed = unsafe { IsZoomed(fg) } != 0;
    let captioned = unsafe { GetWindowLongPtrW(fg, GWL_STYLE) } as u32 & WS_CAPTION == WS_CAPTION;
    let cover = classify(wr, mi.rcMonitor, zoomed, captioned);
    if LOG.get().is_some() {
        let style = unsafe { GetWindowLongPtrW(fg, GWL_STYLE) } as u32;
        let (w, m) = (wr, mi.rcMonitor);
        log(format!(
            "class={} style=0x{style:08X} zoomed={zoomed} rect=({},{},{},{}) monitor=({},{},{},{}) -> {cover:?}",
            class_name(fg), w.left, w.top, w.right, w.bottom, m.left, m.top, m.right, m.bottom
        ));
    }
    cover
}

/// 제목 표시줄을 가진 최대화 창은 모니터를 다 덮어도(작업표시줄 자동 숨김) 최대화다 — 자동 숨김을 켜자 Alt+Tab으로
/// 최대화 창에 갈 때마다 Dock이 숨었다(사용자 보고). 진짜 전체 화면은 제목 표시줄 스타일이 빠진다:
/// 사용자 로그에서 Chrome 전체 화면은 style 0x170B0000(제목 없음), 최대화 Chrome은 0x17CF0000(제목 있음).
fn classify(window: RECT, monitor: RECT, zoomed: bool, captioned: bool) -> Cover {
    let covers = window.left <= monitor.left && window.top <= monitor.top && window.right >= monitor.right && window.bottom >= monitor.bottom;
    if zoomed && captioned {
        Cover::Maximized
    } else if covers {
        Cover::Fullscreen
    } else if zoomed {
        Cover::Maximized
    } else {
        Cover::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT { left, top, right, bottom }
    }

    #[test]
    fn classifies_by_monitor_coverage_then_zoom() {
        let mon = r(0, 0, 2560, 1440);
        assert_eq!(classify(r(0, 0, 2560, 1440), mon, false, false), Cover::Fullscreen, "테두리 없는 전체 화면");
        assert_eq!(classify(r(0, 0, 2560, 1440), mon, true, false), Cover::Fullscreen, "최대화된 채 제목 없이 전체 화면(Chrome 영상)");
        assert_eq!(classify(r(-8, -8, 2568, 1400), mon, true, true), Cover::Maximized, "작업표시줄을 남긴 최대화");
        assert_eq!(classify(r(-8, -8, 2568, 1448), mon, true, true), Cover::Maximized, "작업표시줄 자동 숨김의 최대화(모니터를 다 덮음)");
        assert_eq!(classify(r(100, 100, 900, 700), mon, false, true), Cover::None);
    }
}
