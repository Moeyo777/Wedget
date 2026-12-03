# 0003 Windows API 사실 조사

조사일: 2026-11-30. 방법: Microsoft Learn 공식 문서 읽기 전용 조사(다운로드·실행·시스템 실험 없음).

표기 규칙
- **[문서]** = 아래 출처 링크의 Microsoft Learn 본문에서 직접 확인한 사실.
- **[일반지식]** = 이번에 문서로 확인하지 못한 일반적으로 알려진 내용. 빌드 전에 실측으로 확인해야 한다.
- 각 항목 끝의 "안전" 줄 = 관리자 권한 없이 되는지 / 다른 프로세스를 건드리는지.

## 한눈에 보기

| # | 항목 | 결론 | 위험도 |
|---|------|------|--------|
| 1 | 전체 화면 앱 감지 | 가능. `SHQueryUserNotificationState` + 앞 창 크기 비교 병행 | 낮음 (테두리 없는 창 게임은 실측 필요) |
| 2 | 최대화 창 감지 | 가능. `SetWinEventHook`(OUTOFCONTEXT)로 폴링 없이 | 낮음 |
| 3 | 화면 공유에서 숨기기 | 가능(Win10 2004+). 도구별 효과는 실측 필요 | 중간 (보장 아님) |
| 4 | 지금 재생 중 | 가능(Win10 1809+). 권한 선언 필요 여부는 공식 문서에 없음 | 낮음 |
| 5 | 시스템 상태 | 가능. 전부 가벼운 Win32 호출 | 낮음 |
| 6 | 항상 위 창 함정 | 시작 메뉴·알림 센터 위로 올리는 것은 **공식 보장 없음/불가능 가능성** | **높음** |
| 7 | 여러 모니터·DPI | 가능. Per-Monitor V2 매니페스트 + 메시지 3종 | 낮음 |
| 8 | 즐겨찾는 앱 실행 | 가능. 스토어 앱은 별도 경로 | 낮음 |

---

## 1. 전체 화면 앱 감지

**API**
- `SHQueryUserNotificationState(QUERY_USER_NOTIFICATION_STATE*)` (shell32). 값: `QUNS_NOT_PRESENT=1`(화면보호기·잠금·사용자 전환), `QUNS_BUSY=2`(전체 화면 앱 또는 발표 설정), `QUNS_RUNNING_D3D_FULL_SCREEN=3`(독점 모드 Direct3D 전체 화면), `QUNS_PRESENTATION_MODE=4`, `QUNS_ACCEPTS_NOTIFICATIONS=5`, `QUNS_QUIET_TIME=6`(Win7+), `QUNS_APP=7`(Win8+, 스토어 앱 실행 중). [문서]
- 보완: `GetForegroundWindow` + `GetWindowRect`를 `GetMonitorInfo`의 `rcMonitor`와 비교(앞 창이 모니터 전체를 덮는가). 테두리 없는 창(borderless) 게임·영상은 이쪽이 필요할 수 있다. [일반지식: 함수 자체는 문서 확인, 테두리 없는 창에서 SHQUNS가 BUSY를 돌려주는지는 문서에 없음]

**최소 버전**: `SHQueryUserNotificationState` Windows Vista, enum 값 일부는 Win7/Win8. [문서]

**함정**
- 문서에 명시: **전체 화면 앱이 시작·종료될 때 알림 메시지가 없다.** (발표 설정 변경·세션 잠금/해제 때만 `WM_SETTINGCHANGE`가 온다.) → 이벤트가 아니라 **앞 창 변경 이벤트(항목 2)가 일어날 때마다 한 번 조회**하는 방식이 좋다. 상시 폴링은 CPU 0% 원칙에 반한다. [문서]
- `QUNS_BUSY`는 "전체 화면 앱 **또는** 발표 설정"이라 둘을 구분하지 못한다. 어느 쪽이든 숨기는 것이 맞으므로 문제는 아니다. [문서]
- 조사 가능한 모든 값이 "알림을 보내도 되는가"용으로 설계된 API라서, "게임이 화면을 덮고 있다"의 정의와 정확히 같지 않다. 앞 창 크기 비교와 **OR**로 쓰는 것을 권장.

