---
id: 5
title: 배포·설치·업데이트 방식 조사
labels: [wayfinder:research]
parent: 1
blocked_by: []
assignee: claude
status: closed
---

## Question

wedget을 무료로, 코드 서명 없이, 설치 파일만 공개해 배포하는 방법을 조사한다.

1. **설치 형식 비교:** MSIX, Inno Setup, WiX, NSIS, Velopack, 압축 파일(포터블). 관리자 권한 없이 사용자 폴더에 설치 가능한지, 제거가 깨끗한지, 크기.
2. **서명 없는 배포의 실제:** SmartScreen 경고가 어떻게 뜨는지, 평판이 쌓이는 방식, 안티바이러스 오탐을 줄이는 방법. 나중에 서명할 때 드는 비용(인증서 종류, Azure Trusted Signing 등) 참고용으로만.
3. **소스 비공개 + 설치 파일만 공개:** GitHub에서 비공개 저장소의 Releases는 공개되지 않으므로 어떤 구성이 가능한지(공개용 릴리스 저장소 분리 등).
4. **업데이트 알림:** 새 버전 확인 방법(GitHub Releases API 등), 호출 빈도 제한, 자동 설치 없이 알림만 주는 흐름.
5. **winget 등록** 가능 여부와 조건.

결과는 `research/0005-distribution-update.md`에 적고 추천안을 붙인다.

## Resolution

설치 파일은 Inno Setup(사용자 범위, 관리자 없음)과 포터블 zip, 소스는 비공개 저장소 + 릴리스만 올리는 공개 저장소(`wedget-releases`)로 분리한다. 업데이트 알림은 `releases/latest`를 하루 1회 이하로 호출해 새 버전이면 릴리스 페이지를 브라우저로 여는 알림만 준다(인증 없는 한도는 IP당 시간당 60회, 실패는 조용히 무시).
v1은 서명 없이 출시하되 SmartScreen 경고와 Smart App Control 차단 가능성을 README에 적고, 서명은 나중에 Azure Artifact Signing(개인은 미국·캐나다만 자격이 되므로 한국이면 OV 인증서 검토)을 본다. winget은 안정화 후 시도하며, 서명·소스 공개 필수 조항은 문서에서 찾지 못했다.
상세: [../research/0005-distribution-update.md](../research/0005-distribution-update.md)
