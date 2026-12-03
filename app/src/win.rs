//! 창 레시피(research/0015 "v1에 가져갈 레시피"). eframe·egui-winit 내부 동작에 기대므로 버전을 올리면 다시 확인한다.
use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT, WPARAM},
    Graphics::Dwm::{
        DWMNCRP_DISABLED, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_NCRENDERING_POLICY, DWMWA_WINDOW_CORNER_PREFERENCE,
        DWMWCP_DONOTROUND, DwmExtendFrameIntoClientArea, DwmFlush, DwmSetWindowAttribute,
    },
    Graphics::Gdi::{CreateRectRgn, SetWindowRgn},
    System::Threading::{CreateMutexW, GetCurrentProcessId},
    UI::Controls::MARGINS,
    UI::Shell::{DefSubclassProc, SetWindowSubclass},
    UI::WindowsAndMessaging::*,
};

pub const TITLE: &str = "wedget";

/// "포커스 안 뺏기"를 원하는지(접힘 = 켬, 펼침·메뉴 = 끔). winit이 확장 스타일을 다시 계산하며 이 비트를 지우므로
/// STYLECHANGING에서 이 값대로 되돌린다(측정: 시작 직후 접힌 상태인데 비트가 빠져 있었다).
static WANT_NOACTIVATE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// 트레이·알약 메뉴가 떠 있는 동안: 메뉴 주인이 포그라운드가 되도록 "포커스 안 뺏기"를 잠시 끈다.
/// 원하는 값(WANT)은 건드리지 않는다 — 메뉴가 떠 있는 동안 패널이 접혀도 메뉴가 옛 값을 되돌려 놓지 않게.
static MENU_OPEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn apply_noactivate(h: HWND) {
    let on = noactivate_wanted();
    unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        let ex = if on { ex | WS_EX_NOACTIVATE } else { ex & !WS_EX_NOACTIVATE };
        SetWindowLongPtrW(h, GWL_EXSTYLE, ex as isize);
    }
}

/// 접힘 = 켬, 펼침 = 끔.
pub fn set_noactivate_raw(h: HWND, on: bool) {
    WANT_NOACTIVATE.store(on, std::sync::atomic::Ordering::Relaxed);
    apply_noactivate(h);
}

/// 메뉴를 여는 동안만 끄고, 닫으면 그때의 원하는 값으로 되돌린다.
pub fn set_menu_open(h: HWND, open: bool) {
    MENU_OPEN.store(open, std::sync::atomic::Ordering::Relaxed);
    apply_noactivate(h);
}

/// 지금 창에 걸려 있어야 할 값(원하는 값이 켬이고 메뉴가 닫혀 있을 때만 켬).
pub fn noactivate_wanted() -> bool {
    WANT_NOACTIVATE.load(std::sync::atomic::Ordering::Relaxed) && !MENU_OPEN.load(std::sync::atomic::Ordering::Relaxed)
}

/// 그려지면 안 되는 고전 창 장식 비트.
const CAPTION_BITS: u32 = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_THICKFRAME;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// 프로그램은 한 번에 하나만(0011). 핸들을 쥐고 있는 동안 유지된다.
pub struct SingleInstance(HANDLE);

impl SingleInstance {
    pub fn acquire() -> Option<Self> {
        let name = wide("Local\\wedget-single-instance");
        let h = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        if h.is_null() {
            return None;
        }
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe { CloseHandle(h) };
            return None;
        }
        Some(Self(h))
    }
}

impl Drop for SingleInstance {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

#[derive(Clone, Copy)]
pub struct Win(HWND);

impl Win {
    pub fn find() -> Option<Self> {
        // 같은 제목의 다른 창(예: "wedget" 폴더를 연 탐색기)을 건드리지 않게 이 프로세스의 창만 고른다.
        let title = wide(TITLE);
        let me = unsafe { GetCurrentProcessId() };
        let mut h: HWND = std::ptr::null_mut();
        loop {
            h = unsafe { FindWindowExW(std::ptr::null_mut(), h, std::ptr::null(), title.as_ptr()) };
            if h.is_null() {
                return None;
            }
            let mut pid = 0u32;
            unsafe { GetWindowThreadProcessId(h, &mut pid) };
            if pid == me {
                return Some(Self(h));
            }
        }
    }