**안티치트**: 두 방법 모두 **wedget 자신의 프로세스가 OS에 질의만** 한다. 게임 프로세스의 메모리를 읽거나 주입하지 않는다. Riot 공식 Vanguard FAQ 요약(검색 결과 기준, 원문 미열람): 게임 API를 쓰는 오버레이·도구는 계속 동작하고 **외부 프로그램의 게임 메모리 읽기**가 막힌다고 한다. 따라서 이 방식은 해당 범주 밖이라고 판단되나, **Riot의 항상 위 창 호환성에 대한 전용 공식 문서는 찾지 못했다.** 안티치트별 공식 허용 목록은 없음 → "전체 화면이면 숨는다"는 지도 원칙(안전 원칙 2)이 최종 안전장치.

**안전**: 관리자 불필요. 다른 프로세스 접근 없음(읽기 전용 OS 질의).

출처
- https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shqueryusernotificationstate
- https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ne-shellapi-query_user_notification_state
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getforegroundwindow (앞 창은 창이 활성을 잃는 중 등에서 **NULL일 수 있음**)
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-monitorinfo

---

## 2. 최대화 창 감지 / 앞 창 변경 이벤트

**API**
- `SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, NULL, proc, 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS)`. 앞 창이 바뀔 때마다 콜백. [문서: 함수·플래그; EVENT_SYSTEM_FOREGROUND 상수 자체는 이벤트 상수 페이지 미열람 [일반지식]]
- 앞 창이 최대화인지: `IsZoomed(hwnd)` 또는 `GetWindowPlacement`의 `showCmd == SW_SHOWMAXIMIZED`, 또는 창 사각형 vs `rcWork`/`rcMonitor` 비교. [일반지식, 미열람]
- 이미 앞에 있는 창이 나중에 최대화/복원될 때: `EVENT_OBJECT_LOCATIONCHANGE` 등이 필요(빈도 높음). 앞 창 프로세스만 `idProcess`로 걸어 다시 등록하는 방식으로 부하를 줄일 수 있다. [`idProcess`/`idThread` 필터 지원은 문서] / [LOCATIONCHANGE 사용은 일반지식]
- 숨겨진/가려진 창 제외: `DwmGetWindowAttribute(DWMWA_CLOAKED)`(Win8+, 다른 가상 데스크톱의 창 등이 cloaked). [문서: 값 정의. Win7 이하 미지원]

**최소 버전**: `SetWinEventHook` Windows 2000. [문서]

**핵심 확인 사항 (주입 여부)**: 문서상 `WINEVENT_OUTOFCONTEXT`는 "콜백 함수가 이벤트를 발생시킨 프로세스의 주소 공간에 **매핑되지 않는다**", 이벤트는 프로세스 경계를 넘어 마샬링되어 **호출한 스레드**에 전달된다. 반대로 `WINEVENT_INCONTEXT`는 **DLL이 대상 프로세스에 매핑**되므로 쓰면 안 된다. → **OUTOFCONTEXT만 사용**하면 "DLL 주입 없음" 원칙을 지킨다. [문서]

**함정**
- 호출 스레드에 **메시지 루프가 필수**. 콜백이 느리면 USER 리소스가 소진된다(문서 경고). 콜백에서는 플래그만 세우고 즉시 반환. [문서]
- 콜백은 재진입 가능(처리 중 새 이벤트). [문서]
- 관리형 코드는 콜백 델리게이트를 `GCHandle` 등으로 고정해야 예외가 없다(Rust에서는 해당 없음). [문서]
- 앞 창이 UAC/관리자 권한 창이어도 이벤트는 받지만 그 창을 조작하지는 않는다(우리는 읽기만).
- `GetForegroundWindow`는 NULL일 수 있다 → 방어 코드 필요. [문서]

