# 0015 투명 알약 창 측정 결과

측정일: 2026-11-30 ~ 2026-12-01. 티켓: [issues/0015](../issues/0015-transparent-window-measurement.md).

- **환경:** Windows 11 Home 10.0.26200, 주 모니터 2560×1440 **359Hz**, 배율 **100%**, GPU NVIDIA RTX 5080 + AMD 내장. Rust 1.100, eframe/egui `=0.37.0`(glow), windows-sys 0.61.2, windows 0.62.2(keydeck과 같은 고정, 로컬 캐시로 오프라인 빌드, 새로 받은 크레이트 없음).
- **측정하지 못한 것:** Windows 10(이 PC가 11), 고DPI 배율(시스템 설정을 바꾸지 않음), Spotify(설치 안 됨), OBS·Discord 등 캡처 도구별 효과.
- **코드:** `prototypes/pill-measure/`(버리는 코드). `src/bin/pill.rs` = 알약 창, `src/bin/gsmtc.rs` = 미디어 세션 콘솔. 원시 로그 `pill-*.log`, `gsmtc-watch-*.txt`, 스크린샷 `shot-*.png`도 같은 폴더에 있다. 로그의 곡 제목은 이 문서에 옮기지 않았다.
- **표기:** [계측] = 프로그램 로그·픽셀로 잰 것, [사용자 관찰] = 사용자가 눈으로 본 것.

## 결론

