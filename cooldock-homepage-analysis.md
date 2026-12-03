# CoolDock 홈페이지 관찰 기록 (cooldock.app)

- **관찰일:** 2026-11-30 (UTC 13:50 전후)
- **관찰 방법:** 내장 브라우저(1440×900 데스크톱 뷰포트)로 라이브 페이지를 섹션별로 스크린샷·텍스트·DOM 확인, Firecrawl 캐시본(2026-11-29 19:36 UTC)과 비교, 하위 페이지 `/updates`, `/widgets` 확인
- **참고:** 첫 접속 때 Cloudflare **520 오류**(원본 서버 응답 없음)가 났고, 몇 분 뒤 정상 로드됨. 영상 아웃트로의 `www.dock.cool`은 `cooldock.app`으로 리다이렉트됨
- **표시 통화:** 라이브 접속 시 **유로(€)**, 캐시본은 **달러($)** — 접속 지역에 따라 통화와 결제 링크(`…-eur`)가 바뀜

---

## 1. 한눈에 보기

| 항목 | 내용 |
|---|---|
| 제품명 | **CoolDock** (영상·초기 표기는 "Cooldock") |
| 한 줄 소개 | "A useful Dock for live widgets." / "Your smart second Dock" |
| 플랫폼 | macOS **Sonoma 14.0 이상** |
| 개발/판매 | **Appit Studio** (원 개발자 **Solt Wagner**에게서 인수, 2.0.0부터 Appit Studio 릴리스) |
| 과금 | **일회성 결제, 구독 없음** (1년 라이선스 / 평생 / Forever Edition) |
| 환불 | 14일 환불 보장 |
| 다운로드 | GitHub Releases의 DMG 직링크 (`AppitStudio/cooldock-updates`) |
| 위젯 수 | 영상 속 갤러리 87개 → `/widgets` 페이지는 **"160+ live widgets"** |
| 페이지 길이 | 약 16,200px (1440px 폭 기준) |

---

## 2. 페이지 구조 (위→아래, 1440×900 기준 y좌표)

| # | 섹션 (id / class) | 위치·높이 | 핵심 |
|---|---|---|---|
| 0 | 고정 내비게이션 | 상단 중앙 플로팅 | 흰색 알약형 바: 로고 + Features · Widgets · Pricing · FAQ · Updates + **BUY 50% OFF 🚨** |
| 1 | `#cyber-monday` (`cm-hero`) | 0 / 900px | 시즌 세일 배너 (풀스크린, 검정) |
| 2 | `#hero` | 900 / 1,326px | 헤드라인 + 산 배경 영상 + 떠 있는 바위 + Dock 목업 |
| 3 | 수상 배지 | 히어로 하단 | CSS Design Awards 배지 4개 |
| 4 | `#features` | 2,226 / 1,321px | "Everything useful, one Dock away" + 기능 칩 15개 + 개요 영상 |
| 5 | 추천 후기 (`cd-featured-testimonial`) | 3,546 / 301px | 별 5개 + James Ferguson 인용 |
| 6 | `#widgets-list` | 3,847 / 2,060px | "Widgets for everything you do" — 6개 카테고리 카드 (2열) |
| 7 | 커스터마이징 (`cd-customization`) | 5,907 / 1,114px | "Make your Dock truly yours" + 데모 영상 |
| 8 | `#testimonials` | 7,021 / 1,524px | "Loved by Mac Users" — 후기 카드 |
| 9 | `#widgets` (`cd-call-to-action`) | 8,545 / 3,886px | 검정 배경에 위젯 이미지 ~70개를 깐 거대한 월(wall) + CTA |
| 10 | 스크린샷 마퀴 | 12,431 / 700px | 사용자 데스크톱 스크린샷이 가로로 흐름 |
| 11 | `#pricing` | 13,131 / 1,061px | 요금제 3장 |
| 12 | `#faq` | 14,192 / 913px | FAQ 13개 (아코디언, 2열) |
| 13 | 클로징 (`cd-closing`) | 15,105 / 351px | 런치 플랫폼 배지 + Dock 목업 반복 |
| 14 | 푸터 | 15,456 / 760px | 브랜드 칼럼 + 링크 4칼럼 |

---

## 3. 섹션별 상세

