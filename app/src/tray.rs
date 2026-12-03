//! 트레이 아이콘과 메뉴(0011: 트레이와 알약 우클릭이 같은 메뉴). keydeck tray.rs에서 필요한 부분만 옮겼다.
//! 따로 숨은 창을 만들지 않고 wedget 창 서브클래스가 트레이 메시지를 받는다.
use crate::theme::tr;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
    UI::Shell::{
        NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_SETVERSION, NIN_SELECT, NOTIFYICON_VERSION_4,
        NOTIFYICONDATAW, Shell_NotifyIconW,
    },
    UI::WindowsAndMessaging::*,
};

const WM_TRAY: u32 = WM_APP + 1;
const ID_TOGGLE_HIDE: usize = 1;
const ID_QUIT: usize = 9;
/// 위젯 메뉴 항목은 이 값 + CATALOG 순번.
const ID_WIDGET_BASE: usize = 100;
/// 키보드로 트레이 아이콘을 고르고 Enter·Space(NIN_SELECT | NINF_KEY). windows-sys에 없다.
const NIN_KEYSELECT: u32 = NIN_SELECT | 1;

static HWND_: AtomicUsize = AtomicUsize::new(0);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
/// 새 알림 방식(WM_CONTEXTMENU)을 받는지. 아니면 WM_RBUTTONUP으로 대신한다.
static VERSION_4: AtomicBool = AtomicBool::new(false);
/// 숨기기(사용자가 메뉴로)와 자동 숨김(전체 화면)은 따로 기억한다: 전체 화면이 끝나도 사용자 숨기기는 유지.
static USER_HIDDEN: AtomicBool = AtomicBool::new(false);
static AUTO_HIDDEN: AtomicBool = AtomicBool::new(false);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn base(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid
}

pub fn install(hwnd: HWND) {
    HWND_.store(hwnd as usize, Ordering::Relaxed);
    TASKBAR_CREATED.store(unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) }, Ordering::Relaxed);
    add_icon(hwnd);
}

/// 실행 파일에 넣은 1번 아이콘(assets/icon, build.rs)을 트레이 크기로. LoadIconW는 32px을 골라 줄여 흐려진다.
/// 리소스가 없으면(테스트 빌드 등) Windows 기본 앱 아이콘.
fn app_icon() -> HICON {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    let (w, h) = unsafe { (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON)) };
    let icon = unsafe { LoadImageW(GetModuleHandleW(std::ptr::null()), 1 as _, IMAGE_ICON, w, h, LR_DEFAULTCOLOR) };
    if icon.is_null() { unsafe { LoadIconW(std::ptr::null_mut(), IDI_APPLICATION) } } else { icon as HICON }
}

fn add_icon(hwnd: HWND) {
    let mut nid = base(hwnd);
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY;
    nid.hIcon = app_icon();
    for (d, c) in nid.szTip.iter_mut().zip("wedget".encode_utf16()) {
        *d = c;
    }
    unsafe { Shell_NotifyIconW(NIM_ADD, &nid) };
    nid.Anonymous.uVersion = NOTIFYICON_VERSION_4;
    VERSION_4.store(unsafe { Shell_NotifyIconW(NIM_SETVERSION, &nid) } != 0, Ordering::Relaxed);
}

/// 트레이 아이콘을 지우고 끝낸다(지우지 않으면 마우스를 댈 때까지 유령 아이콘이 남는다).
pub fn quit() -> ! {
    let h = HWND_.load(Ordering::Relaxed) as HWND;
    if !h.is_null() {
        unsafe { Shell_NotifyIconW(NIM_DELETE, &base(h)) };
    }
    std::process::exit(0)
}