1. **GSMTC는 패키지 없는 exe에서 된다.** `globalMediaControl` 선언도 MSIX도 필요 없다. 무서명 Inno Setup 전제는 유지된다.
2. 스택 1순위(Rust + eframe/egui 0.37 + windows-sys)로 투명 알약은 **된다.** 다만 Win11에서 깔끔한 모양과 부드러운 애니메이션을 얻으려면 아래 [v1 레시피](#v1에-가져갈-레시피)의 우회책이 모두 필요하다. eframe 기본값만으로는 사각 테두리·그림자·스타일 풀림·덜컥거림이 생긴다.
3. 대기 중 CPU는 사실상 0. 메모리는 약 80MB(한글 글꼴 12MB 포함), GSMTC까지 읽으면 약 92MB(작업 집합). 0011의 목표 100MB 안이지만 여유가 작다.
5. **덜 풀린 문제 하나:** 바깥 클릭으로 접힐 때 패널 위쪽이 잠깐 지직거린다. `WM_NCACTIVATE` 처리로 많이 줄었지만, 빠르게 반복하면 아직 나온다. 빌드 때 마저 풀어야 한다.
4. "패널이 펼쳐진 동안만 활성화, 비활성화되면 접기"는 전역 훅 없이 동작한다.

## 1. GSMTC (지금 재생 중) — 최우선

| 항목 | 결과 |
|---|---|
| 패키지 신원 | 없음(`GetCurrentPackageFullName` = `APPMODEL_ERROR_NO_PACKAGE`) [계측] |
| 실행 권한 | 관리자 아닌 셸 [계측] |
| `RequestAsync` | 성공(매번) [계측] |
| Chrome(유튜브) | 잡힘. `SourceAppUserModelId` = `Chrome`, 재생/일시정지 상태, 제목·아티스트, 썸네일 있음 [계측] |
| Edge(유튜브) | 잡힘. `MSEdge`, 재생 중, 썸네일 있음. 세 번 측정 중 1·3회차에 잡혔고(약 10초, 약 40초), 2회차에는 안 잡혔다. 사용자는 2·3회차 모두 "실패"로 봤다 [계측 + 사용자 관찰] |
| Spotify | 측정 안 함(설치 안 됨) |
| 알약 프로세스 안에서 | 패널을 펼칠 때 별도 스레드에서 읽어 패널에 앱·상태·제목·아티스트 표시. 사용자가 Chrome 재생을 패널에서 확인 [사용자 관찰 "보임"] |

- 해석: API는 패키지 없이 정상 동작한다. Edge 세션이 나타났다 사라지는 것은 Edge가 SMTC에 자기를 등록·해제하는 동작(재생 상태, 탭, Edge의 미디어 키 처리 설정)에 달려 있다. 우리 쪽 권한 문제라면 `RequestAsync`가 실패하거나 Chrome도 안 잡혀야 한다.
- 할 일(빌드 때): Edge가 Windows 볼륨 플라이아웃의 미디어 컨트롤에 보이는 동안 wedget에도 보이는지 다시 대조한다. 위젯은 "세션이 사라질 수 있다"를 기본으로 설계한다(`SessionsChanged` 이벤트 구독).
- exe 크기: `gsmtc.exe` 0.16MB(`windows` 크레이트의 Media_Control만 써도 작다).

## 2. 자원 [계측]

릴리스 빌드(`lto = "thin"`, `codegen-units = 1`, `strip`), 알약만 떠 있고 마우스를 대지 않은 상태.

| 항목 | 값 |
|---|---|
| 대기 CPU | 60초 동안 CPU 시간 16ms(≈0.03%). 10초 구간마다 다시 그린 프레임 0(창 크기 방식·고정 방식 둘 다). **펼친 채로 대기**하는 상태는 따로 재지 않았다 |
| 작업 집합 / 전용 메모리 | 약 80MB / 약 77MB(펼침·접기 수십 번 뒤 약 87MB / 80MB) |
| 한글 글꼴 몫 | 맑은 고딕(`malgun.ttf`, 12.8MB)을 빼면 68MB / 64MB → 글꼴이 약 12MB |
| GSMTC를 알약 안에서 읽은 뒤 | 작업 집합 약 92MB / 전용 약 83MB(WinRT 로드 + 애니메이션 여러 번 뒤) |
| 핸들 / 스레드 | 367 / 10 |
| `pill.exe` 크기 | 5.7MB |
| 애니메이션 중 CPU | 0.25초 애니메이션 한 번에 약 90프레임(359Hz). 10초에 10번가량 반복하면 CPU 약 1~3초. 움직일 때만 쓴다 |

- 메모리 대부분은 OpenGL(glow) 드라이버·컨텍스트다. 글꼴은 필요한 글자만 담은 부분 글꼴로 줄일 여지가 있다.
- 0011의 "메모리 목표 100MB 이하"는 빠듯하다. 알약 + 글꼴 + GSMTC만으로 작업 집합 약 92MB라서, 나머지 위젯과 썸네일의 여유는 10MB 안팎이다. 부분 글꼴(약 -10MB)이나 상한을 120MB로 올리는 것 중 하나를 0007에서 정한다.

## 3. 투명·모양 [계측]

- 투명 클리어(`clear_color` = 0)와 `with_transparent(true)`로 모서리 바깥이 투명하게 그려졌다. egui#4458 같은 깨짐은 Win11에서 보이지 않았다(Win10은 미측정).
- **문제:** Win11 DWM이 테두리 없는 창에도 **1px 회색 테두리, 둥근 사각 모서리, 그림자**를 그려서 알약 밖으로 사각형 외곽선이 보였다. 원인은 둘이다. ① Win11 기본 창 테두리·모서리. ② egui-winit 0.37이 테두리 없는 창에 **항상** `with_undecorated_shadow(true)`를 켠다(소스 확인, Windows에서 끌 옵션이 없다). 프레임 확장을 0으로 되돌리는 것만으로는 그림자가 남았으므로, 그림자가 정확히 어떤 경로로 그려지는지는 가려내지 못했다.
- **해결(픽셀로 확인):** `DWMWA_BORDER_COLOR = DWMWA_COLOR_NONE`, `DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_DONOTROUND`, `DwmExtendFrameIntoClientArea(0,0,0,0)`, `DWMWA_NCRENDERING_POLICY = DWMNCRP_DISABLED`, 그리고 자기 창 서브클래스에서 `WM_NCCALCSIZE`(wParam=TRUE) → 0. 마지막 두 개를 빼면 그림자나 위쪽 1px 검은 줄이 남았다. 넷 중 어느 것이 꼭 필요한지는 하나씩 빼 보지 않았다.
- 고DPI: 배율 100%에서만 확인했다. 크기는 논리 크기 × `native_pixels_per_point`로 물리 픽셀을 계산했다.

## 4. 항상 위·작업표시줄·Alt+Tab·포커스·캡처 제외 [계측 + 사용자 관찰]

| 항목 | 결과 |
|---|---|
| 항상 위(`WS_EX_TOPMOST`) | 유지됨 |
| 작업표시줄·Alt+Tab에 안 나옴 | 됨. 단 **winit이 `WS_EX_APPWINDOW`를 켜고, 포커스가 바뀔 때마다 `TOOLWINDOW`를 빼고 `APPWINDOW`를 다시 켠다.** 서브클래스에서 `WM_STYLECHANGING`(GWL_EXSTYLE)을 가로채 `TOOLWINDOW` 고정·`APPWINDOW` 제거로 해결. 펼친 상태·접힌 상태 모두 Alt+Tab·작업표시줄에 없음 [사용자 관찰] |
| 포커스 안 뺏기(`WS_EX_NOACTIVATE`) | 됨. 다른 창이 활성인 채로 알약을 클릭하면 클릭은 받고 포그라운드는 안 바뀐다(로그 "클릭 직후 포그라운드였나 false") |
| 화면 캡처 제외(`WDA_EXCLUDEFROMCAPTURE`) | 됨. affinity 0x11, 화면 캡처(BitBlt)에 알약이 빠진다. 도구별(OBS·Discord·Teams 등) 확인은 안 함 |
| 네 가지를 함께 | 서로 충돌 없음. 펼침·접기를 수십 번 반복해도 TOPMOST·affinity 유지 |

## 5. 바깥 클릭 시 접기 [계측 + 사용자 관찰]

- 방식: 접힌 동안 `WS_EX_NOACTIVATE`. 알약을 클릭하면 `NOACTIVATE`를 빼고 `SetForegroundWindow`(성공, 클릭한 프로세스라 포그라운드 잠금에 안 걸린다). 펼친 동안 창이 비활성화되면(egui `viewport().focused` false) 접고 `NOACTIVATE`를 다시 켠다.
- 결과: 바깥 클릭으로 매번 접혔다. 전역 마우스 훅(`WH_MOUSE_LL`)도 `SetWinEventHook`도 필요 없다.
- **주의:** 패널을 직접 클릭해 접으면(비활성화가 아닌 접기) 알약이 계속 포그라운드 창으로 남는다(로그 "접기(패널 클릭) … 포그라운드 true"). 사용자가 다른 곳을 클릭할 때까지 키보드 입력이 wedget으로 간다. 비활성화가 아닌 방법으로 접을 때는 직전 포그라운드 창으로 돌려주는 처리가 필요하다.
- 스타일 고정 확인 [계측]: `WM_STYLECHANGING` 처리 뒤 로그에서 펼친 뒤·접은 뒤 모두 `TOOLWINDOW O, APPWINDOW X`, 접힌 동안 `NOACTIVATE O`.
- 프로토타입 버그 한 가지: 처음에 진행도를 프레임 간격 합으로 계산해서, 대기 뒤 첫 프레임 간격(최대 632ms)이 섞여 접기가 순간이동했다("어떨 땐 배속"). 시작 시각 기준으로 바꿔 해결 → 사용자 "속도는 같아서 좋다".

## 6. 펼치기 애니메이션

세 가지 방식을 차례로 시험했다(0.25초, ease-out).

| 방식 | 결과 |
|---|---|
| A. 창 크기를 매 프레임 `SetWindowPos`로 바꿈 | [사용자 관찰] 화면이 깔끔하지 않음, 글자가 부자연스럽게 움직임. GL 표면 크기 변경이 프레임마다 생겨 맞지 않는다. **v1에서 쓰지 않는다** |
| B. 창은 패널 크기로 고정, 모양만 애니메이션 + 매 프레임 창 영역(`SetWindowRgn`) 변경, 60fps 제한 | [사용자 관찰] 속도 일정, 모션 덜컥거림, 위쪽 간헐적 지직거림 |
| C. B에서 영역은 애니메이션이 끝날 때만 자름, 프레임은 `DwmFlush`로 화면 합성 주기에 맞춤 | [사용자 관찰] **모션 부드러움.** [계측] 평균 2.8ms(≈359fps = 모니터 주사율), 최대 3~8ms. 바깥 클릭으로 접을 때 위쪽 지직거림: 아래 "남은 문제" |

- **vsync가 먹지 않았다:** eframe 기본(vsync 켬)인데도 애니메이션 중 400~500fps로 돌았다. 불투명 창과 비교하지 않아서 투명 창 탓인지, 359Hz 모니터·GPU 조합 탓인지는 가려내지 못했다. 고정 60fps 제한은 359Hz 모니터에서 고르지 않았다. 화면 합성 주기마다 한 프레임(`DwmFlush` 뒤 `request_repaint`)이 어떤 주사율에서도 맞는다.
- **글자:** 모양을 따라 글자를 움직이면 부자연스럽다. 알약 글자는 제자리에서 빨리 사라지고(t<0.25), 패널 글자는 거의 다 펼친 뒤(t>0.7) 나타나게 했다.
- **고정 창의 클릭 통과:** 접힌 동안 창 영역을 알약 사각형으로 자르면 투명한 나머지 부분 아래 창이 정상적으로 클릭된다([계측] `WindowFromPoint`, [사용자 관찰] "돼"). 펼치는 0.25초 동안은 패널 크기 전체가 클릭을 받는다.

### 남은 문제

- **바깥 클릭으로 접힐 때 패널 위쪽이 잠깐 지직거리며 뒤 화면이 비침**(방식 C, [사용자 관찰]). 패널을 직접 클릭해 접을 때는 보고되지 않았다. 접을 때 창 영역을 건드리지 않게 고쳐도 **여전히 지직거렸다**(4차, 5차 실행에서도 사용자 "여전히"). 남은 원인 후보: 비활성화 순간 winit이 확장 스타일을 다시 계산하며 일으키는 `SWP_FRAMECHANGED` 재배치, 또는 비활성 전환 중 GL 표면과 DWM 합성의 어긋남. - **5차: 많이 줄었다.** winit은 `WM_NCACTIVATE`를 원래 lParam 그대로 기본 처리(DefWindowProc)에 넘긴다(winit 0.30.13 `event_loop.rs` 확인). NC 렌더링을 끈 창에서는 이 기본 처리가 위쪽에 고전 테두리를 다시 그리는 것으로 보고, 서브클래스에서 `WM_NCACTIVATE`를 lParam = -1(다시 그리지 않음)로 넘겼다. 사용자 관찰: "빠르게 하면 여전히 나오긴 하는데 그래도 전보단 안정적". **완전히 해결하지는 못했다.**
- 빌드 때 이어서 볼 것: ① 빠른 연속 클릭(애니메이션 도중 비활성화) 때 남는 경우를 로그로 재현, ② 비활성화 시 스타일 변경 자체를 취소, ③ glow 대신 wgpu(DX12) 백엔드, ④ 그래도 남으면 비활성화로 접을 때만 짧은 페이드.

## v1에 가져갈 레시피

1. eframe `ViewportBuilder`: `with_decorations(false)`, `with_transparent(true)`, `with_always_on_top()`, `with_taskbar(false)`, `with_resizable(false)`, `clear_color` 투명.
2. 창이 생기면(HWND는 제목으로 찾거나 raw-window-handle): 확장 스타일 `TOOLWINDOW | NOACTIVATE`, `APPWINDOW` 제거.
3. DWM: 테두리 색 없음, 모서리 둥글리지 않음, 프레임 확장 0, NC 렌더링 끔.
4. 자기 창 서브클래스(`SetWindowSubclass`, 전역 훅 아님): `WM_NCCALCSIZE` → 0, `WM_STYLECHANGING`에서 `TOOLWINDOW` 고정·`APPWINDOW` 제거, `WM_NCACTIVATE`는 lParam = -1로 기본 처리.
5. `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)`(설정으로 끌 수 있게).
6. 창은 패널 크기로 고정하고 모양만 그린다. 정지 상태에서는 `SetWindowRgn`으로 현재 모양의 사각형만 남긴다. 움직이는 동안은 매 프레임 영역을 바꾸지 않는다.
7. 애니메이션은 시작 시각 기준 진행도, 프레임은 `DwmFlush`로 합성 주기에 맞춘다. 정지 상태에서는 다시 그리지 않는다.
8. 바깥 클릭 접기: 펼칠 때 `NOACTIVATE` 해제 + `SetForegroundWindow`, 비활성화되면 접고 `NOACTIVATE` 복구.

eframe·egui-winit이 창 스타일과 그림자를 스스로 다시 정하는 부분이 많아서, 위 우회책은 eframe을 올릴 때마다 다시 확인해야 한다(버전 고정 이유가 하나 더 생겼다).

## 측정 못 한 것과 빌드 때 확인할 것

- Windows 10 22H2·2004에서 위 레시피 전체(특히 DWM 속성 33·34는 Win11 전용이라 Win10에서는 실패 HRESULT가 정상이다).
- 고DPI(125%·150%)와 배율 변경 중 모양.
- 캡처 도구별 숨김(OBS·Discord·Teams·Zoom·Game Bar·캡처 도구).
- 60Hz 모니터에서 `DwmFlush` 방식 모션.
- Spotify 세션, Edge 세션이 볼륨 플라이아웃과 일치하는지.
- [research/0003 빌드 전 실측 목록](0003-windows-api-facts.md) 중 이번에 잰 것은 1(GSMTC)과 6(Chrome·Edge 세션)뿐이다. **재지 못한 것과 넘길 곳:** 2(전체 화면 감지)·4(시작 메뉴·알림 센터 z-order)·5(모니터 연결·해제, DPI 변경) → [0010](../issues/0010-overlap-hide-rules.md) 규칙 결정과 빌드 실측, 3(캡처 도구별 숨김)·7(Vanguard 등 안티치트) → 빌드의 수동 검증 목록.
