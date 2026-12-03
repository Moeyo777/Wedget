// wedget: 화면 아래 CoolDock 풍 Dock(research/cooldock-video/SPEC.md). 알약 버전은 archive/pill-v1.
// 실행: wedget.exe [--capturable] [--exit=초]
//   --capturable  화면 캡처 제외를 끈다(스크린샷 확인용).
//   --exit=초     시험 실행용. 이 초가 지나면 스스로 끝난다.
//   --toggle=id,… 시험 실행용. 4초마다 위젯 하나를 메뉴에서 고른 것처럼 켜고 끈다.
//   --config=경로 설정 파일을 이 경로로(시험이 실제 %APPDATA%\wedget\config.json을 건드리지 않게).
//   --ui=menu|picker[:분류 번호]|reorder|pop 시험 실행용. 창이 자리 잡은 뒤 그 화면을 연다(화면 상태만, 포커스는 가져오지 않음).
//   --perf=경로   시험 실행용. 1초마다 그린 프레임 수·프레임 CPU 시간 누적을 이 파일에 쓴다.
//   --log-cover   전체 화면·최대화 판정을 %TEMP%\wedget-cover.log에 남긴다(진단용, 창 제목 없음).
#![windows_subsystem = "windows"]
// shortcut: 알약 버전(archive/pill-v1)의 패널·라이브 표시·스프링 코드가 아직 남아 있어 쓰이지 않는 항목이 많다.
// Dock의 편집 모드·갤러리 조각에서 다시 쓸 것을 고른 뒤 나머지를 지운다.
#![allow(dead_code)]

mod config;
mod dock;
mod glass;
mod layout;
mod menu;
mod overlap;
mod picker;
mod theme;
mod tray;
mod widgets;
mod win;

use eframe::egui;
use std::time::Duration;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let capturable = args.iter().any(|a| a == "--capturable");
    if args.iter().any(|a| a == "--log-cover") {
        overlap::enable_log();
    }
    let exit_secs: Option<u64> = args.iter().find_map(|a| a.strip_prefix("--exit=")?.parse().ok());
    // 시험 실행용: 4초 뒤 메뉴에서 이 위젯을 고른 것처럼 켜고 끈다(쉼표로 여러 개, 4초 간격).
    let toggles: Vec<String> = args.iter().find_map(|a| a.strip_prefix("--toggle=")).map(|s| s.split(',').map(str::to_owned).collect()).unwrap_or_default();

    config::init(args.iter().find_map(|a| a.strip_prefix("--config=")).map(std::path::PathBuf::from));
    let Some(_instance) = win::SingleInstance::acquire() else {
        return; // shortcut: 두 번째 실행은 그냥 끝난다, 설정 창이 생기면 그걸 연다(0011).
    };
    win::recover_taskbar();
    if !toggles.is_empty() {
        std::thread::spawn(move || {
            for id in toggles {
                std::thread::sleep(Duration::from_secs(4));
                widgets::request_toggle(&id);
            }
        });
    }
    if let Some(p) = args.iter().find_map(|a| a.strip_prefix("--perf=")) {
        dock::perf::start(p.into());
    }
    if let Some(secs) = exit_secs {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(secs));
            tray::quit();
        });
    }

    let test_ui = args.iter().find_map(|a| a.strip_prefix("--ui=")).map(str::to_owned);
    let dock = dock::Dock::new(widgets::default_set(), capturable, test_ui);
    let size = dock.size();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(win::TITLE)
            .with_inner_size(size)
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_taskbar(false)
            .with_resizable(false),
        ..Default::default()
    };
    let _ = eframe::run_native(
        win::TITLE,
        options,
        Box::new(move |cc| {
            theme::install_fonts(&cc.egui_ctx);
            Ok(Box::new(dock))
        }),
    );
}
