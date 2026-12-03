# 0005 배포·설치·업데이트 방식 조사

조사일: 2026-11-30. 읽기 전용 웹 조사(아무것도 내려받거나 실행하지 않음). 확인 못 한 것은 "미확인"으로 표시했다.

## 한눈에 보는 추천

1. **설치 파일: Inno Setup** (`PrivilegesRequired=lowest`, 사용자 폴더 설치) + **포터블 zip**을 같이 올린다.
2. **저장소 2개:** 소스는 비공개 저장소, 릴리스는 **공개 "릴리스 전용" 저장소**(코드 없음, README와 Releases만).
3. **업데이트 알림:** 공개 저장소의 `GET /repos/{owner}/{repo}/releases/latest`를 하루 1회 이하로 호출하고, 새 버전이면 알림만 띄운다(자동 설치 없음).
4. **서명:** v1은 서명 없이 출시. SmartScreen 경고와 Smart App Control 차단 가능성을 README에 적는다. 서명은 나중에 Azure Artifact Signing(월 약 $10)을 검토한다.
5. **winget:** 서명 없이도 등록 가능해 보이나, 안정화 후(v1.x)에 시도한다.

## 1. 설치 형식 비교

| 형식 | 관리자 없이 사용자 폴더 설치 | 제거 | 비고 |
|---|---|---|---|
| **Inno Setup** | 가능. `PrivilegesRequired=lowest`면 관리자 권한을 요청하지 않고 항상 비관리자 설치 모드로 동작 [1] | 설치 시 제거 프로그램이 함께 만들어짐(일반적 동작, 이번 조사에서 1차 문서로는 미확인) | winget이 `inno` 형식을 공식 인식 [2]. 설치 파일 크기는 미확인(압축 방식에 따라 다름) |
| **NSIS** | 가능. `RequestExecutionLevel user`를 쓰면 관리 권한 없이 동작. 기본값은 admin [3] | 제거 프로그램 작성은 스크립트로 직접 | 스크립트를 직접 짜야 함. winget이 `nullsoft`로 인식 [2] |
| **WiX(MSI)** | 사용자 범위 MSI 가능(WiX 문서에서 확인 못 함, 미확인) | MSI 표준 제거 | 학습 비용이 큼. winget이 `wix`/`msi` 인식 [2] |
| **MSIX** | 서명이 필수. 서명 안 된 패키지는 설치되지 않는다. 개발용 자체 서명 인증서는 사용자 PC에 신뢰시켜야 함 [4] | 깔끔함 | 서명 없는 무료 배포와 맞지 않음 → **제외** |
| **Velopack** | `Setup.exe`가 기본으로 `%LocalAppData%\{packId}`에 설치, 서명은 Windows에서 선택 [5] | `{packId}` 폴더 전체 제거, Add/Remove 항목 [5][6] | Rust 크레이트(`velopack`) 있음. 패키징 도구 `vpk`는 .NET 8 SDK 필요 [7]. 자동 업데이트 프레임워크가 핵심이라 "알림만" 전제와 결이 다름 |
| **zip(포터블)** | 폴더만 풀면 됨 | 폴더 삭제 | winget이 zip/portable 지원 [2]. 자동 실행 등록·시작 메뉴는 직접 해야 함 |

**판단:** wedget은 "알림만, 자동 설치 없음"이고 의존성 최소 원칙이므로 Velopack의 업데이트 프레임워크는 과하다. Inno Setup은 가장 단순하고 사용자 폴더 설치가 되며 winget 연동도 쉽다. 설치 파일은 `%LocalAppData%\Programs\wedget` 같은 사용자 폴더에 넣고, 자동 실행은 설치 옵션(기본 꺼짐)으로 HKCU Run에만 등록한다.

## 2. 서명 없는 배포의 실제

