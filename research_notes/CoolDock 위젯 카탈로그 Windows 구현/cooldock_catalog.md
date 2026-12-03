# CoolDock 위젯 카탈로그 (2026-12-02 조사)

> 출처 약어 — [D-W](https://cooldock.app/docs/widgets) 위젯 문서 · [D-I](https://cooldock.app/docs/integrations) 연결형 위젯 · [D-C](https://cooldock.app/docs/customizingwidgets) 위젯 사용자화 · [D-P](https://cooldock.app/docs/permissions) 권한 · [D-A](https://cooldock.app/docs/automation) 링크/단축어/집중 모드 · [UPD](https://cooldock.app/updates) 변경 로그 · [CLK](https://cooldock.app/widgets/clock-app-for-mac) 시계 SEO 페이지 · [POM](https://cooldock.app/widgets/pomodoro-timer-app-for-mac) 뽀모도로 SEO 페이지 · [HOME](https://cooldock.app/) · [VID](https://www.youtube.com/watch?v=ia0wb7rQJ4U) 시연 영상(1:19; 위젯 갤러리 "All Widgets 134"가 0:04–0:23에 스크롤됨). 영상 프레임은 로컬 사본에서 1초 간격으로 뽑아 봤고, 아래 `VID 0:xx`는 그 시각이다.
> **영상의 앱 버전은 불확실하다.** 변경 로그의 v1.3 항목("Create multiple Dock profiles … New widgets for Shopify, Supabase, GitHub")이 이 영상을 링크하지만, 그 뒤 v1.6 항목에 "New Claude widget", "New Crypto widget"이 있고 두 위젯 모두 영상 갤러리에 나온다 — [UPD](https://cooldock.app/updates). 그래서 이 문서는 영상 빌드를 "v1.x 후반(1.3~1.6 이후)"으로만 본다.
> 위젯 이름·메뉴 이름은 원문(영어) 그대로 둔다. 행마다 붙인 L/P/N/A 데이터 출처 표시는 [D-P](https://cooldock.app/docs/permissions)·[D-I](https://cooldock.app/docs/integrations)를 인용한 행을 빼면 **조사자의 분류**다.

## 1. 위젯의 공식 이름과 갤러리 분류는 무엇인가 (+ 사용자 스크린샷 대응표)

### Takeaway
영상 속 갤러리(v1.x 후반 빌드, 134개)의 모든 카드 이름을 분류별로 읽어 냈고 합계가 정확히 **134**로 맞는다(Tier A). 현재 문서·변경 로그에는 그 뒤에 추가된 AI·Todoist·Home Assistant 등 위젯이 이름만 나오며(Tier B), 사이트가 말하는 "160+"를 이름 단위로 전부 열거할 공개 자료는 없다.

### Cited Findings

#### 1-0. 갤러리(위젯 브라우저) 구조
- 위젯 브라우저 열기: CoolDock 우클릭 → **Widgets**, 메뉴 막대 아이콘 → Widgets, 위젯이 없는 프로필에서 **Open Widgets**. 왼쪽 분류 목록 + **Search widgets**(⌘F) — [D-W](https://cooldock.app/docs/widgets)
- 현재 문서의 분류: All Widgets, Apps, Folders, Social, Finance, Commerce, Stocks, Crypto, **AI**, Analytics, Clocks, Calendar, Reminders, Tasks, Phone, Media, Photos, System, Weather, Mail, Notes — [D-W](https://cooldock.app/docs/widgets)
- 영상 빌드의 분류 목록에는 **AI가 없고** Claude Usage·Cursor Usage가 **Analytics** 안에 있다. 현재 문서에서는 둘 다 AI 분류다(분류 이동) — [VID 0:09–0:10](https://www.youtube.com/watch?v=ia0wb7rQJ4U); [D-W](https://cooldock.app/docs/widgets)
- 조건부 카드: **Battery**(내장 배터리 Mac), **AirPods**·**Apple Watch**(연결 중일 때), **App Volume**(앱별 오디오 제어 지원 Mac) — [D-W](https://cooldock.app/docs/widgets)
- 위젯 수 표기: 영상 갤러리 "134", 영상 제목 "130+", 현재 사이트 "160+ live widgets", 시계 페이지 "19 clock, timer & world time widgets" — [VID](https://www.youtube.com/watch?v=ia0wb7rQJ4U); [POM](https://cooldock.app/widgets/pomodoro-timer-app-for-mac); [CLK](https://cooldock.app/widgets/clock-app-for-mac)

#### 1-1. Tier A — 영상 갤러리의 134개 (분류별, 폭 = 갤러리 카드 가로÷세로)
폭 측정법: 갤러리 카드 하나의 가로÷세로(같은 프레임 안, 눈대중, 소수 한 자리). 영상 속 실제 Dock 기준점(SPEC.md: 링 1×, 디지털 시계·날씨 ≈1.45×, Now Playing ≈3.8×)과 비교하면 갤러리 카드 비율이 Dock 칸보다 5–15% 크게 나온다(시계 1.7→1.45, Now Playing 3.9→3.8, 링 1.1→1). 오차 ±20%.
**버킷 규칙(모든 행 공통):** 갤러리 비율 ≤1.3 → **1×** · 1.4–1.7 → **1.45×** · 1.8–2.4 → **2×** · 2.5–3.3 → **~3×**(사용자의 네 버킷 밖, 2×와 3.8× 사이에 실제로 많은 위젯이 있음) · ≥3.4 → **3.8×**(4.2 이상은 "≥3.8×"로 표시). 또 시계 페이지는 "Resize them"이라 해서 크기를 바꿀 수 있다 — [CLK](https://cooldock.app/widgets/clock-app-for-mac). 데이터 출처 범례: **L**=로컬 시스템(권한 불필요/OS API), **P**=로컬 앱·macOS 권한(Calendar/Reminders/Contacts/Photos/Mic/Automation 등), **N**=공개 인터넷 데이터(날씨·시세; 제공처 미확인), **A**=외부 계정/API 토큰.

**Apps (10)** — VID 0:04–0:05: Applications, Safari, Mail, Messages, Notes, Calendar, Music, Photos, Finder, More Apps. 앱 아이콘 칸 = 1×, L. "Apps — featured apps, More Apps, Applications, and Trash" — [D-W](https://cooldock.app/docs/widgets)

**Folders (9)** — VID 0:05–0:07: Applications, Downloads, Documents, Desktop, Pictures, Movies, Music, Home, More Folders. 1×, L(폴더는 사용자가 고른 폴더만 접근 — [D-P](https://cooldock.app/docs/permissions)). 폴더 클릭 = Dock 안 갤러리 열림 — [D-W](https://cooldock.app/docs/widgets)

**Social (3)** — VID 0:07: X, TikTok, YouTube (각 "12K followers/subscribers"). 비율 2.2→2×. A(X/TikTok/YouTube 연결 — [D-I](https://cooldock.app/docs/integrations))

**Finance (3)** — VID 0:07: Polar, Stripe, Dodo Payments ("$12,450 net revenue · last 30 days"). 2.4→2×. A — [D-I](https://cooldock.app/docs/integrations); "Finance — Polar, Stripe, and Dodo Payments revenue" — [D-W](https://cooldock.app/docs/widgets)

**Commerce (3)** — VID 0:08: Shopify Revenue("Today 6 042 US$ total sales ↑27%"), Shopify Overview(Sales/Orders/AVG Order + 증감 %), Shopify Trend("6 042 US$ · 42 orders · last 7d" + 선 그래프). 각 3.8–4.0→3.8×. A(Shopify)

**Stocks (3)** — VID 0:08: Stock(AAPL Apple Inc. 295.95, +3.29 (+1.12%); 2.8→~3×), Stock Chart(티커+가격+%+스파크라인; 2.4→2×), Stock Watchlist(AAPL/MSFT/NVDA 3줄; 3.5→3.8×). N. 설정 시 심볼 선택 패널 — [D-W](https://cooldock.app/docs/widgets)

**Crypto (3)** — VID 0:09: Crypto(BTC 97,245 +1,842; 2.8→~3×), Crypto Chart(2.5→~3×), Crypto Watchlist(BTC/ETH/SOL; 3.5→3.8×). N

**Analytics (14)** — VID 0:09–0:10:
| 이름 | 표시 내용 | 비율→버킷 | 출처 |
|---|---|---|---|
| DataFast | "1 284 visitors · last 7d" | 2.4→2× | A |
| DataFast Chart | 방문자 수 + 선 그래프 | 3.7→3.8× | A |
| Plausible | visitors · last 7d | 2.4→2× | A |
| Plausible Chart | 방문자 + 그래프 | 3.7→3.8× | A |
| Claude Usage | "1.2M tokens · last 7d", "42,80 US$ · in 892K" | 2.2→2× | A(현재 문서상 AI 분류) |
| Cursor Usage | "128 US$ spent · last 7d", "1.2K req · 9.2M tok" | 3.1→~3× | A(현재 AI 분류) |
| Supabase | "12 480 REST · 24h" | 2.4→2× | A |
| Supabase Overview | Disk usage %, REST API, Auth | 3.1→~3× | A |
| GitHub | "7 Unread · cooldock" | 2.4→2× | A |
| GitHub Overview | Unread / PRs / Stars | 3.1→~3× | A |
| GitHub Contributions | "4 today 15 week 🔥streak" + 초록 점 히트맵 | 2.3→2× | A |
| Resend | "42 sent today · Resend" | 2.4→2× | A |
| Resend Overview | Sent today / Delivered % / This month | 3.1→~3× | A |
| Dub Analytics | Clicks / Leads / Sales (7D) | 3.1→~3× | A |

**Clocks (16)** — VID 0:11–0:12:
| 이름 | 표시 | 비율→버킷 | 출처 |
|---|---|---|---|
| Time | "12:34" 큰 숫자 | 1.7→1.45× | L |
| Time + Seconds | "12:34:56" | 2.2→2× | L |
| Stopwatch | "0:00.0" + 파란 ▶ | 2.8→~3× | L |
| Timer | "5:00" + 파란 ▶ (하단 진행선) | 2.3→2× | L |
| Pomodoro | "Focus 2/4 18:42" + ⏭ + 빨간 ⏸ | 2.8→~3× | L |
| Posture | "Seated 2/4 18:42" + ⏭ + ⏸ | 2.8→~3× | L |
| Time & Date | "12:34 Sun 14 Jun" | 1.7→1.45× | L |
| Flip Clock | 1 2 3 4 플립 숫자 | 2.6→~3× | L |
| World Clock | New York/London/Tokyo 시각 + 시차 | 3.3→~3× | L |
| World Time | "10:54 New York −6h" | 1.9→2× | L |
| Today | "Jun 24, Saturday 14:32 ☁ 21°" | 2.4→2× | L + 위치 날씨(N) |
| Date | "Sunday June 14" | 1.6→1.45× | L |
| Day Number | "14 Jun" | 1.3→1× | L |
| Analog Minimal | 숫자 없는 바늘 시계 | 1× | L |
| Analog Classic | 흰 문자판, 빨간 초침 | 1× | L |
| Analog Classic Dark | 검은 문자판 | 1× | L |
- Clocks 분류 정의: "time, date, timers, stopwatch, Pomodoro, posture, world clocks, and analog styles" — [D-W](https://cooldock.app/docs/widgets)
- Location 권한이 "Weather, **Today**, and 7 Days" 위젯에 지역 날씨를 준다 → Today 시계 타일의 21°는 날씨 데이터 — [D-P](https://cooldock.app/docs/permissions)

**Calendar (11)** — VID 0:12–0:14 (모두 Calendar 권한, P):
| 이름 | 표시 | 비율→버킷 |
|---|---|---|
| Today | 캘린더 아이콘 + "Today" 일정 2개(시각) | 3.6→3.8× |
| Next Event | "Today · 17:30 Team standup" | 3.6→3.8× |
| Next 3 Events | 일정 3줄 + 시각 | 3.1→~3× |
| Today Agenda | 큰 날짜 "1 Jul" + 일정 시간대 + "+3" | 3.6→3.8× |
| Week | 요일 글자 + 날짜 7칸, 오늘 파란 원, 일정 점 | 3.3→~3× |
| 7 Days | "July ☁21°" + Wed 1 … Tue 7 | 3.5→3.8× (Location도 사용, [D-P](https://cooldock.app/docs/permissions)) |
| Month Progress | 점 격자 "July 2026 3%" | 1.8→2× |
| Day Progress | 점 격자 "July 1 70%" | 1.9→2× |
| Year Progress | 점 격자 "2026 52%" | 2.1→2× |
| Next Meeting | "Product Sync 10:30–11:15 8m" + 파란 비디오 버튼 | 3.5→3.8× |
| Meeting Center | "Product Sync · Google Meet 14:00–14:30 · Starts in 8 min" + 마이크(초록)·카메라 끔·비디오(파랑) 버튼 3개 | 4.5→≥3.8× |
- Calendar 분류 정의: "events, agendas, meetings, Zoom Meeting, and day, month, and year progress"; Calendar and Reminders 권한이 "events, agendas, meetings, progress widgets, and due reminders"를 공급 — [D-W](https://cooldock.app/docs/widgets); [D-P](https://cooldock.app/docs/permissions)

**Reminders (3)** — VID 0:14 (Reminders 권한, P): Next Reminder("Today · 18:54 Send invoice"; 3.6→3.8×), Due Today(체크 원 3줄, "Call dentist **Overdue**"; 3.2), Reminders Agenda("1 Overdue" + 목록별 항목 "Work · 18:54", "+2"; 3.6→3.8×)

**Tasks (2)** — VID 0:14: Linear("ENG-128 Fix dock tooltip clippin… In Progress · Today"; 3.6→3.8×), Linear Tasks("3 active · 1 overdue" + 이슈 3줄 + 기한/ID; 4.2→≥3.8×). A(Linear)

**Phone (1)** — VID 0:15: Quick Contacts(이니셜 원 A·S·J; 2.3→2×). Contacts 권한(P) — [D-P](https://cooldock.app/docs/permissions)

**Media (3)** — VID 0:15: Now Playing(앨범아트 + Song Title/Artist + 진행 막대 + ⏮ ▶ ⏭; 3.9→3.8×), Now Playing Mini(재생/일시정지 원 버튼 하나; 1×), Now Playing Bar(제목 + ⏸ ⏭ + 1:24 ─── 3:42 진행 막대; 4.4→≥3.8×). L(시스템 Now Playing, 권한 불필요) — [D-P](https://cooldock.app/docs/permissions)

**Photos (2)** — VID 0:16: Recent Photo(1×, Photos Library 권한), Wallpaper(1×, 배경화면 고르기) — [D-P](https://cooldock.app/docs/permissions); [D-W](https://cooldock.app/docs/widgets)

**System (34)** — VID 0:16–0:19:
| 이름 | 표시 | 비율→버킷 | 출처 |
|---|---|---|---|
| Drink Water | 물결 채움 "18:42 Every 30 min" | 2.4→2× | L(알림 권한) |
| Battery | 초록 링 + ⚡ "78" | 1× | L |
| CPU | 링 "34" | 1× | L |
| RAM | 링 "61" | 1× | L |
| CPU Chart | "CPU 34%" + 선 그래프 | 2.4→2× | L |
| RAM Chart | "RAM 61%" + 그래프 | 2.4→2× | L |
| CPU + RAM Chart | 34% / 61% 두 선 | 2.6→~3× | L |
| Top Apps | Chrome/Xcode/Slack CPU %·메모리 | 3.5→3.8× | L |
| Network | ↓4.2 MB/s ↑312 KB/s | 1.4→1.45× | L |
| Download | ↓ 4.2 MB… | 1× | L |
| Upload | ↑ 312 K… | 1× | L |
| Network Chart | ↓/↑ 속도 + 두 선 그래프 | 2.6→~3× | L |
| Storage | 주황 링 + 드라이브 아이콘 "128" | 1× | L |
| Audio Output | "MacBook" 볼륨 슬라이더 58% + AirPods·Display 버튼 | 3.6→3.8× | L |
| App Volume | 음파 막대 아이콘 버튼 | 1× | L |
| Mic Mute | 초록 링 + 마이크 | 1× | P(Microphone) |
| Clipboard | "Copied text preview…" | 2.1→2× | L(Clipboard History) |
| Recent Screenshots | 스크린샷 아이콘 버튼 | 1× | L |
| Screenshot Capture | 버튼 3개(파랑 겹친 사각·초록 크롭·보라 사각) | 2.4→2× | P(Screen Recording) |
| Recent Files | 시계 되감기(history) 아이콘 | 1× | L |
| Downloads | ↓ 원 아이콘 | 1× | L |
| Trash | 휴지통 | 1× | L/Finder Automation |
| AirDrop | AirDrop 아이콘 | 1× | L |
| File Shelf | 선반 아이콘 | 1× | L |
| Dropbox | Dropbox 아이콘 | 1× | A(Dropbox) |
| Dub Shortener | Dub 아이콘 | 1× | A(Dub) |
| Search | "Search web…" 입력 + → | 3.4→3.8× | 웹 검색 |
| Finder Search | "Find files…" 입력 + → | 3.3→~3× | L |
| App Switcher | 2×2 격자 아이콘 | 1× | L(+Accessibility) |
| Quick Toggles | Wi-Fi·Bluetooth·밝기(해)·야간(달, 주황) 원 4개 | 3.1→~3× | L |
| Emoji | 이모지 격자 2줄 + "+" | 2.4→2× | L |
| Voice Memo | "0:14" + 빨간 파형 + ⏸ + 빨간 ■ | 2.7→~3× | P(Microphone) |
| Converter | "12,345 ↔ 7,672…" km⇅mi | 2.9→~3× | L(단위)/N(통화) |
| Color Picker | 색 견본 3개 + 스포이트 | 1× | P(Screen Recording, 화면 색 추출) |
- System 분류 정의(현재): "battery, CPU, RAM, temperature, network, storage, audio, clipboard, screenshots, files, search, App Switcher, Quick Toggles, Emoji, Voice Memo, Converter, Calculator, Color Picker, Separator, and Space" — [D-W](https://cooldock.app/docs/widgets)

**Weather (8)** — VID 0:19–0:20 (N + Location 또는 수동 도시):
| 이름 | 표시 | 비율→버킷 |
|---|---|---|
| Weather | "☁ 21°" | 1.4→1.45× |
| Weather Details | "Location · 18 km/h · 0 mm" + 21° | 3.5→3.8× |
| Weather Forecast | Today/Tomorrow/Tue/Wed 아이콘 + 기온 | 2.9→~3× |
| Today & Forecast | 큰 "21° Today" + Mon/Tue/Wed 3일 | 3.2→~3× |
| Weather Status | 큰 비 구름 아이콘 "Rain, 21°" | 1.5→1.45× |
| Hourly | Now, 17, 18 … 22시 아이콘+기온 | 4.2→≥3.8× |
| Wind | 나침반 + "18 km/h SW wind, Gusts 28 km/h" | 3.1→~3× |
| Sunrise & Sunset | 해 궤적 곡선 + 점 "6:12 / 20:18" | 3.8→3.8× |
- "Weather can also use a manually selected city without location access: right-click → Customize Location" — [D-P](https://cooldock.app/docs/permissions); v2.0.3 "Weather widgets can use a custom city without Location Services" — [UPD](https://cooldock.app/updates)

**Mail (4)** — VID 0:20–0:23: Mail Unread("12 Unread · +3 today" + 작성 버튼; 3.6→3.8×), Latest Mail("Alex Morgan sent / Project kickoff timeli… / +4 more unread" + 작성 버튼; 4.4→≥3.8×), Gmail Unread, Latest Gmail(같은 모양). Mail = P(Mail Automation, 로컬), Gmail = A — [D-P](https://cooldock.app/docs/permissions); [D-I](https://cooldock.app/docs/integrations)

**Notes (2)** — VID 0:21: Bookmarks(책갈피 아이콘; 1×, L), Notes("Meeting notes / Discuss launch timeline…" + 작성 버튼; 3.6→3.8×; P Notes Automation)

합계: 10+9+3+3+3+3+3+14+16+11+3+2+1+3+2+34+8+4+2 = **134** (갤러리 배지와 일치).

#### 1-2. Tier B — 문서·변경 로그에만 이름이 나오는 위젯(모양·폭 미확인)
| 이름 | 분류 | 근거 |
|---|---|---|
| Trash(앱 분류), More Apps | Apps | [D-W](https://cooldock.app/docs/widgets) |
| YouTube Studio, X Studio | Social | [D-W](https://cooldock.app/docs/widgets) |
| Codex, Claude Code, Antigravity, GLM(Z.ai), Grok, OpenCode, Copilot, Gemini(API), Perplexity, Cursor Personal 사용량 | AI | [D-W](https://cooldock.app/docs/widgets); [UPD](https://cooldock.app/updates) v2.0.5 |
| AI Usage Overview (AI 1–4개를 한 타일) | AI | [UPD](https://cooldock.app/updates) v2.2.4 |
| Simple Analytics | Analytics | [D-W](https://cooldock.app/docs/widgets) |
| Pixel Clock, Overlap Clock, ring clock, Focus Timer, Clicker, Metronome | Clocks 계열 | [CLK](https://cooldock.app/widgets/clock-app-for-mac); [UPD](https://cooldock.app/updates) v2.2.3 |
| Zoom Meeting(Zoom Meetings) | Calendar | [D-W](https://cooldock.app/docs/widgets); [UPD](https://cooldock.app/updates) v1.6 |
| Todoist, Todoist Tasks, Todo | Tasks | [D-W](https://cooldock.app/docs/widgets); [UPD](https://cooldock.app/updates) v1.6·v2.2.2 |
| YouTube Video, Background Sounds | Media | [D-W](https://cooldock.app/docs/widgets) |
| Temperature(System Temperature), Calculator, Separator, Space, AirPods, Apple Watch, Keyboard Lock | System | [D-W](https://cooldock.app/docs/widgets); [D-P](https://cooldock.app/docs/permissions) |
| Habit Tracker | (분류 미확인) | [UPD](https://cooldock.app/updates) |
| Home Assistant (잠금 해제 전 확인 질문) | (미확인) | [UPD](https://cooldock.app/updates) v2.2.4 |
| Custom GIF (앱 아이콘 크기·모서리로 GIF 재생) | (미확인) | [UPD](https://cooldock.app/updates) v2.2.4 |
| Folder Stack (폴더 미리보기) | Folders | [UPD](https://cooldock.app/updates) v2.2.1 |

#### 1-3. 사용자 스크린샷 → 위젯 이름 대응표
**주의: 이 조사에서는 사용자의 스크린샷과 사이트 위젯 월 이미지를 직접 보지 않았다.** 대응은 과제에 적힌 글 설명과 영상 갤러리 카드를 맞춘 것이다. 확신 열: **갤러리 이름 확인** = 설명과 같은 모양의 카드가 영상 갤러리에 그 이름으로 있음(그래도 매칭 자체는 설명 기준) · **후보 2개** = 둘 중 하나 · **추정** = 아이콘/상태 해석.
값이 다른 것("June 18 85%" vs 영상 "July 1 70%")은 같은 위젯을 다른 날짜에 찍은 것이다.
| 사용자 스크린샷 | 위젯 이름 | 확신(설명 기준) |
|---|---|---|
| now-playing compact / wide | Now Playing Mini(1×) / Now Playing(3.8×), 진행 막대형은 Now Playing Bar | 갤러리 이름 확인(VID 0:15) |
| mail unread + 작성 버튼 | Mail Unread (Gmail이면 Gmail Unread) | 갤러리 이름 확인 |
| "June 2026 60%" / "2026 48%" / "June 18 85%" | Month Progress / Year Progress / Day Progress | 갤러리 이름 확인 |
| apps 2×2 폴더 | Applications 카드 또는 사용자 커스텀 앱 폴더(v1.x "Create custom app folders" — [UPD](https://cooldock.app/updates)) | 후보 2개 |
| 앱 격자 런처 버튼 | **App Switcher**(2×2 격자 아이콘) 추정; 대안 Applications | 추정 |
| 다음 일정 + 비디오 통화 버튼 | Next Meeting | 갤러리 이름 확인 |
| 주간 달력 + 날씨 | 7 Days | 갤러리 이름 확인 |
| 노트 + 작성 | Notes | 갤러리 이름 확인 |
| 메일 "X sent <제목>" | Latest Mail / Latest Gmail | 갤러리 이름 확인 |
| 미리알림 목록(Overdue) | Due Today (목록형·"1 Overdue" 큰 숫자형은 Reminders Agenda) | 갤러리 이름 확인 |
| 오늘 일정 목록 | Today(캘린더) 또는 Next 3 Events | 후보 2개 |
| 일정 "18 Jun" | Today Agenda | 갤러리 이름 확인 |
| CPU 선 그래프 / CPU 링 | CPU Chart / CPU | 갤러리 이름 확인 |
| 링 "128" 주황 아이콘 | Storage ("128"의 단위 미확인) | 갤러리 이름 확인 |
| 배터리 링 / 충전 중 배터리 링 | Battery (⚡를 충전 상태로 읽은 것은 아이콘 해석). 두 번째 링은 AirPods·Apple Watch 배터리 카드일 수도 있음([D-W](https://cooldock.app/docs/widgets), 모양 미확인) | 갤러리 이름 확인 / ⚡·두 번째 링은 추정 |
| 네트워크 위/아래 그래프 | Network Chart (숫자만이면 Network) | 갤러리 이름 확인 |
| 바람 나침반 | Wind | 갤러리 이름 확인 |
| 초 포함 디지털 시계 | Time + Seconds | 갤러리 이름 확인 |
| 아날로그 시계 밝음/어두움 | Analog Classic / Analog Classic Dark (바늘만: Analog Minimal) | 갤러리 이름 확인 |
| 해 궤적 일출/일몰 | Sunrise & Sunset | 갤러리 이름 확인 |
| 시간별 예보 | Hourly | 갤러리 이름 확인 |
| 큰 날씨 아이콘 "Rain, 21°" | Weather Status | 갤러리 이름 확인 |
| 3일 예보 날씨 | Today & Forecast | 갤러리 이름 확인 |
| Today/Tomorrow 예보 | Weather Forecast | 갤러리 이름 확인 |
| 장소 + 바람 + 강수 mm | Weather Details | 갤러리 이름 확인 |
| 작은 날씨 | Weather | 갤러리 이름 확인 |
| 주식 목록 / 차트 / 큰 시세 | Stock Watchlist / Stock Chart / Stock | 갤러리 이름 확인 |
| net revenue | Polar / Stripe / Dodo Payments (로고로 구분) | 갤러리 이름 확인 |
| visitors 두 종류 | DataFast·Plausible (숫자형) / DataFast Chart·Plausible Chart | 갤러리 이름 확인 |
| 스크린샷 버튼 3개 | Screenshot Capture | 갤러리 이름 확인 |
| 다운로드 버튼 | Downloads (속도 숫자면 Download) | 갤러리 이름 확인 |
| history 버튼 | Recent Files | 갤러리 이름 확인 |
| 음파 버튼 | App Volume | 갤러리 이름 확인 |
| 마이크 링 | Mic Mute | 갤러리 이름 확인 |
| 볼륨 슬라이더 + AirPods/Display | Audio Output | 갤러리 이름 확인 |
| 빠른 토글(Wi-Fi·BT·밝기·야간·키보드) | Quick Toggles; 5번째 키보드 = **Keyboard Lock**(영상엔 4개뿐) | 키보드는 추정 |
| 파일 찾기 검색창 / 웹 검색창 | Finder Search / Search | 갤러리 이름 확인 |
| 파형 음성 녹음 | Voice Memo | 갤러리 이름 확인 |
| 이모지 격자 | Emoji | 갤러리 이름 확인 |
| YouTube/TikTok/X 팔로워 | YouTube / TikTok / X | 갤러리 이름 확인 |
| 큰 시계 "12:34" | Time | 갤러리 이름 확인 |
| 날짜 "14 Jun" | Day Number | 갤러리 이름 확인 |
| 통화 제어 막대 | **Meeting Center** 추정; 대안 Zoom Meeting(Tier B) | 추정 |
| 사람 아바타 | Quick Contacts | 갤러리 이름 확인 |
| 타이머(취소/일시정지) | Timer — 실행 중 상태 | 추정(갤러리엔 정지 상태만) |
| 스톱워치(리셋/재생) | Stopwatch — 정지·경과 상태 | 추정 |
| "12:34 Sun 14 Jun" | Time & Date | 갤러리 이름 확인 |
| 플립 시계 | Flip Clock | 갤러리 이름 확인 |
| "Jun 24, Saturday 14:32 21°" | Today (Clocks) | 갤러리 이름 확인 |
| "Sunday June 14" | Date | 갤러리 이름 확인 |
| AI 토큰 사용량 | Claude Usage(토큰·US$) 또는 Cursor Usage(US$·req); 현재 빌드면 다른 AI 사용량 위젯일 수도 | 후보 2개 이상 |
| Focus 2/4 | Pomodoro (Founder 프로필의 "Focus 25:00 ▶"도 같은 계열 — [VID 0:30](https://www.youtube.com/watch?v=ia0wb7rQJ4U)) | 갤러리 이름 확인 |
| 물결 "Every 30 min" | Drink Water | 갤러리 이름 확인 |
| 색 견본 | Color Picker | 갤러리 이름 확인 |
| USD/EUR 환율 | Converter(통화 모드; v1.x "All currencies are now available in the Convert widget") | 갤러리 이름 확인 |
| Shopify 매출 여러 개 / 주문 차트 | Shopify Revenue·Overview / Shopify Trend | 갤러리 이름 확인 |
| 잔디 히트맵 | GitHub Contributions | 갤러리 이름 확인 |
| 이메일 발송 통계 | Resend Overview (숫자 하나는 Resend) | 갤러리 이름 확인 |
| clicks/leads/sales | Dub Analytics | 갤러리 이름 확인 |
| Linear 이슈 카드 | Linear (목록형은 Linear Tasks) | 갤러리 이름 확인 |

### Inferences
- 사이트 위젯 월(`frame-copy-*.webp` ~70장)은 alt 텍스트가 없어 이름을 줄 수 없다. 과제에 적힌 스크린샷 설명은 거의 전부 영상 갤러리 134개의 카드 설명과 들어맞으므로, 사이트 이미지는 영상 빌드의 갤러리 카드와 같은 디자인일 가능성이 높다(이미지를 직접 대조하지는 않음).
- 영상 빌드 이후 추가분: 현재 "160+" − 134 ≈ 26개 이상이 Tier B(AI 10여 개, Todoist·Todo, Studio, 시계 변형 등)로 채워졌을 것이다.

### Gaps
- 홈페이지 위젯 월 이미지를 브라우저로 직접 대조하지 않았다(호출 수 제한). 그래서 앱 격자 버튼·통화 막대·키보드 토글·타이머/스톱워치 실행 상태는 "추정"으로 남겼다.
- Tier B 위젯의 모양·크기·버튼은 공개 자료에서 찾지 못했다.
- 폭 비율은 저해상도 영상 프레임에서 눈으로 잰 값이다(±20%).

## 2. 각 위젯의 데이터는 어디서 오는가 (로컬 / 계정·API / 공개 인터넷)

### Takeaway
로컬 위젯은 macOS API와 권한(Calendar·Reminders·Contacts·Photos·Microphone·Automation)만 쓴다. Mail·Notes는 계정 로그인이 아니라 **실행 중인 Mail/Notes 앱을 Automation으로 읽는다**. 사업·개발·소셜·AI 위젯은 토큰/계정 연결이 필요하며, 자격 증명은 그 Mac의 Keychain에만 저장된다. 날씨·주식·암호화폐·환율의 데이터 제공처는 공개되어 있지 않다.

### Cited Findings
- 연결형 위젯 그룹: Mail and productivity(Gmail, Mail, Linear, Todoist, Calendar, Reminders, Notes) · Developer and AI(GitHub, Supabase, Resend, Claude, Claude Code, Codex, Cursor, Gemini, Copilot, Perplexity, Grok, GLM, OpenCode, Antigravity) · Analytics and links(DataFast, Simple Analytics, Plausible, Dub) · Revenue and commerce(Polar, Stripe, Dodo Payments, Shopify) · Social publishing(YouTube, YouTube Studio, X, X Studio, TikTok) · Cloud(Dropbox) — [D-I](https://cooldock.app/docs/integrations)
- 연결 절차: 위젯 선택 → 계정/토큰/사이트/조직/워크스페이스 입력 → 브라우저나 macOS 인증 → **Add Widget**. 우클릭으로 연결 정보, Refresh, 계정·지표 변경, 제공처 열기 — [D-I](https://cooldock.app/docs/integrations)
- 자격 증명: macOS Keychain(권장) 또는 "Encrypted file on this Mac". 클라우드 계정·기기 간 동기화 없음 — [D-I](https://cooldock.app/docs/integrations); [D-P](https://cooldock.app/docs/permissions)
- 문제 해결 항목: "Open the provider's app when the widget reads local app data" — 어떤 위젯이 로컬 앱 데이터를 읽는지는 명시 없음 — [D-I](https://cooldock.app/docs/integrations)
- v2.2.4 "The Cursor widget asks for Keychain access only once", v2.0.3 "Fixed repeated Claude Keychain prompts" — [UPD](https://cooldock.app/updates)
- DataFast는 계정 토큰으로 동작(v2.2.1) — [UPD](https://cooldock.app/updates)
- Now Playing: System Now Playing은 권한 불필요(Spotify·Apple Music 등). 선택 사항으로 Browser Automation(YouTube/YouTube Music 탭: Safari, Chrome, Brave, Edge, Arc, Dia, Opera, Vivaldi, Orion), Apple Music/Spotify Automation(앨범 표지) — [D-P](https://cooldock.app/docs/permissions)
- Calendar and Reminders → 일정·안건·회의·진행률·미리알림; Contacts → Quick Contacts; Mail/Notes Automation → 안 읽은 수·최근 메일·최근 노트, "Both apps must be running in the background, and data stays local"; Photos Library → Recent Photo; Location → Weather, Today, 7 Days; Microphone → Mic Mute·Voice Memo — [D-P](https://cooldock.app/docs/permissions)
- Notifications → 물 마시기 알림; Clipboard History → 짧은 로컬 기록; Finder Automation → Trash 목록; Bluetooth → 외부 기기 배터리·Bluetooth 토글; Keyboard Lock → Accessibility 이벤트 탭; Wi-Fi 제어는 권한 불필요 — [D-P](https://cooldock.app/docs/permissions)
- Accessibility → App Switcher 창 제어 등; Screen Recording → 창 미리보기, 스크린샷, 화면 색 추출 — [D-P](https://cooldock.app/docs/permissions)
- Calendar 위젯은 설정한 앱(예: Fantastical)으로 일정을 연다 — [D-C](https://cooldock.app/docs/customizingwidgets)
- 텔레메트리·사용 분석 없음, 데이터는 Mac에 저장 — [UPD](https://cooldock.app/updates)

### Inferences
- Cursor·Claude 사용량 위젯은 Keychain 프롬프트 기록으로 보아 그 앱이 Mac에 저장한 로컬 자격 증명/데이터를 읽는 것으로 보인다(추정).
- Windows 이식 관점의 3분류: **로컬**(시계·타이머·시스템 통계·오디오·파일·클립보드·이모지·색·Now Playing·물/자세·북마크), **로컬 앱/OS 권한**(일정·미리알림·연락처·사진·메일·노트·마이크·화면), **인터넷 공개 데이터**(Weather 8종, Today 시계, 7 Days, Stock·Crypto 6종, Converter 통화), **계정/API**(Social 3+Studio, Finance 3, Commerce 3, Analytics 14 중 Claude/Cursor 제외 전부, Linear 2, Todoist, AI 사용량, Gmail 2, Dropbox, Dub Shortener, Home Assistant).
- Search("Search web…")는 브라우저/검색 엔진으로 넘기는 입력창일 것이다(제공처 미확인).

### Gaps
- 날씨·주식·암호화폐·환율 데이터 제공처(API 이름)는 문서·변경 로그 어디에도 없다. 추측하지 않는다.
- 소셜 위젯(X/TikTok/YouTube)이 공식 API 토큰인지 공개 프로필 조회인지 미확인.
- Storage 링 "128"의 의미(남은 GB? 사용량?) 미확인.

## 3. 각 버튼은 무엇을 하는가

### Takeaway
문서로 확인되는 것은 뽀모도로의 일시정지·건너뛰기·초기화, Now Playing 재생 제어, Todoist의 체크·Quick Add, AI 위젯의 클릭 동작 설정, Calendar의 Fantastical 새 일정뿐이다. 작성(연필) 버튼, 비디오 버튼, Meeting Center 3버튼, 스크린샷 3버튼의 동작은 아이콘 해석에 따른 추정이다.

### Cited Findings
- Pomodoro: 집중/짧은 휴식/긴 휴식 길이와 긴 휴식 전 라운드 수 설정, "pause, skip, or reset with one click" — [POM](https://cooldock.app/widgets/pomodoro-timer-app-for-mac)
- Timer·Stopwatch: "Start a countdown, run a stopwatch, or work in Pomodoro rounds" — [CLK](https://cooldock.app/widgets/clock-app-for-mac)
- Now Playing: 전송 제어(재생/일시정지/탐색)는 실제 재생 중인 플레이어로 간다, 메뉴는 그 플레이어가 지원하는 동작만 표시; YouTube 탭 재생/일시정지/탐색 — [UPD](https://cooldock.app/updates)
- Todoist: 다음 작업 또는 목록, 작업 체크, Quick Add — [UPD](https://cooldock.app/updates) v2.2.2
- AI 사용량 위젯 우클릭: **Percentage**(Used 기본 / Remaining), **Click Action**(Refresh 기본 / 앱·사이트 열기) — [D-C](https://cooldock.app/docs/customizingwidgets)
- Calendar + Fantastical: 일정이 그날로 열리고 우클릭에 **New Event in Fantastical** — [D-C](https://cooldock.app/docs/customizingwidgets)
- Home Assistant: 잠금 해제 전 확인 질문 — [UPD](https://cooldock.app/updates)
- File Shelf: Space 또는 우클릭 → Quick Look — [UPD](https://cooldock.app/updates)
- Keyboard Lock: 청소용으로 키보드 입력을 막고 Dock에서 해제 — [D-P](https://cooldock.app/docs/permissions)
- Voice Memo: "records voice memos you start" — [D-P](https://cooldock.app/docs/permissions)
- 폴더 클릭 → Dock 안 갤러리, 앱 → 실시간 창 미리보기, 날씨 → 현재 위치를 다른 장소로 변경 가능 — [D-W](https://cooldock.app/docs/widgets)

### Inferences (아이콘 해석, 미확인)
- Mail Unread / Latest Mail / Notes의 연필-사각 아이콘 = 새 메일 / 새 노트 작성(앱 우클릭 메뉴에 "New Message"가 있다는 v2 기록과 일치 — [UPD](https://cooldock.app/updates)).
- Next Meeting 파란 비디오 버튼 = 회의 참가(링크 열기).
- Meeting Center 3버튼 = 마이크 음소거, 카메라 끄기, 참가/비디오.
- Screenshot Capture 3버튼 = 창 / 영역(크롭 아이콘) / 전체 화면 또는 녹화 — 각각 무엇인지 미확인.
- Audio Output의 AirPods·Display 버튼 = 출력 장치 전환.
- Quick Toggles = Wi-Fi·Bluetooth 켜기/끄기, 밝기, 야간(Night Shift/다크 모드 중 미확인), Keyboard Lock.
- Timer 실행 중 "취소/일시정지", Stopwatch "리셋/재생" — 사용자 스크린샷 기준, 문서 없음.

### Gaps
- 위 추정 버튼들의 실제 동작을 설명한 문서·영상 장면을 찾지 못했다.

## 4. 어떤 상호작용이 있는가 (클릭, 편집 모드 "−", 프로필, 위젯 설정)

### Takeaway
위젯은 클릭(주 동작/미니 창) · 호버(라벨·간단 제어·미리보기) · 우클릭(Customize·Refresh·Visibility·Remove) 3단 구조다. 편집은 위젯 브라우저를 연 상태에서 드래그·"−"로 하고, 프로필은 탭·링크·단축어·집중 모드로 바꾼다.

### Cited Findings
- 3단 상호작용: "Click for the primary action or an expanded mini window. Hover for a label, compact controls, or a preview. Right-click for configuration, refresh, visibility, and removal" — [D-W](https://cooldock.app/docs/widgets)
- 추가: 카드를 클릭하면 활성 프로필 끝에 추가, 드래그하면 원하는 위치에. 계정·위치·심볼·폴더가 필요하면 설정 패널이 먼저 뜸 — [D-W](https://cooldock.app/docs/widgets)
- 제거: 우클릭 → **Remove**(연결·권한은 해제되지 않음) — [D-W](https://cooldock.app/docs/widgets). 편집 중 칸마다 **오른쪽 위**에 빨간 "−" 원(SPEC.md는 "왼쪽 위"라고 적었지만 프레임 t0010에서는 오른쪽 위로 보임) — [VID 0:06–0:10](https://www.youtube.com/watch?v=ia0wb7rQJ4U); v2.2.0 "Remove buttons while customizing are smaller" — [UPD](https://cooldock.app/updates)
- 재배치: 위젯 브라우저가 열린 상태에서 드래그, 또는 ⌘-드래그로 언제든 빠른 재배치; 앱·폴더는 "Drag apps to rearrange" 설정 시 그냥 드래그 — [D-C](https://cooldock.app/docs/customizingwidgets). **출처 충돌:** v2.1.0 변경 로그는 "⌘-drag still switches profiles"라고 함 — [UPD](https://cooldock.app/updates). 맥락상 Dock 빈 곳 ⌘-드래그(스와이프)=프로필 전환, 타일 ⌘-드래그=재배치일 수 있으나 미확인
- **Customize**: 시간, 위치, 심볼, 캘린더, 계정, 표시 형식, 색, 폴더 변경. 연결형은 "Configure DataFast", "Usage Details & Connection" 같은 전용 명령. Now Playing은 **Configure Player Access** — [D-C](https://cooldock.app/docs/customizingwidgets)
- **Visibility**(조건부 표시): Always visible / Show while playing / Show when CPU is high / Show when memory is high / Show when temperature is above 80°C / Show on low battery / Show before meetings / Show while in a Zoom meeting. 온도는 **Show When Above** 60/70/80/90°C. 빈 곳 우클릭 → **Hidden Widgets** → Always Show / Always Show All — [D-C](https://cooldock.app/docs/customizingwidgets)
- 넘침: Settings → Appearance → When Widgets Don't Fit = **Adapt Size**(기본, 축소) / **Scroll**(가로 스와이프) — [D-C](https://cooldock.app/docs/customizingwidgets)
- 프로필: Dock 위 프로필 탭("Daily"/"Founder"/"+"), 우클릭 "Switch Profile ›", "New Profile…" — [VID 0:04–0:07](https://www.youtube.com/watch?v=ia0wb7rQJ4U). 프로필마다 위젯 순서·설정이 따로 — [D-C](https://cooldock.app/docs/customizingwidgets)
- 프로필 전환 방법: `cooldock://profile/Name`, `cooldock://switch?name=Name`, `cooldock://switch/next|previous`, Shortcuts 동작 2개(Switch / List CoolDock Profiles), 집중 모드 필터 — [D-A](https://cooldock.app/docs/automation). v2.1.0 "⌘-drag still switches profiles", 1.x 후반 "Profile swipes no longer hijack rearranges" — [UPD](https://cooldock.app/updates)
- 기타: 폴더 우클릭 → Folder Color, 앱 우클릭 → Add to Folder / New Folder with, New Window(with Profile), Export/Import Profiles — [UPD](https://cooldock.app/updates)

### Inferences
- Windows 구현 시 최소 상호작용 세트: 클릭(주 동작) + 우클릭 메뉴(Customize/Refresh/Visibility/Remove) + 편집 모드("−" + 드래그) + 프로필 탭. 호버 미리보기와 조건부 표시는 다음 단계로 미룰 수 있다.

### Gaps
- Product Hunt, X(@soltwagner), Reddit r/macapps, 개요 영상 `4GB3XQaYejk`는 이번에 검색·시청하지 않았다(호출 수 제한). 거기에 없다는 뜻이 아니다.
- 호버 시 각 위젯이 보여 주는 "compact controls"의 구체 모양은 미확인.