    /// 레시피 2~5: 작업표시줄·Alt+Tab 제외, 포커스 안 뺏기, Win11 테두리·그림자 제거, 캡처 제외.
    pub fn apply_recipe(self, exclude_from_capture: bool) {
        let h = self.0;
        unsafe {
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
            SetWindowLongPtrW(h, GWL_EXSTYLE, ((ex & !WS_EX_APPWINDOW) | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) as isize);
            let (none, corner, policy) = (DWMWA_COLOR_NONE, DWMWCP_DONOTROUND, DWMNCRP_DISABLED);
            // Win10에서는 앞의 둘이 실패 HRESULT를 돌려주는 게 정상이라 결과를 보지 않는다.
            DwmSetWindowAttribute(h, DWMWA_BORDER_COLOR as u32, &none as *const _ as _, 4);
            DwmSetWindowAttribute(h, DWMWA_WINDOW_CORNER_PREFERENCE as u32, &corner as *const _ as _, 4);
            DwmExtendFrameIntoClientArea(h, &MARGINS { cxLeftWidth: 0, cxRightWidth: 0, cyTopHeight: 0, cyBottomHeight: 0 });
            DwmSetWindowAttribute(h, DWMWA_NCRENDERING_POLICY as u32, &policy as *const _ as _, 4);
            SetWindowSubclass(h, Some(subclass), 1, 0);
            // winit은 테두리 없는 창에도 제목 표시줄·시스템 메뉴·최소화·최대화 비트를 남긴다. 펼칠 때 영역·활성 상태가
            // 바뀌는 순간 Windows가 그 비트를 보고 고전 제목 표시줄과 버튼을 잠깐 그렸다(자동 측정: 펼칠 때마다 약 10ms,
            // 비트를 떼자 0). 서브클래스를 붙인 뒤 떼야 STYLECHANGING이 그 뒤로도 막는다.
            let st = GetWindowLongPtrW(h, GWL_STYLE) as u32;
            SetWindowLongPtrW(h, GWL_STYLE, (st & !CAPTION_BITS) as isize);
            if exclude_from_capture {
                SetWindowDisplayAffinity(h, WDA_EXCLUDEFROMCAPTURE);
            }
        }
        crate::tray::install(h);
    }

    /// 펼친 패널로 포커스를 다시 가져온다(직전 창 기억은 바꾸지 않는다).
    pub fn focus(self) {
        unsafe { SetForegroundWindow(self.0) };
    }

    pub fn raw(self) -> HWND {
        self.0
    }

    pub fn show_menu(self) {
        crate::tray::show_menu(self.0);
    }

    /// 위치·크기는 그대로 두고 "항상 위" 맨 앞으로 다시 올린다(포커스는 가져오지 않음).
    pub fn raise_topmost(self) {
        unsafe { SetWindowPos(self.0, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
    }

    /// 가상 화면 물리 픽셀 위치에 놓는다.
    pub fn place_at(self, x: i32, y: i32, w: i32, h: i32) {
        unsafe { SetWindowPos(self.0, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | SWP_FRAMECHANGED) };
    }

    /// 주 모니터 위쪽 가운데에 물리 픽셀로 배치한다.
    pub fn place(self, w: i32, h: i32, top: i32) {
        let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) };
        unsafe { SetWindowPos(self.0, HWND_TOPMOST, (screen_w - w) / 2, top, w, h, SWP_NOACTIVATE | SWP_FRAMECHANGED) };
    }

    /// 클릭·그리기 영역을 이 사각형(창 기준 물리 픽셀)으로 자른다. None이면 창 전체.
    pub fn set_region(self, r: Option<[i32; 4]>) {
        let rgn = r.map_or(std::ptr::null_mut(), |[x0, y0, x1, y1]| unsafe { CreateRectRgn(x0, y0, x1, y1) });
        unsafe { SetWindowRgn(self.0, rgn, 1) };
    }

