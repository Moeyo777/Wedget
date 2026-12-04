# 0006 날씨 서비스 조사

조사일: 2026-11-30. 1차 출처(각 서비스 공식 문서·약관)만 읽었고, API는 호출하지 않았다(읽기 전용).

## 결론 (추천)

**Open-Meteo**(예보 API + 지오코딩 API)를 쓴다. 키 없음, 위치 권한 없음, 도시 이름 검색 가능, 호출 한도 넉넉함. DayFlip도 이미 같은 서비스를 쓴다.

## DayFlip이 쓰는 서비스 (읽기만)

`C:\Users\User\Documents\github\dayflip\index.html` 확인 결과 Open-Meteo.

- 지오코딩: `https://geocoding-api.open-meteo.com/v1/search?name=...&count=5&language=<ko|en>&format=json`, 도시 번호로 다른 언어 이름: `/v1/get?id=...&language=...`
- 날씨: `https://api.open-meteo.com/v1/forecast?latitude=..&longitude=..&current=temperature_2m,weather_code&timezone=auto`
- 갱신: 30분마다 새로(`FRESH_MS`), 연결 실패 시 3시간까지 저장본 사용(`KEEP_MS`). 숨은 탭이면 호출 안 함.
- 화면에 `open-meteo.com` 링크를 달아 출처 표기.

## 후보 비교

| 항목 | Open-Meteo | MET Norway (api.met.no) | OpenWeatherMap |
|---|---|---|---|
| API 키 | 무료는 불필요 | 불필요(식별 User-Agent 필수) | **필요**(계정 가입) |
| 도시 이름 → 좌표 | 자체 지오코딩 API 있음 | **없음**(좌표만) | 별도 geocoding API(키 필요) |
| 배포 앱 | 비상업이면 무료 | 앱 전체 설치분 합쳐 20 req/s, 직접 호출 대신 프록시 권장 | 키를 앱에 넣어야 해 배포에 부적합 |
| 출처 표기 | 필요(CC BY 4.0) | 필요(CC BY 4.0) | 필요 |

→ 키 없음 + 지오코딩 내장 + 배포 가능 조건을 모두 만족하는 것은 Open-Meteo뿐이다. (MET Norway는 지오코딩이 없고 User-Agent 규칙이 까다롭다. OpenWeatherMap은 키가 필요해 전제 6에 맞지 않는다.)

## Open-Meteo 약관 (배포 프로그램 관점)