### 3-0. 내비게이션
- 화면 상단 중앙에 떠 있는 **흰색 알약형(pill) 바**, 스크롤해도 고정
- 좌측: 앱 아이콘(검정 라운드 사각형 + 흰 막대) + "CoolDock"
- 링크 5개: Features, Widgets, Pricing, FAQ(모두 앵커), Updates(별도 페이지)
- 우측 CTA: **"BUY 50% OFF 🚨"** — 배경 `rgb(31,36,201)`(≈ `#1F24C9` 로열 블루), 흰 글자, 모서리 8px
- "Skip to content" 접근성 링크 있음

### 3-1. 시즌 세일 배너 (라이브: Cyber Monday)
- 배경 `#08080B`(거의 검정), 상단에 앱 아이콘이 크게 걸쳐 있음
- 작은 대문자 "LOWEST PRICE OF THE YEAR"
- **"CYBER MONDAY"** — 굵은 와이드 폰트에 **RGB 분리(글리치) 효과**, 같은 텍스트 3겹 레이어
- 주변에 빨강/파랑/청록 **픽셀 막대가 흩어진 글리치 장식**
- 카운트다운: "ONLY **34:06:38** LEFT" — 실시간 감소, "UNTIL THE SALE ENDS ON TUESDAY, DECEMBER 1 AT 23:59 UTC"
- 가격: ~~€39.99~~ → **€19.99** (평생 1기기 가격)
- 버튼 "Get your offer now!" (파란 글로우)
- 하단 설명: "50% off lifetime licenses and forever edition. 14-day money-back guarantee."
- **캐시본(11/29)은 "Black Friday sale"** 이었음: "only 04:22:15 left until the sale ends on Sunday, November 29 at 23:59 UTC", Was $46.50 → now $23.25, 취소선·화살표는 SVG 이미지(`price-strike.svg`, `price-arrow.svg`)
- → 블랙프라이데이 종료 후 **사이버먼데이로 세일 연장**하면서 배너만 교체한 상태

### 3-2. 히어로
- 상단 라벨: " Your smart second Dock · by [AppitStudio 로고] AppitStudio" (AppitStudio 링크는 추적용 단축 URL `appit.mylnk.click`)
- **H1: "A useful Dock for live widgets."** — Inter Display, **80px / 700**, 2줄
- 본문: "CoolDock brings music, todos, events, weather, search, stats, quick actions, and more useful widgets into one beautiful live dock beside your original Mac Dock."
- CTA: "BUY 50% OFF 🚨"
- 체크 포인트 4개: One-time purchase · Live widgets · Customizable second Dock · macOS Sonoma 14.0 or later
- 배경: 안개 낀 **산맥 풍경 영상**(`hero/scene-optimized.mp4`, 자체 호스팅)
- 좌우에 **3D 바위 오브젝트**(`rock-left/right-1000.webp`)가 떠 있음 — 요금제 섹션에서도 재사용
- 중앙 **Mac 화면 목업**(메뉴바 "CoolDock 09:41") 안에 Dock 목업:
  - 시계 **10:42 Wed, Jun 17**
  - 날씨 **26° Today**, 예보 "Thu 30° / Thu 30° / Thu 30°" ← **세 칸 모두 Thu로 같음(플레이스홀더로 보임)**
  - 앱 아이콘 4개: Safari, Music, Framer, 파란 앱 1개
  - 진행률 링 **57**
  - Now Playing: **God's Plan – Drake** + 앨범아트 + 재생 컨트롤
- 대체텍스트: "A preview of CoolDock displaying time, weather, apps, progress, and music widgets beside the Mac Dock."
- 바로 아래 "Recognized for thoughtful Mac design" + **CSS Design Awards 배지 4개**: Best UI Design, Best UX Design, Best Innovation, Special Kudos (모두 cssdesignawards.com 링크). 원형 도장 모양의 흑백 배지

### 3-3. Features — "Everything useful, one Dock away"
- 서브카피: "Add live widgets, quick actions, apps, folders, search, stats, weather, calendars, reminders, and more into a beautiful second Dock beside your original Mac Dock."
- **기능 칩 15개**(테두리 있는 작은 알약, 2줄 중앙 정렬): Local first · Privacy first · Live widgets · Quick actions · Favorite apps · App folders · Events · Reminders & todos · Weather · Music · System · Search · Controls · Clipboard · Screenshots
- 아래 큰 **검정 라운드 카드 영상** (`features/overview-30fps.mp4`) — 중앙에 앱 아이콘 → 재생 시 개요 영상. "Watch the overview"는 YouTube(`4GB3XQaYejk`) 링크, 설명 "A 90-second overview…" → **앞서 분석한 1:30 영상과 같은 길이**
- 이어서 별 5개(주황) + 인용: "Amazing. Great job! I've replaced my default dock entirely already. This is the kind of dock Apple should have built!" — **James Ferguson, Design leadership** (아바타)

