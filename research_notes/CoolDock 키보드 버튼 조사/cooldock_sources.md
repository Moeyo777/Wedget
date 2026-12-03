# CoolDock "Quick Toggles" 위젯의 5번째(키보드) 원은 무엇을 하는가

조사일: 2026-12-02. 범위: cooldock.app 공식 자료(문서 22쪽 + 일반 페이지 14쪽 = 사이트맵 36개 URL 전체를 키워드로 훑음)와 웹 검색.
결론 요약: 공식 자료 어디에도 "Quick Toggles의 키보드 원 = Keyboard Lock"이라고 **직접 적은 문장은 없다**. 다만 CoolDock 자료에서 키보드 관련 제어 기능으로 나오는 것은 Keyboard Lock 하나뿐이다. 그래서 **강한 추론**으로 Keyboard Lock이라고 본다. 대안(키보드 백라이트, 입력 소스 전환, 키보드 뷰어)은 36쪽 어디에도 언급이 없다.

## 1. cooldock.app 각 페이지가 Quick Toggles와 Keyboard Lock에 대해 하는 말

### Takeaway
Quick Toggles는 "흔한 시스템 제어" 묶음이라고만 설명된다. 어떤 버튼이 들어 있는지 글로 적은 목록은 없다. Keyboard Lock은 /docs/permissions 한 곳에만 나온다. 키보드 원이 있는 위젯 그림(홈페이지)에는 캡션도 alt 텍스트도 없다.