    /// 클릭·그리기 영역을 여러 사각형(창 기준 물리 픽셀 [x0, y0, x1, y1])의 합으로 자른다. 나머지는 아래 창이 받는다.
    pub fn set_regions(self, rects: &[[i32; 4]]) {
        use windows_sys::Win32::Graphics::Gdi::{CombineRgn, DeleteObject, RGN_OR};
        unsafe {
            let rgn = CreateRectRgn(0, 0, 0, 0);
            for &[x0, y0, x1, y1] in rects {
                let r = CreateRectRgn(x0, y0, x1, y1);
                CombineRgn(rgn, rgn, r, RGN_OR);
                DeleteObject(r);
            }
            SetWindowRgn(self.0, rgn, 1); // 성공하면 영역은 Windows 것이 된다(지우지 않는다)
        }
    }

    pub fn set_noactivate(self, on: bool) {
        set_noactivate_raw(self.0, on);
    }

    /// 펼칠 때: 활성화하고, 돌려줄 직전 포그라운드 창을 반환한다.
    pub fn activate(self) -> Option<Foreground> {
        let prev = unsafe { GetForegroundWindow() };
        self.set_noactivate(false);
        unsafe { SetForegroundWindow(self.0) };
        (!prev.is_null() && prev != self.0).then_some(Foreground(prev))
    }
}

/// 비활성화가 아닌 방법(알약 클릭·Esc)으로 접을 때 포커스를 돌려줄 창.
#[derive(Clone, Copy)]
pub struct Foreground(HWND);

impl Foreground {
    pub fn restore(self) {
        unsafe {
            if IsWindow(self.0) != 0 {
                SetForegroundWindow(self.0);
            }
        }
    }
}

/// 주 모니터 작업 영역(작업표시줄을 뺀 곳, 가상 화면 물리 픽셀) [왼, 위, 오른, 아래]. 자동 숨김이면 화면 전체.
pub fn primary_work_area() -> [i32; 4] {
    let mut r: windows_sys::Win32::Foundation::RECT = unsafe { std::mem::zeroed() };
    if unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut _ as _, 0) } != 0 {
        [r.left, r.top, r.right, r.bottom]
    } else {
        unsafe { [0, 0, GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)] }
    }
}

/// 작업표시줄 창들(주 모니터 Shell_TrayWnd, 다른 모니터 Shell_SecondaryTrayWnd).
fn taskbar_windows() -> Vec<HWND> {
    let mut out = Vec::new();
    for class in ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"] {
        let class = wide(class);
        let mut h: HWND = std::ptr::null_mut();
        loop {
            h = unsafe { FindWindowExW(std::ptr::null_mut(), h, class.as_ptr(), std::ptr::null()) };
            if h.is_null() {
                break;
            }
            out.push(h);
        }
    }
    out
}

/// 예전 버전(작업표시줄을 숨기던 wedget, 2026-12-03까지)이 강제 종료돼 작업표시줄이 숨은 채 남았으면 되살린다.
/// 작업표시줄 창이 실제로 숨어 있을 때만 건드린다(자동 숨기기만 켠 작업표시줄은 창이 보이는 상태라 그대로 둔다).
pub fn recover_taskbar() {
    let hidden: Vec<HWND> = taskbar_windows().into_iter().filter(|&h| unsafe { IsWindowVisible(h) } == 0).collect();
    if hidden.is_empty() {
        return;
    }
    set_taskbar_autohide(false); // 예전 버전이 숨기는 동안 켜 둔 것(이 사용자의 원래 값 = 꺼짐)
    for h in hidden {
        unsafe { ShowWindow(h, SW_SHOWNA) };
    }
}