### 3-4. Widgets — "Widgets for everything you do"
- 서브카피: "From apps and folders to weather, music, todos, files, stats, search, and quick actions."
- 연회색 라운드 카드 **6개, 2열 그리드**. 각 카드: 제목 + 설명 + "Includes:" 목록 + 위젯 스크린샷 콜라주(검정 위젯 타일)
- 스크롤하면 **페이드인 리빌 애니메이션**(진입 전 흐리게 보임)

| 카테고리 | Includes |
|---|---|
| Apps, Files & Quick Access | Apps & Folders, Bookmarks, File Shelf, Files & Downloads, Search, App Switcher, Dropbox |
| Productivity & Daily Focus | Pomodoro, Drink Water, Calendar & Meetings, Reminders & Todos, Progress, Time Widgets, Notes, Mail |
| Mac Controls & System Tools | System Stats, Quick Toggles, Audio Controls, Clipboard, Screenshots, Voice Memo, Emoji, Weather, Photos, Now Playing |
| Creator & Utility Widgets | Color Picker, Converter(통화·단위), Bookmarks, Notes, Clipboard, Screenshots |
| Founder & Business Widgets | Revenue, Social Followers, Website Analytics, **Shopify, Resend, Dub, Dodo Payments, Polar, Plausible, DataFast** |
| Developer & Startup Widgets | **GitHub, Linear, Supabase**, Dropbox, Resend, Dub, Website Analytics |

- Founder 카드 콜라주 예시값: $12,450 / 1 284 / $8,920 / YouTube 12K / X 12K
- Developer 카드 콜라주: 1.2M, GitHub 잔디 그래프, Linear 이슈 목록 등
- 관찰: Bookmarks, Clipboard, Screenshots, Dropbox, Resend, Dub가 **여러 카테고리에 중복** 등장

### 3-5. 커스터마이징 — "Make your Dock truly yours"
- 상단에 **Background.Supply** 로고 배지(제휴 배경화면 사이트)
- 카피: "Customize every detail with beautiful wallpapers from Backgrounds.Supply, useful widgets, **multiple Dock profiles, floating layouts**, and flexible styling options."
- 큰 데모 영상(`customization/customization-30fps.mp4`) — **영상 분석 때와 같은 초원 배경화면**, 메뉴바 보임. YouTube 링크 `ia0wb7rQJ4U` ("Watch the customization overview")
- 관찰: 표기가 "Backgrounds.Supply"(본문)와 "Background.Supply"(배지), "background.supply"(푸터)로 **섞여 있음**

### 3-6. 후기 — "Loved by Mac Users"
- 서브: "Real feedback from people using CoolDock every day."
- 연회색 카드, 별 5개, 일부 카드 우상단에 **X(트위터) 로고**

| 이름 | 소속/핸들 | 요지 |
|---|---|---|
| Ben Kiesler | (아바타 없음) | 위젯이 많고 프로필 기능이 좋다 — **인용부호가 `""…""`로 두 번 들어간 오타** |
| (긴 후기) → Dave Katague | @DaveKatague | "functional, fast, sexy 세 가지를 다 갖췄다… the trifecta" |
| James Ferguson | Design leadership | 기본 Dock을 완전히 대체했다 (**Features 섹션과 중복 게재**) |
| Lazar Stojković | @LazarStojkovic | "가격을 더 받아야 한다… 다듬어지면 $50짜리 제품" (=거친 부분이 아직 있다는 뜻도 포함) |
| Грег Сидоренко | @rottencry71 | 둘 다 샀다, Structured 연동 위젯을 원함 + 본인 데스크톱 스크린샷 |
| Michael Keller | CEO, Dental Database Referencing | Dock 대체 앱 4개를 지웠고 이 회사 앱만 안정적 |

- 관찰: 마크다운 순서상 긴 "trifecta" 후기와 Dave Katague 아바타의 **귀속이 모호**함. Greg·Michael 후기는 "your apps / your docks"라고 해서 **Appit Studio의 다른 Dock 앱 후기와 섞인 것**으로 보임

