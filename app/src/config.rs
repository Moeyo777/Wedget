//! 설정 파일(0012 가정): `%APPDATA%\wedget\config.json`, 버전 필드, 원자적 저장, 깨진 파일은 `.bad`로 옮기고 기본값, 잠긴 파일은 덮어쓰지 않는다.
//! 시험 실행은 `--config=경로`로 다른 파일을 쓴다(사용자의 실제 설정을 건드리지 않게).
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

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
    /// 파일이 있는데 못 읽어서(다른 프로그램이 잡고 있음) 대신 쓰는 기본값. 저장하면 사용자 설정을 덮어쓰므로 `save`가 거절한다.
    #[serde(skip)]
    pub unread: bool,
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
        Self { version: VERSION, city: None, apps: Vec::new(), auto_location: true, dock: DEFAULT_DOCK.map(String::from).to_vec(), dock_added: DEFAULT_DOCK.map(String::from).to_vec(), unread: false }
    }
}

static PATH: OnceLock<PathBuf> = OnceLock::new();
/// 못 읽은 채 기본 Dock으로 켜졌다: 첫 저장 전에 원래 파일을 `.bak`로 남긴다.
static KEEP_OLD: AtomicBool = AtomicBool::new(false);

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
    load_waiting(path(), 3, pause)
}

/// 켤 때 한 번. 백신·백업이 파일을 잡고 있으면 최대 2초 기다린다.
pub fn load_at_start() -> Config {
    let c = load_waiting(path(), 100, pause);
    KEEP_OLD.store(c.unread, Ordering::Relaxed);
    c
}

pub fn save(c: &Config) -> std::io::Result<()> {
    save_keeping(path(), c, &KEEP_OLD)
}

fn pause() {
    std::thread::sleep(Duration::from_millis(20));
}

fn load_waiting(p: &Path, tries: u32, mut pause: impl FnMut()) -> Config {
    for _ in 1..tries {
        let c = load_from(p);
        if !c.unread {
            return c;
        }
        pause();
    }
    load_from(p)
}

fn save_keeping(p: &Path, c: &Config, keep_old: &AtomicBool) -> std::io::Result<()> {
    if !c.unread && keep_old.load(Ordering::Relaxed) && p.exists() {
        std::fs::copy(p, p.with_extension("json.bak"))?;
    }
    save_to(p, c)?;
    keep_old.store(false, Ordering::Relaxed);
    Ok(())
}

/// 없으면 기본값. 깨졌으면 `.bad`로 옮겨 두고 기본값, 잠겨서 못 읽거나 못 옮기면 `unread` 기본값(사용자 파일을 덮어써 잃지 않게).
fn load_from(p: &Path) -> Config {
    use std::io::ErrorKind;
    let set_aside = || Config { unread: std::fs::rename(p, p.with_extension("json.bad")).is_err(), ..Config::default() };
    let text = match std::fs::read_to_string(p) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Config::default(),
        Err(e) if e.kind() == ErrorKind::InvalidData => return set_aside(), // UTF-8이 아니다(메모장에서 ANSI로 저장 등)
        Err(_) => return Config { unread: true, ..Config::default() },
    };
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
        Err(_) => set_aside(),
    }
}

/// 임시 파일에 다 쓴 뒤 바꿔 끼운다: 쓰다가 꺼져도 원래 파일이 반쯤 쓰인 채로 남지 않는다.
fn save_to(p: &Path, c: &Config) -> std::io::Result<()> {
    if c.unread {
        return Err(std::io::Error::other("settings file could not be read"));
    }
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

    /// 다른 프로그램(백신, 백업)이 잡고 있는 것처럼 파일을 잠근다. 돌려준 값을 버리면 풀린다.
    fn lock(p: &Path) -> std::fs::File {
        use std::os::windows::fs::OpenOptionsExt;
        std::fs::OpenOptions::new().read(true).share_mode(0).open(p).unwrap()
    }

    fn mine() -> Config {
        Config { city: Some(City { name: "부산".into(), latitude: 35.18, longitude: 129.08 }), apps: vec![r"C:\x\a.exe".into()], auto_location: false, ..Config::default() }
    }

    #[test]
    fn settings_survive_a_change_made_while_the_file_was_locked() {
        let p = dir("locked").join("config.json");
        save_to(&p, &mine()).unwrap();
        let held = lock(&p);
        let mut c = load_from(&p); // 앱이 하는 순서: 읽고, 하나 고치고, 통째로 저장한다
        drop(held);
        c.dock = ids(&["clock"]);
        assert!(save_to(&p, &c).is_err(), "못 읽은 설정 위에 저장하지 않는다");
        assert_eq!(load_from(&p), mine());
    }

    #[test]
    fn a_short_lock_is_waited_out_and_a_long_one_is_not_forever() {
        let p = dir("waited").join("config.json");
        save_to(&p, &mine()).unwrap();
        let mut held = Some(lock(&p));
        assert!(load_waiting(&p, 3, || ()).unread);
        let mut waited = 0;
        let c = load_waiting(&p, 100, || {
            waited += 1;
            if waited == 5 {
                held = None; // 다섯 번째 기다릴 때 풀린다
            }
        });
        assert_eq!((c, waited), (mine(), 5));
    }

    #[test]
    fn after_starting_without_the_settings_the_first_save_keeps_a_copy() {
        let p = dir("blind").join("config.json");
        let keep_old = AtomicBool::new(true); // 잠긴 채 켜져 기본 Dock이 보인다
        save_to(&p, &mine()).unwrap();
        let held = lock(&p);
        assert!(save_keeping(&p, &load_from(&p), &keep_old).is_err());
        drop(held);
        let mut c = load_from(&p);
        c.dock = ids(&["clock", "timer"]);
        save_keeping(&p, &c, &keep_old).unwrap();
        let bak = p.with_extension("json.bak");
        assert_eq!(load_from(&bak), mine());
        save_keeping(&p, &c, &keep_old).unwrap(); // 두 번째 저장이 남긴 사본을 덮지 않는다
        assert_eq!(load_from(&bak), mine());
    }

    #[test]
    fn a_broken_file_that_cannot_be_moved_is_not_overwritten() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = dir("stuck");
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("config.json");
        std::fs::write(&p, "{ not json").unwrap();
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&p).unwrap(); // 읽기만 함께: 옮길 수 없다
        let c = load_from(&p);
        drop(held);
        assert!(save_to(&p, &c).is_err());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "{ not json");
    }

    #[test]
    fn a_file_that_is_not_utf8_is_moved_aside_not_lost() {
        let d = dir("ansi");
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("config.json");
        let ansi = b"{\"city\":{\"name\":\"\xbc\xad\xbf\xef\",\"latitude\":37.5,\"longitude\":127.0}}"; // 메모장에서 ANSI로 저장한 "서울"
        std::fs::write(&p, ansi).unwrap();
        save_to(&p, &load_from(&p)).unwrap();
        assert_eq!(std::fs::read(p.with_extension("json.bad")).unwrap(), ansi);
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
