---
id: 7
title: 기술 스택과 지원 Windows 버전 결정
labels: [wayfinder:grilling]
parent: 1
blocked_by: [2, 3, 4, 15]
assignee:
status: open
---

## Question

조사 결과([기술 스택 후보 조사](0002-stack-candidates.md), [Windows API 사실 조사](0003-windows-api-facts.md), [비슷한 Windows 앱 조사](0004-similar-windows-apps.md))를 바탕으로 wedget의 언어·GUI 방식·주요 라이브러리를 정하고, 지원할 Windows 버전(11만, 또는 10 22H2 포함)을 정한다. keydeck 코드·결정을 얼마나 재사용할지도 정한다. [측정 프로토타입](0015-transparent-window-measurement.md) 결과도 근거로 쓴다. 단 이 PC는 Windows 11이라 Windows 10에서의 동작은 실측하지 못한다. Windows 10을 지원한다면 그 위험을 어떻게 다룰지(테스트 기기, 지원 문구)도 정한다. 조사상 최소 버전은 Windows 10 2004다.

측정 결과([0015 결과](../research/0015-transparent-window-measurement.md))로 함께 정할 것:
- 1순위 스택(eframe/egui 0.37, glow)으로 투명 알약은 되지만, eframe 기본값으론 안 되고 우회책 8가지(결과 문서의 "v1 레시피")가 필요하다. 이 우회책은 eframe·egui-winit 내부 동작에 기대므로 버전 고정과 업그레이드 때 재검증을 규칙으로 둘지.
- 바깥 클릭으로 접힐 때 위쪽 지직거림은 `WM_NCACTIVATE` 처리로 많이 줄었지만, 빠르게 반복하면 남는다. 빌드 첫 과제로 마저 풀 때 어디까지 시도할지(결과 문서의 후보 ①~④) 정한다. 남은 정도로는 스택을 바꿀 근거가 되지 않는다.
- 메모리: 알약 + 한글 글꼴 + GSMTC만으로 작업 집합 약 92MB. 0011의 목표 100MB를 지키려면 부분 글꼴(약 -10MB) 등이 필요하다. 목표를 유지할지 올릴지 정한다.
- 레시피의 DWM 속성(테두리 색·모서리)은 Win11 전용이라, Windows 10에서는 모양이 다르게 나올 수 있고 실측도 못 했다. Windows 10 지원 여부를 정할 때 이 위험을 넣는다.