- SmartScreen은 (1) 게시자 평판 (2) 파일 해시 평판 두 신호를 본다. 서명이 없으면 첫 실행 때 "Windows protected your PC" 경고가 뜨고 사용자가 "Run anyway"를 눌러야 한다. 기업 정책으로는 계속 진행 자체를 막을 수도 있다 [8].
- **서명이 없으면 새 버전마다 평판이 0부터 다시 쌓인다.** 서명해서 같은 게시자 신원으로 내야 이전 버전 평판이 이어진다 [8].
- 평판은 "수 주, 깨끗한 설치 수백 건" 정도에서 쌓이며 정해진 기준은 없고, 소비자용으로는 평판 심사를 직접 신청하는 방법도 없다 [8].
- **Smart App Control(Windows 11):** SmartScreen을 대신할 수 있고, 서명 안 된 파일을 평판이 좋지 않으면 **실행 자체를 차단**한다 [8]. 이 기능이 켜진 PC에서는 "Run anyway"로도 못 쓸 수 있으므로 README에 반드시 적는다.
- 자체 서명 인증서는 서명 없음과 같은 경고가 뜬다 [8]. EV 인증서도 더 이상 SmartScreen을 우회하지 못한다 [8].
- **백신 오탐 줄이기** (Microsoft 문서 기준):
  - 오탐이면 Microsoft Defender 팀에 파일을 제출한다(WDSI 파일 제출 페이지) [9][10].
  - 디버깅·저수준 도구와 비슷한 코드(후킹, 입력 감시 등)는 PUA로 잡히기 쉽다고 명시돼 있다 [9]. wedget은 이미 안전 원칙으로 DLL 주입·후킹을 안 쓰므로 유리하다.
  - 릴리스마다 파일의 SHA-256 해시를 릴리스 노트에 적는다(사용자가 검증 가능, 일반 관행).
  - Rust 바이너리 특유의 오탐 대처법은 1차 자료에서 확인하지 못했다(미확인).
- **나중에 서명할 때(참고용):**
  - Azure Artifact Signing(구 Trusted Signing): 기본 요금 월 약 $9.99 [8], 가격 페이지의 숫자는 이번에 직접 확인하지 못함. 인증서는 3일짜리가 매일 새로 발급되고, GitHub Actions와 연동된다 [4].
  - **자격:** 개인 개발자는 미국·캐나다만, 조직은 미국·캐나다·EU·영국이며 3년 이상 세금 이력이 필요하다 [4]. **한국 거주 개인이라면 현재 자격이 안 될 수 있다.** 이 경우 CA의 OV 인증서(연 $300~500 [4])가 대안이다.
  - 유료 Azure 구독이 필요(무료·체험 구독 불가) [11]. 평판은 서명해도 처음엔 경고가 뜨고 수 주에 걸쳐 쌓인다 [4][8].
  - Microsoft Store 게시는 경고가 없는 가장 확실한 길이지만 v1 범위 밖이다 [8].

## 3. 소스 비공개 + 설치 파일만 공개

- GitHub 문서: 저장소 읽기 권한이 있는 사람만 릴리스를 볼 수 있다 [12]. 비공개 저장소의 릴리스 자산은 로그인한 권한자만 받을 수 있고, Velopack 문서도 비공개 저장소는 토큰이 필요하다고 한다 [6]. 즉 **비공개 저장소의 Releases를 일반 사용자에게 줄 수 없다.**
- **구성(추천):** 공개 저장소 `wedget-releases`(소스 없음)를 따로 만들고, 거기에 릴리스를 올린다.
  - 올리는 방법: 비공개 저장소의 CI(또는 사용자의 PC)에서 `POST /repos/{owner}/wedget-releases/releases`로 만든다. 세분화된 개인 액세스 토큰에 **그 저장소 하나에 대해 Contents: write**만 주면 된다 [13]. 토큰은 비공개 저장소의 Secrets에 둔다(소스에 넣지 않음).
  - 자산 파일 하나는 2 GiB 미만, 릴리스당 최대 1,000개 [14]. wedget에는 충분.
  - 공개 저장소의 이슈·README는 사용자 지원 창구가 된다. 이름은 나중에 정식 이름으로 바꿀 때 URL이 바뀌는 점을 유의(릴리스 저장소 이름 변경은 리다이렉트되지만, 앱에 박은 주소는 갱신 필요).
