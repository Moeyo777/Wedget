//! Dock 바탕 유리(Liquid Glass 풍, 사용자 요청 2026-12-03). 아무것도 그리지 않는 Win32 창에 Windows 11의 문서화된
//! 시스템 백드롭(아크릴 = 뒤를 흐리게)을 걸고, egui 창 바로 아래 Dock 막대 자리에 둔다. egui가 그 위에 색·테두리·칸을 그린다.
//! 따로 창을 두는 이유(실측): 백드롭은 SetWindowRgn을 무시하고 창 전체를 덮어서, 큰 egui 창에 걸면 투명한 곳까지 흐려진다.
//! 화면은 찍지 않는다 — 흐림은 Windows 화면 합성(DWM)이 한다.
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    Graphics::Dwm::{
        DWMSBT_TRANSIENTWINDOW, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
    },
    UI::Controls::MARGINS,
    UI::WindowsAndMessaging::*,
};

static GLASS: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());
/// 처음 자리를 잡기 전에는 보이지 않는다(1×1 창이 화면 왼쪽 위에 뜨지 않게).
static PLACED: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        // 백드롭은 비활성 창이면 단색 회색으로 바뀐다(실측). 이 창은 활성화되지 않으므로 늘 활성처럼 그리게 한다.
        WM_NCACTIVATE => unsafe { DefWindowProcW(h, msg, 1, lp) },
        WM_NCCALCSIZE if wp != 0 => 0,
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        // 클릭은 위의 egui 창이 받는다(영역이 늘 이 창을 덮는다). 혹시 닿으면 통과.
        WM_NCHITTEST => HTTRANSPARENT as LRESULT,
        _ => unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
}

/// 유리 창을 만든다. Windows가 시스템 백드롭을 모르면(Win10 등) 만들지 않고 false — Dock은 불투명 막대로 그린다.
/// egui 창과 같은 UI 스레드에서 불러야 메시지가 처리된다.
pub fn create(exclude_from_capture: bool) -> bool {
    let class: Vec<u16> = "wedget-glass\0".encode_utf16().collect();
    unsafe {
        let inst = std::ptr::null_mut(); // 이 실행 파일
        let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), ..std::mem::zeroed() };
        RegisterClassW(&wc);
        let ex = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_NOREDIRECTIONBITMAP;
        let h = CreateWindowExW(ex, class.as_ptr(), class.as_ptr(), WS_POPUP, 0, 0, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), inst, std::ptr::null());
        if h.is_null() {
            return false;
        }
        let set = |attr: i32, v: i32| DwmSetWindowAttribute(h, attr as u32, &v as *const i32 as _, 4);
        DwmExtendFrameIntoClientArea(h, &MARGINS { cxLeftWidth: -1, cxRightWidth: -1, cyTopHeight: -1, cyBottomHeight: -1 });
        set(DWMWA_USE_IMMERSIVE_DARK_MODE, 1);
        set(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND);
        set(DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE as i32);
        if set(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_TRANSIENTWINDOW) < 0 {
            DestroyWindow(h);
            return false;
        }
        SendMessageW(h, WM_NCACTIVATE, 1, 0);
        if exclude_from_capture {
            SetWindowDisplayAffinity(h, WDA_EXCLUDEFROMCAPTURE);
        }
        GLASS.store(h, Ordering::Relaxed);
    }
    true
}

/// 유리를 화면 물리 픽셀 [x0, y0, x1, y1]에, egui 창(`above`) 바로 아래 순서로 놓는다.
pub fn place(r: [i32; 4], above: HWND) {
    let h = GLASS.load(Ordering::Relaxed);
    if h.is_null() {
        return;
    }
    unsafe { SetWindowPos(h, above, r[0], r[1], r[2] - r[0], r[3] - r[1], SWP_NOACTIVATE) };
    PLACED.store(true, Ordering::Relaxed);
}

/// egui 창을 맨 앞으로 다시 올린 뒤: 유리를 그 바로 아래로.
pub fn restack(above: HWND) {
    let h = GLASS.load(Ordering::Relaxed);
    if !h.is_null() {
        unsafe { SetWindowPos(h, above, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
    }
}

/// Dock과 함께 보이고 숨는다(tray::apply_visibility가 매번 부른다).
pub fn show(visible: bool) {
    let h = GLASS.load(Ordering::Relaxed);
    if h.is_null() {
        return;
    }
    let visible = visible && PLACED.load(Ordering::Relaxed);
    if (unsafe { IsWindowVisible(h) } != 0) != visible {
        unsafe { ShowWindow(h, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
    }
}

/// 유리가 있는지(없으면 Dock을 불투명하게 그린다).
pub fn present() -> bool {
    !GLASS.load(Ordering::Relaxed).is_null()
}
