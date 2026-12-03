---
id: 6
title: 날씨 서비스 조사
labels: [wayfinder:research]
parent: 1
blocked_by: []
assignee: claude
status: closed
---

## Question

API 키 없이, 위치 권한 없이 도시 이름으로 날씨를 받을 수 있는 공개 서비스를 조사한다.

- 후보(예: Open-Meteo 등): 도시 이름 → 좌표(지오코딩), 현재 날씨·간단한 예보, 한국어 도시 이름 지원.
- **배포 프로그램에서 써도 되는지:** 이용 약관, 무료 사용 범위(비상업/상업), 호출 제한, 출처 표기 의무.
- 섭씨·화씨, 날씨 상태 코드 → 아이콘 대응.
- DayFlip(`../dayflip`)이 쓰는 날씨 서비스가 있으면 무엇인지 확인한다(읽기만).
- 적절한 갱신 주기.

결과는 `research/0006-weather-service.md`에 적고 추천안을 붙인다.

## Resolution

- 추천: **Open-Meteo**(예보 + 지오코딩 API). 키·위치 권한 없음, DayFlip도 같은 서비스를 쓴다.
- 무료는 **비상업 한정**(구독·광고 없는 앱은 해당). wedget v1(무료·광고 없음)은 허용, 나중에 수익화하면 유료 플랜 필요.
- 한도: 분당 600 / 일 10,000 / 월 300,000(IP·앱 단위). 30분 간격 갱신이면 사용자당 하루 48회라 여유 충분.
- 출처 표기: "Weather data by Open-Meteo.com" 링크 필수(CC BY 4.0), 위치 데이터는 GeoNames 크레딧. 현재 값 15분 단위 모델 → 30분마다 갱신.
- 빌드 때 확인: `language=ko` 한글 도시 검색 동작. 자세한 내용은 [조사 결과](../research/0006-weather-service.md).