**안전**: 관리자 불필요. OUTOFCONTEXT는 다른 프로세스에 코드를 넣지 않는다. 다만 "접근성 이벤트 훅"이 어떤 안티치트에 어떻게 보이는지는 공식 정보가 없다(일반적 접근성 도구가 전부 이 API를 쓴다는 점이 근거일 뿐) → 실측·모니터링 대상.

출처
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook
- https://learn.microsoft.com/en-us/windows/win32/winauto/out-of-context-hook-functions
- https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute

---

## 3. 화면 공유·녹화에서 숨기기

**API**: `SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)`. [문서]
- `WDA_NONE=0`, `WDA_MONITOR=1`(캡처에서는 **검은 사각형**), `WDA_EXCLUDEFROMCAPTURE=0x11`(캡처에서 **창이 아예 없는 것처럼**; 모니터에만 표시).
- 값 `WDA_EXCLUDEFROMCAPTURE`는 **Windows 10 버전 2004(빌드 19041)부터**. 이전 버전에서는 `WDA_MONITOR`처럼 동작(검은 상자가 보임). 함수 자체는 Win7+. [문서]

**제약·함정**
- **자신의 프로세스 소유 최상위 창**에만 적용(다른 프로세스 창에는 못 건다). wedget 창에는 문제없음. [문서]
- **DWM 합성이 켜져 있어야** 동작. [문서]
- 문서가 직접 경고: "DRM이나 보안 기능이 아니다. 화면을 사진으로 찍는 것 등은 막지 못한다." 효과는 "특정한 공개 OS 캡처 기능·API"에 대해서만이라고 되어 있고 **어느 도구(OBS, Discord, Teams, Zoom, 윈도우 캡처 도구 등)가 존중하는지 목록은 문서에 없다.** → 도구별 실측 필요(빌드 티켓의 수동 검증 목록으로). 캡처 카드·휴대폰 촬영은 당연히 못 막음. [문서]
- 지도 전제 3 "기본으로 숨김"은 **Win10 2004 미만에서 검은 상자**가 뜨는 부작용 → 최소 지원 버전을 Win10 2004 이상으로 하거나, 그 미만에서는 이 옵션을 비활성화·경고 필요. (Win10 20H1 이후 대부분 지원 종료된 버전이라 실질적 문제는 작음)
- 레이어드 창(`WS_EX_LAYERED`)과의 조합 제약 여부는 해당 문서에 언급 없음 → 둥근 알약을 어떤 방식(레이어드/리전/DWM 코너)으로 그릴지 정할 때 실측. [미확인]

**안전**: 관리자 불필요. 자기 창 설정만. 다른 프로세스 접촉 없음.

출처
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity

---

## 4. 지금 재생 중 (Windows 미디어 제어)

**API**: WinRT `Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager`. [문서]
- 최소 버전: **Windows 10 버전 1809 (10.0.17763.0)**. API contract UniversalApiContract v7.
- 진입: `GlobalSystemMediaTransportControlsSessionManager.RequestAsync()` → `GetCurrentSession()`(시스템이 "사용자가 제어하려 할 것 같은" 세션) / `GetSessions()`(전체). 이벤트 `CurrentSessionChanged`, `SessionsChanged`.
- 세션(`...Session`): `SourceAppUserModelId`, `TryGetMediaPropertiesAsync()`, `GetPlaybackInfo()`, `GetTimelineProperties()`, `TryTogglePlayPauseAsync()`, `TryPlayAsync()`, `TryPauseAsync()`, `TrySkipNextAsync()`, `TrySkipPreviousAsync()`, `TryChangePlaybackPositionAsync()` 등. 이벤트 `MediaPropertiesChanged`, `PlaybackInfoChanged`, `TimelinePropertiesChanged`. → **폴링 없이 이벤트 기반**.
- 곡 정보(`...SessionMediaProperties`): `Title`, `Artist`, `AlbumTitle`, `AlbumArtist`, `Subtitle`, `TrackNumber`, `Thumbnail`(= RandomAccessStream 참조, 앨범아트).

