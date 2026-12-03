<div align="center">

<img src="docs/banner.svg" width="100%" alt="wedget — A quiet widget bar for Windows">

<br>

**화면 왼쪽 가장자리에 조용히 놓인 위젯 막대**

시계와 날씨, 음악과 배터리. 필요한 것만, 필요한 순간에.

<br>

[![Download](https://img.shields.io/github/v/release/Moeyo777/Wedget?style=flat-square&label=DOWNLOAD&labelColor=111111&color=c9b48a)](https://github.com/Moeyo777/Wedget/releases/latest)
![Windows 11](https://img.shields.io/badge/WINDOWS-11-c9b48a?style=flat-square&labelColor=111111)
![Rust](https://img.shields.io/badge/BUILT_WITH-RUST-c9b48a?style=flat-square&labelColor=111111)

<sub>[소개](#소개) &nbsp;·&nbsp; [위젯](#위젯) &nbsp;·&nbsp; [설치](#설치) &nbsp;·&nbsp; [사용법](#사용법) &nbsp;·&nbsp; [개인정보](#개인정보) &nbsp;·&nbsp; [빌드](#빌드)</sub>

</div>

<br>

## 소개

wedget은 화면 왼쪽 끝 가운데에 반투명 유리 막대로 머뭅니다. 고른 위젯이 아이콘과 이름으로 차례로 놓이고, 음악이나 볼륨처럼 손이 가야 하는 위젯은 아이콘을 누르면 옆으로 넓은 칸이 펼쳐집니다.

<table>
<tr>
<td width="33%" valign="top">

**물러설 줄 압니다**<br>
<sub>전체 화면 게임이나 영상이 시작되면 스스로 사라지고, 끝나면 돌아옵니다.</sub>

</td>
<td width="33%" valign="top">

**자리를 탐하지 않습니다**<br>
<sub>막대 바깥의 빈 곳을 누르면 뒤에 있는 창이 그대로 받습니다.</sub>

</td>
<td width="33%" valign="top">

**가볍습니다**<br>
<sub>바뀐 것이 없을 때는 화면을 다시 그리지 않습니다.</sub>

</td>
</tr>
</table>

<div align="center">
<br>
<img src="docs/picker.png" width="760" alt="위젯 고르기 화면">
<br>
<sub>위젯 고르기</sub>
</div>

<br>

## 위젯

여섯 갈래, 서른세 가지.

| | |
|:--|:--|
| **시계·날짜** | 시계 · 초 시계 · 큰 시계 · 넘김 시계 · 아날로그 시계 · 날짜 · 이번 주 · 하루/이번 달/올해 진행 |
| **날씨** | 오늘·3일 · 날씨 상태 · 시간별 · 날짜별 · 자세히 · 바람 · 해 뜨고 지는 시각 |
| **미디어** | 지금 재생 중 (이전 · 재생 · 다음) |
| **앱·파일** | 즐겨찾는 앱 · 다운로드 · 최근 파일 |
| **시스템** | 볼륨·소리 출력 · 앱별 볼륨 · 빠른 설정 · 배터리 · CPU 그래프 · CPU 고리 · 저장 공간 · 네트워크 |
| **생산성** | 타이머 · 스톱워치 · 집중(뽀모도로) · 물 마시기 |

<br>

## 설치

1. [Releases](https://github.com/Moeyo777/Wedget/releases/latest)에서 `wedget-x.x.x-setup.exe`를 내려받아 실행합니다.
2. "Windows의 PC 보호" 창이 뜨면 **추가 정보 → 실행**을 누릅니다.<br>
   <sub>아직 코드 서명을 하지 않아 나타나는 안내입니다.</sub>

<br>

## 사용법

| | |
|:--|:--|
| **위젯 추가·제거** | 막대를 우클릭 → 위젯 고르기 |
| **순서 바꾸기** | 우클릭 → 위치 바꾸기, 아이콘을 끌어서 옮깁니다 |
| **처음 배치로** | 우클릭 → 위치 초기화 |
| **숨기기·종료** | 작업 표시줄의 트레이 아이콘, 또는 우클릭 → wedget 종료 |

설정은 `%APPDATA%\wedget\config.json`에 저장됩니다.

<br>

## 개인정보

- 날씨는 [Open-Meteo](https://open-meteo.com)에서 받아옵니다. 계정도, API 키도 필요 없습니다.
- 위치는 Windows 위치 권한을 허락하면 자동으로 잡고, 허락하지 않으면 직접 입력한 도시를 씁니다.
- 그 밖의 정보는 어디로도 보내지 않습니다.

<br>

## 빌드

[Rust](https://rustup.rs)가 필요합니다.

```powershell
cd app
cargo build --release
```

결과물은 `app\target\release\wedget.exe`에 생깁니다.

<br>

---

<div align="center">
<sub>

**라이선스** &nbsp; 아직 정하지 않았습니다. 코드는 자유롭게 읽을 수 있으나, 복사·수정·재배포에는 허락이 필요합니다.<br>
글꼴 [Pretendard](https://github.com/orioncactus/pretendard)와 [SUIT](https://github.com/sun-typeface/SUIT)는 각자의 SIL Open Font License를 따릅니다.

</sub>

<br>

<img src="docs/icon.png" width="28" alt="">

</div>