- 대안: 직접 운영하는 웹 서버/정적 호스팅에 설치 파일을 올려도 되지만 무료·간단함 면에서 GitHub가 낫다.
- 주의: "소스 비공개"여도 설치된 바이너리는 역공학이 가능하다. 비밀 값(API 키 등)을 바이너리에 넣지 않는다(전제 6: 키 없는 날씨 서비스라 해당 없음).

## 4. 업데이트 알림

- **엔드포인트:** `GET /repos/{owner}/{repo}/releases/latest`. 초안(draft)과 프리릴리스를 제외한 가장 최근 릴리스를 `created_at` 기준으로 돌려준다. 응답에 `tag_name`, `html_url`, `assets[].browser_download_url`이 있다 [15].
- **호출 한도:** 인증 없는 요청은 **시간당 60회, IP 기준** [16]. 같은 공유기·회사망의 사용자들이 한도를 나눠 쓴다. → 시작 시 한 번, 그 뒤 24시간 이상 간격으로만 확인하고, 마지막 확인 시각을 설정 파일에 저장한다. 한도 초과(403/429)나 네트워크 실패는 **조용히 무시**하고 다음에 다시 시도한다.
- **조건부 요청(ETag):** 304 응답이 한도에 안 잡힌다는 문서 문장은 `Authorization` 헤더가 있는 요청에만 해당하는 것으로 읽힌다 [17]. 인증 없는 wedget에는 기대하지 않는다. 토큰을 앱에 넣는 것은 비밀 유출 위험이 있어 하지 않는다.
- **알림만 주는 흐름:**
  1. 시작 후 지연(예: 몇 분)과 하루 한 번 확인 → `tag_name`을 현재 버전과 비교(SemVer).
  2. 새 버전이면 패널에 작은 "새 버전 있음" 표시. 클릭하면 `html_url`(릴리스 페이지)을 **기본 브라우저로 연다**. 앱이 직접 내려받거나 실행하지 않는다(안전 원칙 1·3).
  3. "이 버전 건너뛰기"와 "업데이트 확인 끄기" 설정 제공.
- 전송 정보: 요청 자체 외에 아무것도 보내지 않는다(User-Agent에 앱 이름·버전만, 개인 정보 없음). User-Agent 필수 여부는 이번 문서에서 확인하지 못했으나(미확인) 일반적으로 요구되므로 `wedget/버전`을 넣는다.
- 대안(미확인): 릴리스 저장소의 `releases/latest` 웹 주소 리다이렉트나 정적 `latest.json`을 쓰면 API 한도를 피할 수 있을 수 있으나, 한도 정책을 1차 자료로 확인하지 못했다. 필요하면 새 조사 티켓으로.

## 5. winget 등록

- 방법: 공개 저장소 `microsoft/winget-pkgs`에 매니페스트 풀 리퀘스트를 낸다. 자동 검증 뒤 사람 검토를 거쳐 등록된다. 버전마다 새 PR이 필요하다 [9].
- 조건(문서에 명시된 것) [9][18]:
  - 설치 프로그램이 **무인(비대화) 설치**를 지원하고, 관리자·비관리자 모두에서 설치·제거가 깨끗해야 한다.
  - 설치 URL은 **게시자의 릴리스 위치에서 직접**, HTTPS여야 하고 리다이렉터 불가. GitHub Releases의 공개 저장소 자산이 이에 해당하는 것으로 보이나 명시적 확인은 못 했다.
  - 바이러스·PUA 검사를 여러 백신으로 통과해야 한다. 오탐이면 Defender 팀에 제출한다.
  - 정책: 정확한 설명, 개인정보 수집 시 개인정보 처리방침 URL 제공(PrivacyUrl), 콘텐츠 정책 등 [18].
  - **코드 서명이 필수라는 조항과 소스 공개가 필수라는 조항은 이번에 읽은 문서에서 찾지 못했다.** 단, 운영 쪽이 이유 없이 거부할 권리를 가진다고 적혀 있다 [9].
