//! 설정 파일(0012 가정): `%APPDATA%\wedget\config.json`, 버전 필드, 원자적 저장, 깨진 파일은 `.bad`로 옮기고 기본값.
//! 시험 실행은 `--config=경로`로 다른 파일을 쓴다(사용자의 실제 설정을 건드리지 않게).
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const VERSION: u32 = 1;
pub const MAX_APPS: usize = 4;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct City {
    /// 화면에 보이는 이름(지오코딩 결과, 사용자 언어).
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub version: u32,
    pub city: Option<City>,
    /// 즐겨찾는 앱: 실행 파일·바로 가기 경로.
    pub apps: Vec<String>,
    /// 날씨 위치를 Windows 위치 서비스로 자동으로(사용자 승인 2026-12-01). 없는 옛 설정 파일은 켬으로 읽힌다.
    pub auto_location: bool,
    /// Dock 칸 순서(위젯 id, widgets::make). 없는 옛 설정 파일은 원본 Dock(dock-reference.png) 다섯 칸으로 읽힌다.
    pub dock: Vec<String>,
    /// Dock에 더한 순서("위치 초기화"가 돌아갈 순서). 위치 바꾸기로는 바뀌지 않는다. 없는 옛 설정은 지금 `dock` 순서로 채운다.
    #[serde(default)]
    pub dock_added: Vec<String>,
}

/// 더한 순서(`added`)를 지금 Dock(`dock`)에 맞춘다: Dock에 없는 id는 빼고, 새로 더한 id는 그 순서대로 뒤에 붙인다.
pub fn reconcile(added: &[String], dock: &[String]) -> Vec<String> {
    let kept = added.iter().filter(|id| dock.contains(id));
    let mut out: Vec<String> = Vec::new();
    for id in kept.chain(dock.iter()) {
        if !out.contains(id) {
            out.push(id.clone());
        }
    }
    out
}

pub const DEFAULT_DOCK: [&str; 5] = ["clock", "weather", "apps", "battery-ring", "media"];

impl Default for Config {
    fn default() -> Self {
        Self { version: VERSION, city: None, apps: Vec::new(), auto_location: true, dock: DEFAULT_DOCK.map(String::from).to_vec(), dock_added: DEFAULT_DOCK.map(String::from).to_vec() }
    }
}

static PATH: OnceLock<PathBuf> = OnceLock::new();

/// main에서 한 번. `--config=경로`가 있으면 그 파일을 쓴다.
pub fn init(override_path: Option<PathBuf>) {
    let path = override_path.unwrap_or_else(|| {
        let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        base.join("wedget").join("config.json")
    });
    let _ = PATH.set(path);
}

fn path() -> &'static Path {
    PATH.get().expect("config::init을 먼저 부른다")
}

pub fn load() -> Config {
    load_from(path())
}

pub fn save(c: &Config) -> std::io::Result<()> {
    save_to(path(), c)
}

/// 없으면 기본값. 읽을 수 없거나 깨졌으면 `.bad`로 옮겨 두고 기본값(사용자 파일을 덮어써 잃지 않게).
fn load_from(p: &Path) -> Config {
    let Ok(text) = std::fs::read_to_string(p) else { return Config::default() };
    match serde_json::from_str::<Config>(&text) {
        Ok(mut c) => {
            // 손으로 고치거나 다른 프로그램이 바꾼 설정도 실행할 수 있는 경로만 남긴다.
            c.apps.retain(|p| crate::widgets::launchable(p));
            c.apps.truncate(MAX_APPS);
            let mut seen = Vec::new();
            c.dock.retain(|id| !seen.contains(id) && { seen.push(id.clone()); true }); // 손으로 고친 중복 칸은 하나만
            c.dock_added = reconcile(&c.dock_added, &c.dock); // 옛 파일(없음)·손으로 고친 파일도 Dock과 맞춘다
            c
        }
        Err(_) => {
            let _ = std::fs::rename(p, p.with_extension("json.bad"));
            Config::default()
        }
    }
}