**권한**: 문서의 "App capabilities" 칸에 `globalMediaControl`이 적혀 있다. 이것은 **패키지(MSIX) 앱의 매니페스트 capability** 항목이다. wedget은 설치 파일(비패키지 Win32)이라 **선언이 필요한지는 이 문서에 설명이 없다.** 일반적으로 비패키지 데스크톱 앱에서 별도 권한 대화상자 없이 쓰는 사례가 많다고 알려져 있으나 [일반지식], 공식 확인이 안 되므로 **빌드 초기에 최우선으로 실측**(실패하면 MSIX 패키징 필요 → 지도 전제 7 배포 방식에 영향).

**Spotify / Chrome·Edge 유튜브 뮤직**: 문서는 "SystemMediaTransportControls와 통합한 앱의 세션"이라고만 말하고 개별 앱 목록은 없다. 두 경우 모두 해당 앱이 SMTC에 자신을 등록해야 보인다(Chromium 계열은 Media Session API를 SMTC로 연결, Spotify 데스크톱도 등록) [일반지식]. → 실측 목록: Spotify, Chrome, Edge, 유튜브 뮤직 탭.

**함정**
- 앨범아트 `Thumbnail`이 null이거나 갱신이 늦을 수 있다(브라우저 세션 등) → 기본 이미지 대체 필요. [일반지식]
- `GetCurrentSession()`이 재생 중인 세션이 아닐 수 있다 → 여러 세션 중 `PlaybackStatus == Playing`을 우선 선택하는 정책 필요. (`PlaybackInfo` 세부는 미열람)
- 진행 시간(타임라인)은 이벤트가 드물게 오므로 UI에서는 마지막 값 + 경과 시간으로 보간. [일반지식]
- 비동기 `Try*` 호출은 성공 여부(bool)를 돌려줄 뿐, 앱이 거부할 수 있다.

**언어 접근**: 닷넷은 TFM `net8.0-windows10.0.19041.0` 등으로 WinRT 투영 사용(Microsoft Learn 문서 확인). Rust는 `windows` 크레이트의 WinRT 바인딩 사용(해당 공식 문서는 이번에 미열람 → 스택 결정 티켓에서 확인).

**안전**: 관리자 불필요. 다른 프로세스에 주입 없음(OS의 미디어 세션 서비스에 질의하고 제어 요청을 보낼 뿐). 오디오 내용은 접근하지 않는다.

출처
- https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssessionmanager
- https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssession
- https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssessionmediaproperties
- https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/winrt-com-interop-csharp

---

## 5. 시스템 상태 (CPU·메모리·배터리)

| 값 | API | 최소 버전 | 메모 |
|----|-----|-----------|------|
| CPU 사용률 | `GetSystemTimes(idle, kernel, user)` | Vista / XP SP1 | **kernel 시간에 idle 시간이 포함**됨 → 사용률 = 1 − Δidle / (Δkernel + Δuser). 두 번 읽어 차이로 계산. 64개 초과 논리 프로세서에서는 호출 스레드가 속한 기본 그룹만 합산 |
| 메모리 | `GlobalMemoryStatusEx` → `MEMORYSTATUSEX.dwMemoryLoad`, `ullTotalPhys`, `ullAvailPhys` | XP | 값은 휘발성(연속 호출 간 같다는 보장 없음) |
| 배터리 | `GetSystemPowerStatus` → `SYSTEM_POWER_STATUS` | XP | `ACLineStatus`(255=알 수 없음), `BatteryFlag`(128=배터리 없음, 255=알 수 없음, 8=충전 중), `BatteryLifePercent`(0~100, 255=알 수 없음), `BatteryLifeTime`(-1=알 수 없음/AC), `SystemStatusFlag`(절전 모드, Win10+) |

[문서: 구조체·필드·값. `GetSystemPowerStatus` 함수 페이지 자체는 미열람]

