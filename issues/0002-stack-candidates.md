---
id: 2
title: 기술 스택 후보 조사
labels: [wayfinder:research]
parent: 1
blocked_by: []
assignee: claude
status: closed
---

## Question

wedget(화면 위 가운데에 떠 있는 투명·둥근 알약, 클릭하면 아래로 패널이 펼쳐짐)을 만들 기술 스택 후보를 비교한다. 후보는 최소한 다음과 같다.

- Rust + egui/eframe + `windows-sys` (keydeck과 같은 조합, 재사용 가능)
- Rust + 다른 GUI(예: Slint, iced) 또는 Win32/Direct2D·DirectComposition 직접
- C# + WinUI 3 (Windows App SDK)
- C# + WPF
- Tauri(웹뷰) 등 웹 기반

비교 기준:

1. 테두리 없는 투명·둥근 창, 항상 위, 작업표시줄·Alt+Tab에 안 나타나기, 클릭 통과 여부 제어
2. 펼치기·늘어나기 애니메이션을 60fps로 매끄럽게 그릴 수 있는가
3. 대기 중 CPU·메모리 사용량(상주 프로그램), 설치 크기
4. 고DPI·여러 모니터 지원
5. WinRT API(미디어 제어 등) 호출 쉬움
6. Windows 10(22H2) 지원 가능 여부, Windows 11 전용 기능 의존 여부
7. 의존성 규모와 성숙도, 라이선스
8. 한국어 글꼴·IME 문제

결과는 `research/0002-stack-candidates.md`에 표와 함께 적고, 추천 1~2개와 그 이유를 붙인다. 결정은 [기술 스택과 지원 Windows 버전 결정](0007-stack-decision.md)에서 한다.

## Resolution

- 1순위는 Rust + eframe/egui 0.37 + windows-sys다. keydeck 재사용이 가능하고 투명·테두리 없음·항상 위·작업표시줄 숨김이 기본 API에 있으며, 부족한 부분(NOACTIVATE, 부분 클릭 통과, 캡처 제외)은 어느 스택이든 Win32 호출이다.
- 2순위는 C# + WPF다. 창 속성과 한글 IME, WinRT 미디어가 쉽지만 .NET 런타임 의존이고 레이어드 창 성능은 측정이 필요하다.
- WinUI 3는 투명 창이 공식 지원이 아니라 제외했고, Tauri는 WebView2 상주와 JS 의존성 때문에, Slint는 투명 확인 실패와 표기 의무 때문에 제외했다.
- Windows 11 전용 기능(DWM 코너, 시스템 백드롭)은 쓰지 않고 둥근 모양을 직접 그리므로 10 22H2와 11이 같다. 미디어 API는 10 1809 이상, 캡처 제외는 10 2004 이상이다.
- 대기 CPU·메모리·크기와 Windows 10 투명 창 안정성은 측정하지 못했으니 0007 전에 프로토타입으로 확인한다. 상세: [research/0002-stack-candidates.md](../research/0002-stack-candidates.md)