/// 임시 파일에 다 쓴 뒤 바꿔 끼운다: 쓰다가 꺼져도 원래 파일이 반쯤 쓰인 채로 남지 않는다.
fn save_to(p: &Path, c: &Config) -> std::io::Result<()> {
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = p.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(c).map_err(std::io::Error::other)?;
    {
        use std::io::Write;
        // 남은 임시 파일(또는 누가 심어 둔 링크)을 따라 쓰지 않도록 지우고 새로 만든다.
        let _ = std::fs::remove_file(&tmp);
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, p) // Windows에서 MoveFileEx(REPLACE_EXISTING)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("wedget-config-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn missing_file_gives_defaults_and_save_round_trips() {
        let p = dir("roundtrip").join("config.json");
        assert_eq!(load_from(&p), Config::default());
        let c = Config { city: Some(City { name: "서울".into(), latitude: 37.57, longitude: 126.98 }), apps: vec![r"C:\x\a.exe".into()], ..Config::default() };
        save_to(&p, &c).unwrap(); // 두 번 저장해도(임시 파일 재생성) 된다
        save_to(&p, &c).unwrap();
        assert_eq!(load_from(&p), c);
        assert!(!p.with_extension("json.tmp").exists(), "임시 파일이 남지 않는다");
    }

    #[test]
    fn broken_file_is_moved_aside_not_lost() {
        let d = dir("broken");
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("config.json");
        std::fs::write(&p, "{ not json").unwrap();
        assert_eq!(load_from(&p), Config::default());
        assert_eq!(std::fs::read_to_string(p.with_extension("json.bad")).unwrap(), "{ not json");
    }

    #[test]
    fn unknown_or_missing_fields_fall_back_and_apps_are_capped() {
        let d = dir("partial");
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"apps":["C:\\a\\1.exe","C:\\a\\2.exe","\\\\srv\\x.exe","C:\\a\\3.lnk","C:\\a\\4.exe","C:\\a\\5.exe"],"future":true}"#).unwrap();
        let c = load_from(&p);
        assert_eq!(c.version, VERSION);
        assert_eq!(c.apps.len(), MAX_APPS);
        assert!(c.apps.iter().all(|a| !a.starts_with(r"\\")), "네트워크 경로는 걸러진다");
        assert_eq!(c.city, None);
        assert!(c.auto_location, "필드가 없는 설정 파일은 위치 자동(사용자 승인: 자동이 먼저, 실패하면 입력한 도시)");
    }

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn reconcile_keeps_added_order_drops_removed_and_appends_new() {
        let added = ids(&["clock", "weather", "apps", "media"]);
        let dock = ids(&["media", "timer", "clock", "apps"]); // weather 끔, timer 더함, 순서 바꿈
        assert_eq!(reconcile(&added, &dock), ids(&["clock", "apps", "media", "timer"]));
        assert_eq!(reconcile(&[], &dock), dock, "옛 설정 파일은 지금 순서가 곧 더한 순서");
    }

    #[test]
    fn a_dock_with_retired_widget_ids_loads_and_saves_back_unchanged() {
        let d = dir("retired");
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("config.json");
        // 사용자 Dock(2026-12-03) + 목록에서 뺀 id: 설정은 위젯 목록과 상관없이 그대로 남아야 한다.
        let dock = ids(&["clock", "weather", "apps", "cpu-ring", "downloads", "media", "clock-date", "date", "weather-small", "battery"]);
        let c = Config { dock: dock.clone(), dock_added: dock.clone(), ..Config::default() };
        save_to(&p, &c).unwrap();
        let back = load_from(&p);
        assert_eq!(back.dock, dock);
        save_to(&p, &back).unwrap();
        assert_eq!(load_from(&p), c);
    }

    #[test]
    fn old_file_without_added_order_is_seeded_from_dock() {
        let d = dir("added");
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"dock":["media","clock","media"]}"#).unwrap();
        let c = load_from(&p);
        assert_eq!(c.dock, ids(&["media", "clock"]), "중복 칸은 하나만");
        assert_eq!(c.dock_added, ids(&["media", "clock"]));
    }
}
