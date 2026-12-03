# wedget

Windows 데스크톱 위쪽에 떠 있는 알약 형태의 위젯 앱입니다.

평소에는 시계 또는 재생 중인 타이머·미디어를 표시하고, 알약을 클릭하면 시계, 미디어 제어, 시스템 상태, 타이머, 날씨, 즐겨찾는 앱을 모은 패널로 펼쳐집니다.

![Windows 전용](https://img.shields.io/badge/Platform-Windows-0078D4)
![Rust](https://img.shields.io/badge/Rust-2024-orange)

## 주요 기능

- 접힌 상태
  - 기본 시계 표시
  - 재생 중인 미디어 또는 실행 중인 타이머가 있으면 라이브 알약 표시
  - 전체 화면 앱 위에서는 자동으로 숨김
  - 최대화 창 위에서는 얇은 선으로 축소
- 펼친 패널
  - 시계와 사용자 로캘 형식의 날짜·시간
  - Windows GSMTC가 제공하는 현재 미디어의 재생, 이전 곡, 다음 곡
  - CPU, 메모리, 배터리 사용량
  - 1분, 5분, 10분, 30분 프리셋을 지원하는 타이머
  - Open-Meteo 기반 현재 날씨와 일 최고·최저 온도
  - 최대 4개까지 등록 가능한 즐겨찾는 앱
- 창 동작
  - 항상 데스크톱 위쪽에 배치
  - 작업표시줄과 Alt+Tab 표시에서 제외
  - 화면 캡처 제외 기본 적용
  - 이중 실행 방지
  - 트레이 아이콘으로 숨기기/보이기/종료
  - 전체 화면 전환 중 깜빡임을 줄이는 스프링 애니메이션

## 실행 환경

- Windows 10/11
- Rust Edition 2024를 지원하는 Rust toolchain
- 날씨 검색 및 갱신을 위한 인터넷 연결
- 자동 위치 기능 사용 시 Windows 위치 서비스 권한

## 실행

미리 빌드된 실행 파일:

```powershell
.\bin\wedget-pill.exe
```

소스에서 실행할 때는 로컬 Cargo 캐시를 사용하도록 offline 빌드를 권장합니다.

```powershell
cargo build --offline
cargo run --offline
```

릴리스 빌드:

```powershell
cargo build --release --offline
```

실행 파일은 일반적으로 다음 위치에 생성됩니다.

```text
target\release\wedget.exe
```

## 명령줄 옵션

| 옵션 | 설명 |
|---|---|
| `--capturable` | 화면 캡처 제외를 해제합니다. |
| `--exit=<초>` | 지정한 시간 후 프로세스를 종료합니다. |
| `--expanded` | 패널을 펼친 상태로 시작합니다. |
| `--config=<경로>` | 기본 설정 파일 대신 지정한 설정 파일을 사용합니다. |
| `--cycle` | 펼침과 접힘 상태를 시험용으로 반복합니다. |
| `--focus-cycle` | 포커스 활성화와 복원을 포함한 펼침/접힘을 반복합니다. |
| `--log-cover` | 전체 화면 및 최대화 판정 결과를 `%TEMP%\wedget-cover.log`에 기록합니다. |
| `--apps-demo` | 즐겨찾는 앱 추가/제거 애니메이션을 시험용으로 실행합니다. |

예:

```powershell
.\bin\wedget-pill.exe --capturable --expanded
cargo run --offline -- --config=C:\Temp\wedget-test.json --exit=30
```

## 설정

기본 설정 파일 위치:

```text
%APPDATA%\wedget\config.json
```

`--config`를 지정하면 해당 경로의 파일을 사용합니다.

```json
{
  "version": 1,
  "city": {
    "name": "서울",
    "latitude": 37.566,
    "longitude": 126.9784
  },
  "apps": [
    "C:\\Windows\\System32\\notepad.exe"
  ],
  "auto_location": false
}
```

- `city`: 직접 선택한 도시와 좌표
- `apps`: 즐겨찾는 앱 목록, 최대 4개
- `auto_location`: Windows 위치 서비스를 이용해 날씨 위치를 갱신할지 여부
- 설정이 없거나 잘못되면 기본값을 사용합니다.
- 깨진 JSON은 `config.json.bad`로 옮긴 뒤 기본값으로 실행합니다.
- 설정은 임시 파일에 기록한 후 교체합니다.
- 앱 목록에는 로컬 드라이브의 `.exe` 또는 `.lnk` 절대 경로만 저장됩니다.

## 위젯

| 위젯 | 내용 |
|---|---|
| 시계 | Windows 로캘의 요일, 시각, 날짜 |
| 미디어 | 현재 재생 세션, 앨범 아트, 재생/일시정지, 이전/다음 곡 |
| 시스템 | CPU, 메모리, 배터리 활동 링 |
| 타이머 | 프리셋 선택, 시작/일시정지/재설정 |
| 날씨 | 현재 위치 또는 선택한 도시의 기온, 날씨 상태, 최고/최저 기온 |
| 앱 | 최대 4개의 즐겨찾는 앱 실행 및 제거 |

## 트레이 메뉴

- 알약 우클릭 또는 트레이 아이콘 우클릭
- 숨기기/보이기
- wedget 종료

트레이 아이콘 메뉴로 숨긴 경우, 전체 화면에서 다시 나와도 계속 숨겨집니다. 프로그램을 다시 시작하면 숨김 상태는 초기화됩니다.

## 프로젝트 구성

```text
src/
  main.rs       앱 초기화와 eframe 실행
  config.rs     설정 로드/저장
  layout.rs     패널 배치와 애니메이션 스프링
  shell.rs      접힌/펼친 창 상태와 화면 위 배치
  win.rs        Windows 창 스타일과 단일 실행 인스턴스
  overlap.rs    최대화/전체 화면 판정
  tray.rs       트레이 아이콘과 메뉴
  theme.rs      색상, 글꼴, 한/영 문구
  widgets/      시계, 미디어, 시스템, 타이머, 날씨, 앱 위젯
assets/fonts/   내장 글꼴과 라이선스
bin/            사전 빌드된 실행 파일
tools/          캡처 검사 도구
```

새 위젯은 `Widget` 트레잇을 구현한 뒤 `widgets::default_set()`에 추가할 수 있습니다.

## 테스트

```powershell
cargo test --offline
```

실제 네트워크 또는 Windows 위치 권한이 필요한 일부 테스트는 기본적으로 ignored 처리되어 있습니다.

```powershell
cargo test --offline weather::tests::live_forecast_request -- --ignored
cargo test --offline weather::tests::live_location -- --ignored
cargo test --offline weather::tests::live_city_search -- --ignored
```

## 외부 데이터 및 글꼴

- 날씨 데이터와 도시 검색: [Open-Meteo](https://open-meteo.com/)
- Pretendard: `assets/fonts/Pretendard-LICENSE.txt`
- SUIT: `assets/fonts/SUIT-LICENSE.txt`