### 3-7. 위젯 월 + CTA (`#widgets`)
- 약 3,900px 높이의 **검정 배경**에 위젯 스크린샷 약 **70장**을 촘촘한 그리드로 배치(시계, 날씨, 주식, 캘린더, 매출, 소셜, 시스템, 음성메모, 이모지 등)
- 끝에 앱 아이콘 + "Make your Mac Dock more useful" + 서브카피 + "BUY 50% OFF 🚨"

### 3-8. 스크린샷 마퀴
- 사용자 데스크톱 스크린샷(열대 해변 항공샷, 파스텔 그라디언트 등)이 가로로 흐르는 캐러셀. Greg의 스크린샷 재사용

### 3-9. Pricing — "One-time payment. No subscription."
- 카드 3장, **가운데 카드가 살짝 위로 올라온 강조형**. 좌우에 바위 오브젝트
- 가운데·오른쪽 카드 상단에 파란 리본 **"BLACK FRIDAY - 50% OFF"** ← 상단 배너는 Cyber Monday인데 **리본은 Black Friday 그대로**
- Lifetime Access 카드에 **1 / 2 / 3 devices 세그먼트 토글**(검정 = 선택)

| 플랜 | 라이브 (EUR) | 캐시 (USD, 11/29) | 포함 내용 |
|---|---|---|---|
| One Year License | **€14.99** | $14.99 | Mac 1대 1년 사용, 1년 업데이트. 12개월 후 만료, **자동 갱신 없음** |
| Lifetime · 1 device | ~~€39.99~~ **€19.99** (Save €20.00) | ~~$46.50~~ **$23.25** | 평생 사용, 1년 업데이트 |
| Lifetime · 2 devices | ~~€59.99~~ **€29.99** (€15.00/대) | ~~$69.99~~ **$34.99** ($17.50/대) | 〃 |
| Lifetime · 3 devices | ~~€74.99~~ **€37.49** (€12.50/대) | ~~$89.99~~ **$44.99** ($15.00/대) | 〃 |
| Forever Edition | ~~€99.99~~ **€49.99** | ~~$115.99~~ **$57.99** | Mac **최대 5대**, **평생 업데이트**, 향후 모든 버전 |

- 공통: "Tax might apply", 14-day money-back guarantee
- 버튼: One Year는 **검정 버튼**, 나머지는 **파란 버튼** (화살표 →)
- 각주: "Lifetime Access includes one year of updates, and your version keeps working forever. Forever Edition includes all future updates for life. The One Year License expires after 12 months and does not renew automatically."
- 결제 링크: `/privacy/checkout/{one-year|one-device|two-devices|three-devices|forever}[-eur]?prefilled_promo_code=BLACK2026FRIDAY50` — **프로모 코드가 URL에 미리 들어감**, 경로가 `/privacy/` 아래인 점이 특이
- 관찰: 기기 수가 늘수록 대당 단가 하락(1→3대: €19.99 → €12.50). 같은 숫자로 보면 USD 정가가 EUR 정가보다 높게 책정됨

### 3-10. FAQ (13문항, 2열 아코디언, "+" 아이콘)
1. **What is CoolDock?** — 라이브 위젯·퀵액션·앱·폴더를 담는 Mac용 두 번째 Dock
2. **Does CoolDock replace my original Mac Dock?** — **No**, 기존 Dock 옆에서 동작
3. **What can I add?** — 음악, 날씨, 캘린더, 미리알림, 시스템 통계, 검색, 퀵토글, 파일, 다운로드, 노트, 메일 등
4. **Favorite apps and folders?** — 앱 고정, 폴더로 정리, 즐겨찾는 폴더 추가 가능
5. **Supported macOS?** — Sonoma 14.0 이상
6. **Is it private?** — 네이티브 앱, 로컬 위젯은 Mac 안에서 동작, 연결형 위젯은 해당 기능에 필요한 접근만 사용
7. **License transfer?** — 가능. Appit Studio 고객 포털 → Licenses에서 구 Mac 비활성화 후 같은 키로 새 Mac 활성화. 1기기 라이선스 = 동시 1대
8. **One-time purchase?** — 모든 플랜 일회성, 구독·자동갱신 없음
9. **Permissions?** — Calendar, Reminders, Contacts, Photos, Microphone, Accessibility, Automation 등을 **필요한 기능을 쓸 때만** 요청
10. **Customize?** — 위젯, 앱, 폴더, 레이아웃, 크기, 외형
11. **Multiple displays?** — 외부 디스플레이 포함 지원
12. **Original Dock hidden?** — 가능, macOS Dock 자동 숨김과 함께 사용 가능
13. **More widgets?** — 로드맵과 사용자 요청에 따라 추가 → "See the roadmap" (`/roadmap`)

