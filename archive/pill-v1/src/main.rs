// wedget: 모니터 위쪽 가운데에 떠 있는 알약 + 위젯 패널.
// 실행: wedget.exe [--capturable] [--exit=초]
//   --capturable  화면 캡처 제외를 끈다(스크린샷 확인용).
//   --exit=초     시험 실행용. 이 초가 지나면 스스로 끝난다.
//   --expanded    펼친 패널로 시작한다(포커스를 가져오지 않음, 스크린샷 확인용).
//   --config=경로 설정 파일을 이 경로로(시험이 실제 %APPDATA%\wedget\config.json을 건드리지 않게).
//   --focus-cycle 실제 경로(활성화·포커스 반환)로 펼치기/접기를 10번 반복(창 장식 지직거림 재발 확인용).
//   --cycle       시작 1초 뒤 펼치고 2.5초 뒤 접는다(애니메이션 뒤 대기 CPU 측정용).
//   --log-cover   전체 화면·최대화 판정을 %TEMP%\wedget-cover.log에 남긴다(진단용, 창 제목 없음).
#![windows_subsystem = "windows"]

mod config;
mod layout;
mod overlap;
mod shell;
mod theme;
mod tray;
mod widgets;
mod win;

use eframe::egui;
use std::time::Duration;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let capturable = args.iter().any(|a| a == "--capturable");
    let expanded = args.iter().any(|a| a == "--expanded");
    if args.iter().any(|a| a == "--log-cover") {
        overlap::enable_log();
    }
    let exit_secs: Option<u64> = args.iter().find_map(|a| a.strip_prefix("--exit=")?.parse().ok());

    config::init(args.iter().find_map(|a| a.strip_prefix("--config=")).map(std::path::PathBuf::from));
    let Some(_instance) = win::SingleInstance::acquire() else {
        return; // shortcut: 두 번째 실행은 그냥 끝난다, 설정 창이 생기면 그걸 연다(0011).
    };
    if let Some(secs) = exit_secs {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(secs));
            tray::quit();
        });
    }

    let widgets = widgets::default_set();
    let panel = layout::panel_size(&widgets.iter().map(|w| w.span()).collect::<Vec<_>>());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(win::TITLE)
            .with_inner_size(panel)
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
            let shell = shell::Shell::new(widgets, panel, capturable);
            let shell = if args.iter().any(|a| a == "--cycle") { shell.preview_cycle() } else { shell };
            let shell = if args.iter().any(|a| a == "--focus-cycle") { shell.preview_focus_cycle() } else { shell };
            Ok(Box::new(if expanded { shell.preview_expanded() } else { shell }))
        }),
    );
}