출처: [Terms](https://open-meteo.com/en/terms), [Pricing](https://open-meteo.com/en/pricing), [Licence](https://open-meteo.com/en/licence)

- **라이선스:** 데이터는 CC BY 4.0. 무료 API를 쓰면 이 라이선스에 동의하는 것.
- **무료는 비상업 한정:** "무료 API는 비상업 목적으로만" 쓸 수 있다. 비상업 예시: 구독·광고가 없는 개인·비영리 사이트/앱. 구독이나 광고가 있는 사이트/앱은 상업으로 보고 유료 플랜 필요.
  - wedget은 무료, 광고 없음, 구독 없음(전제 7) → **비상업에 해당**. 단 나중에 유료 판매·광고를 붙이면(지도의 Out of scope) 유료 플랜(상업 라이선스 + 키)으로 바꿔야 한다.
  - 페이지에 "비상업"의 엄밀한 정의는 없다. 위 예시에 따른 판단이다.
- **호출 한도(무료):** 분당 600, 시간당 5,000, 일 10,000, 월 300,000 미만. 한도는 **IP·애플리케이션 단위**로 적용된다고 적혀 있다. 사용자 PC마다 IP가 다르므로 한 사용자가 쓰는 양(30분 간격이면 하루 48회)은 한도에 한참 못 미친다. 지오코딩 한도는 문서에 별도 명시가 없다.
- **출처 표기 의무:** 날씨가 표시되는 위치 옆에 링크를 단다. 예: "Weather data by Open-Meteo.com" → `https://open-meteo.com/`. 지오코딩은 GeoNames(CC BY) 기반이라 설정 화면이나 정보 창에 "Location data: GeoNames" 크레딧을 넣는 것이 안전하다(표기 문구 규정은 없음).
- **배포 앱 직접 금지 조항:** 앱 배포 자체를 막는 문구는 찾지 못했다. 제약은 상업 여부뿐.

## 지오코딩과 한국어 도시 이름

출처: [Geocoding API 문서](https://open-meteo.com/en/docs/geocoding-api)

- `name`(필수, 도시명 또는 우편번호), `count`(기본 10, 최대 100), `language`(기본 en), `countryCode`(ISO 3166-1 alpha2), `format`.
- 한국어는 문서에 따로 명시되지 않았고 "번역이 있으면 반환, 없으면 영어/현지 이름"이라고만 한다. 즉 `language=ko`가 번역을 돌려주는지는 **빌드 때 실제로 확인해야 한다**(이번 조사는 호출 금지라 못 함). DayFlip은 `language=ko`로 이미 사용 중이므로 동작할 가능성이 높다.
- 응답: id, name, latitude, longitude, timezone, country_code, country, admin1~4, population 등. 동명 도시 구분을 위해 `admin1`·`country`를 후보 목록에 같이 보여준다.
- 도시 이름 입력은 후보 목록에서 고르게 하고(DayFlip 방식, `count=5`), 고른 도시의 id·좌표만 저장한다.

## 날씨 값

출처: [Forecast API 문서](https://open-meteo.com/en/docs)

- 현재: `current=temperature_2m,weather_code` (추가 가능: `is_day`, `apparent_temperature`, `relative_humidity_2m`, `wind_speed_10m`, `precipitation` 등).
- 간단한 예보: `daily=temperature_2m_max,temperature_2m_min,weather_code` + `timezone=auto`(daily에는 timezone 필수). 하루 `weather_code`는 그날 가장 심한 상태.
- 단위: `temperature_unit=celsius|fahrenheit`. 기본은 섭씨. 한 번 받은 섭씨를 앱에서 환산해도 된다(DayFlip이 이 방식).
- 현재 값은 15분 간격 모델 데이터 기반(문서 표현: "15-minutely weather model data"). 갱신 주기를 따로 명시하진 않는다.
- `is_day`를 받으면 낮/밤 아이콘을 구분할 수 있다(맑음·구름 조금).

### WMO 날씨 코드 → 아이콘 대응 (제안)

| 코드 | 의미 | 아이콘 |
|---|---|---|
| 0 | 맑음 | 해(밤: 달) |
| 1, 2 | 대체로 맑음, 구름 조금 | 해+구름 |
| 3 | 흐림 | 구름 |
| 45, 48 | 안개, 서리 안개 | 안개 |
| 51, 53, 55, 56, 57 | 이슬비(어는 이슬비 포함) | 약한 비 |
| 61, 63, 65, 66, 67 | 비(어는 비 포함) | 비 |
| 71, 73, 75, 77 | 눈, 싸락눈 | 눈 |
| 80, 81, 82 | 소나기 | 소나기 |
| 85, 86 | 눈 소나기 | 눈 |
| 95, 96, 97, 99 | 뇌우(우박 포함) | 번개 |

문서에 없는 코드가 오면 아이콘 없이 온도만 보여준다(DayFlip도 모르는 코드는 빈 문자열 처리).

## 갱신 주기 제안

- **30분마다**(DayFlip과 동일). 현재 값이 15분 단위 모델이라 더 자주 받아도 이득이 없고, 한도에는 여유가 크다.
- 시작 직후와 패널을 펼칠 때 마지막 갱신이 30분 넘었으면 새로 받는다.
- 오프라인이면 3시간까지는 저장본을 쓰고, 그 이후엔 날씨 칸을 비운다.
- 전체 화면 앱·화면 잠금 상태에서는 호출하지 않는다(안전 원칙: 대기 중 부하 최소).
- 실패 시 재시도는 점점 간격을 늘린다(예: 1분 → 5분 → 30분).

## 안전·네트워크 점검 (전제 6)

- 보내는 정보: 도시 검색어, 고른 도시의 좌표뿐. 계정·식별자·키 없음. IP는 서버에 보이는 것이 불가피하다(설명서에 한 줄 적기).
- 허용 도메인을 `api.open-meteo.com`, `geocoding-api.open-meteo.com` 두 개로 고정한다. HTTPS만.
- 응답은 길이·타입을 검증하고(온도가 ±100 이내 숫자 등) 이상하면 버린다.

## 열린 점 (빌드 때 확인)

1. `language=ko` 지오코딩이 한국 도시를 한글 이름으로 돌려주는지, "서울" 같은 한글 검색어가 잘 맞는지 실제 호출로 확인.
2. 지오코딩 호출 한도는 문서에 없음. 설정에서 검색할 때만 호출하므로 영향 작음.
3. "비상업" 정의가 문서에 엄밀하지 않음. 무료·광고 없음이면 해당한다고 판단하나, 사용자가 늘거나 수익화하면 다시 본다.

## 출처

- https://open-meteo.com/en/terms
- https://open-meteo.com/en/pricing
- https://open-meteo.com/en/licence
- https://open-meteo.com/en/docs
- https://open-meteo.com/en/docs/geocoding-api
- https://api.met.no/doc/TermsOfService
- https://openweathermap.org/faq
- 로컬: `C:\Users\User\Documents\github\dayflip\index.html` (읽기만)
