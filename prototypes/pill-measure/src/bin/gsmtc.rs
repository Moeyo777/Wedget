// PROTOTYPE (throwaway): issues/0015 — 패키지 없는 exe에서 GSMTC(지금 재생 중)가 되는지 잰다.
// 실행: gsmtc.exe [--watch=초]  → 5초마다 세션 목록을 출력한다(기본 한 번).
use std::{thread::sleep, time::Duration};
use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;
use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;

const APPMODEL_ERROR_NO_PACKAGE: u32 = 15700;

fn main() {
    let mut len = 0u32;
    let rc = unsafe { GetCurrentPackageFullName(&mut len, std::ptr::null_mut()) };
    let identity = if rc == APPMODEL_ERROR_NO_PACKAGE { "없음(비패키지)".to_string() } else { format!("있음 또는 확인 불가(코드 {rc})") };
    println!("패키지 신원: {identity}");

    let watch: u64 = std::env::args().find_map(|a| a.strip_prefix("--watch=")?.parse().ok()).unwrap_or(0);
    let manager = match Manager::RequestAsync().and_then(|op| op.join()) {
        Ok(m) => m,
        Err(e) => {
            // 여기서 실패하면 권한(globalMediaControl) 문제일 수 있다 → MSIX 필요 신호.
            println!("RequestAsync 실패: HRESULT 0x{:08X} {}", e.code().0, e.message());
            return;
        }
    };
    println!("RequestAsync 성공");
    for round in 0..=watch / 5 {
        if round > 0 {
            sleep(Duration::from_secs(5));
        }
        list(&manager);
    }
}

fn list(manager: &Manager) {
    let current = manager.GetCurrentSession().and_then(|s| s.SourceAppUserModelId()).map(|s| s.to_string()).unwrap_or_else(|_| "(없음)".into());
    let sessions = match manager.GetSessions() {
        Ok(s) => s,
        Err(e) => return println!("GetSessions 실패: 0x{:08X}", e.code().0),
    };
    println!("--- 세션 {}개, 현재 세션: {current}", sessions.Size().unwrap_or(0));
    for s in sessions {
        let aumid = s.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default();
        let status = s.GetPlaybackInfo().and_then(|p| p.PlaybackStatus()).map(|st| format!("{st:?}")).unwrap_or_else(|e| format!("오류 0x{:08X}", e.code().0));
        match s.TryGetMediaPropertiesAsync().and_then(|op| op.join()) {
            Ok(p) => println!(
                "  {aumid} | 상태 {status} | 제목 {:?} | 아티스트 {:?} | 썸네일 {}",
                p.Title().map(|h| h.to_string()).unwrap_or_default(),
                p.Artist().map(|h| h.to_string()).unwrap_or_default(),
                if p.Thumbnail().is_ok() { "있음" } else { "없음" },
            ),
            Err(e) => println!("  {aumid} | 상태 {status} | 속성 실패 0x{:08X}", e.code().0),
        }
    }
}
