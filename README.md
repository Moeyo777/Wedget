<div align="center">

<img src="docs/icon.png" width="112" alt="wedget 아이콘">

# wedget

**Windows 화면 왼쪽에 떠 있는 작은 위젯 막대**

시계, 날씨, 지금 재생 중인 음악, 배터리, 타이머를 창 전환 없이 한눈에.

[![다운로드](https://img.shields.io/github/v/release/Moeyo777/Wedget?label=%EB%8B%A4%EC%9A%B4%EB%A1%9C%EB%93%9C&color=1f1f1f)](https://github.com/Moeyo777/Wedget/releases/latest)
![Windows 11](https://img.shields.io/badge/Windows-11-0078D4)
![Rust](https://img.shields.io/badge/made%20with-Rust-B7410E)

</div>

---

## 어떤 프로그램인가요

wedget은 화면 왼쪽 끝 가운데에 반투명 유리 막대로 떠 있습니다. 막대에는 고른 위젯이 아이콘과 이름으로 위에서 아래로 쌓입니다. 음악이나 볼륨처럼 조작이 필요한 위젯은 아이콘을 누르면 옆에 큰 칸이 열립니다.

- **방해하지 않습니다.** 전체 화면 게임이나 영상이 켜지면 스스로 사라졌다가, 끝나면 다시 나타납니다.
- **화면 자리를 차지하지 않습니다.** 막대 바깥의 빈 곳을 클릭하면 뒤에 있는 창이 그대로 받습니다.
- **가볍습니다.** 아무 변화가 없을 때는 화면을 다시 그리지 않습니다.

<div align="center">
<img src="docs/picker.png" width="720" alt="위젯 고르기 화면">
<br><sub>위젯 고르기 화면</sub>
</div>

## 위젯

| 분류 | 위젯 |
|---|---|
| 🕐 시계·날짜 | 시계 · 초 시계 · 큰 시계 · 넘김 시계 · 아날로그 시계 · 날짜 · 이번 주 · 하루/이번 달/올해 진행 |
| ☀️ 날씨 | 오늘·3일 · 날씨 상태 · 시간별 · 날짜별 · 자세히 · 바람 · 해 뜨고 지는 시각 |
| 🎵 미디어 | 지금 재생 중 (이전 · 재생 · 다음) |
| 📁 앱·파일 | 즐겨찾는 앱 · 다운로드 · 최근 파일 |
| 💻 시스템 | 볼륨·소리 출력 · 앱별 볼륨 · 빠른 설정(Wi-Fi·블루투스·야간) · 배터리 · CPU · 저장 공간 · 네트워크 |
| ⏱️ 생산성 | 타이머 · 스톱워치 · 집중(뽀모도로) · 물 마시기 |

## 설치

1. [**Releases**](https://github.com/Moeyo777/Wedget/releases/latest)에서 `wedget-x.x.x-setup.exe`를 받아 실행합니다.
2. "Windows의 PC 보호" 창이 뜨면 **추가 정보 → 실행**을 누릅니다.
   아직 코드 서명을 하지 않은 프로그램이라 뜨는 안내입니다.

## 사용법

| 하고 싶은 것 | 방법 |
|---|---|
| 위젯 추가·빼기 | 막대 **우클릭 → 위젯 고르기** |
| 순서 바꾸기 | 우클릭 → 위치 바꾸기, 아이콘을 끌어서 옮기기 |
| 처음 배치로 | 우클릭 → 위치 초기화 |
| 잠시 숨기기 · 끄기 | 작업 표시줄 트레이 아이콘 또는 우클릭 → wedget 종료 |

설정은 `%APPDATA%\wedget\config.json`에 저장됩니다.

## 개인정보

- 날씨는 [Open-Meteo](https://open-meteo.com)에서 받아옵니다. 계정이나 API 키는 필요 없습니다.
- 위치는 Windows 위치 권한을 허락하면 자동으로 잡습니다. 허락하지 않으면 직접 입력한 도시를 씁니다.
- 그 밖의 정보는 어디에도 보내지 않습니다.

## 직접 빌드하기

[Rust](https://rustup.rs)가 필요합니다.

```powershell
cd app
cargo build --release
```

결과물은 `app\target\release\wedget.exe`에 생깁니다.

## 라이선스

아직 라이선스를 정하지 않았습니다. 코드는 자유롭게 읽을 수 있지만, 복사·수정·재배포는 허락 없이 할 수 없습니다.
글꼴 [Pretendard](https://github.com/orioncactus/pretendard)와 [SUIT](https://github.com/sun-typeface/SUIT)는 각자의 SIL Open Font License를 따릅니다(`app/assets/fonts`).
