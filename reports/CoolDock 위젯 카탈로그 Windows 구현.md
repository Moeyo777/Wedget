# CoolDock 134개 위젯 중 77개를 Windows로 옮긴다

CoolDock 시연 영상의 위젯 갤러리(v1.x 후반 빌드)에 실린 **134개 위젯은 19개 분류로 이름까지 모두 확인된다**. 영상 갤러리 배지 "134"와 분류별 합계가 정확히 맞는다 ([VID](https://www.youtube.com/watch?v=ia0wb7rQJ4U); [위젯 문서](https://cooldock.app/docs/widgets)). 현재 사이트는 "160+ live widgets"를 내세운다. 하지만 영상 이후 추가된 약 26개 이상(AI 사용량, Todoist, Home Assistant 등)은 문서와 변경 로그에 이름만 나온다. 이름 단위로 전부 열거한 공개 자료는 없다 ([변경 로그](https://cooldock.app/updates)). 134개를 Windows 11의 패키지 없는(unpackaged) Rust/Win32/WinRT 앱, 계정 없음, 허용 호스트 `api.open-meteo.com` 하나라는 조건에 대 보면 결과는 이렇다. **77개는 노트에서 확인한 문서화 API나 앱 자체 저장소로 복제할 수 있다.** 다만 이 중 11개(Calendar 일정 7종, Reminders 3종, Notes)는 시스템 데이터를 읽는 대신 앱 자체 목록으로 대체한 것이다. Apps 목록 열거, World Clock 시간대 DB, Recent Screenshots 폴더 ID, Snipping Tool 오버레이 같은 일부 조각은 아직 검증되지 않았다. 11개는 로컬로 가능해 보이지만 API를 조사하지 않았다. **32개는 외부 계정·API 토큰이 필요**하고, 3개(Crypto)는 새 네트워크 호스트가 필요하다. **8개는 영구 시스템 설정 변경, 마이크, 비문서 API 때문에 사용자 승인이 필요**하다. 3개(AirDrop, Mail Unread, Latest Mail)는 현재 구현할 수 없거나 보류다. 결정적인 경계는 두 가지다. 첫째, 상태를 **읽는** 위젯은 거의 다 문서화된 API 한 줄로 끝나지만 **바꾸는** 버튼(볼륨, 밝기, Wi-Fi/Bluetooth, 야간 조명, 다크 모드, 마이크)은 승인 대상이 된다. 둘째, 날씨 8종과 일출·일몰은 Open-Meteo 요청 한 번으로 채워지지만 도시 이름 검색과 환율은 새 호스트를 부른다.

## 갤러리 134개는 확정, "160+"는 이름만 흩어져 있다

이 보고서의 위젯 목록은 공식 시연 영상의 위젯 브라우저 장면(0:04–0:23, "All Widgets 134")에서 카드 이름을 읽어 낸 것이다. 분류 순서는 Apps, Folders, Social, Finance, Commerce, Stocks, Crypto, Analytics, Clocks, Calendar, Reminders, Tasks, Phone, Media, Photos, System, Weather, Mail, Notes이다 ([VID](https://www.youtube.com/watch?v=ia0wb7rQJ4U)). **영상 빌드의 버전은 확실하지 않다.** 변경 로그의 v1.3 항목이 이 영상을 링크한다. 그런데 v1.6에서 추가된 Claude·Crypto 위젯이 영상 갤러리에 이미 나오므로 "v1.x 후반"으로만 본다 ([변경 로그](https://cooldock.app/updates)). 현재 문서에는 **AI** 분류가 새로 생겼다. 영상에서 Analytics 안에 있던 Claude Usage·Cursor Usage는 그쪽으로 옮겨졌다 ([위젯 문서](https://cooldock.app/docs/widgets)). 갤러리에 조건부로만 뜨는 카드도 있다. Battery는 내장 배터리가 있는 Mac에서, AirPods·Apple Watch는 연결 중일 때, App Volume은 앱별 오디오 제어를 지원하는 Mac에서만 보인다 ([위젯 문서](https://cooldock.app/docs/widgets)).

**타일 폭은 갤러리 카드의 가로÷세로 비율을 눈으로 잰 값이며 오차는 ±20%다.** 영상 속 실제 Dock 기준점(링 1×, 디지털 시계 ≈1.45×, Now Playing ≈3.8×)과 비교하면 갤러리 카드가 5–15% 더 넓게 나온다. 그래서 버킷 규칙을 이렇게 정했다. 비율 ≤1.3은 **1×**, 1.4–1.7은 **1.45×**, 1.8–2.4는 **2×**, 2.5–3.3은 **~3×**, 3.4 이상은 **3.8×**, 4.2 이상은 **≥3.8×**다. 시계 페이지가 "Resize them"이라고 하므로 실제 폭은 사용자가 바꿀 수 있다 ([시계 페이지](https://cooldock.app/widgets/clock-app-for-mac)). 상호작용은 세 단계다. 클릭은 주 동작이나 미니 창, 호버는 라벨·간단 제어·미리보기, 우클릭은 Customize·Refresh·Visibility·Remove를 연다. 편집 중에는 칸마다 빨간 "−"가 붙는다 ([위젯 문서](https://cooldock.app/docs/widgets); [사용자화 문서](https://cooldock.app/docs/customizingwidgets)).

CoolDock 쪽 데이터 출처 표기(L=로컬 시스템, P=로컬 앱·macOS 권한, N=공개 인터넷, A=계정/API)는 대부분 조사자의 분류다. 권한 문서와 연동 문서가 직접 뒷받침하는 것은 Calendar·Reminders·Contacts·Photos·Location·Microphone·Mail/Notes Automation 권한 위젯과 연결형 위젯 목록뿐이다 ([권한 문서](https://cooldock.app/docs/permissions); [연동 문서](https://cooldock.app/docs/integrations)). 눈여겨볼 점이 있다. CoolDock의 Mail·Notes 위젯은 계정에 로그인하지 않는다. **실행 중인 Mail/Notes 앱을 Automation으로 읽고 데이터는 로컬에 머문다.** 날씨·주식·암호화폐·환율의 제공처는 어디에도 공개되어 있지 않다 ([권한 문서](https://cooldock.app/docs/permissions)). 따라서 아래 표의 Open-Meteo는 CoolDock이 쓰는 것이 아니다. **Windows 이식판의 대체 출처**다.

## 134개 위젯 전체 카탈로그와 Windows 구현 분류표

Windows 분류 코드는 다음과 같다. **복제** = 노트에서 확인한 문서화 API나 앱 자체 저장소로 계정 없이 구현 가능. **복제?** = 로컬로 가능해 보이지만 이번 노트에서 Windows API를 조사하지 않음(괄호 속 API는 *후보, 미검증*). **계정** = 외부 계정이나 API 키 필요. **새 호스트** = `api.open-meteo.com` 밖의 네트워크 호스트 필요. **승인** = 영구 시스템 설정 변경, 마이크 사용, 비문서 API 중 하나에 해당해 출시 전 사용자 승인 필요. **불가** = 현재 조건에서 구현 불가 또는 보류. 한 위젯에 여러 성격이 섞이면 주 분류 뒤에 부가 조건을 적었다. 버튼 열에서 "(추정)"은 아이콘을 보고 해석한 것이고 문서 근거가 없다.

### Apps·Folders·Social·Finance·Commerce (28개)

Apps·Folders 정의는 [위젯 문서](https://cooldock.app/docs/widgets), 카드 모양은 [VID 0:04–0:08](https://www.youtube.com/watch?v=ia0wb7rQJ4U), 연결형 위젯 목록은 [연동 문서](https://cooldock.app/docs/integrations)를 따른다.

| 위젯 | 분류 | 표시 / 버튼 | 폭 | CoolDock 출처 | Windows 분류 | Windows API |
|---|---|---|---|---|---|---|
| Applications, Safari, Mail, Messages, Notes, Calendar, Music, Photos, Finder, More Apps (10) | Apps | 앱 아이콘 / 클릭 = 앱 실행, 앱은 호버 시 창 미리보기 | 1× | L | 복제 | `ShellExecuteW`로 대응 앱 실행. 설치 앱 목록 열거와 창 미리보기는 노트 미조사 |
| Applications, Downloads, Documents, Desktop, Pictures, Movies, Music, Home, More Folders (9) | Folders | 폴더 아이콘 / 클릭 = Dock 안 갤러리 | 1× | L(사용자가 고른 폴더만) | 복제 | `SHGetKnownFolderPath(FOLDERID_*)` + 디렉터리 열거. 미리보기 갤러리 UI는 자체 구현 |
| X, TikTok, YouTube (3) | Social | "12K followers" | 2× | A | 계정 | — |
| Polar, Stripe, Dodo Payments (3) | Finance | "$12,450 net revenue · last 30 days" | 2× | A | 계정 | — |
| Shopify Revenue, Shopify Overview, Shopify Trend (3) | Commerce | 오늘 매출·증감 % / Sales·Orders·AVG / 7일 선 그래프 | 3.8× | A | 계정 | — |

### Stocks·Crypto·Analytics (20개)

Stock 3종은 Stocks, Crypto 3종은 Crypto, 나머지 14개는 Analytics 분류다. 카드 모양은 [VID 0:08–0:10](https://www.youtube.com/watch?v=ia0wb7rQJ4U)에서 확인했다. 심볼 선택 패널은 [위젯 문서](https://cooldock.app/docs/widgets)에 나온다.

| 위젯 | 표시 / 버튼 | 폭 | CoolDock 출처 | Windows 분류 | Windows API·출처 |
|---|---|---|---|---|---|
| Stock | AAPL 295.95, +3.29 (+1.12%) | ~3× | N(제공처 미공개) | 계정 + 새 호스트 | 키 없는 합법적 시세 출처를 찾지 못함. 보류 권장 |
| Stock Chart | 티커·가격·%·스파크라인 | 2× | N | 계정 + 새 호스트 | 위와 같음 |
| Stock Watchlist | AAPL/MSFT/NVDA 3줄 | 3.8× | N | 계정 + 새 호스트 | 위와 같음 |
| Crypto | BTC 97,245 +1,842 | ~3× | N | 새 호스트 | 제공처 노트 미조사 |
| Crypto Chart | 시세 + 그래프 | ~3× | N | 새 호스트 | 제공처 노트 미조사 |
| Crypto Watchlist | BTC/ETH/SOL | 3.8× | N | 새 호스트 | 제공처 노트 미조사 |
| DataFast / DataFast Chart | 7일 방문자 / + 그래프 | 2× / 3.8× | A | 계정 | — |
| Plausible / Plausible Chart | 7일 방문자 / + 그래프 | 2× / 3.8× | A | 계정 | — |
| Claude Usage | 7일 토큰·US$ | 2× | A(현재 AI 분류) | 계정 | — |
| Cursor Usage | US$ 지출·요청·토큰 | ~3× | A(현재 AI 분류) | 계정 | — |
| Supabase / Supabase Overview | 24h REST 호출 / Disk %·REST·Auth | 2× / ~3× | A | 계정 | — |
| GitHub / GitHub Overview | 안 읽은 알림 / Unread·PRs·Stars | 2× / ~3× | A | 계정 | — |
| GitHub Contributions | 오늘·주간·streak + 잔디 히트맵 | 2× | A | 계정 | 로컬 습관 히트맵으로 모양만 재사용 가능(아래 참조) |
| Resend / Resend Overview | 오늘 발송 수 / Sent·Delivered %·This month | 2× / ~3× | A | 계정 | — |
| Dub Analytics | Clicks·Leads·Sales (7D) | ~3× | A | 계정 | — |

AI 사용량 위젯은 우클릭에서 Percentage(Used/Remaining)와 Click Action(Refresh 또는 앱·사이트 열기)을 고를 수 있다 ([사용자화 문서](https://cooldock.app/docs/customizingwidgets)). 변경 로그에는 Claude·Cursor 위젯의 반복 Keychain 프롬프트를 고친 기록이 있다. 이로 보아 이 두 위젯은 그 앱이 Mac에 저장한 자격 증명을 읽는 것으로 추정된다 ([변경 로그](https://cooldock.app/updates)). 어느 경우든 외부 계정이 전제다.

### Clocks (16개) — 전부 로컬 시계 계산

Clocks 분류 정의는 [위젯 문서](https://cooldock.app/docs/widgets), 카드는 [VID 0:11–0:12](https://www.youtube.com/watch?v=ia0wb7rQJ4U)에서 확인했다. 뽀모도로 버튼은 [뽀모도로 페이지](https://cooldock.app/widgets/pomodoro-timer-app-for-mac), Today 날씨는 [권한 문서](https://cooldock.app/docs/permissions)가 근거다.

| 위젯 | 표시 / 버튼 | 폭 | CoolDock 출처 | Windows 분류 | Windows API |
|---|---|---|---|---|---|
| Time | "12:34" | 1.45× | L | 복제 | 시스템 시각 |
| Time + Seconds | "12:34:56" | 2× | L | 복제 | 시스템 시각, 초 경계 틱 |
| Stopwatch | "0:00.0" + ▶ (실행 중에는 리셋/재생, 추정) | ~3× | L | 복제 | 단조 시계 `std::time::Instant`, 약 10 Hz 재그리기 |
| Timer | "5:00" + ▶, 하단 진행선 (실행 중에는 취소/일시정지, 추정) | 2× | L | 복제 | 절대 목표 시각 저장 + 종료 시 토스트 |
| Pomodoro | "Focus 2/4 18:42" + ⏭ + ⏸ — 일시정지·건너뛰기·초기화 (문서) | ~3× | L | 복제 | 상태 기계 Focus→Short→…→Long, 단계 종료 시각 저장 + 토스트 |
| Posture | "Seated 2/4 18:42" + ⏭ + ⏸ | ~3× | L | 복제 | Pomodoro와 같은 상태 기계 |
| Time & Date | "12:34 Sun 14 Jun" | 1.45× | L | 복제 | 시스템 시각 |
| Flip Clock | 플립 숫자 1 2 3 4 | ~3× | L | 복제 | 바뀐 자리만 애니메이션 |
| World Clock | New York/London/Tokyo + 시차 | ~3× | L | 복제 | 시간대 변환(시간대 DB 선택은 노트 미조사) |
| World Time | "10:54 New York −6h" | 2× | L | 복제 | 위와 같음 |
| Today | "Jun 24, Saturday 14:32 ☁ 21°" | 2× | L + 위치 날씨 | 복제(기존 호스트) | 시각 + Open-Meteo `current` |
| Date | "Sunday June 14" | 1.45× | L | 복제 | 시스템 날짜 |
| Day Number | "14 Jun" | 1× | L | 복제 | 시스템 날짜 |
| Analog Minimal / Analog Classic / Analog Classic Dark | 숫자 없는 바늘 / 흰 문자판·빨간 초침 / 검은 문자판 | 1× | L | 복제 | 시스템 시각 + 자체 렌더링 |

### Calendar·Reminders·Tasks·Phone (17개)

카드는 [VID 0:12–0:15](https://www.youtube.com/watch?v=ia0wb7rQJ4U), 권한 출처는 [권한 문서](https://cooldock.app/docs/permissions)를 따른다. Windows 쪽 일정 데이터는 아래 "로컬 저장소" 절의 이유로 앱 자체 목록이나 .ics 가져오기로 대체한다.

| 위젯 | 분류 | 표시 / 버튼 | 폭 | CoolDock 출처 | Windows 분류 | Windows API·출처 |
|---|---|---|---|---|---|---|
| Today | Calendar | 오늘 일정 2개 | 3.8× | P(Calendar) | 복제 | 앱 자체 일정 목록 / .ics 가져오기 |
| Next Event | Calendar | "Today · 17:30 Team standup" | 3.8× | P | 복제 | 위와 같음 |
| Next 3 Events | Calendar | 일정 3줄 | ~3× | P | 복제 | 위와 같음 |
| Today Agenda | Calendar | 큰 날짜 + 시간대 + "+3" | 3.8× | P | 복제 | 위와 같음 |
| Week | Calendar | 7일 띠, 오늘 파란 원, 일정 점 | ~3× | P | 복제 | 날짜 계산 + 자체 목록 |
| 7 Days | Calendar | "July ☁21°" + 7일 | 3.8× | P + Location | 복제(기존 호스트) | 자체 목록 + Open-Meteo `daily` |
| Month Progress | Calendar | 점 격자 "July 2026 3%" | 2× | P(분류상) | 복제 | 순수 시계 계산 |
| Day Progress | Calendar | 점 격자 "July 1 70%" | 2× | P(분류상) | 복제 | 순수 시계 계산 |
| Year Progress | Calendar | 점 격자 "2026 52%" | 2× | P(분류상) | 복제 | 순수 시계 계산 |
| Next Meeting | Calendar | "Product Sync 10:30–11:15 8m" + 비디오 버튼(회의 참가, 추정) | 3.8× | P | 복제 | 자체 목록 + `ShellExecuteW`로 회의 https 링크 열기 |
| Meeting Center | Calendar | 회의·남은 시간 + 마이크·카메라·비디오 버튼 3개(각각 음소거·카메라 끄기·참가, 추정) | ≥3.8× | P | **승인** | 회의 앱 제어는 노트 미조사. 시스템 마이크 음소거는 마이크 상태 변경 |
| Next Reminder | Reminders | "Today · 18:54 Send invoice" | 3.8× | P(Reminders) | 복제 | 자체 미리알림 목록 + 토스트 |
| Due Today | Reminders | 체크 원 3줄, "Overdue" | ~3× | P | 복제 | 위와 같음 |
| Reminders Agenda | Reminders | "1 Overdue" + 목록별 항목 | 3.8× | P | 복제 | 위와 같음 |
| Linear | Tasks | 이슈 1건 + 상태 | 3.8× | A | 계정 | — |
| Linear Tasks | Tasks | "3 active · 1 overdue" + 3줄 | ≥3.8× | A | 계정 | — |
| Quick Contacts | Phone | 이니셜 원 A·S·J | 2× | P(Contacts) | 복제? | 앱 자체 연락처 목록. Windows 연락처 저장소와 통화 동작은 노트 미조사 |

### Media·Photos (5개)

Now Playing 3종은 Media, Recent Photo·Wallpaper는 Photos 분류다. 카드는 [VID 0:15–0:16](https://www.youtube.com/watch?v=ia0wb7rQJ4U)에서 확인했다. Now Playing의 전송 제어가 실제 재생 중인 플레이어로 간다는 점은 [변경 로그](https://cooldock.app/updates)에 나온다.

| 위젯 | 표시 / 버튼 | 폭 | CoolDock 출처 | Windows 분류 | Windows API |
|---|---|---|---|---|---|
| Now Playing | 앨범아트·제목·아티스트·진행 막대 + ⏮ ▶ ⏭ | 3.8× | L(권한 불필요) | 복제? | 노트 미조사 (후보: WinRT `GlobalSystemMediaTransportControlsSessionManager`, 미검증) |
| Now Playing Mini | 재생/일시정지 원 버튼 | 1× | L | 복제? | 위와 같음 |
| Now Playing Bar | 제목 + ⏸ ⏭ + 진행 막대 | ≥3.8× | L | 복제? | 위와 같음 |
| Recent Photo | 최근 사진 1장 | 1× | P(Photos Library) | 복제 | `SHGetKnownFolderPath(FOLDERID_Pictures)` 최신 파일 |
| Wallpaper | 배경화면 고르기 | 1× | L | **승인** | 배경화면 변경은 영구 개인 설정 변경. API는 노트 미조사 |

### System (34개)

System 분류 정의는 [위젯 문서](https://cooldock.app/docs/widgets), 카드는 [VID 0:16–0:19](https://www.youtube.com/watch?v=ia0wb7rQJ4U), CoolDock 권한은 [권한 문서](https://cooldock.app/docs/permissions)를 따른다.

| 위젯 | 표시 / 버튼 | 폭 | CoolDock 출처 | Windows 분류 | Windows API |
|---|---|---|---|---|---|
| Drink Water | 물결 채움 "18:42 Every 30 min" | 2× | L(알림) | 복제 | 간격 타이머 + AUMID 토스트 |
| Battery | 초록 링 + ⚡ "78" | 1× | L | 복제 | `GetSystemPowerStatus`, `RegisterPowerSettingNotification` |
| CPU | 링 "34" | 1× | L | 복제 | `GetSystemTimes` 델타 |
| RAM | 링 "61" | 1× | L | 복제 | `GlobalMemoryStatusEx.dwMemoryLoad` |
| CPU Chart | "CPU 34%" + 선 그래프 | 2× | L | 복제 | `GetSystemTimes` + 링 버퍼 |
| RAM Chart | "RAM 61%" + 그래프 | 2× | L | 복제 | `GlobalMemoryStatusEx` + 링 버퍼 |
| CPU + RAM Chart | 두 선 | ~3× | L | 복제 | 위 둘 조합 |
| Top Apps | 앱별 CPU %·메모리 | 3.8× | L | 복제? | 노트 미조사 (프로세스별 통계) |
| Network | ↓4.2 MB/s ↑312 KB/s | 1.45× | L | 복제 | `GetIfTable2`/`GetIfEntry2` 옥텟 델타 + `GetBestInterfaceEx` |
| Download | ↓ 속도 | 1× | L | 복제 | 위와 같음 |
| Upload | ↑ 속도 | 1× | L | 복제 | 위와 같음 |
| Network Chart | ↓/↑ 두 선 | ~3× | L | 복제 | 위와 같음 |
| Storage | 주황 링 "128"(단위 미확인) | 1× | L | 복제? | 노트 미조사 (후보: `GetDiskFreeSpaceExW`, 미검증) |
| Audio Output | 볼륨 슬라이더 58% + AirPods·Display 버튼(출력 장치 전환, 추정) | 3.8× | L | **승인** | 읽기: `IAudioEndpointVolume`, `PKEY_Device_FriendlyName`. 쓰기: `SetMasterVolumeLevelScalar`(영구). 장치 전환은 비문서 `IPolicyConfig`, 대안 `ms-settings:sound` |
| App Volume | 음파 아이콘 버튼 | 1× | L | **승인** | 앱별 볼륨 API 노트 미조사, 볼륨 변경 |
| Mic Mute | 초록 링 + 마이크 | 1× | P(Microphone) | **승인** | 레벨은 `IAudioMeterInformation`(eCapture). 음소거 쓰기 API는 노트 미조사 |
| Clipboard | "Copied text preview…" | 2× | L(Clipboard History) | 복제? | 쓰기 `SetClipboardData(CF_UNICODETEXT)`. 기록 수집 API는 노트 미조사 |
| Recent Screenshots | 스크린샷 아이콘 | 1× | L | 복제 | 스크린샷 폴더의 최신 파일(KnownFolder 방식, 폴더 ID는 미검증) |
| Screenshot Capture | 버튼 3개(창/영역/전체 또는 녹화, 추정) | 2× | P(Screen Recording) | 복제 | `ms-screenclip://capture/image?rectangle`(또는 `freeform`, `window`), `capture/video`. 결과 회수는 불가 |
| Recent Files | history 아이콘 | 1× | L | 복제 | `FOLDERID_Recent` .lnk + `IShellLinkW` |
| Downloads | ↓ 원 아이콘 | 1× | L | 복제 | `FOLDERID_Downloads` 최신 파일, `.crdownload/.part/.tmp` 제외 |
| Trash | 휴지통 | 1× | L / Finder Automation | **승인** | 휴지통 API 노트 미조사. 비우기는 영구 삭제 |
| AirDrop | AirDrop 아이콘 | 1× | L | 불가 | Windows 대응 기능 노트 미조사 |
| File Shelf | 선반 아이콘, Space로 Quick Look | 1× | L | 복제? | 드래그 앤 드롭 보관함. 노트 미조사 |
| Dropbox | Dropbox 아이콘 | 1× | A | 계정 | — |
| Dub Shortener | Dub 아이콘 | 1× | A | 계정 | — |
| Search | "Search web…" + → | 3.8× | 웹 검색 | 복제 | `ShellExecuteW("https://…?q=<인코딩>")`로 기본 브라우저에 넘김 |
| Finder Search | "Find files…" + → | ~3× | L | 복제 | `search-ms:query=…` (탐색기 검색 창) |
| App Switcher | 2×2 격자 아이콘 | 1× | L + Accessibility | 복제? | 창 열거·전환 노트 미조사 |
| Quick Toggles | Wi-Fi·Bluetooth·밝기·야간 원 4개 | ~3× | L / Bluetooth 권한 | **승인** | `Radio.SetStateAsync`, WMI `WmiSetBrightness`/DDC-CI, 야간 조명은 비문서 CloudStore(대안 `ms-settings:nightlight`) |
| Emoji | 이모지 격자 + "+" | 2× | L | 복제 | 자체 격자 → `SetClipboardData`. 보조로 `SendInput` Win+. |
| Voice Memo | "0:14" + 파형 + ⏸ + ■ | ~3× | P(Microphone) | **승인** | 캡처 스트림(`IAudioClient` 공유 모드) = 실제 녹음. 파일 저장은 노트 미조사 |
| Converter | "12,345 ↔ 7,672" km⇅mi, 통화 모드 | ~3× | L(단위) / N(통화) | 복제 / 통화는 새 호스트 | 단위는 로컬 계산. 통화는 Frankfurter 또는 ECB |
| Color Picker | 색 견본 3개 + 스포이트 | 1× | P(Screen Recording) | 복제? | 화면 픽셀 읽기 노트 미조사 |

### Weather·Mail·Notes (14개)

카드는 [VID 0:19–0:23](https://www.youtube.com/watch?v=ia0wb7rQJ4U)에서 확인했다. 수동 도시 선택은 [권한 문서](https://cooldock.app/docs/permissions)와 [변경 로그 v2.0.3](https://cooldock.app/updates), Mail/Gmail 구분은 [연동 문서](https://cooldock.app/docs/integrations)를 따른다.

| 위젯 | 분류 | 표시 / 버튼 | 폭 | CoolDock 출처 | Windows 분류 | Windows API·출처 |
|---|---|---|---|---|---|---|
| Weather | Weather | "☁ 21°", 클릭 = 장소 변경 | 1.45× | N + Location/수동 도시 | 복제(기존 호스트) | Open-Meteo `current` + WMO 코드 아이콘 |
| Weather Details | Weather | 장소·18 km/h·0 mm·21° | 3.8× | N | 복제(기존 호스트) | `current`의 wind_speed_10m·precipitation |
| Weather Forecast | Weather | Today/Tomorrow/Tue/Wed | ~3× | N | 복제(기존 호스트) | `daily` 4일 |
| Today & Forecast | Weather | 큰 "21° Today" + 3일 | ~3× | N | 복제(기존 호스트) | `current` + `daily` |
| Weather Status | Weather | 큰 비 구름 "Rain, 21°" | 1.45× | N | 복제(기존 호스트) | `weather_code` + `is_day` |
| Hourly | Weather | Now, 17 … 22시 | ≥3.8× | N | 복제(기존 호스트) | `hourly` + `forecast_hours=9`에서 첫 칸 제외 |
| Wind | Weather | 나침반 + "18 km/h SW, Gusts 28" | ~3× | N | 복제(기존 호스트) | `wind_speed_10m`·`wind_direction_10m`·`wind_gusts_10m` |
| Sunrise & Sunset | Weather | 해 궤적 곡선 "6:12 / 20:18" | 3.8× | N | 복제(기존 호스트) | `daily=sunrise,sunset`, 오프라인 대안 NOAA 계산 |
| Mail Unread | Mail | "12 Unread · +3 today" + 작성 버튼(새 메일, 추정) | 3.8× | P(Mail Automation, 로컬) | 불가 | 클래식 Outlook COM `Folder.UnReadItemCount`만 존재, 보류 |
| Latest Mail | Mail | "Alex Morgan sent / 제목 / +4 more" + 작성 버튼 | ≥3.8× | P | 불가 | 위와 같음 |
| Gmail Unread | Mail | Mail Unread와 같은 모양 | 3.8× | A | 계정 | — |
| Latest Gmail | Mail | Latest Mail과 같은 모양 | ≥3.8× | A | 계정 | — |
| Bookmarks | Notes | 책갈피 아이콘 | 1× | L | 복제? | 의미 미확인(브라우저 책갈피인지 불명). 노트 미조사 |
| Notes | Notes | "Meeting notes / …" + 작성 버튼(새 노트, 추정) | 3.8× | P(Notes Automation) | 복제 | 앱 자체 노트 저장소(로컬 JSON/SQLite) |

분류별 합계는 10+9+3+3+3+3+3+14+16+11+3+2+1+3+2+34+8+4+2 = **134**이고, Windows 분류별로는 복제 77, 복제? 11, 계정 32, 새 호스트 3, 승인 8, 불가 3으로 다시 134가 된다. "복제" 안에도 부가 조건이 붙는 위젯이 있다. Weather 8종·Today·7 Days는 허용된 Open-Meteo 호스트를 쓰고, Converter의 통화 모드는 새 호스트가 필요하다.

### 이름만 확인된 후속 위젯 (Tier B)

다음 위젯은 현재 문서나 변경 로그에 이름만 나온다. **모양·폭·버튼은 확인되지 않았다.** 아래 Windows 분류는 이름에서 미루어 본 1차 판단이다 ([위젯 문서](https://cooldock.app/docs/widgets); [변경 로그](https://cooldock.app/updates); [시계 페이지](https://cooldock.app/widgets/clock-app-for-mac); [권한 문서](https://cooldock.app/docs/permissions)).

| 위젯 | 분류 | 알려진 사실 | Windows 분류(1차 판단) |
|---|---|---|---|
| Codex, Claude Code, Antigravity, GLM(Z.ai), Grok, OpenCode, Copilot, Gemini, Perplexity, Cursor Personal, AI Usage Overview | AI | 사용량 표시, Overview는 AI 1–4개를 한 타일에 | 계정 |
| YouTube Studio, X Studio | Social | — | 계정 |
| Simple Analytics | Analytics | — | 계정 |
| Pixel Clock, Overlap Clock, ring clock, Focus Timer, Clicker, Metronome | Clocks 계열 | 시계 페이지가 "19 clock, timer & world time widgets"라고 함 | 복제(Metronome 소리 재생 API는 노트 미조사) |
| Zoom Meeting | Calendar | Zoom 회의 중 표시 조건과 연동 | 승인/미조사(회의 앱 제어) |
| Todoist, Todoist Tasks | Tasks | 작업 체크, Quick Add | 계정 |
| Todo | Tasks | — | 복제(자체 목록) |
| YouTube Video | Media | — | 새 호스트 |
| Background Sounds | Media | — | 복제?(번들 오디오 재생, 노트 미조사) |
| Temperature | System | 80°C 초과 시 표시 조건 존재 | 불가(사용자 모드 CPU 온도 API 없음) |
| Calculator, Separator, Space | System | — | 복제 |
| AirPods, Apple Watch | System | 연결 중일 때 배터리 | 복제?(Bluetooth 기기 배터리, 노트 미조사) |
| Keyboard Lock | System | 청소용 키보드 입력 차단, Accessibility 이벤트 탭 | 승인/미조사(전역 입력 차단) |
| Habit Tracker | 미확인 | — | 복제(로컬 히트맵) |
| Home Assistant | 미확인 | 잠금 해제 전 확인 질문 | 계정 + 새 호스트(로컬 서버) |
| Custom GIF, Folder Stack | 미확인 / Folders | GIF 재생, 폴더 미리보기 | 복제 |

## 상태 읽기 위젯은 문서화된 Win32 호출 하나로 끝난다

먼저 출처의 한계를 밝혀 둔다. 이 절과 다음 절의 Microsoft API 링크 가운데 상당수는 조사 중 실제로 열어 본 페이지가 아니라 표준 레퍼런스 주소다. 대상은 CPU·RAM·네트워크·배터리(`BatteryFlag` 값 등)·오디오·KnownFolder 관련 페이지다. 필드와 플래그의 세부 값은 조사 노트의 배경지식이므로 코드에 쓰기 전에 원문으로 확인해야 한다. windows-rs 기능(feature) 이름도 같은 이유로 이 보고서에 싣지 않았다. System 분류의 핵심인 CPU·RAM·네트워크·배터리 위젯은 모두 **관리자 권한이 필요 없는 읽기 전용 kernel32/iphlpapi 호출**로 복제된다. CPU는 `GetSystemTimes`가 시스템 전체의 idle·kernel·user FILETIME을 돌려준다. kernel 시간에 idle이 포함되므로 `busy% = 1 − Δidle / (Δkernel + Δuser)`로 계산한다 ([GetSystemTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getsystemtimes)). 작업 관리자 수치와 정확히 맞춰야 할 때만 PDH를 쓴다. 이때는 두 번 수집해야 값이 나오고, 한국어 Windows에서도 경로가 통하도록 `PdhAddEnglishCounterW`를 써야 한다 ([PdhAddEnglishCounterW](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhaddenglishcounterw)). RAM은 `GlobalMemoryStatusEx`의 `dwMemoryLoad`가 그대로 0–100%다. 단, 호출 전에 `dwLength`를 채워야 한다 ([GlobalMemoryStatusEx](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-globalmemorystatusex)).

네트워크 4종(Network, Download, Upload, Network Chart)은 `GetIfTable2`/`GetIfEntry2`의 64비트 `InOctets`/`OutOctets` 초당 델타로 만든다. 테이블은 `FreeMibTable`로 해제한다 ([GetIfTable2](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/nf-netioapi-getiftable2); [MIB_IF_ROW2](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/ns-netioapi-mib_if_row2)). 함정은 **중복 집계**다. 루프백, `HardwareInterface == false`, `FilterInterface == true` 행을 빼지 않으면 필터 드라이버 행이 실제 NIC 카운터를 한 번 더 센다. VPN과 Hyper-V 가상 스위치도 트래픽을 겹쳐 센다. 그래서 `GetBestInterfaceEx`가 고른 인터페이스를 우선한다. Battery는 `GetSystemPowerStatus`의 `BatteryLifePercent`와 `BatteryFlag`(8=충전 중, 128=배터리 없음)로 충분하다. 빠른 폴링 대신 `RegisterPowerSettingNotification(GUID_BATTERY_PERCENTAGE_REMAINING)` 알림을 받는다 ([SYSTEM_POWER_STATUS](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-system_power_status); [Power Setting GUIDs](https://learn.microsoft.com/en-us/windows/win32/power/power-setting-guids)). 데스크톱에서는 `BatteryFlag = 128`이 나오므로 위젯을 숨긴다. 이는 CoolDock이 Battery를 배터리 있는 Mac에서만 보여 주는 방식과 같다. mWh와 충전 속도가 필요하면 WinRT `Battery.AggregateBattery.GetReport()`를 쓴다 ([Battery.AggregateBattery](https://learn.microsoft.com/en-us/uwp/api/windows.devices.power.battery.aggregatebattery)). 다만 이 API와 `Windows.Devices.Radios`가 unpackaged 앱에서 동작한다는 근거는 하나뿐이다. Microsoft의 "데스크톱 미지원/패키지 ID 필요" 목록에 없다는 것이고, 그 목록 스스로 완전하지 않을 수 있다고 밝힌다 ([WinRT APIs not supported in desktop apps](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/winrt-api-desktop-app-support)). 대상 빌드에서 스모크 테스트가 필요하다.

Tier B의 Temperature 위젯은 Windows에서 정직하게 **"지원 안 함"**으로 남겨야 한다. `MSAcpi_ThermalZoneTemperature`는 보통 관리자 권한을 요구하고 OEM이 막기도 한다. 값도 CPU 다이가 아니라 보드 열 영역인 경우가 많다 ([Microsoft Q&A](https://learn.microsoft.com/en-ca/answers/questions/4323807/how-do-i-get-exact-cpu-temps-using-cmd-wmic); [HP 포럼](https://h30434.www3.hp.com/t5/Unanswered-Topics-Notebook/Thermal-Zone/td-p/8067486)). 조사 노트의 배경지식(출처 미확인)에 따르면, 실제 다이 온도는 WinRing0 같은 커널 드라이버로 MSR을 읽어야 한다. 이런 드라이버는 Defender가 취약 드라이버로 표시하므로 배포 대상이 아니다. 파일 계열 위젯도 읽기 전용이다. Recent Files는 `FOLDERID_Recent`의 .lnk를 수정 시각순으로 정렬하고 `IShellLinkW`로 대상을 푼다. Downloads는 `SHGetKnownFolderPath(FOLDERID_Downloads)`로 OneDrive 리디렉션까지 따라간 뒤 최신 파일을 고른다 ([SHGetKnownFolderPath](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shgetknownfolderpath); [KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)). 사용자가 "최근 항목 표시"를 꺼 두었다면 아무것도 보여 주지 않는 것이 맞다.

## 쓰기 버튼은 거의 모두 승인 경계에 걸린다

CoolDock 위젯을 옮길 때 가장 큰 설계 결정은 **"보여 주기"와 "바꾸기"를 분리하는 것**이다. 승인 대상 8개(Audio Output, App Volume, Mic Mute, Quick Toggles, Voice Memo, Wallpaper, Trash, Meeting Center)는 모두 상태 표시만 하면 승인이 필요 없다. 승인이 필요해지는 것은 버튼이 시스템 전체에 남는 변경을 할 때다. Audio Output을 보자. 기본 출력 장치의 볼륨·음소거 읽기와 쓰기는 문서화된 `IAudioEndpointVolume`(`GetMasterVolumeLevelScalar`/`SetMasterVolumeLevelScalar`, `GetMute`/`SetMute`, `RegisterControlChangeNotify`)로 되고, 장치 이름은 `PKEY_Device_FriendlyName`에서 읽는다 ([IAudioEndpointVolume](https://learn.microsoft.com/en-us/windows/win32/api/endpointvolume/nn-endpointvolume-iaudioendpointvolume); [PKEY_Device_FriendlyName](https://learn.microsoft.com/en-us/windows/win32/coreaudio/pkey-device-friendlyname)). 그러나 볼륨 쓰기는 장치에 남는 변경이다. CoolDock의 AirPods·Display 버튼처럼 **기본 출력 장치를 바꾸는 공개 API는 없다.** 가능한 길은 비문서 COM 인터페이스 `IPolicyConfig`뿐이다. 조사 노트의 Microsoft 문서 검색에서도 `IPolicyConfig` 레퍼런스는 나오지 않았다. 그래서 기본값은 `ms-settings:sound`를 여는 것으로 하고, `IPolicyConfig`는 별도 승인 항목으로 둔다. 기본 장치가 바뀌었다는 알림은 문서화된 `IMMNotificationClient::OnDefaultDeviceChanged`로 받을 수 있다 ([IMMDeviceEnumerator](https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nn-mmdeviceapi-immdeviceenumerator)). 이 인터페이스의 vtable이 24H2/25H2에서 그대로인지는 확인하지 못했다.

Quick Toggles는 버튼 네 개가 각각 다른 위험을 지닌다. **Wi-Fi·Bluetooth**는 `Windows.Devices.Radios.Radio`로 다룬다. 열거와 상태 읽기는 "접근 상태와 무관하게 항상 허용"된다. 켜고 끄기는 `RequestAccessAsync() == Allowed` 뒤에 `SetStateAsync`로 하며, 처음 요청할 때 동의 창이 뜰 수 있다 ([Radio.RequestAccessAsync](https://learn.microsoft.com/en-us/uwp/api/windows.devices.radios.radio.requestaccessasync)). 하드웨어 스위치나 비행기 모드가 호출을 막을 수 있으므로, 호출 뒤에는 성공을 가정하지 말고 실제 `State`를 다시 읽어 표시한다. **밝기**는 내장 패널이면 WMI `WmiMonitorBrightnessMethods.WmiSetBrightness`, 외부 모니터면 dxva2의 `GetPhysicalMonitorsFromHMONITOR` → `SetMonitorBrightness`(DDC/CI)를 쓴다 ([WmiSetBrightness](https://learn.microsoft.com/en-us/windows/win32/wmicoreprov/wmisetbrightness-method-in-class-wmimonitorbrightnessmethods); [SetMonitorBrightness](https://learn.microsoft.com/en-us/windows/win32/api/highlevelmonitorconfigurationapi/nf-highlevelmonitorconfigurationapi-setmonitorbrightness)). 여기에는 출처 충돌이 있다. Microsoft 문서는 권한을 언급하지 않는데, 커뮤니티 gist는 관리자 권한이 필요하다고 주장한다 ([gist](https://gist.github.com/ErikPlachta/01030475999503e89abf4790dad65191)). 일반 사용자 권한으로 되는지 실제 기기에서 확인해야 한다. DDC/CI는 호출이 느리고 모니터 NVRAM에 기록되므로 UI 스레드 밖에서 호출하고 슬라이더 입력을 디바운스한다. **야간 조명**에는 공개 API가 없다. 유일한 방법은 HKCU CloudStore의 `bluelightreductionstate` 이진 blob을 다시 쓰는 것이다. 이 blob에는 타임스탬프가 섞여 있어 값이 매번 다르고 Windows 업데이트 때마다 깨질 수 있다 ([Q&A: Night Light API](https://learn.microsoft.com/en-us/answers/questions/5599912/night-light-api-im-building-wpf-application-and-wa); [nightlight-cli](https://github.com/nathanbabcock/nightlight-cli); [sem-reg](https://docs.rs/sem-reg/0.1.1/src/sem_reg/cloud_store/night_light.rs.html)). 권장 기본값은 상태를 읽기 전용으로 파싱해 표시하고, 버튼은 `ms-settings:nightlight`를 여는 것이다. CoolDock의 달 아이콘이 다크 모드 전환이라면 이것도 승인 항목이다. 읽기는 `UISettings.GetColorValue`로 문서화되어 있지만, 쓰기(HKCU `Personalize`의 `AppsUseLightTheme`/`SystemUsesLightTheme` + `WM_SETTINGCHANGE "ImmersiveColorSet"`)는 Microsoft 문서에 없다 ([Support Dark and Light themes in Win32 apps](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-windows-themes)).

마이크 위젯(Mic Mute, Voice Memo, Meeting Center의 마이크 버튼)은 다른 종류의 승인 문제를 안고 있다. 캡처 엔드포인트의 `IAudioMeterInformation`은 읽기 API다. 하지만 하드웨어 피크 미터가 없는 일반 마이크에서는 **다른 앱이 녹음 중이 아니면 항상 0.0**이다 ([Peak Meters](https://learn.microsoft.com/en-us/windows/win32/coreaudio/peak-meters); [van Eerde 블로그 보관본](https://learn.microsoft.com/en-us/archive/blogs/matthew_van_eerde/getting-peak-meters-and-volume-settings-for-all-apps-and-audio-devices-on-the-system)). 실시간 레벨을 얻으려면 `IAudioClient` 캡처 스트림을 열어야 한다. 그 순간 OS는 이를 녹음으로 본다. 작업 표시줄 마이크 아이콘과 "최근 활동" 기록이 뜨고, "데스크톱 앱의 마이크 액세스 허용" 설정에 좌우된다 ([Microsoft Support](https://support.microsoft.com/en-us/windows/turn-on-app-permissions-for-your-microphone-94991183-f69d-b4cf-4679-c98ca45f577a)). 따라서 Mic Mute는 수동 미터(다른 앱이 녹음할 때만 반응)를 기본으로 하고, 능동 미터와 Voice Memo 녹음은 옵트인으로 둔다. 미터만 활성화해도 사용 중 표시가 뜨는지는 1차 자료로 확인되지 않았다. 10초 폴링 테스트로 직접 확인해야 한다. 한 가지 더 주의할 점이 있다. Wi-Fi 이름(SSID)은 읽기인데도 24H2부터 **위치 동의 창**이 걸린다. `WlanQueryInterface(current_connection)`가 정밀 위치 동의 없이는 `ERROR_ACCESS_DENIED`를 돌려주고, 호출이 위치 사용 아이콘에 표시된다 ([Wi-Fi access and location changes](https://learn.microsoft.com/en-us/windows/win32/nativewifi/wi-fi-access-location-changes)). Microsoft는 `WlanConnectionProfileDetails.GetConnectedSsid`를 권하지만, 이 경로도 unpackaged 앱에서 위치 동의를 요구하는지는 문서에 없다. 가장 안전한 대안은 `ConnectionProfile.ProfileName`을 표시하는 것이다.

실행만 하는 위젯은 승인이 필요 없지만 결과를 돌려받지 못한다는 한계가 있다. Screenshot Capture는 `ms-screenclip://capture/image?rectangle|freeform|window`와 `capture/video`로 Snipping Tool 오버레이를 띄운다. 그러나 "Unpackaged (Win32) callers cannot receive responses via redirect-uri"이고, 반환 파일 토큰은 패키지 ID 없이 쓸 수 없다 ([Launch Snipping Tool](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-snipping-tool)). 결국 "띄우고 끝"이고, 저장과 복사는 Snipping Tool 몫이다. `redirect-uri` 없이 오버레이가 정상으로 뜨는지는 출처가 엇갈리므로 로컬에서 시험해야 한다. Emoji는 자체 격자에서 `SetClipboardData(CF_UNICODETEXT)`로 복사하는 쪽이 결정적이다. 반면 `SendInput` Win+.은 셸 단축키 주입이 "not guaranteed to work"이고 UIPI 때문에 관리자 권한 창에서는 조용히 실패한다 ([SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput)). 위젯 창에 `WS_EX_NOACTIVATE`를 주지 않으면 이모지 패널이 위젯 자신에게 입력하게 된다는 점도 주의한다.

## Open-Meteo 요청 하나가 날씨 8종과 일출·일몰을 채운다

Weather 분류 8종과 Clocks의 Today, Calendar의 7 Days는 **이미 허용된 `api.open-meteo.com` 한 호스트, 한 번의 GET**으로 모두 채워진다. 2026-12-02에 실제로 호출해 본 요청은 `current`(기온·체감·weather_code·is_day·강수·풍속·풍향·돌풍), `hourly`(8시간), `daily`(4일, 최고·최저·sunrise·sunset·강수 합)를 한꺼번에 돌려주었다 ([Open-Meteo Docs](https://open-meteo.com/en/docs)). 아래 요청은 실측한 요청에서 두 가지(`forecast_hours=8`→`9`, `wind_speed_unit=kmh` 명시)만 바꾼 것이다. 바꾼 부분은 실행해 보지 않았다. `https://api.open-meteo.com/v1/forecast?latitude=37.57&longitude=126.98&current=temperature_2m,apparent_temperature,weather_code,is_day,precipitation,wind_speed_10m,wind_direction_10m,wind_gusts_10m&hourly=temperature_2m,weather_code,precipitation_probability&forecast_hours=9&daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,precipitation_sum&forecast_days=4&timezone=auto&wind_speed_unit=kmh`이다. 실측 응답에서 확인한 함정이 넷 있다. 첫째, `forecast_hours`는 **현재 시각의 정시부터** 시작한다. 그래서 Hourly 위젯은 9시간을 받아 첫 칸을 버려야 한다. 둘째, 응답 시각은 오프셋이 없는 문자열이다. PC 시간대가 아니라 응답의 `utc_offset_seconds`로 해석해야 다른 시간대 도시도 맞는다. 셋째, 좌표가 모델 격자로 붙어서(37.57→37.55) 돌아오므로 표시명은 사용자가 고른 장소 이름을 쓴다. 넷째, 날씨 상태는 숫자 WMO 코드로만 온다. 0(맑음)부터 99(강한 우박 뇌우)까지 공개된 코드표를 클라이언트에서 아이콘으로 매핑하고, `is_day`로 해와 달을 고른다 ([Open-Meteo Docs](https://open-meteo.com/en/docs)).

무료 엔드포인트에는 지켜야 할 의무가 붙는다. 상업적 이용은 금지되고 한도는 하루 10,000회·시간당 5,000회·분당 600회 미만이다. 구독이나 광고가 붙는 순간 무료 사용이 허용되지 않는다 ([Open-Meteo Terms](https://open-meteo.com/en/terms)). 유료 전환에는 `customer-api` 호스트와 키가 필요하므로 새 호스트와 계정이 동시에 생긴다 ([Open-Meteo Pricing](https://open-meteo.com/en/pricing)). 데이터가 보이는 곳 옆에는 "Weather data by Open-Meteo.com"과 링크를 **반드시 표시**해야 한다(CC BY 4.0) ([Open-Meteo Licence](https://open-meteo.com/en/licence)). 서버가 좌표가 담긴 로그를 최대 90일 보관할 수 있다는 점도 사용자에게 알릴 만하다. 가격 페이지 규칙상 변수 10개를 넘는 요청은 여러 호출로 계산된다. 위 요청(변수 17개)은 갱신 한 번에 약 2회로 셈한다. 15분마다 갱신해도 하루 192회 정도로 한도와 거리가 멀다. Sunrise & Sunset은 같은 응답의 `daily=sunrise,sunset`을 쓰면 추가 비용이 없다. 오프라인 대안으로는 NOAA/Meeus 식을 쓸 수 있는데, ±72° 위도 안에서 1분 정확도이고 대기 굴절 0.833°를 가정한다 ([NOAA GML](https://gml.noaa.gov/grad/solcalc/calcdetails.html)). 극야·백야에는 일출·일몰이 없으므로 UI가 "없음"을 처리해야 한다.

새 호스트가 생기는 지점은 세 곳이다. 첫째는 **도시 이름 검색**이다. Open-Meteo의 지오코딩 API(노트상 `geocoding-api.open-meteo.com`, 문서 페이지는 확인하지 않음)를 쓰면 호스트가 하나 늘어난다. 사용자가 위도·경도를 직접 넣게 하거나 오프라인 도시 목록을 번들하면 피할 수 있다. 오프라인 목록을 쓰면 GeoNames CC-BY 표기가 따로 필요하다. 둘째는 **Converter의 통화 모드**다. 키 없이 쓸 수 있는 출처는 ECB 일일 XML(`www.ecb.europa.eu`, EUR 기준 약 30개 통화)과 Frankfurter(`api.frankfurter.dev`, JSON, 임의 기준 통화)다. 둘 다 2026-12-02에 실제로 응답했고, 값은 하루 한 번 갱신되는 기준 환율이다 ([ECB eurofxref-daily.xml](https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml); [Frankfurter](https://frankfurter.dev/)). 위젯에 "as of 2026-12-01"처럼 기준일을 표시해야 실시간 환율로 오해받지 않는다. 셋째는 Stocks와 Crypto다. 주식은 주요 무료 등급(Alpha Vantage, Finnhub, Twelve Data)이 모두 키를 요구한다 ([dev.to 비교](https://dev.to/nexgendata/best-free-stock-market-apis-and-data-tools-in-2026-a-developers-honest-comparison-1926)). 스크래핑은 약관 위반 소지가 있으므로 보류하거나 "사용자 키 지참"으로 미룬다. 암호화폐는 이번 노트에서 제공처를 조사하지 않았으므로 새 호스트가 필요하다는 것 외에는 말할 수 없다.

## 시계·타이머·알림·메모는 앱 자체 저장소로 계정 없이 돈다

Clocks 16종과 Calendar의 진행률 3종은 데이터 출처가 시스템 시계 하나뿐이다. 정확성은 두 가지 정의에 달려 있다. 첫째, 진행률은 `(now − start) / (end − start)`를 실제 시각(instant)으로 계산한다. 서머타임 지역에서는 하루가 23·25시간이 될 수 있으므로 `hour/24`로 계산하면 안 된다. 둘째, Stopwatch는 벽시계가 아니라 단조 시계(`Instant`)로 재고, Timer와 Pomodoro는 **절대 종료 시각을 저장**해 매 틱마다 남은 시간을 다시 계산한다. 그래야 절전과 재개 뒤에도 저절로 맞고, 앱을 재시작해도 이어진다. Pomodoro의 "Focus 2/4"는 Focus→Short break를 N번 반복한 뒤 Long break로 가는 상태 기계다. CoolDock은 집중·짧은 휴식·긴 휴식 길이, 긴 휴식 전 라운드 수 설정과 한 번 클릭으로 일시정지·건너뛰기·초기화를 문서로 밝혀 두었다 ([뽀모도로 페이지](https://cooldock.app/widgets/pomodoro-timer-app-for-mac)).

단계 종료, Drink Water, 미리알림은 모두 **토스트 알림**에 기대는데, 토스트는 MSIX 없이도 된다. Windows App SDK의 로컬 앱 알림 API는 "packaged와 unpackaged 앱 모두에서 동작하고 패키지 ID가 필요 없다" ([Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/modernize-packaged-apps)). 더 가벼운 길도 있다. Windows Community Toolkit처럼 `HKCU\Software\Classes\AppUserModelId\<AUMID>`에 `DisplayName`·`IconUri`를 등록한 뒤 WinRT 토스트를 보내는 것이다 ([ToastNotificationManagerCompat.cs](https://github.com/CommunityToolkit/WindowsCommunityToolkit/blob/main/Microsoft.Toolkit.Uwp.Notifications/Toasts/Compat/ToastNotificationManagerCompat.cs)). Rust에서는 `tauri-winrt-notification`이 AUMID를 인자로 받는다 ([tauri-apps/winrt-notification](https://github.com/tauri-apps/winrt-notification)). 이 HKCU 키는 시스템 설정이 아니라 앱 자신의 등록 정보다. 관리자 권한은 필요 없고 제거할 때 지우면 된다. 다만 컴퓨터에 남는 쓰기이므로 첫 실행 때 한 줄로 고지하는 편이 안전하다. 발신자가 "Windows PowerShell"로 보이는 `POWERSHELL_APP_ID` 대체 경로는 쓰지 않는다.

Calendar·Reminders·Notes 위젯은 CoolDock이 macOS 권한으로 시스템 데이터를 읽는 곳이다. Windows에서는 **앱 자체 저장소**로 바꾸는 것이 현실적이다. `AppointmentManager.RequestStoreAsync`는 `appointments` 매니페스트 기능을 요구하고, 매니페스트는 패키지에만 있다 ([AppointmentManager.RequestStoreAsync](https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.appointments.appointmentmanager.requeststoreasync)). 따라서 unpackaged 앱은 Windows 일정 저장소를 읽지 못한다고 추론된다. 명시적인 1차 자료는 없으므로 실험으로 확정해야 한다. 대안은 로컬 JSON/SQLite 일정·미리알림 목록에 ".ics 가져오기"(파일 선택 + VEVENT 파싱)를 더하는 것이다. RRULE 전개가 가장 어려우므로 처음에는 단순 규칙만 지원한다. 웹 ICS 구독 URL을 받으면 URL마다 새 호스트가 생긴다. 반면 **Mail은 사실상 불가**다. 로그인 없는 로컬 경로는 클래식 Outlook COM의 `Folder.UnReadItemCount`뿐인데, 클래식 Outlook이 설치되어 로그인된 경우에만 동작하고 호출하면 Outlook이 실행된다 ([Folder.UnReadItemCount](https://learn.microsoft.com/en-us/office/vba/api/outlook.folder.unreaditemcount)). 새 Outlook과 웹메일 사용자에게는 쓸모가 없다. GitHub Contributions의 잔디 히트맵은 계정 없이도 모양을 살릴 수 있다. 습관·물 마시기·뽀모도로 완료를 `habit_id, 로컬 날짜, count`로 쌓고 7행×약 53열 격자로 그리면 Tier B의 Habit Tracker까지 같은 저장소로 해결된다.

## 결론

CoolDock을 Windows로 옮기는 일은 "위젯 134개 구현"이라기보다 **세 개의 경계선을 긋는 일**이다. 첫째는 계정 경계다. Social·Finance·Commerce·Analytics·Linear·Gmail·Dropbox·Dub 32개는 CoolDock의 정체성인 "인디 창업자 대시보드"를 이루지만, 계정 없는 조건에서는 통째로 빠진다. 그러면 Windows판은 자연스럽게 **시스템 모니터 + 시계·집중 도구 + 날씨 Dock**으로 성격이 바뀐다. 둘째는 쓰기 경계다. 승인 대상 8개는 모두 "표시는 무료, 변경은 승인"으로 쪼갤 수 있다. 그러니 1차 출시는 읽기 전용 상태 표시와 `ms-settings:` 바로가기로 가고, 볼륨·무선·밝기 쓰기는 사용자 승인 뒤 단계적으로 여는 편이 위험 대비 가치가 가장 크다. 야간 조명 blob과 `IPolicyConfig` 같은 비문서 경로는 가장 마지막 순서다. 셋째는 네트워크 경계다. Open-Meteo 하나로 날씨 10개 타일이 해결되므로, 다음 호스트를 하나 더 연다면 환율용 Frankfurter와 도시 검색용 지오코딩 중에서 고르는 것이 비용 대비 효과가 가장 크다.

남은 불확실성은 구현 전에 짧은 스모크 테스트로 해소할 수 있는 종류다. unpackaged 앱에서 `Radio`·`AggregateBattery`·`AppointmentStore`가 실제로 동작하는지, 일반 사용자 권한으로 `WmiSetBrightness`가 되는지, `redirect-uri` 없는 `ms-screenclip`이 오버레이를 띄우는지, 미터만 켜도 마이크 사용 표시가 뜨는지가 그 목록이다. Now Playing·Top Apps·Storage·App Volume·Clipboard 기록·App Switcher·Color Picker 등 "복제?" 11개는 이번 노트가 다루지 않은 API 영역이다. 이 영역을 한 번 더 조사하면 로컬 복제 가능 위젯은 최대 88개까지 늘어난다. 폭 값은 ±20% 눈대중이고 Tier B 위젯의 모양은 공개 자료에 없다. 픽셀 단위 디자인이 필요하면 실제 앱 화면을 확인해야 한다.