- 매니페스트: `InstallerType: inno`, `Scope: user`, 필요하면 `ElevationRequirement: elevationProhibited` [2]. zip 포터블도 `portable`/`zip` 형식으로 가능하다 [2].
- 시기: 설치 파일이 안정되고(무인 설치 `/VERYSILENT` 등 동작 확인) 릴리스 저장소가 자리잡은 뒤에 한다. 첫 출시 때 서둘 필요 없음. 매 릴리스 해시·URL을 갱신하는 일이 생긴다(자동화 도구는 이번에 조사하지 않음).

## 추천 구성 요약

| 항목 | 선택 |
|---|---|
| 설치 형식 | Inno Setup(사용자 범위, 관리자 없음) + 포터블 zip |
| 저장소 | 비공개 소스 저장소 + 공개 `wedget-releases` 저장소 |
| 릴리스 업로드 | 비공개 저장소 CI, 세분화 토큰(릴리스 저장소 하나, Contents: write) |
| 업데이트 알림 | `releases/latest`, 24시간+ 간격, 알림만, 브라우저로 열기, 실패는 조용히 |
| 서명 | v1 없음. README에 SmartScreen·Smart App Control 안내. 이후 Artifact Signing(자격 확인 필요) 또는 OV |
| winget | v1.x 이후 |

## 사용자 승인이 필요할 수 있는 위험

- 서명 없는 배포는 일부 PC(Smart App Control 켜짐, 기업 정책)에서 **실행이 막힐 수 있다**. 가치(무료·무비용 출시) 대비 위험이 사용자 기반을 제한한다. 지도 전제 7이 이미 승인한 사항이므로 새 승인은 필요 없고, README 안내와 오탐 제출 절차로 완화한다.
- 업데이트 확인은 전제 6이 승인한 네트워크 호출이며 추가 승인 필요 없음.

## 미확인 항목

- Inno Setup 제거 프로그램·기본 설치 경로·설치 파일 크기, WiX 사용자 범위 MSI, Rust 바이너리 오탐 대처, GitHub API User-Agent 규칙, 정적 파일로 한도 피하기, winget에서 서명·소스 공개 요구 여부.

## 출처

1. Inno Setup `PrivilegesRequired` — https://jrsoftware.org/ishelp/topic_setup_privilegesrequired.htm
2. winget 매니페스트 설치 프로그램 스키마 1.10 — https://github.com/microsoft/winget-pkgs/blob/master/doc/manifest/schema/1.10.0/installer.md
3. NSIS `RequestExecutionLevel` — https://nsis.sourceforge.io/Docs/Chapter4.html#requestexecutionlevel
4. MSIX 서명 개요(서명 옵션·Artifact Signing 자격·요금) — https://learn.microsoft.com/en-us/windows/msix/package/signing-package-overview
5. Velopack 설치 프로그램 — https://docs.velopack.io/packaging/installer
6. Velopack 업데이트 소스(GitHub 토큰·한도) — https://docs.velopack.io/integrating/update-sources
7. Velopack Rust 시작하기 — https://docs.velopack.io/getting-started/rust
8. SmartScreen 평판(앱 개발자용) — https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation
9. winget 매니페스트 제출·검증 — https://learn.microsoft.com/en-us/windows/package-manager/package/repository
10. Microsoft Defender SmartScreen 개요(파일 제출) — https://learn.microsoft.com/en-us/windows/security/operating-system-security/virus-and-threat-protection/microsoft-defender-smartscreen/
11. Artifact Signing FAQ — https://learn.microsoft.com/en-us/azure/artifact-signing/faq
12. GitHub 릴리스 정보 — https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases
13. 세분화된 PAT 권한 — https://docs.github.com/en/rest/authentication/permissions-required-for-fine-grained-personal-access-tokens
14. 릴리스 자산 한도 — https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases
15. 최신 릴리스 API — https://docs.github.com/en/rest/releases/releases#get-the-latest-release
16. REST API 호출 한도 — https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api
17. REST API 모범 사례(조건부 요청) — https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api
18. winget 저장소 정책 — https://learn.microsoft.com/en-us/windows/package-manager/package/windows-package-manager-policies
