---
id: 15
title: 투명 알약 창 측정 프로토타입
labels: [wayfinder:task]
parent: 1
blocked_by: [3]
assignee: claude
status: closed
---

## Question

[기술 스택 후보 조사](0002-stack-candidates.md)의 1순위(Rust + eframe/egui 0.37 + windows-sys)로 투명·테두리 없는 둥근 알약 창 하나를 띄우고, 문서로 확인하지 못한 사실을 잰다. 결과는 [기술 스택과 지원 Windows 버전 결정](0007-stack-decision.md)의 근거가 된다.

- 대기 중 CPU·메모리, 실행 파일 크기
- 펼치기 애니메이션이 매끄러운지(60fps 근처)
- 투명 창이 제대로 그려지는지(egui#4458 같은 문제), 고DPI에서 모양
- 항상 위, 작업표시줄·Alt+Tab에 안 나타남, 포커스를 안 뺏음(`WS_EX_NOACTIVATE`), 화면 캡처 제외가 함께 동작하는지
- **최우선:** 패키지 없는 일반 exe에서 GSMTC(지금 재생 중)가 `globalMediaControl` 선언 없이 동작하는지, Spotify·Chrome/Edge 세션이 잡히는지. 안 되면 MSIX가 필요해져 [배포 조사](0005-distribution-update.md)의 전제(무서명 Inno Setup)가 흔들린다.
- 패널이 펼쳐진 동안만 창을 활성화하고, 비활성화되면 접는 방식이 동작하는지(전역 마우스 훅 없이 "바깥 클릭 시 접기")
- 그 밖에 [Windows API 사실 조사 결과](../research/0003-windows-api-facts.md) 끝의 "빌드 전 실측 목록"

**한계:** 이 PC는 Windows 11이라 Windows 10 고유 문제(egui#4458 등)는 여기서 잴 수 없다. 측정 결과는 Windows 11 기준이다.

**내려받을 것(승인 요청 시 밝힌다):** eframe/egui 0.37, windows-sys. GSMTC는 WinRT라 `windows-sys`로 닿지 않을 수 있고, 그러면 `windows` 크레이트가 추가로 필요하다.

**안전:** 사용자 PC에서 프로그램을 빌드·실행하고 크레이트를 내려받는 일이다. 시작 전에 무엇을 내려받고 무엇을 띄우는지 설명하고 승인을 받는다. 관리자 권한 없이, 임시 폴더(`wedget/prototypes/`)에서만, 끝나면 프로세스를 닫는다. 자동 실행 등록은 하지 않는다. 버려질 코드이며 v1 빌드에 그대로 쓰지 않는다.

## Resolution

측정 결과: [../research/0015-transparent-window-measurement.md](../research/0015-transparent-window-measurement.md). 코드: `prototypes/pill-measure/`(버리는 코드, 원시 로그·스크린샷 포함). Windows 11·배율 100%·359Hz 모니터 기준이며, Windows 10과 고DPI는 재지 못했다.

- **GSMTC는 패키지 없는 exe에서 동작한다.** `globalMediaControl` 선언과 MSIX가 필요 없다. Chrome 세션(제목·아티스트·썸네일)은 항상 잡혔고, 알약 패널에서도 사용자가 확인했다. Edge는 세 번 중 두 번 잡혔다가 사라졌다(Edge 쪽 등록 동작으로 판단, 빌드 때 볼륨 플라이아웃과 대조). Spotify는 설치되지 않아 재지 못했다. → 무서명 Inno Setup 전제 유지.
- **자원:** 대기 CPU ≈0(대기 중 다시 그리기 0), 작업 집합 약 80MB(한글 글꼴 12MB 포함), GSMTC까지 읽으면 약 92MB. `pill.exe` 5.7MB.
- **창 조합:** 항상 위 + 작업표시줄·Alt+Tab 제외 + `WS_EX_NOACTIVATE` + 캡처 제외가 함께 동작한다. 단 winit이 `APPWINDOW`를 다시 켜므로 자기 창 서브클래스에서 `WM_STYLECHANGING`을 잡아야 한다.
- **모양:** Win11이 테두리 없는 창에 테두리·모서리·그림자를 그린다(egui-winit이 그림자를 강제). DWM 속성 넷과 `WM_NCCALCSIZE` 처리로 깔끔해졌다.
- **바깥 클릭 접기:** 펼친 동안만 활성화하고 비활성화되면 접는 방식이 전역 훅 없이 동작한다. 단 패널을 직접 클릭해 접으면 wedget이 포그라운드로 남아 키보드 입력을 가져가므로, 직전 창으로 돌려주는 처리가 필요하다.
- **재지 못한 것:** Windows 10, 고DPI, Spotify, 펼친 채 대기 자원. research/0003 실측 목록 중 2·4·5는 0010과 빌드로, 3·7은 빌드 수동 검증으로 넘긴다.
- **애니메이션:** 창 크기를 매 프레임 바꾸는 방식은 지저분해서 버린다. 창을 패널 크기로 고정하고 모양만 그리며, 영역은 정지 상태에서만 자르고, `DwmFlush`로 합성 주기에 맞추면 부드럽다(투명 창에서 vsync가 먹지 않음). **바깥 클릭으로 접힐 때 패널 위쪽이 잠깐 지직거리는 문제**는 `WM_NCACTIVATE`를 lParam = -1로 처리해 많이 줄었지만, 빠르게 반복하면 아직 나온다 — 빌드 첫 과제.
