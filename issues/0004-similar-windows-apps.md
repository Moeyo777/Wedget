---
id: 4
title: 비슷한 Windows 앱 조사
labels: [wayfinder:research]
parent: 1
blocked_by: []
assignee: claude
status: closed
---

## Question

Windows에서 화면 위에 떠 있는 "다이내믹 아일랜드"·노치형 위젯 앱이 이미 있는지 조사한다(오픈소스·상용 모두).

- 각 앱: 이름, 상태(유지보수 여부), 사용 기술, 주요 기능, 가격, 라이선스.
- 사용자 불만·이슈에서 드러난 함정: 성능, 게임·전체 화면 충돌, 최대화 창 가림, 안티바이러스 오탐, 여러 모니터 문제 등.
- wedget이 차별화할 수 있는 지점.

코드를 내려받거나 실행하지 않는다(웹 문서·저장소 페이지 읽기만). 결과는 `research/0004-similar-windows-apps.md`에 적는다.

## Resolution

Windows용 다이내믹 아일랜드 앱은 이미 9개 이상 있다(DynamicWin, Taxperia, WinIsland, Yata Notch, HeyyCzer, Notchify, Isle Notch, Tomte 등). 대부분 소규모 개인 프로젝트다.
공통 함정: 전체 화면 게임 위에 남음, 대기 CPU 과다(Notchify 약 55%), 전역 마우스 훅, 작업표시줄·뒤쪽 앱 가림, 로그인 위젯 고장, SmartScreen 경고. 안티바이러스·다중 모니터 불만은 근거를 못 찾았다.
차별화: 안전(권한·네트워크 최소), 전체 화면 완전 숨김+얇은 선, 대기 CPU 0%, 클릭 기본, 로그인 없는 위젯만, 한국어. 약점은 소스 비공개·무서명이라 신뢰 보완책이 필요하다는 점.
자세한 표와 근거: [../research/0004-similar-windows-apps.md](../research/0004-similar-windows-apps.md)