- 관찰: FAQ 2는 "대체하지 않는다"인데, `/updates`에는 **"Replace the macOS Dock", "Hide macOS Dock", "Swap at the Bottom"** 모드가 있고 후기도 "기본 Dock을 대체했다"고 함 → 실제로는 **옆에 두기와 대체하기 둘 다 가능**한데 FAQ가 낡은 설명

### 3-11. 클로징 & 런치 배지
- 런치 플랫폼 배지 7종(마퀴로 2회 반복): ScrollLaunch, TinyShelf, Startup Fame, **Uneed #1 Product of the Week**, TinyLaunch, Scout Forge, MacNative
- Dock 목업(히어로와 같은 내용) 반복

### 3-12. 푸터
- 브랜드 칼럼: 로고 + "Your smart second Dock" + 소개문 + "BUY 50% OFF 🚨" + "© 2026 CoolDock - All rights reserved" + "Built with 🧡 by AppitStudio"
- **Quick Links:** Manage Licenses(services.appitstudio.com 포털), **Download**(GitHub DMG 직링크), Share feedback, Reviews, Roadmap, Privacy policy, Terms of service, Privacy choices
- **Resources:** Docs, Widgets, Guides, Updates, CoolDock on Awwwards
- **Our Apps:** DockFlow, ExtraDock, ExtraBar, Shiori, Bundle — **같은 회사의 Dock·메뉴바 앱 라인업**
- **Partners:** Affiliate program, background.supply, LnkFlow
- **Get in touch:** Support, Partnerships (appitstudio.com 이메일)
- 맨 아래 대형 "CoolDock" 워드마크

---

## 4. 디자인 시스템 관찰

| 요소 | 값 |
|---|---|
| 페이지 배경 | `rgb(237,236,235)` (≈ `#EDECEB`, 따뜻한 연회색) |
| 세일 배너 배경 | `rgb(8,8,11)` (≈ `#08080B`) |
| 주 강조색 (CTA) | `rgb(31,36,201)` (≈ `#1F24C9`, 로열 블루), 흰 글자, radius 8px |
| 본문·헤딩 폰트 | **Inter Display** (폴백 -apple-system / SF Pro) |
| H1 | 80px / weight 700 |
| 세일 배너 폰트 | BF Encode Sans Condensed, CM Unbounded, BF Codec Pro (와이드·콘덴스드 디스플레이체) |
| 카드 | 연회색 대형 라운드 카드(밝은 섹션), 검정 위젯 타일(앱 UI 재현) |
| 별점 | 주황색 별 5개 |
| 모션 | 히어로 배경 영상, 스크롤 페이드인, 배지·스크린샷 마퀴, 실시간 카운트다운, 글리치 장식 |
| 3D 요소 | 떠 있는 바위(히어로·요금제) |
| 미디어 | 자체 호스팅 MP4 3개(`assets.appitstudio.com`), WebP 이미지, YouTube 링크 2개 |
| 톤 | 밝은 회색 + 검정 앱 UI 대비, Apple 스타일 미니멀 + 세일 구간만 강한 글리치 |

---

## 5. 메타데이터 / SEO

- `<title>`: **CoolDock — Smart Second Dock with Live Widgets for Mac**
- description: "CoolDock adds a beautiful second Dock to your Mac with live widgets for music, todos, calendar events, weather, search, system stats, quick actions, and more."
- OG 이미지 1200×630 WebP, Twitter `summary_large_image`, `robots: index, follow, max-image-preview:large`, `og:locale en_US`
- `toolfolio-verify` 메타 태그(디렉터리 사이트 소유 인증)
- `/widgets`는 **SEO 랜딩 페이지 묶음**: "Clock App for Mac", "Pomodoro Timer App for Mac" 등 키워드형 하위 페이지

---

## 6. 하위 페이지에서 확인한 사실