**갱신 주기와 부하**: 문서에는 호출 비용 수치가 없다. 세 호출 모두 단순한 시스템 정보 조회로 알려져 있으나 **측정값은 이번 조사에 없음** [일반지식]. 설계 권장: 패널이 열려 있을 때만 1~2초 주기로 읽고, 닫혀 있으면 타이머 정지(안전 원칙 6). 배터리는 폴링 대신 `RegisterPowerSettingNotification`(절전 모드는 `GUID_POWER_SAVING_STATUS`, 문서가 명시)와 전원 상태 변경 브로드캐스트를 쓰는 편이 대기 CPU 0%에 가깝다. 단 전원 변경 메시지(`WM_POWERBROADCAST`) 자체는 미열람 [일반지식].

**함정**: 데스크톱 PC는 배터리 없음(128) → 배터리 위젯 숨김 처리. 255/-1 "알 수 없음" 처리. `dwMemoryLoad`는 "사용 중 메모리 비율"이며 작업 관리자 값과 정확히 같지 않을 수 있음.

**안전**: 모두 관리자 불필요, 다른 프로세스 접근 없음(시스템 전체 합계 값).

출처
- https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getsystemtimes
- https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-globalmemorystatusex
- https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-system_power_status

---

## 6. 항상 위 창의 함정

**기본 API**: `SetWindowPos(hwnd, HWND_TOPMOST, ..., SWP_NOACTIVATE)`, 확장 스타일 `WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`.
- `HWND_TOPMOST`: 모든 비-topmost 창 위에 놓이고 비활성이 되어도 유지. [문서]
- `WS_EX_TOOLWINDOW`: 작업표시줄·Alt+Tab에 안 나옴. [문서]
- `WS_EX_NOACTIVATE`: 클릭해도 앞 창(foreground)이 되지 않고, 앞 창이 닫히거나 최소화될 때 시스템이 이 창을 앞으로 가져오지도 않음. 기본으로 작업표시줄에도 안 뜸. [문서]

**함정별 정리**