/// Windows "작업 표시줄 자동 숨기기"(설정 앱과 같은 공식 설정)를 켜고 끈다.
/// shortcut: 끌 때 원래 값을 기억하지 않고 늘 끈다(이 사용자의 원래 값 = 꺼짐). 자동 숨김을 원래 쓰는 사람이 생기면 시작 때 값을 저장해 되돌린다.
fn set_taskbar_autohide(on: bool) {
    use windows_sys::Win32::UI::Shell::{ABM_SETSTATE, ABS_AUTOHIDE, SHAppBarMessage};
    let mut d = appbar_data(unsafe { FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null()) });
    d.lParam = if on { ABS_AUTOHIDE as isize } else { 0 };
    unsafe { SHAppBarMessage(ABM_SETSTATE, &mut d) };
}

/// SHAppBarMessage에 넘길 구조체(작업표시줄 자동 숨기기 설정용).
fn appbar_data(h: HWND) -> windows_sys::Win32::UI::Shell::APPBARDATA {
    let mut d: windows_sys::Win32::UI::Shell::APPBARDATA = unsafe { std::mem::zeroed() };
    d.cbSize = size_of_val(&d) as u32;
    d.hWnd = h;
    d
}

/// 투명 창에서 vsync가 먹지 않으므로 화면 합성 주기마다 한 프레임을 그린다.
/// (초당 120프레임 상한은 덜 부드러워 되돌렸다 — 사용자 피드백.)
pub fn wait_for_compositor() {
    let started = std::time::Instant::now();
    unsafe { DwmFlush() };
    // 화면 합성을 기다리지 못하고 바로 돌아오면(원격 데스크톱 끊김 등) 애니메이션이 CPU를 다 쓰지 않게 직접 쉰다.
    // (정상이어도 화면 갱신 직전에 부르면 1ms 안에 돌아올 수 있어서, 기준은 그보다 훨씬 짧게.)
    if started.elapsed() < std::time::Duration::from_micros(200) {
        std::thread::sleep(std::time::Duration::from_millis(8));
    }
}


unsafe extern "system" fn subclass(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _id: usize, _data: usize) -> LRESULT {
    if let Some(r) = crate::tray::handle(h, msg, wp, lp) {
        return r;
    }
    if msg == WM_NCCALCSIZE && wp != 0 {
        return 0; // 비클라이언트 영역 없음
    }
    // NC 렌더링을 끈 창에서 기본 처리가 위쪽에 고전 테두리를 다시 그린다 → lParam=-1로 다시 그리지 않게.
    if msg == WM_NCACTIVATE {
        return unsafe { DefSubclassProc(h, msg, wp, -1) };
    }
    // winit이 포커스가 바뀔 때 TOOLWINDOW를 빼고 APPWINDOW를 켠다 → 바뀌기 직전에 고정.
    // 제목 표시줄 비트도 winit이 다시 켜지 못하게 고정한다(아래 apply_recipe 설명).
    if msg == WM_STYLECHANGING && wp as i32 == GWL_STYLE {
        let ss = lp as *mut STYLESTRUCT;
        unsafe { (*ss).styleNew &= !CAPTION_BITS };
    }
    if msg == WM_STYLECHANGING && wp as i32 == GWL_EXSTYLE {
        let ss = lp as *mut STYLESTRUCT;
        let ss = unsafe { &mut *ss };
        ss.styleNew = (ss.styleNew | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW;
        ss.styleNew = if noactivate_wanted() { ss.styleNew | WS_EX_NOACTIVATE } else { ss.styleNew & !WS_EX_NOACTIVATE };
    }
    unsafe { DefSubclassProc(h, msg, wp, lp) }
}

/// Windows "애니메이션 효과"가 켜져 있는지(설정 > 접근성 > 시각 효과). 끄면 움직임 없이 흐려지기만 한다.
pub fn animations_on() -> bool {
    let mut on: i32 = 1;
    unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut on as *mut _ as _, 0) };
    on != 0
}

/// 할 수 없는 동작(마지막 칸 끄기, 화면에 안 들어가는 칸 더하기)을 알리는 기본 경고음.
pub fn beep() {
    unsafe { windows_sys::Win32::System::Diagnostics::Debug::MessageBeep(MB_ICONWARNING) };
}
