//! 색·글꼴·문구. 색은 iOS 다크 모드 시스템 색, 링 색은 애플워치 활동 링을 따른다.
use eframe::egui::{self, Color32, FontFamily, FontId};
use std::sync::{Arc, OnceLock};

pub const ISLAND: Color32 = Color32::from_rgb(0, 0, 0);
pub const TILE: Color32 = Color32::from_rgb(28, 28, 30);
pub const TILE_RAISED: Color32 = Color32::from_rgb(44, 44, 46);
pub const LABEL: Color32 = Color32::from_rgb(255, 255, 255);
pub const SECONDARY: Color32 = Color32::from_rgb(142, 142, 147);
pub const RED: Color32 = Color32::from_rgb(255, 69, 58);
pub const ORANGE: Color32 = Color32::from_rgb(255, 159, 10);
pub const GREEN: Color32 = Color32::from_rgb(48, 209, 88);
pub const RING_MOVE: Color32 = Color32::from_rgb(250, 17, 79);
pub const RING_EXERCISE: Color32 = Color32::from_rgb(146, 232, 42);
pub const RING_STAND: Color32 = Color32::from_rgb(30, 234, 239);

pub fn text(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

/// 알약의 시각: 수트(SUIT) ExtraBold(사용자 요청 — 눈누에서 새로, 굵게).
pub fn pill(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("pill".into()))
}

pub fn icon(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}

/// Segoe Fluent Icons(Win11) / Segoe MDL2 Assets(Win10) 코드포인트.
pub mod glyph {
    pub const PLAY: &str = "\u{E768}";
    pub const PAUSE: &str = "\u{E769}";
    pub const PREV: &str = "\u{E892}";
    pub const NEXT: &str = "\u{E893}";
    pub const MUSIC: &str = "\u{E8D6}";
    pub const RESET: &str = "\u{E72C}";
    pub const CHECK: &str = "\u{E73E}";
}

pub fn korean() -> bool {
    static KO: OnceLock<bool> = OnceLock::new();
    // LANG_KOREAN = 0x12. 처음엔 Windows 표시 언어를 따른다(지도 전제 8).
    *KO.get_or_init(|| unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() } & 0x3FF == 0x12)
}

pub fn tr(ko: &'static str, en: &'static str) -> &'static str {
    if korean() { ko } else { en }
}

/// 글꼴: Pretendard(OFL 1.1, 길형진, 원본 그대로 실행 파일에 넣음 — 라이선스는 assets/fonts/Pretendard-LICENSE.txt,
/// 배포물에 함께 넣어야 한다). Pretendard에 없는 한자·일본어(곡 제목)는 맑은 고딕, 아이콘은 Segoe 아이콘 글꼴(시스템)에서.
const PRETENDARD_REGULAR: &[u8] = include_bytes!("../assets/fonts/Pretendard-Regular.otf");
const PRETENDARD_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Pretendard-SemiBold.otf");
/// 수트 ExtraBold(SIL OFL 1.1, SUNN, 예약 이름 "SUIT" — 원본 그대로, 라이선스 assets/fonts/SUIT-LICENSE.txt 함께 배포).
/// Bold는 작은 크기에서 중간 굵기로 보여서 더 굵은 굵기로 바꿨다(사용자 요청).
const SUIT_EXTRABOLD: &[u8] = include_bytes!("../assets/fonts/SUIT-ExtraBold.otf");

fn fonts_dir() -> String {
    std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into()) + r"\Fonts\"
}

/// 맑은 고딕(12.8MB)은 처음부터 올리지 않는다: 곡 제목·도시 이름에 Pretendard에 없는 한자·가나가 나올 때만
/// 한 번 불러와 대체 글꼴로 붙인다. 대부분의 사용자는 끝까지 불러오지 않는다.
pub fn ensure_cjk(ctx: &egui::Context, text: &str) {
    static LOADED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    // 글꼴 조회는 첫 프레임 전엔 못 하므로 문자 범위로 판단한다.
    if LOADED.load(std::sync::atomic::Ordering::Relaxed) || !needs_cjk(text) {
        return;
    }
    LOADED.store(true, std::sync::atomic::Ordering::Relaxed);
    let Ok(bytes) = std::fs::read(fonts_dir() + "malgun.ttf") else { return };
    let families = ["bold", "pill", "icons"].into_iter().map(|n| FontFamily::Name(n.into())).chain([FontFamily::Proportional]);
    ctx.add_font(egui::epaint::text::FontInsert {
        name: "cjk-fallback".into(),
        data: egui::FontData::from_owned(bytes),
        families: families.map(|family| egui::epaint::text::InsertFontFamily { family, priority: egui::epaint::text::FontPriority::Lowest }).collect(),
    });
}

/// 한자·가나·전각 문자가 있으면 true(Pretendard에 없는 범위). 한글·라틴은 Pretendard가 가진다.
pub fn needs_cjk(text: &str) -> bool {
    text.chars().any(|c| matches!(c as u32, 0x3000..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF))
}

pub fn install_fonts(ctx: &egui::Context) {
    let dir = fonts_dir();
    let mut fonts = egui::FontDefinitions::default();
    let mut add = |key: &str, data: egui::FontData| {
        fonts.font_data.insert(key.into(), Arc::new(data));
        key.to_owned()
    };
    // 내장 글꼴은 실행 파일 안의 바이트를 그대로 쓴다(복사하지 않아 메모리 절약).
    let regular = add("pretendard", egui::FontData::from_static(PRETENDARD_REGULAR));
    let semibold = add("pretendard-semibold", egui::FontData::from_static(PRETENDARD_SEMIBOLD));
    let suit = add("suit-extrabold", egui::FontData::from_static(SUIT_EXTRABOLD));
    let system = |files: &[&str]| files.iter().find_map(|f| std::fs::read(format!("{dir}{f}")).ok()).map(egui::FontData::from_owned);
    // 날씨 기호(☁ ❄ ⛈ 등)는 egui 기본 이모지 글꼴에 없다 → Windows 기호 글꼴(흑백).
    let symbols = system(&["seguisym.ttf"]).map(|b| add("symbols", b));
    let icons = system(&["SegoeIcons.ttf", "segmdl2.ttf"]).map(|b| add("icons", b));

    // egui 기본 글꼴(이모지 등)은 맨 뒤 대체로 남긴다: 빼도 메모리가 줄지 않았고(실측), 곡 제목 이모지가 네모로 나올 수 있다.
    let defaults = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let chain = |first: String| -> Vec<String> { [first].into_iter().chain(symbols.clone()).chain(defaults.clone()).collect() };
    fonts.families.insert(FontFamily::Proportional, chain(regular.clone()));
    fonts.families.insert(FontFamily::Monospace, chain(regular.clone())); // egui가 고정폭 글꼴을 찾을 때를 위해
    fonts.families.insert(FontFamily::Name("pill".into()), [suit].into_iter().chain(chain(semibold.clone())).collect());
    fonts.families.insert(FontFamily::Name("bold".into()), chain(semibold));
    fonts.families.insert(FontFamily::Name("icons".into()), icons.into_iter().chain(chain(regular)).collect());
    ctx.set_fonts(fonts);
    ctx.set_visuals(egui::Visuals::dark()); // 입력 칸(날씨 도시)이 검은 패널에 맞게
}