1. **시작 메뉴·알림 센터(작업 표시줄 UI)와의 관계**: 이들은 셸이 소유한 창이다. 일반 `HWND_TOPMOST` 창이 이들보다 위에 있을지 아래에 있을지에 대한 **공식 문서가 없다.** 알려진 바로는 셸 UI가 더 높은 내부 z-order 밴드를 쓸 수 있고, 그 위로 올라가려면 `UIAccess` 권한(서명된 실행 파일 + 보안 위치 설치 필요)이 필요하다 [일반지식, 미확인]. wedget은 **코드 서명 없음 + 관리자 권한 없음**이 전제라 UIAccess는 사실상 불가. → 결론: **시작 메뉴를 열면 알약이 가려지거나 겹칠 수 있다고 가정하고 설계**(예: 시작 메뉴 열림 시 문제 없이 가려져도 되도록). 실측 필요.
2. **잠금 화면·UAC 화면**: 이들은 별도 데스크톱(보안 데스크톱)에서 그려진다. 일반 사용자 프로세스의 창은 거기 표시되지도, 그릴 수도 없다. 이는 문제가 아니라 오히려 의도한 안전 동작이다(비교: wedget이 UAC 화면 위에 뜨면 안 됨). 단 세션 잠금/해제는 `WTSRegisterSessionNotification` + `WM_WTSSESSION_CHANGE`로 받을 수 있고(Vista+, `NOTIFY_FOR_THIS_SESSION` 가능), 잠금 중에는 갱신을 멈출 수 있다. `SHQueryUserNotificationState`도 `QUNS_NOT_PRESENT`로 잠금을 알려준다. [문서]
3. **다른 항상 위 창과의 순서 다툼**: topmost 창끼리의 위아래는 **마지막으로 topmost가 된/배치된 순서**로 정해진다고 알려져 있다 [일반지식]. 문서가 보장하는 것은 "topmost 창은 모든 비-topmost 창 위"까지. 두 앱이 서로 `HWND_TOPMOST`를 반복 호출하면 깜박이는 전쟁이 되므로 **주기적으로 재호출하지 말고**, 필요할 때(앞 창 변경, 디스플레이 변경, TaskbarCreated)만 1회 재적용. 알약 영역은 화면 맨 위 중앙 작은 영역이라 충돌이 드물다.
4. **포커스·"바깥을 클릭하면 접기"**: `WS_EX_NOACTIVATE`이면 창이 활성화되지 않아 `WM_ACTIVATE`/`WM_KILLFOCUS`로 "바깥 클릭"을 알 수 없다. 대안: 패널이 펼쳐진 동안은 창을 활성 가능하게 하고 비활성(`WM_ACTIVATE` WA_INACTIVE) 때 접기. 또는 마우스 캡처(`SetCapture`)로 바깥 클릭 감지. 전역 저수준 마우스 훅(`WH_MOUSE_LL`)은 입력을 가로채는 방식이라 안티치트·보안 도구의 의심을 살 수 있어 **피할 것**을 권장(설계 판단). 이 항목은 공식 문서 없이 메시지 규약에서 도출한 설계 제안이다.
5. **가상 데스크톱 전환**: 창은 기본적으로 한 가상 데스크톱에 속한다(`IVirtualDesktopManager`, Win10+, COM `CLSID_VirtualDesktopManager`: `GetWindowDesktopId`, `IsWindowOnCurrentVirtualDesktop`, `MoveWindowToDesktop`). [문서] 문서는 "앱이 자동으로 사용자를 다른 데스크톱으로 전환시키면 안 된다"고만 말한다. **모든 데스크톱에 창을 고정(Pin)하는 공개 API는 없다**(내부 비공개 인터페이스만 존재) [일반지식]. 제안(미검증): 앞 창 변경 이벤트가 올 때 `GetWindowDesktopId(앞 창)`로 현재 데스크톱을 알아내 `MoveWindowToDesktop(자기 창, 그 id)`로 따라가기. `MoveWindowToDesktop`이 자기 프로세스 창에만 동작한다는 제약이 있을 수 있어 [일반지식] **자기 창만** 이동하는 용도로는 맞다. 비공개 인터페이스는 Windows 업데이트마다 깨지므로 **사용하지 않기**를 권장.
6. **탐색기(Explorer) 재시작 후 복구**: 작업 표시줄이 (재)생성되면 시스템이 등록 메시지 `"TaskbarCreated"`를 모든 최상위 창에 브로드캐스트한다. 트레이 아이콘은 이때 **전부 사라진 것으로 가정하고 다시 추가**해야 한다. [문서] Windows 10에서는 주 모니터 DPI가 바뀔 때도 이 메시지가 온다고 문서에 명시. wedget 창 자체는 explorer의 자식이 아니라서 죽지 않으므로, 이 메시지에서 (a) 트레이 아이콘 재추가 (b) topmost 1회 재적용 (c) 위치 재계산을 하면 된다.

**안전**: 관리자 불필요. 다른 프로세스 접촉 없음. 단 UIAccess를 쓰려면 서명이 필요해 전제와 충돌 → **채택 불가로 두는 것을 권장.** 가치: 시작 메뉴 위로 올라가는 것은 필수가 아님.

출처
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowpos
- https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles
- https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ivirtualdesktopmanager
- https://learn.microsoft.com/en-us/windows/win32/shell/taskbar
- https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsregistersessionnotification

---

## 7. 여러 모니터·DPI

**주 모니터 찾기**
- `GetMonitorInfo`가 채우는 `MONITORINFO`: `rcMonitor`(가상 화면 좌표, 주 모니터가 아니면 음수 가능), `rcWork`(작업 영역), `dwFlags & MONITORINFOF_PRIMARY`. [문서]
- 열거: `EnumDisplayMonitors`. 주 모니터 직접: `MonitorFromPoint((0,0), MONITOR_DEFAULTTOPRIMARY)`. [일반지식; 함수 자체는 미열람]
- 알약 위치: 모니터 상단 중앙을 `rcMonitor` 기준으로 계산(작업 영역이 아니라 모니터 전체; 작업 표시줄이 위에 있어도 알약은 맨 위 가장자리에 붙인다는 UX 판단은 별도 티켓).

