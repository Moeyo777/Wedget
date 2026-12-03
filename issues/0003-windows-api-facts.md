---
id: 3
title: Windows API 사실 조사
labels: [wayfinder:research]
parent: 1
blocked_by: []
assignee: claude
status: closed
---

## Question

wedget의 v1 동작에 필요한 Windows 기능이 어떤 공식 API로 가능한지, 최소 Windows 버전과 함정은 무엇인지 확인한다. 관리자 권한 없이, 다른 프로세스에 주입하지 않고 되는 방법만 찾는다.

1. **전체 화면 앱 감지:** 게임·영상이 전체 화면인지(`SHQueryUserNotificationState`, 앞 창 크기 비교, 테두리 없는 창 모드 게임 등). 게임 안티치트에 걸리지 않는 방법인지.
2. **최대화 창 감지:** 앞 창이 wedget 아래를 덮는 최대화 창인지. 앞 창 변경 이벤트(`SetWinEventHook` 등)로 폴링 없이 알 수 있는지.
3. **화면 공유·녹화에서 숨기기:** `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)`의 최소 버전과 한계(어떤 캡처 도구에서 통하는지).
4. **지금 재생 중:** `GlobalSystemMediaTransportControlsSessionManager`로 곡 정보·앨범아트·재생/정지/다음 곡. Spotify, Chrome/Edge 속 유튜브 뮤직이 잡히는지. 권한 필요 여부.
5. **시스템 상태:** CPU·메모리·배터리 값을 가볍게 읽는 API와 갱신 주기에 따른 부하.
6. **항상 위 창의 함정:** 시작 메뉴·알림 센터·잠금 화면·UAC 화면과의 관계, 다른 항상 위 창과 순서 다툼, 가상 데스크톱 전환, 탐색기 재시작 후 복구.
7. **여러 모니터·DPI:** 주 모니터 찾기, 모니터 연결/해제·해상도·배율 변경 감지.
8. **즐겨찾는 앱 실행:** 앱 아이콘 얻기(exe, 바로 가기, 스토어 앱), 일반 사용자 권한으로 실행.

결과는 `research/0003-windows-api-facts.md`에 항목별로(API 이름, 최소 버전, 출처 링크, 주의점) 적는다.

## Resolution

8개 항목 모두 관리자 권한 없이, 다른 프로세스에 주입하지 않는 공식 API로 가능하다. 단 일부는 실측이 필요하다.
- 전체 화면은 `SHQueryUserNotificationState` + 앞 창 크기 비교, 최대화·앞 창 변경은 `SetWinEventHook`(`WINEVENT_OUTOFCONTEXT`만; INCONTEXT는 DLL 주입이라 금지). 전체 화면 시작·종료 알림은 없어 앞 창 변경 때마다 조회.
- 캡처 제외 `WDA_EXCLUDEFROMCAPTURE`는 Windows 10 2004부터(이전은 검은 상자), 도구별 효과는 문서에 없다. 지금 재생 중은 GSMTC(Win10 1809+).
- 위험: 시작 메뉴·알림 센터 위로 올라가는 것은 공식 보장이 없고 UIAccess(서명 필요)는 전제와 충돌한다. 모든 가상 데스크톱 고정 공개 API도 없다. GSMTC의 `globalMediaControl` 선언 필요 여부와 Riot 등 안티치트의 항상 위 창 공식 호환 문서는 확인하지 못했다.
- 자세한 내용과 빌드 전 실측 목록: [../research/0003-windows-api-facts.md](../research/0003-windows-api-facts.md)