fn apply_visibility(h: HWND) {
    let visible = !USER_HIDDEN.load(Ordering::Relaxed) && !AUTO_HIDDEN.load(Ordering::Relaxed);
    if (unsafe { IsWindowVisible(h) } != 0) != visible {
        unsafe { ShowWindow(h, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
    }
    crate::glass::show(visible); // Dock 뒤 유리도 함께(전체 화면 숨김·트레이 숨기기 모두 여기를 지난다)
}

fn set_user_hidden(h: HWND, hidden: bool) {
    USER_HIDDEN.store(hidden, Ordering::Relaxed);
    apply_visibility(h);
}

pub fn user_hidden() -> bool {
    USER_HIDDEN.load(Ordering::Relaxed)
}

pub fn set_auto_hidden(h: HWND, hidden: bool) {
    AUTO_HIDDEN.store(hidden, Ordering::Relaxed);
    apply_visibility(h);
}

/// 알약 우클릭·트레이 우클릭이 함께 쓰는 메뉴. 숨기기는 다시 시작하면 풀린다(0011).
pub fn show_menu(h: HWND) {
    unsafe {
        let hidden = USER_HIDDEN.load(Ordering::Relaxed);
        let menu = CreatePopupMenu();
        AppendMenuW(menu, MF_STRING, ID_TOGGLE_HIDE, wide(if hidden { tr("보이기", "Show") } else { tr("숨기기", "Hide") }).as_ptr());
        let dock = crate::config::load().dock;
        let widgets = CreatePopupMenu();
        for (i, (id, ko, en, _)) in crate::widgets::CATALOG.iter().enumerate() {
            let on = if dock.iter().any(|d| d == id) { MF_CHECKED } else { MF_UNCHECKED };
            AppendMenuW(widgets, MF_STRING | on, ID_WIDGET_BASE + i, wide(tr(ko, en)).as_ptr());
        }
        AppendMenuW(menu, MF_POPUP, widgets as usize, wide(tr("위젯", "Widgets")).as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(menu, MF_STRING, ID_QUIT, wide(tr("wedget 종료", "Quit wedget")).as_ptr());
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        // 메뉴 밖을 누르면 닫히려면 메뉴 주인이 포그라운드여야 한다. 끝나면 원래 창·스타일로 돌려놓는다.
        let prev = GetForegroundWindow();
        let was_noactivate = crate::win::noactivate_wanted();
        crate::win::set_menu_open(h, true);
        SetForegroundWindow(h);
        let id = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, h, std::ptr::null()) as usize;
        PostMessageW(h, WM_NULL, 0, 0);
        DestroyMenu(menu);
        crate::win::set_menu_open(h, false);
        if was_noactivate && !prev.is_null() && prev != h {
            SetForegroundWindow(prev);
        }
        match id {
            ID_TOGGLE_HIDE => set_user_hidden(h, !hidden),
            ID_QUIT => quit(),
            i if i >= ID_WIDGET_BASE => toggle_widget(i - ID_WIDGET_BASE),
            _ => {}
        }
    }
}

/// 켜고 끄기와 저장은 Dock이 한다: 화면에 들어가는지 알고, 남는 위젯의 상태(돌던 타이머)를 살린다.
fn toggle_widget(index: usize) {
    if let Some((id, ..)) = crate::widgets::CATALOG.get(index) {
        crate::widgets::request_toggle(id);
    }
}

/// 창 서브클래스에서 부른다. 처리했으면 Some.
pub fn handle(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    if msg == WM_TRAY {
        match (lp & 0xFFFF) as u32 {
            WM_CONTEXTMENU => show_menu(h),
            WM_RBUTTONUP if !VERSION_4.load(Ordering::Relaxed) => show_menu(h),
            // 왼쪽 클릭: 숨겨 둔 wedget을 다시 보인다.
            NIN_SELECT | NIN_KEYSELECT => set_user_hidden(h, false),
            WM_LBUTTONUP if !VERSION_4.load(Ordering::Relaxed) => set_user_hidden(h, false),
            _ => {}
        }
        return Some(0);
    }
    let taskbar = TASKBAR_CREATED.load(Ordering::Relaxed);
    if taskbar != 0 && msg == taskbar {
        add_icon(h); // 탐색기가 다시 시작되면 아이콘을 다시 붙인다.
        return Some(0);
    }
    // Alt+F4, Windows 종료(취소되면 wParam 0): 트레이 아이콘을 지우고 끝낸다.
    if msg == WM_CLOSE || (msg == WM_ENDSESSION && wp != 0) {
        quit();
    }
    None
}