**DPI**
- 프로세스 기본 DPI 인식은 **매니페스트 권장**(API 방식은 비권장). `<dpiAwareness>PerMonitorV2</dpiAwareness>`(Windows 10 1607부터 `dpiAwareness` 태그 지원; 1607 이상에서는 `<dpiAware>`는 무시됨) + 구버전 대비 `<dpiAware>true</dpiAware>`. 코드로 바꿀 경우 **HWND가 생기기 전에** `SetProcessDpiAwarenessContext`를 호출해야 한다. [문서] PerMonitorV2 값이 1703부터라는 버전 표기는 해당 페이지에 없음 [일반지식].
- `WM_DPICHANGED`(Win8.1+): 창이 DPI가 다른 모니터로 이동하거나 모니터 DPI가 바뀌면 전달. `wParam` 하위 워드 = 새 DPI(96=100%, 120=125%, 144=150%, 192=200%), `lParam` = 권장 사각형 `RECT*`. **그 RECT로 `SetWindowPos`(SWP_NOZORDER|SWP_NOACTIVATE)를 호출해야 한다.** Per-Monitor 인식 프로세스에서만 의미. [문서]
- `WM_DISPLAYCHANGE`(Win2000+): 해상도가 바뀌면 최상위 창에 전달(wParam=비트 깊이, lParam=가로·세로). 문서 문구는 "display resolution has changed"이며 **모니터 연결/해제를 명시하지는 않는다.** → 연결/해제 직후에는 이 메시지가 오는 것이 일반적이지만 문서 확증이 없으므로, 모니터 목록 재열거는 `WM_DISPLAYCHANGE` + `WM_DPICHANGED` + `TaskbarCreated` + 필요 시 `WM_SETTINGCHANGE`(작업 영역 변경)에서 모두 수행하고 빌드 단계에서 실제 케이블 뽑기로 확인. [문서 + 일반지식]

**함정**
- DPI 비인식 프로세스는 좌표가 가상화되어(가짜 좌표) 알약이 흐려지고 위치가 틀어진다 → 반드시 Per-Monitor V2.
- 모든 크기(알약 폭 등)는 논리 단위로 정의하고 DPI/96을 곱해 물리 픽셀로.
- 선택한 모니터가 사라지면 주 모니터로 대체하는 정책 필요(설정 티켓).
- 창 위치 저장은 모니터 ID가 아니라 "주 모니터/모니터 이름 + 오프셋" 등으로 저장(재연결 시 좌표가 바뀔 수 있음) [일반지식].

**안전**: 관리자 불필요. 읽기 전용 조회. 다른 프로세스 접촉 없음.

출처
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-monitorinfo
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getmonitorinfow
- https://learn.microsoft.com/en-us/windows/win32/hidpi/setting-the-default-dpi-awareness-for-a-process
- https://learn.microsoft.com/en-us/windows/win32/hidpi/wm-dpichanged
- https://learn.microsoft.com/en-us/windows/win32/gdi/wm-displaychange

---

## 8. 즐겨찾는 앱 실행

**아이콘 얻기**
- `IShellItemImageFactory::GetImage(SIZE, SIIGBF flags)` → `HBITMAP`. 셸 항목의 아이콘 또는 썸네일을 돌려주고, 없으면 확장자별 기본 아이콘을 제공. 인스턴스는 `SHCreateItemFromParsingName`/`SHCreateItemFromIDList` 등으로 얻는다. Vista+. [문서]
  - exe, 바로 가기(.lnk): 파일 경로로 항목 생성 → 아이콘. [일반지식; 인터페이스 일반 동작은 문서]
  - 스토어(UWP/MSIX) 앱: 파싱 이름 `shell:AppsFolder\<AppUserModelID>`로 항목 생성(일반지식, 이번에 문서 미확인) → 같은 방법으로 아이콘.
  - 대안 `SHGetFileInfo`(구형) 미열람.