### Cited Findings
- 홈페이지 "Mac Controls & System Tools" 묶음의 포함 목록에 Quick Toggles가 있다. 문구: "Includes: System Stats, Quick Toggles, Audio Controls, …" — [CoolDock 홈](https://cooldock.app/)
- 홈페이지 FAQ도 추가할 수 있는 위젯으로 "quick toggles"를 든다. 각 토글의 기능 설명은 없다. — [CoolDock 홈](https://cooldock.app/)
- Quick Start 문서: "Quick Toggles for common system controls" — [Quick Start](https://cooldock.app/docs/quickstart)
- Widgets 문서는 Quick Toggles를 **System** 분류에 넣는다. 같은 목록에 "Keyboard Lock" 카드는 **없다**. System 목록 전체는 battery, CPU, RAM, temperature, network, storage, audio, clipboard, screenshots, files, search, App Switcher, Quick Toggles, Emoji, Voice Memo, Converter, Calculator, Color Picker, Separator, Space이다. — [Widgets](https://cooldock.app/docs/widgets)
- Permissions 문서의 Keyboard Lock 설명: "Keyboard Lock temporarily blocks keyboard input for cleaning." — [Permissions](https://cooldock.app/docs/permissions)
- 같은 bullet의 이어지는 부분: Keyboard Lock은 키보드 이벤트 탭을 쓰고, 그래서 Accessibility 권한이 필요하며, 잠금은 "until you unlock it from the Dock" 동안 이어진다. — [Permissions](https://cooldock.app/docs/permissions)
- 같은 bullet은 바로 이어서 Wi-Fi 제어가 macOS 네트워크 API를 쓰므로 권한이 필요 없다고 말한다. 바로 앞 bullet은 Bluetooth 권한이 "the Bluetooth quick toggle"에 쓰인다고 말한다. — [Permissions](https://cooldock.app/docs/permissions)
- Accessibility 권한 항목은 이 권한으로 켜지는 기능 목록 끝에 "Reserve Dock Space, and Keyboard Lock"을 둔다. — [Permissions](https://cooldock.app/docs/permissions)
- 변경 기록(Updates)에서 Quick Toggles가 나오는 곳은 버그 수정 한 줄뿐이다. "Profiles and backups with Quick Toggles … widgets restore again" (v2.2.1 부근 항목). Keyboard Lock은 변경 기록 어디에도 없다. — [Updates](https://cooldock.app/updates)
- 홈페이지 위젯 그림 `frame-copy-30.webp`(530×124)에는 원 다섯 개가 있다. 왼쪽부터 Wi-Fi(파란 테두리, 켜짐), Bluetooth(파란 테두리, 켜짐), 해 모양(회색), "zz"가 붙은 달(주황, 켜짐), 키보드 글리프(회색)이다. 이 그림이 Quick Toggles라는 것은 alt/캡션이 아니라 "Mac Controls" 묶음 안에서의 위치와 내용으로 판단했다. — [그림 원본](https://assets.appitstudio.com/cooldock/fd221ab87483566f/images/cooldock/widgets/frame-copy-30.webp), [CoolDock 홈](https://cooldock.app/)
- 사이트맵 36개 URL을 전부 읽어서 grep했다(같은 출처 fetch). "Keyboard Lock"은 /docs/permissions에서만 나온다. 나머지 "keyboard" 등장은 전부 관련 없는 내용이었다(/docs/automation의 Keyboard Maestro, /docs/profiles의 프로필 단축키, 로드맵의 외부 기기 배터리 요청과 웹 위젯 단축키 요청). — [sitemap-docs](https://cooldock.app/sitemap-docs.xml), [sitemap-pages](https://cooldock.app/sitemap-pages.xml)

### Inferences
- 키보드 원 = Keyboard Lock (강한 추론, 확인 아님). 근거는 세 가지다.
  - (a) CoolDock 공식 자료에서 키보드 관련 제어 기능은 Keyboard Lock 하나뿐이다.
  - (b) Permissions 문서가 Keyboard Lock을 Wi-Fi 제어와 같은 bullet에, Bluetooth quick toggle 바로 다음에 적는다. Quick Toggles의 원 구성(Wi-Fi·BT·…·키보드)과 같은 묶음으로 읽힌다.
  - (c) 약한 근거: Widgets 문서의 System 목록에 독립 Keyboard Lock 카드가 없다. 다만 이 목록은 느슨한 분류 요약이다. 사이트의 다른 곳에 위젯으로 나오는 Habit Tracker와 Drink Water도 빠져 있다. 그래서 목록에 없다는 사실만으로 독립 카드가 없다고 볼 수는 없다.
- 이전 노트(cooldock_catalog.md 175행)는 Keyboard Lock을 /docs/widgets 근거의 **독립 System 위젯**으로 적었다. 이번에 읽은 /docs/widgets는 Keyboard Lock을 어느 쪽으로도 언급하지 않는다. 그러니 그 행의 출처 표기는 맞지 않는다(파일은 수정하지 않음).
- 그림에서 키보드 원이 회색인 것은 "잠금 꺼짐" 상태로 읽을 수 있다. 하지만 해(밝기) 원도 회색이라서, 그림만으로는 토글인지 단순 버튼·슬라이더인지 구별할 수 없다.

### Gaps
- 공식 자료 중 "Quick Toggles 안에 Keyboard Lock이 있다"고 적은 문장은 찾지 못했다.
- 그림에 alt/캡션이 없어 원의 이름(호버 라벨)을 확인할 수 없었다.
- 확정할 방법: 앱 안의 Settings → Privacy 화면(문서상 권한별로 "the widgets that use it"을 보여 준다), 키보드 원의 호버 라벨, support@appitstudio.com 문의.

## 2. Keyboard Lock은 별도 위젯인가, Quick Toggles 일부인가? 언제 추가됐나? 어떤 권한이 필요한가?

### Takeaway
권한은 Accessibility로 확인됐다(macOS 27에서는 이름이 "Device Control and Data Access"). Input Monitoring은 언급이 없다. 별도 위젯인지, Quick Toggles 일부인지, 둘 다인지는 **알 수 없다**. Quick Toggles 안의 원이라는 것이 유력한 추론이지만 독립 카드도 배제되지 않는다. 추가된 버전도 알 수 없다.

### Cited Findings
- Keyboard Lock은 키보드 이벤트 탭을 쓰며 Accessibility가 필요하다. — [Permissions](https://cooldock.app/docs/permissions)
- macOS 27에서 Accessibility 권한의 이름은 "Device Control and Data Access"이고 CoolDock도 같은 이름을 쓴다. — [Permissions](https://cooldock.app/docs/permissions); 변경 기록의 "On macOS 27, CoolDock uses the permission's new name" 항목(v2.2.3 부근) — [Updates](https://cooldock.app/updates)
- Widgets 문서의 System 목록에 Keyboard Lock 카드가 없다. 조건부로만 보이는 카드(Battery, AirPods, Apple Watch, App Volume)에도 없다. — [Widgets](https://cooldock.app/docs/widgets)
- 변경 기록에 Keyboard Lock 추가 항목이 없다. — [Updates](https://cooldock.app/updates)

### Inferences
- Quick Toggles 안의 원 하나일 가능성이 있다(1번 근거 a, b). 단 Widgets 목록은 느슨한 요약이라 독립 카드가 따로 있을 가능성도 남는다.
- 이전 노트(cooldock_catalog.md 137, 221행)는 영상 속 Quick Toggles에 원이 4개뿐이었다고 기록했다. 지금 홈페이지 그림에는 원이 5개다. 키보드 원이 나중에 추가됐다는 약한 신호다(영상은 이번에 다시 확인하지 않음).
- 사이트맵상 /docs/permissions의 lastmod는 2026-11-10이다. 늦어도 이때까지는 기능이 있었다는 약한 상한으로만 쓸 수 있다.

### Gaps
- 도입 버전/날짜: 변경 기록, 로드맵, 문서 어디에도 없다.
- Input Monitoring 필요 여부: 언급이 없다(문서는 Accessibility만 적음).

## 3. 어떻게 해제하나? 안전 동작은?

### Takeaway
문서화된 해제 방법은 "Dock에서 해제" 하나뿐이다. 타이머, 키 조합, 자동 해제 같은 안전 동작은 적혀 있지 않다.

### Cited Findings
- 잠금은 Dock에서 해제할 때까지 유지된다("until you unlock it from the Dock"). — [Permissions](https://cooldock.app/docs/permissions)
- 목적은 청소("for cleaning")이고 차단은 "temporarily"라고 적혀 있다. — [Permissions](https://cooldock.app/docs/permissions)

### Inferences
- 키보드 입력만 막고 마우스/트랙패드는 그대로 두어야 Dock 클릭으로 풀 수 있다. 그래서 Dock의 같은 원(또는 그 위젯)을 다시 누르는 방식으로 해제할 가능성이 높다(추론).

### Gaps
- 시간 제한, 비상 키 조합, 앱 종료나 크래시 때의 자동 해제, 잠금 중 화면 표시 같은 안전 동작은 문서에 없다.

## 4. CoolDock 자료가 키보드 밝기/백라이트를 언급하는가? (대안 가설 점검)

### Takeaway
36쪽 전체에서 "backlight", "Night Shift", "input source", "brightness"는 0회 나왔다. 대안 가설(백라이트 밝기, 입력 소스 전환, 키보드 뷰어)을 뒷받침하는 공식 문장은 없다. 이것을 "반박됨"이 아니라 "읽은 페이지에서 언급 없음"으로 기록한다.

### Cited Findings
- 사이트맵 36개 URL 키워드 검색 결과: backlight / night shift / input source / brightness는 0건이다. "keyboard" 등장은 Keyboard Lock(permissions)과 관련 없는 문맥뿐이다. — [sitemap-docs](https://cooldock.app/sitemap-docs.xml), [sitemap-pages](https://cooldock.app/sitemap-pages.xml)
- 로드맵에서 키보드가 나오는 요청은 외부 기기(키보드·마우스 등) 배터리 위젯 요청과 웹 위젯 안 단축키 요청뿐이다. — [Roadmap](https://cooldock.app/roadmap)

### Inferences
- 공식 자료가 키보드 관련 제어로 설명하는 것은 Keyboard Lock뿐이므로 대안들은 가능성이 낮다. 그래도 앱 자체를 보지 않았으니 완전히 배제할 수는 없다.
- 해 원(밝기)과 달 원의 정확한 기능도 공식 글로는 확인되지 않는다. 달 원에는 "zz" 글리프가 붙어 있다. 그래서 Night Shift/다크 모드가 아니라 잠자기·방해 금지·잠자기 방지 계열일 수도 있다(관찰만, 미확인).

### Gaps
- 해 원과 달 원의 정확한 기능(디스플레이 밝기인지, Night Shift·다크 모드·방해 금지·잠자기 방지 중 무엇인지).

## 5. 외부 자료(Product Hunt, Reddit, X, YouTube, 리뷰)

### Takeaway
외부 자료는 모두 "Quick Toggles"라는 이름만 되풀이한다. 원별 기능을 설명한 외부 자료는 찾지 못했다.

### Cited Findings
- 검색 스니펫 수준에서 Quick Toggles를 이름으로만 언급한 곳: [macfolio 비교 글](https://macfolio.com/blog/best-mac-dock-replacements-cooldock-dockset-tinyfolder), [thistools](https://thistools.app/projects/cooldock), [Scout Forge](https://scoutforge.net/apps/cooldock), [Mindber](https://mindber.com/en/products/cooldock-2). 본문은 열어 보지 않았다.
- NiceDock(farvisun/nicedock)은 CoolDock에서 영감을 받은 별개 클론이다. README의 위젯 표에 "Quick Toggles"가 있지만 구성 설명은 없다. CoolDock의 증거가 아니다. — [GitHub](https://github.com/farvisun/nicedock)
- 변경 기록에 링크된 원 개발자(Solt Wagner)의 X 데모 게시물과 YouTube 영상(4GB3XQaYejk, ia0wb7rQJ4U)은 열어 보지 않았다. — [Updates](https://cooldock.app/updates)

### Gaps
- 사용한 검색어: `CoolDock "Keyboard Lock"`, `CoolDock "Quick Toggles" mac dock widget`, `cooldock.app docs "quick toggle" keyboard`, `soltwagner CoolDock quick toggles keyboard lock`. 결과 중 키보드 원을 설명한 외부 자료는 없었다.
- Product Hunt, Reddit 본문, X 게시물, YouTube 영상 내용은 확인하지 못했다(호출 수 제한, 동영상 미시청).
