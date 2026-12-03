---
id: 13
title: 배포·설치·업데이트 방식 결정
labels: [wayfinder:grilling]
parent: 1
blocked_by: [5, 7, 15]
assignee:
status: open
---

## Question

[배포·설치·업데이트 방식 조사](0005-distribution-update.md) 결과를 바탕으로 설치 형식, 릴리스 저장소 구성(소스 비공개 + 설치 파일 공개), 버전 번호 규칙, 업데이트 알림 흐름, 제거 시 남기는 것(설정 파일)을 정한다.

함께 정할 것:
- 무서명 빌드는 Windows 11 **Smart App Control**이 켜진 PC에서 아예 실행되지 않을 수 있다(경고가 아니라 차단). 이 상태로 v1을 낼지, 서명(한국 개인은 OV 인증서, 연 $300~500)을 앞당길지.
- 소스 비공개 + 무서명이라 사용자가 믿을 근거가 약하다. 보완책(해시 공개, 네트워크 사용 범위 설명, VirusTotal 결과 링크 등)을 무엇으로 할지.
- 릴리스 업로드용 토큰(공개 릴리스 저장소 하나에만 쓰기 권한)의 보관 방법.
- GSMTC는 MSIX를 요구하지 않는다(패키지 없는 exe에서 동작, [측정 결과](../research/0015-transparent-window-measurement.md)). 무서명 Inno Setup + 포터블 zip 전제는 그대로다.