### `/updates` (변경 로그) — 버전 번호는 이미지 파일명 기준
- **소유권 이전:** 원 개발자 **Solt Wagner** → **Appit Studio** 인수. 1.9.4가 브리지, **2.0.0이 첫 Appit Studio 릴리스**. 기존 라이선스 유효, **텔레메트리·사용 분석 없음**, 데이터는 Mac에 저장
- **v1.x (Solt Wagner 시절):** 출시 → 1.2(GitHub, Resend, Shopify, Linear, Dropbox, Dub, Supabase, Plausible, Dodo Payments 위젯) → 1.3(멀티 Dock 프로필, Liquid Glass 스타일) → 이후 Wallpaper 위젯, 구분선, 실행 중 앱 표시, 커스텀 폴더 → 1.6(Claude, Crypto, Todo, Zoom Meetings 위젯, 윈도우 매니저) → 네이티브 우클릭 메뉴, 폴더 색상, Habit Tracker, 시스템 온도
- **2.0.x:** Keychain 프롬프트 감소, 암호화 로컬 파일 저장 옵션, Screens 창(한 디스플레이/선택/전체), 고정 레이아웃 6개 위치, 위치 서비스 없이 도시 지정 날씨, AI 사용량 위젯(Cursor, Antigravity, GLM, Grok, OpenCode, Copilot, Gemini API, Perplexity), 로컬 진단 내보내기
- **2.1.0:** **AI Assistant — Claude, Codex, Cursor, VS Code 등 MCP 클라이언트가 CoolDock 설정을 읽고 바꿀 수 있음**(기본 읽기 전용), 기분·날씨별 배경화면 요청, Hide on Window Hover, 드래그 재배치, 디스플레이별 독립 Dock
- **2.2.x(최신):** 브라우저 프로필별 새 창, 프로필 내보내기·가져오기, 백업 미리보기, Todoist·Fantastical 연동, **화면 공유·녹화에서 Dock 숨기기**, 폴더 색상, 유휴 전력 감소, **AI Usage Overview**(AI 제공사 1–4개를 한 타일에), **Home Assistant 위젯**, **Custom GIF 위젯**, File Shelf Quick Look
- 표기 변화: 초기 "Cooldock" → 현재 "CoolDock"

### `/widgets`
- 카테고리별 SEO 가이드 진입점. **"160+ live widgets"** 문구 (영상 속 갤러리 87개보다 크게 늘어남)

---

## 7. 눈에 띈 불일치·오류

1. 상단 배너는 **Cyber Monday**인데 요금 카드 리본과 프로모 코드는 **"BLACK FRIDAY" / `BLACK2026FRIDAY50`** 그대로
2. 히어로 Dock 목업 날씨 예보가 **"Thu 30°"만 3번 반복**
3. Ben Kiesler 후기 인용부호 **`""…""` 이중 표기**
4. James Ferguson 후기 **두 곳에 중복** 게재, 일부 후기가 다른 앱(같은 회사 Dock 앱) 후기로 보임
5. FAQ "기존 Dock을 대체하지 않는다" ↔ 업데이트 로그의 **Replace / Hide macOS Dock 모드**
6. "Backgrounds.Supply" / "Background.Supply" / "background.supply" 표기 혼용
7. 결제 경로가 `/privacy/checkout/…`
8. 첫 접속 시 Cloudflare 520 — 세일 기간 트래픽에 원본 서버가 불안정했을 가능성

---

## 8. 영상 분석과 교차 확인

| 영상에서 본 것 | 홈페이지 확인 |
|---|---|
| 업로더 Solt Wagner | 원 개발자. 현재는 Appit Studio가 인수·운영 |
| 아웃트로 `www.dock.cool` | `cooldock.app`으로 리다이렉트 |
| 90초 영상 | "A 90-second overview" (YouTube `4GB3XQaYejk`) |
| 갤러리 87개 위젯 | 현재 "160+" |
| 초원 배경화면 | 커스터마이징 섹션 데모 영상에 같은 배경 |
| Claude Usage, Cursor Usage, DataFast, Polar, Stripe | Founder/Developer 카테고리 + AI 사용량 위젯으로 확장 |
| Drink Water, Pomodoro 설정 팝오버 | Productivity & Daily Focus 카테고리 |
| 기본 Dock과 번갈아 나타남 | 업데이트 로그의 Swap at the Bottom / Above macOS Dock / Replace 모드 |
| 가격 정보 없음 | 일회성: €14.99(1년) / €19.99~(평생, 세일가) / €49.99(Forever, 세일가) |
