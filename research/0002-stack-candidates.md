# 0002 기술 스택 후보 조사

조사일: 2026-11-30. 읽기 전용 웹 조사만 했다(다운로드·설치·실행 없음). 아래 "측정 안 함" 표시는 문서로 확인되지 않았고 프로토타입으로 재야 한다는 뜻이다.

## 한 줄 결론

1순위 **Rust + eframe/egui + windows-sys**(keydeck 재사용, 창 동작은 Win32 스타일 직접 지정), 2순위 **C# + WPF**. WinUI 3는 투명·둥근 창이 공식적으로 뒷받침되지 않아 제외하고, Tauri는 상주 프로그램으로는 메모리가 무겁다고 판단해 제외했다. 다만 1순위의 투명 창 안정성은 문서만으로 확정할 수 없으니, 결정 티켓(0007) 전에 작은 창 프로토타입으로 확인해야 한다(아래 "남은 위험").

## 비교표

범례: O = 문서로 확인, △ = 가능하지만 우회·주의 필요, ? = 문서로 확인 못 함(측정 필요), X = 안 됨/비추천

| 기준 | Rust + egui/eframe | Rust + Slint | Rust + iced | Win32 + DirectComposition 직접 | C# + WinUI 3 | C# + WPF | Tauri 2 (WebView2) |
|---|---|---|---|---|---|---|---|
| 1. 투명·테두리 없음 | O `with_transparent`, `with_decorations(false)` | △ `no-frame`은 문서에 있음. 투명 배경은 문서 페이지에서 확인 못 함 | O `Settings.transparent`, `decorations` | O (직접 만듦) | X 공식 지원 없음. 시도한 사례도 해결 못 함(질문 스레드) | O `AllowsTransparency=true` + `WindowStyle=None` | O `transparent`, `decorations` |
| 1. 항상 위 | O `with_always_on_top` | O `always-on-top` | O `level` (세부 확인 못 함) | O `WS_EX_TOPMOST` | O `IsAlwaysOnTop` 프레젠터 | O `Topmost` | O `always_on_top` |
| 1. 작업표시줄·Alt+Tab 숨김 | O `with_taskbar(false)`(Windows 전용) | ? | ? (`platform_specific` 내용 확인 못 함) | O `WS_EX_TOOLWINDOW`(작업표시줄·Alt+Tab에서 빠짐) | O `AppWindow.IsShownInSwitchers` | O `ShowInTaskbar=false` (+ `WS_EX_TOOLWINDOW`) | O `skip_taskbar` |
| 1. 클릭 통과 | △ `with_mouse_passthrough`는 창 전체만. 부분 통과는 직접 | ? | ? | O `WS_EX_TRANSPARENT`+`WS_EX_LAYERED`, 영역 제어 자유 | △ 스레드에서 미해결 | O (`WS_EX_TRANSPARENT` 직접 지정) | O 창 단위 |
| 1. 포커스 안 뺏기(`WS_EX_NOACTIVATE`) | △ egui에 옵션 없음. HWND에 직접 지정해야 함 | △ 동일 | △ 동일 | O | △ HWND 직접 | △ HWND 직접 | △ HWND 직접 |
| 2. 60fps 애니메이션 | O 즉시 모드, 애니메이션 중에만 다시 그리게 하면 됨 | O | O | O 최고 | O | △ 레이어드 창이 소프트웨어 렌더링으로 떨어질 수 있다는 오래된 문서(최근 Windows 기준 ?) | O 웹 애니메이션 풍부 |
| 3. 대기 CPU·메모리, 설치 크기 | ? 측정 안 함. keydeck에서 재볼 것 | ? | ? | 가장 작을 것(추정, 측정 안 함) | ? (런타임 필요) | ? (.NET 런타임 필요) | 웹뷰 프로세스가 별도로 뜸. 공개 수치는 일화 수준이라 신뢰 낮음 |
| 4. 고DPI·여러 모니터 | O winit이 모니터별 배율 이벤트 제공 | O | O | 직접 구현 | O | O (PerMonitorV2 설정 필요) | O |
| 5. WinRT(미디어 제어) | △ `windows` 크레이트(MS 공식)로 가능. 아래 참고 | △ 동일 | △ 동일 | △ 동일 | O 가장 쉬움 | O TFM `net8.0-windows10.0.19041` 식으로 projection 사용(문서 직접 확인은 못 함) | △ Rust 쪽에서 `windows` 크레이트 |
| 6. Windows 10 22H2 | O (윈도우 11 전용은 선택 기능만) | O | O | O | O (Windows App SDK는 10 1809+) | O | O (WebView2 런타임 필요) |
| 7. 의존성·성숙도·라이선스 | eframe 0.37(keydeck과 동일), MIT/Apache | 로열티 프리 데스크톱 라이선스(AboutSlint 표기 또는 다운로드 페이지에 배지 필수) 또는 GPLv3 | iced 0.14, MIT | 의존성 최소, 개발량 최대 | Windows App SDK 런타임 의존 | .NET 런타임 의존, 오래되고 안정적 | Tauri + WebView2 런타임 + JS 생태계. 안전 원칙 5(의존성 최소)에 불리 |
| 8. 한국어 글꼴·IME | △ 기본 글꼴에 한글 없음 → 맑은 고딕 로드(keydeck 0009에서 확인). winit 한글 IME 캐럿 버그(winit#4746) | ? | ? | 직접 처리 | O 네이티브 | O 네이티브 | O 브라우저 IME |

## 기준별 근거(출처)

### 1. 창 동작

- egui 0.37 `ViewportBuilder`: `with_transparent`(기본 false), `with_decorations`, `with_always_on_top`, `with_taskbar`(Windows 전용), `with_mouse_passthrough`(데스크톱, 투명·항상 위와 같이 쓰라고 권장), `with_active`, `with_position`. [docs.rs ViewportBuilder](https://docs.rs/egui/latest/egui/viewport/struct.ViewportBuilder.html)
- winit 0.30의 Windows 확장: `with_skip_taskbar`, `with_no_redirection_bitmap`(`WS_EX_NOREDIRECTIONBITMAP`), `with_undecorated_shadow`(기본은 그림자 숨김), `with_corner_preference`·`with_system_backdrop`·`with_border_color`는 Windows 11 빌드 22000/22523 이상 필요. [docs.rs WindowAttributesExtWindows](https://docs.rs/winit/latest/winit/platform/windows/trait.WindowAttributesExtWindows.html)
- Win32 확장 스타일: `WS_EX_TOOLWINDOW`는 작업표시줄과 Alt+Tab에 안 나온다. `WS_EX_NOACTIVATE`는 클릭해도 포그라운드 창이 되지 않고 기본적으로 작업표시줄에도 안 나온다. `WS_EX_TRANSPARENT`의 문서 설명은 "형제 창이 먼저 그려진 뒤 그려지는 투명"이고, 클릭 통과는 `WS_EX_LAYERED`와 같이 쓰는 관용 방식이다(클릭 통과 자체를 직접 설명하는 문장은 이 페이지에 없음). [Extended Window Styles](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles)
- egui 알려진 문제: Windows 10에서 화면 크기만큼 큰 항상 위 창이 포커스를 받으면 검게 덮이고 투명이 깨지는 보고가 열려 있다(egui#4458, 2024-05, 재현은 기기마다 다름). 화면보다 조금 작게 만들면 피한다는 우회가 나와 있다. wedget 창은 화면보다 훨씬 작아 해당되지 않을 가능성이 높지만 프로토타입으로 확인해야 한다. [egui#4458](https://github.com/emilk/egui/issues/4458)
- Tauri 2.13 `WindowBuilder`: `transparent`, `decorations`, `always_on_top`, `skip_taskbar`, `shadow` 있음. Windows에서 투명 창을 만들 때 흰 번쩍임은 `no_redirection_bitmap`으로 줄일 수 있고, `shadow(true)`를 켜면 Windows 11에서 둥근 모서리, Windows 10에서는 1px 흰 테두리가 생긴다고 문서에 있다. [docs.rs tauri WindowBuilder](https://docs.rs/tauri/latest/tauri/window/struct.WindowBuilder.html)
- WPF: `AllowsTransparency`는 비직사각형 창용이고 `WindowStyle=None`이어야 한다. [Window.AllowsTransparency](https://learn.microsoft.com/en-us/dotnet/api/system.windows.window.allowstransparency)
- WinUI 3: `AppWindow`에 `IsShownInSwitchers`, 프레젠터, 크기·위치 API는 있지만 투명 창 항목은 없다. 시스템 백드롭(Mica/Acrylic)은 별도 소재. [Windowing overview](https://learn.microsoft.com/en-us/windows/apps/develop/ui/windowing-overview) 투명·클릭 통과를 시도한 Microsoft Q&A 스레드는 해결 없이 끝났다(다크 모드에서 테두리·그림자가 남는 보고도 있음). [Q&A: semi transparent + click through](https://learn.microsoft.com/en-us/answers/questions/1418063/(winui3)-semi-transparent-window-click-through-win), [Q&A: transparent window](https://learn.microsoft.com/en-sg/answers/questions/1463839/how-to-make-winui-3-window-transparent) 동작하는 비공식 샘플은 있으나(guildofcalamity/transparency) 공식 보증이 아니다.
- Slint: `Window`에 `no-frame`, `always-on-top`, `background`가 있다. 문서 페이지는 투명에 대해 아무 말도 없고, 투명 창 질문 스레드의 답은 확인하지 못했다. [Slint Window](https://docs.slint.dev/latest/docs/slint/reference/window/window/)
- iced 0.14 `window::Settings`: `transparent`, `decorations`, `level`, `platform_specific`, `position` 있음. 세부 값은 페이지에서 확인 못 함. [docs.rs iced Settings](https://docs.rs/iced/latest/iced/window/struct.Settings.html)

### 2. 60fps

- 모든 후보가 가능하다. 차이는 "대기 중 그리기를 멈추는가"와 구현 난이도다.
- WPF는 레이어드 창(`AllowsTransparency`)의 하드웨어/소프트웨어 렌더링이 문서마다 엇갈린다. 렌더링 티어 문서는 일부 환경에서 소프트웨어 렌더링이라고 했고, MS 엔지니어 블로그는 하드웨어 경로가 단순 2D에서는 소프트웨어보다 느릴 수 있다고 했다. 둘 다 2006~2010년 자료라 현재 Windows 10/11에서는 측정이 필요하다. 작은 창(알약, 패널)이라 큰 문제는 아닐 가능성이 높다(추정). [Layered windows SW vs HW](https://learn.microsoft.com/en-gb/archive/blogs/seema/layered-windows-sw-is-sometimes-faster-than-hw), [Graphics Rendering Tiers](https://msdn.microsoft.com/en-us/library/ms742196)
- 펼치기·늘어나기를 창 크기 변경으로 그리면 프레임마다 OS 창을 리사이즈해야 해서 끊길 수 있다. 가장 안전한 설계는 **최대 크기의 투명 창을 하나 두고 안의 그림만 애니메이션**하는 것이다. 이때 바깥 투명 영역은 클릭이 통과해야 하므로 영역별 히트 테스트가 필요하다(egui 단독으로는 부족, windows-sys로 보완). 이는 설계 제안이며 측정은 아직 안 했다.

### 3. CPU·메모리·크기

- 이번 조사에서 신뢰할 만한 1차 수치는 얻지 못했다. keydeck 쪽 조사도 "실행 파일 크기·RAM 미측정"이라고 기록했다([keydeck 0003](../../keydeck/issues/0003-gui-tray-crate.md)).
- WebView2: 같은 런타임을 공유하지만 앱마다 별도 프로세스가 뜬다. 고정 버전 배포는 250MB 이상이라 현실적이지 않고, 일반 배포(Evergreen)는 런타임이 이미 있다고 가정해야 한다. [WebView2 배포](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution) Tauri 대기 메모리 수치(42MB 등)는 방법 없는 개인 후기라 쓰지 않는다.

### 5. WinRT 미디어 제어

- `Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager`는 **Windows 10 1809(10.0.17763)** 이상에서 쓰며 `GetCurrentSession`, `GetSessions`, `RequestAsync`, `CurrentSessionChanged`, `SessionsChanged`를 제공한다. 문서의 앱 기능 표기는 `globalMediaControl`이지만, 이것이 패키지 없는 데스크톱 앱에서 꼭 필요한지는 이 페이지만으로는 모르겠다(프로토타입에서 확인). [API 문서](https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssessionmanager)
- Rust에서는 Microsoft의 `windows` 크레이트가 WinRT 투영을 제공한다(해당 크레이트 페이지는 이번에 열람하지 못해 기능 플래그 이름은 미확인). keydeck은 `windows-sys`만 쓰는데, `windows-sys`는 WinRT 클래스 래퍼를 제공하지 않는 것으로 알고 있으나 이번에 확인하지 못했다. 안전 원칙 5(의존성 최소, 잘 알려진 것만)로 보면 `windows`는 Microsoft 공식이라 허용 가능한 추가 후보다. 추가 여부는 0007에서 승인 대상이다.

### 6. Windows 10 vs 11

- Windows 11 전용: `with_corner_preference`, `with_system_backdrop`, `with_border_color`, DWM 코너 기본 둥근 모양(`DWMWA_WINDOW_CORNER_PREFERENCE`는 빌드 22000부터). [DWMWINDOWATTRIBUTE](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute) **wedget은 투명 창에 둥근 모양을 직접 그리므로 이 기능들에 의존하지 않는다**. 그림자·테두리도 직접 그리면 10과 11이 같게 보인다.
- 화면 공유·녹화에서 숨기기: `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)`는 **Windows 10 2004 이상**에서 동작하고, 이전 버전에서는 `WDA_MONITOR`처럼 동작한다(캡처에서 검은 상자로 보임). DWM 합성이 켜져 있을 때만 작동하며 보안 기능은 아니다. 스택과 무관하게 같은 호출이다. [SetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity)
- Windows App SDK(WinUI 3)는 Windows 10 1809 이상 지원. [Windows App SDK](https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/)
- WebView2 런타임: Windows 11은 기본 포함, Windows 10은 "대부분" 설치되어 있으나 없는 기기가 있어 설치기에서 확인해야 한다. [WebView2 배포](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution)
- Windows 10 지원 종료: 2025-10-14에 종료됐고 소비자 ESU가 2027-10까지 연장됐다는 2026-06 보도가 있다(언론 보도이며 MS 공식 페이지는 열람 못 함. 날짜는 매체마다 12일/14일로 갈림). 그래서 10 22H2 사용자가 아직 있다는 전제는 유지하되 10 전용 우회는 최소로 둔다. [BleepingComputer](https://bleepingcomputer.com/news/microsoft/microsoft-quietly-extends-free-windows-10-esu-support-to-october-2027)

### 7. 라이선스·의존성

- Slint 로열티 프리 데스크톱 라이선스 2.0: 소스 비공개 앱 가능, 단 About 화면에 `AboutSlint` 위젯을 넣거나 다운로드 페이지에 배지를 표시해야 한다. 임베디드는 불허. 그렇지 않으면 GPLv3(소스 공개 의무). 소스를 비공개로 두는 wedget 전제 7과 맞으려면 표기 의무를 받아들여야 한다. [Slint 약관](https://slint.dev/terms-and-conditions)
- egui/eframe: keydeck과 같은 0.37, 이미 의존성 심사를 거침.

### 8. 한국어

- keydeck 기록: egui 기본 글꼴에 한글이 없어 시스템 맑은 고딕을 읽어 대체 글꼴로 넣는다. winit의 Windows 한글 IME 캐럿 위치 버그(winit#4746 미병합)와 조합 중 포커스 상실 동작은 미확인이다. wedget은 텍스트 입력이 드물어(날씨 도시 이름, 타이머 이름 정도) 위험이 작다.
- WPF/WinUI는 네이티브 IME 사용으로 문제가 없다고 본다(별도 근거 문서는 열람 안 함).

## 추천

### 1순위: Rust + eframe/egui 0.37 + windows-sys (+ 필요 시 `windows` 크레이트는 WinRT 미디어 전용)

이유
- keydeck에서 이미 검증한 조합이라 크레이트·빌드·트레이·단일 실행·원자적 저장 코드를 그대로 가져온다. 의존성이 새로 늘지 않아 안전 원칙 5에 가장 잘 맞는다.
- 필요한 창 동작이 기본 API에 거의 다 있다(투명, 테두리 없음, 항상 위, 작업표시줄 숨김). 빠진 것(`WS_EX_NOACTIVATE`, 부분 클릭 통과, 캡처 제외, 전체 화면 감지)은 어느 스택을 써도 Win32 호출이므로 `windows-sys`로 한 번만 작성하면 된다.
- 대기 중 repaint를 멈추게 만들 수 있어 안전 원칙 6(대기 CPU 0%에 가깝게)에 맞는 구조가 가능하다. 애니메이션 때만 프레임을 요청한다.
- Windows 10/11 차이가 거의 없다(둥근 모양을 직접 그리므로).

위험(프로토타입으로 확인할 것)
- 투명 창이 Windows 10에서 깨지는 보고(egui#4458), 시작 때 흰 번쩍임 가능성.
- 최대 크기 투명 창 + 부분 클릭 통과 설계가 실제로 매끄러운지.
- 대기 CPU·메모리·실행 파일 크기를 직접 재야 한다(keydeck도 미측정).

### 2순위(대안): C# + WPF (.NET 8 이상, Windows 10 1809 이상 대상)

이유
- 투명·테두리 없음·항상 위·작업표시줄 숨김이 속성 몇 개로 끝나고, 한글 IME와 WinRT 미디어 API가 가장 쉽다.
- Windows 10/11 모두 안정적으로 알려진 기술이다.

약점
- .NET 런타임 의존(자체 포함 배포 시 크기 증가, 수치 미측정), 레이어드 창 렌더링 성능은 최신 환경에서 측정이 필요하다.
- keydeck 코드·크레이트 재사용이 없다.

### 제외

- **WinUI 3**: 투명·둥근·클릭 통과 창이 공식 기능이 아니고 알려진 해결 사례가 없다. wedget의 핵심(투명 알약)과 정면으로 맞지 않는다.
- **Tauri**: 애니메이션은 쉽지만 WebView2 프로세스가 상주하고(대기 메모리 부담), JS 의존성이 안전 원칙 5와 맞지 않으며, 둥근 모서리·그림자가 Windows 10/11에서 다르게 보일 수 있다.
- **Slint**: 투명 창 지원 확인 실패, 라이선스 표기 의무. **iced**: 가능은 하나 keydeck 재사용 이점이 없고 작업표시줄 숨기기 옵션이 확인되지 않음.
- **Win32 + DirectComposition 직접**: 품질·크기는 최고이지만 UI 위젯 전부를 직접 그려야 해서 v1 범위에 비해 개발량이 크다. 1순위의 프로토타입이 실패할 때의 최후 대안으로만 남긴다.

## 남은 위험(0007 결정 전 확인)

1. 프로토타입 하나로 확인: 투명 창이 Windows 10과 11에서 정상인지(흰 번쩍임, 검은 덮임), `WS_EX_NOACTIVATE`와 부분 클릭 통과, 애니메이션 프레임, 대기 CPU·메모리·실행 파일 크기.
2. `windows` 크레이트 추가 여부(WinRT 미디어)와 `globalMediaControl` 기능이 패키지 없는 앱에서 필요한지.
3. 위 "측정 안 함" 항목 전부.
