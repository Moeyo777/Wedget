# 0004 비슷한 Windows 앱 조사

조사일: 2026-11-30. 웹 문서·저장소 페이지 읽기만 했다(내려받기·실행 없음). 별·날짜·가격은 조사 시점 값이며 빠르게 바뀐다. "미확인"은 페이지에서 확인하지 못했다는 뜻이다.

## 결론 요약

- "Windows용 다이내믹 아일랜드"는 **이미 흔하다**(최소 9개). 대부분 개인 개발자의 소규모 프로젝트이고 별 20~700개 수준.
- 가장 큰 공통 약점은 **게임·전체 화면 충돌, 대기 중 CPU, 화면 가림, 설치 파일 경고(SmartScreen)**. 이 4가지가 wedget 전제(안전 원칙 6, 전제 3)와 정확히 겹친다.
- 기능 과적재(캘린더 로그인, 클립보드, 파일 선반, Claude Code 연동 등)가 오히려 오류·권한 문제의 원인이다. wedget의 "작고 안전한" 방향은 빈틈이다.

## 앱 목록

| 이름 | 유지보수 | 기술 | 주요 기능 | 가격 | 라이선스 | 링크 |
|---|---|---|---|---|---|---|
| DynamicWin (FlorianButz) | 이슈 29개 열림, 답변 없는 이슈 다수. 최신 릴리스 날짜 미확인 | C# (FenUISharp 라이브러리) | 미디어 컨트롤, 구글 캘린더, 파일 선반, 블루투스 배터리, 자동 업데이트 | 무료 | CC BY-SA 4.0. 저장소에 **소스 없음**(릴리스만 호스팅) | https://github.com/FlorianButz/DynamicWin |
| Windows Notch Overlay (Taxperia) | 활발(v0.4.0까지 빠른 릴리스), 별 23 | Electron + koffi + .NET 8 헬퍼 | 호버 제어센터, 미디어(SMTC), 뽀모도로, 메모, 날씨, 알림센터, 볼륨 믹서, 카메라/마이크 점 표시 | 무료 | Apache 2.0 | https://github.com/Taxperia/windows-notch-overlay |
| WinIsland (adityasrivastava5098) | 2026-05 갱신, 별 40 | JavaScript(Electron 계열로 추정, 목록에는 JS로만 표기) | 미디어 캡슐, 모든 모니터에 표시, 전체 화면에서도 위에 유지, 앨범 색 동기화, 달력 | 무료 | 오픈소스(구체 라이선스 미확인) | https://github.com/adityasrivastava5098/WinIsland |
| Yata Notch (akaneni) | 활발(저장소 2026-11-17 갱신) | C# | 지금 재생 중+가사, 구글 캘린더, 뽀모도로, 알림, 파일 선반. 텔레메트리 없음 | 무료, 광고 없음 | MIT | https://github.com/akaneni/yata |
| Dynamic Island for Windows (HeyyCzer) | 활발(커밋 320), 별 36 | Tauri(Rust) + React/TS | Claude Code 상태, OCR 검색, 음악, 클립보드 기록, 파일 선반, 알림 미러링, 로컬 HTTP API | GitHub판 무료, Microsoft Store판 유료 | GPL-3.0 이상 | https://github.com/HeyyCzer/windows-dynamic-island |
| Notchify | 유지(변경 로그 있음) | 미확인(Store 앱) | 화면 위 가운데 아일랜드형 제어면 | 무료 체험 후 $1.99 | 상용(비공개) | https://www.windowscentral.com/software-apps/notchify-brings-macos-style-dynamic-island-flair-to-windows-11 |
| Isle Notch | 유지(가격 확인일 2026-11-26) | 미확인. "백그라운드 경량 프로세스", 메모리 50MB 미만이라 주장 | 알림, 미디어, 시스템 상태, 클립보드, 타이머, 볼륨, 모니터 다중 지원, 앱·전체 화면에서 숨기기 | 무료판 + 프리미엄 $2.99 1회 | 미표기(상용으로 추정) | https://toolradar.com/tools/isle-notch |
| Tomte | 신규(Product Hunt 출시글) | 미확인 | 평소엔 아무것도 안 그리다가 화면 위쪽 가장자리·단축키·파일 끌기로 나타남 | 무료(개발자 주장) | MIT(개발자 주장, 저장소 미확인) | https://www.producthunt.com/products/tomte |
| 기타(이름만 확인) | 미확인 | eIsland(Electron/TS), Ripple(다중 OS), devcode90판(C++ Direct2D), V-Notch(C#, Apache 2.0), Lumen(Rust+Slint) | - | - | - | https://github.com/FrigonTech/WindowslandOverlay 및 trendshift 목록 |

주의: Tomte·Isle Notch 일부 사실은 개발자 소개글이라 독립 검증이 안 됐다. DynamicWin은 "오픈소스"로 알려졌지만 저장소에 소스가 없다.

## 사용자·개발자가 겪은 함정 (근거 있는 것만)

1. **전체 화면 게임 위에 그대로 보임**: DynamicWin 이슈 #89 (Valorant 독점 전체 화면에서 오버레이가 남음, 요구: 자동 감지·게임 제외 목록). https://github.com/FlorianButz/DynamicWin/issues/89
2. **대기 중 CPU 과다**: Notchify 4.0.6.0이 숨은 상태에서 코어 하나의 약 55~58% 사용(사용자 측정), 개발자는 약 5%로 줄였다고 주장(미검증). 출처: https://windowsforum.com/windows-news.4/notchify-claims-idle-cpu-cut-from-55-to-5-after-fix.442253/ (2차 요약, 직접 열람은 403이라 검색 요약 기준)
3. **전역 마우스 훅 때문에 커서 끊김**: Taxperia v0.4.0에서 전역 마우스 훅을 가벼운 커서 폴링으로 교체. 투명 영역이 클릭을 막는 문제, 접을 때 검은 상자, 테마 변경 시 검은 사각형도 수정 이력에 있음.
4. **작업표시줄·뒤쪽 앱 가림**: DynamicWin #54(실행 후 작업표시줄이 가려짐), #87(노치의 예약 공간이 브라우저 탭을 가림). Notchify 리뷰도 "창을 옮길 수 없고 앱이 아일랜드를 피해 배치되지 않아 내용이 가려질 수 있음".
5. **애니메이션 프레임·다른 Dock 프로그램과 충돌**: DynamicWin #73, #71, #59 (MyDockFinder).
6. **안정성·설치**: DynamicWin 시작 시 충돌/"트레이 아이콘만 뜸"(#70, #43, #97, #100), .NET Framework 설치 요구가 부팅마다 반복(#63). 
7. **로그인 의존 기능이 깨짐**: DynamicWin 구글 캘린더 로그인이 구글에 막힘(#86, #84, #82). Taxperia도 YouTube/Discord 연동은 OAuth 설정이 필요하다고 명시.
8. **SmartScreen 경고·서명 없음**: Taxperia README가 "SmartScreen 경고가 나올 수 있음, 공식 Releases에서만 받을 것", 포터블 바이너리 미서명이라 명시. 안티바이러스 오탐은 이번 조사에서 사례를 찾지 못했다(없다는 뜻이 아니라 미확인).
9. **시스템을 건드리는 기능의 위험**: Taxperia v0.1.1 수정 목록에 "마이크 개인정보를 거부로 바꾸거나 캡처 장치를 끄던 문제, 마이크가 음소거로 남는 문제, 어두운 창을 여는 밝기 소프트웨어 디머". HeyyCzer는 `~/.claude/settings.json`을 수정하고 OAuth 토큰을 읽으며 알림 기능이 개발자 모드를 요구. 헬퍼 실행 파일(`nvidia-smi.exe`, `ping.exe`)을 띄우는 앱도 있다.
10. **위치가 어긋남**: DynamicWin #51 "Not positioning center"(제목만 확인).
11. **다중 모니터**: 이번 조사에서 구체적 불만은 찾지 못했다. WinIsland는 모든 모니터에 띄움, Isle Notch는 다중 모니터 지원을 내세운다.

## wedget 차별화 지점

1. **안전을 기능으로**: 관리자 권한 없음, 후킹·주입 없음, 텔레메트리 없음, 네트워크는 날씨·업데이트 확인뿐. 경쟁작은 시스템 설정 변경(마이크, 블루투스, 설정 파일 수정)·OAuth 토큰 읽기·헬퍼 exe를 쓴다. 이 대비를 설명 문구로 쓸 수 있다.
2. **전체 화면 완전 숨김 + 얇은 선**: 가장 많이 드러난 불만(1, 4번)을 정면으로 해결. "게임 위에 안 뜸"을 보장하는 것이 핵심 약속. 단, DynamicWin처럼 독점 전체 화면 감지가 실제로 신뢰할 만한지 구현 티켓에서 따로 검증해야 한다.
3. **대기 CPU 0%에 가깝게**: Electron·전역 훅 기반 앱이 겪은 문제를 구조(이벤트 구동, 폴링 최소)로 피한다. Rust 네이티브라 메모리·CPU 이점. 수치는 구현 후 측정해서 약속할 것.
4. **클릭으로 펼침이 기본**: Taxperia는 호버로 제어센터가 열리고, Tomte는 가장자리 접근으로 나타난다. 호버 방식이 오작동을 낳는다는 직접 증거는 못 찾았다(추정). wedget은 클릭이 기본, 호버는 옵션.
5. **작게 시작해 확실히**: 로그인 필요한 위젯(구글 캘린더)이 가장 많이 깨졌다. wedget v1은 로그인 없는 위젯만(시계, 미디어, 타이머, 앱 실행, 시스템 상태, 날씨).
6. **한국어 지원**: 조사한 앱 중 한국어를 명시한 곳 없음(Taxperia는 영어·터키어, HeyyCzer는 영어·포르투갈어). 근거 약한 부분이라 "미확인"을 전제로 한 가설.
7. **라이선스 투명성은 약한 고리**: wedget은 소스 비공개 설치 파일만 배포(전제 7)라 오픈소스 앱의 "소스를 믿을 수 있다"는 이점은 없다. 서명 없는 설치 파일이라 SmartScreen 경고도 똑같이 겪는다. 이 두 가지를 어떻게 신뢰로 보완할지(변경 로그, 해시 게시, 최소 권한 설명)는 별도 결정이 필요하다.

## 한계

- Windows Central·WindowsForum 본문은 직접 열람 못 했다(잘림/403). 해당 사실은 검색 결과 요약 기준이다.
- 안티바이러스 오탐, 다중 모니터 구체 불만, 최대화 창 처리 방식은 근거를 찾지 못했다.
- 스토어 평점·사용자 리뷰는 읽지 못했다(Microsoft Store 페이지 미열람).