- DPI별 큰 아이콘 요청 시 `SIZE`를 DPI에 맞게 크게 전달. 아이콘 로딩은 UI 스레드를 막을 수 있어 백그라운드 스레드에서 + 캐시 권장.

**실행**
- exe/바로 가기/문서: `ShellExecuteEx`. wedget이 일반 권한(Medium)이므로 자식 프로세스도 **일반 권한으로 시작**된다 — 별도 조치 불필요. 대상이 관리자 권한 매니페스트를 요구하면 UAC 창이 뜰 뿐이며 wedget은 권한 상승을 요청하지도 대신 처리하지도 않는다. [일반지식, ShellExecute 문서 미열람]
- 스토어 앱: `IApplicationActivationManager::ActivateApplication(AppUserModelID, args, options, &pid)`. `CLSID_ApplicationActivationManager`를 `CoCreateInstance`로 생성. 최소 Windows 8. 장수 프로세스(wedget)에서는 in-proc 생성 가능하다고 문서가 명시. [문서] (대안: `ShellExecute("shell:AppsFolder\\<AUMID>")` [일반지식])

**함정**
- 앱을 실행해도 새 창이 **뒤에 열릴 수 있음**(포그라운드 잠금 규칙; 마지막 입력을 받은 창만 앞으로 가져올 권한이 있음). wedget이 `NOACTIVATE`라면 더 그럴 수 있어 실측 필요 [일반지식].
- 바로 가기가 가리키는 대상이 삭제/이동된 경우, 스토어 앱이 제거된 경우의 오류 처리 필요(조용히 무시 금지).
- 경로·AUMID 등 사용자 지정 문자열은 신뢰하지 말고 그대로 `ShellExecute`에 넘길 때 명령줄 인수 주입에 주의(우리가 만드는 설정 파일만 신뢰).
- 아이콘 추출 중 `COM` 초기화(`CoInitializeEx`) 스레드 모델을 맞춰야 함.

**안전**: 관리자 불필요. 다른 프로세스의 코드/메모리를 건드리지 않고 "새 프로세스를 시작"만 한다.

출처
- https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ishellitemimagefactory
- https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-iapplicationactivationmanager

---

## 최소 Windows 버전 요약

wedget 전체 기능을 쓰려면 **Windows 10 버전 2004(19041) 이상**이 필요하다(항목 3의 `WDA_EXCLUDEFROMCAPTURE`가 가장 높은 요구). 항목 4는 1809, 항목 7의 PerMonitorV2 매니페스트는 1607 이상 문서 기준. Windows 11은 모두 충족. 지도에서 "최소 지원 버전"을 정하는 결정이 필요하다(권장: Windows 10 2004 이상, 또는 Windows 10 22H2·11).

## 빌드 전에 실측해야 하는 미확정 사항

1. 비패키지 Win32 앱에서 GSMTC가 `globalMediaControl` 선언 없이 동작하는지 (실패 시 MSIX 필요 → 배포 방식 영향).
2. 테두리 없는 창 게임·영상에서 `SHQueryUserNotificationState` 값 및 앞 창 크기 비교의 정확도.
3. `WDA_EXCLUDEFROMCAPTURE`가 OBS·Discord·Teams·Zoom·Game Bar·캡처 도구에서 실제로 숨겨지는지.
4. 시작 메뉴·알림 센터·Win11 위젯 보드와 알약의 z-order 관계.
5. 모니터 연결/해제 시 수신되는 메시지(`WM_DISPLAYCHANGE` 등)와 DPI 변경 동작.
6. Spotify·Chrome·Edge(유튜브 뮤직) 세션이 `GetSessions()`에 잡히는지, 썸네일 유무.
7. 게임(Riot Vanguard 등) 실행 중 wedget이 떠 있어도 문제가 없는지 — 공식 호환성 문서는 찾지 못함. Riot 공식 Vanguard FAQ 원문 확인 필요.
