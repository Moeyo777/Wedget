# Data sources and local techniques for CoolDock widgets (Windows 11, Rust, only allowed host today: api.open-meteo.com)

Researched 2026-12-02. Live calls to api.open-meteo.com, api.frankfurter.dev and www.ecb.europa.eu were made from this machine on that date, and the responses quoted below are real.

New-host legend: **[NO NEW HOST]** means local only or api.open-meteo.com. **[NEW HOST: x]** means the widget needs a host that is not allowed today.

## 1. Open-Meteo forecast API: one request for current, hourly, daily, wind, precipitation and sunrise/sunset; limits; licence

### Takeaway
One GET to `https://api.open-meteo.com/v1/forecast` covers everything a weather widget needs: current values, the next 8 hours, 3–4 days, wind and gusts, precipitation, and sunrise/sunset. It needs no key and no new host. The free tier is non-commercial only, allows fewer than 10,000 calls per day, and requires the visible credit "Weather data by Open-Meteo.com" (CC BY 4.0). City-name search needs the geocoding API, which is a **new host**.

### Cited Findings
- Verified working single request (live, 2026-12-02):
  `https://api.open-meteo.com/v1/forecast?latitude=37.57&longitude=126.98&current=temperature_2m,apparent_temperature,weather_code,is_day,precipitation,wind_speed_10m,wind_direction_10m,wind_gusts_10m&hourly=temperature_2m,weather_code,precipitation_probability&forecast_hours=8&daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,precipitation_sum&forecast_days=4&timezone=auto`
  It returned `current`, `hourly` (8 entries), and `daily` (4 entries with `sunrise`/`sunset` such as `"2026-12-02T07:28"`), plus `utc_offset_seconds: 32400` and `timezone: "Asia/Seoul"`. — live response from [api.open-meteo.com](https://api.open-meteo.com/v1/forecast); parameter names per [Open-Meteo Docs](https://open-meteo.com/en/docs)
- Daily wind variables verified live: `daily=wind_speed_10m_max,wind_gusts_10m_max,wind_direction_10m_dominant` returned `km/h` / `°` units. Hourly `precipitation` returned `mm`. — live response, [api.open-meteo.com](https://api.open-meteo.com/v1/forecast)
- Current-variable list on the docs page: Temperature (2 m), Relative Humidity, Apparent Temperature, Is Day or Night, Precipitation, Rain, Showers, Snowfall, Weather code, Cloud Cover Total, Sea Level Pressure, Surface Pressure, Wind Speed (10 m), Wind Direction (10 m), Wind Gusts (10 m). — [Open-Meteo Docs](https://open-meteo.com/en/docs)
- "Current conditions are based on 15-minutely weather model data. Every weather variable available in hourly data, is available as current condition as well." The live response showed `"interval":900` and `"time":"2026-12-02T16:45"`. — [Open-Meteo Docs](https://open-meteo.com/en/docs)
- Other documented parameters: `forecast_days`, `forecast_hours`, `past_days`, `timezone`, `wind_speed_unit`, `temperature_unit`, `timeformat`. — [Open-Meteo Docs](https://open-meteo.com/en/docs)
- "The requested timezone's UTC offset at request time is returned as utc_offset_seconds and used for ISO 8601 timestamps and daily boundaries throughout the response." — [Open-Meteo Docs](https://open-meteo.com/en/docs)
- Free tier limits: "Less than 10'000 API calls per day, 5'000 per hour and 600 per minute". It is for non-commercial purposes only, and the user must accept CC-BY 4.0. Rate limits are applied by IP and application. The monthly limit is 300,000. — [Open-Meteo Terms](https://open-meteo.com/en/terms)
- Non-commercial examples: "Private or non-profit websites or apps that do not have subscriptions or advertising", personal home automation, and tip-jar donations are allowed. Commercial examples: apps with subscriptions or ads, and "Commercial products". — [Open-Meteo Terms](https://open-meteo.com/en/terms)
- Commercial use requires a paid plan with an API key on a different host: "an API key for the dedicated customer endpoint at customer-api." Weighting rule: "Requests for data covering more than 10 weather variables or extending over a period of more than 2 weeks for a single location are considered multiple API calls." — [Open-Meteo Pricing](https://open-meteo.com/en/pricing)
- Attribution: show "Weather data by Open-Meteo.com" linking to https://open-meteo.com/. "You must include a link next to any location Open-Meteo data are displayed." The location database is GeoNames (CC-BY). — [Open-Meteo Licence](https://open-meteo.com/en/licence)
- Privacy: the free API may log IPs and "webserver log files that may contain sensitive information such as geographical coordinates", which are deleted after 90 days. — [Open-Meteo Terms](https://open-meteo.com/en/terms)

### Inferences
- Pitfalls seen in the live response:
  - `forecast_hours=8` starts at the **current hour floor**. At 16:45 the first slot was 16:00. Request 9 hours and drop slot 0 if the widget should show only future hours.
  - Coordinates snap to the model grid: 37.57/126.98 came back as 37.55/127.0. Display the user's own place name, not the returned coordinates.
  - Times are local strings without an offset (`"2026-12-02T07:28"`). Interpret them using `utc_offset_seconds` from the response, not the PC timezone, because a user may pick a city in another zone.
  - Wind defaults to km/h. Pass `wind_speed_unit=ms` (or kmh/mph/kn) explicitly.
- The verified request uses 8 current + 3 hourly + 6 daily = 17 variables. Under the pricing-page rule this may count as about 2 calls per refresh. A refresh every 15 minutes (matching the 15-minute current data) is about 96–192 calls per day per user IP, far under 10,000/day.
- `timezone=auto` is required for daily boundaries and sunrise/sunset to be in the location's local time.
- If CoolDock is ever sold or carries ads, the free endpoint is no longer allowed. It would then need `customer-api.open-meteo.com` plus a key, which is a **[NEW HOST]** and an account.
- **[NEW HOST: geocoding-api.open-meteo.com]** is needed only for city-name search. Avoiding it: have the user type lat/lon, or ship an offline city list. GeoNames data is CC-BY, so it needs its own credit.

### Gaps
- I did not fetch the geocoding API docs page itself. Its host name comes from general knowledge of Open-Meteo, not from a page read this session.
- The docs page does not state whether the variable-count weighting from the pricing page also applies to the free tier. Treat it as applying.

## 2. WMO weather_code to condition/icon mapping

### Takeaway
Open-Meteo returns only numeric WMO codes. The docs publish the 28-code table below. Map each code to an icon on the client, and use `is_day` to pick sun or moon variants. **[NO NEW HOST]**

### Cited Findings
- Table, verified from the raw docs HTML: 0 Clear sky · 1 Mainly clear · 2 Partly cloudy · 3 Overcast · 45 Fog · 48 Depositing rime fog · 51/53/55 Light/Moderate/Dense drizzle · 56/57 Light/Dense freezing drizzle · 61/63/65 Slight/Moderate/Heavy rain · 66/67 Light/Heavy freezing rain · 71/73/75 Slight/Moderate/Heavy snowfall · 77 Snow grains · 80/81/82 Slight/Moderate/Violent rain showers · 85/86 Slight/Heavy snow showers · 95 Thunderstorm · 96 Thunderstorm with slight hail · 97 Heavy thunderstorm · 99 Thunderstorm with heavy hail. — [Open-Meteo Docs](https://open-meteo.com/en/docs)
- "Codes 96 and 99 are only reported by models with an explicit hail forecast, such as DWD ICON or UKMO. All other models derive thunderstorms from instability parameters and report codes 95 and 97." — [Open-Meteo Docs](https://open-meteo.com/en/docs)
- "The API only returns numeric weather codes. To display descriptions, map the codes on the client." The page provides a copyable JSON mapping. — [Open-Meteo Docs](https://open-meteo.com/en/docs)

### Inferences
- A practical icon grouping: 0 = sun/moon (by `is_day`); 1–2 = partly cloudy (day/night); 3 = cloud; 45/48 = fog; 51–57 = drizzle; 61–67 and 80–82 = rain; 71–77 and 85–86 = snow; 95–99 = thunder. Add a fallback icon for any unknown code.
- Code 97 does appear in Open-Meteo's table. Keep it.

### Gaps
- I did not fetch the WMO 4677 source document. The table above is Open-Meteo's published subset, which is what the API actually emits.

## 3. Computing sunrise/sunset locally (NOAA) as an alternative

### Takeaway
Sunrise and sunset can be computed offline with the NOAA/Meeus equations to about one minute of accuracy. However, `daily=sunrise,sunset` already arrives in the same Open-Meteo request at no extra cost, so local calculation is only worth it as an offline fallback. **[NO NEW HOST]**

### Cited Findings
- The NOAA calculators are "based on equations from Astronomical Algorithms, by Jean Meeus." — [NOAA GML Solar Calculator details](https://gml.noaa.gov/grad/solcalc/calcdetails.html)
- "The sunrise and sunset results are theoretically accurate to within a minute for locations between +/- 72° latitude, and within 10 minutes outside of those latitudes." — [NOAA GML](https://gml.noaa.gov/grad/solcalc/calcdetails.html)
- "For sunrise and sunset calculations, we assume 0.833° of atmospheric refraction." — [NOAA GML](https://gml.noaa.gov/grad/solcalc/calcdetails.html)
- NOAA notice: "we cannot guarantee its accuracy or functionality and will not be providing updates or technical support." — [NOAA GML](https://gml.noaa.gov/grad/solcalc/calcdetails.html)

### Inferences
- Polar day and polar night have no sunrise or sunset. Both local code and the UI must handle "none".
- The NOAA page also links spreadsheets containing the full equations. Port from those rather than from memory, and add a test against Open-Meteo's values for 2–3 cities.

### Gaps
- I did not check whether a maintained Rust crate implements NOAA sunrise/sunset. Searching crates.io (for example "sunrise") is a follow-up.

## 4. Time and progress widgets: year/month/day progress, week strip, flip clock, stopwatch, countdown, Pomodoro

### Takeaway
All of these are local calculations from the system clock and need no data source. **[NO NEW HOST]** The only design decisions are the progress definitions and using a monotonic clock for timers.

### Cited Findings
- No external source is needed or was consulted. Everything below is a design definition, listed under Inferences.

### Inferences
- Progress definition (recommended): `pct = (now − start) / (end − start) × 100`, using local time with half-open periods.
  - Year: start = Jan 1 00:00 local, end = next Jan 1 00:00. A leap year has 366 days automatically.
  - Month: first day 00:00 to the first day of the next month.
  - Day: 00:00 to the next 00:00. On DST-observing zones a day can be 23 or 25 hours, so compute with real instants, not `hour/24`. Korea has no DST, but the widget should still be correct elsewhere.
  - Clamp to 0–100. Show one decimal place for year and month, and a whole number for day.
- Week strip: 7 days around today. Start the week on Monday (ISO) or Sunday based on the user's locale or a setting. Highlight today. If desired, put ISO week number in the header.
- Flip clock: render HH:MM (optionally :SS) and animate only digits that change. Tick on wall-clock second boundaries.
- Stopwatch with tenths: measure elapsed time with a monotonic clock (Rust `std::time::Instant`), not wall-clock time, so system clock changes cannot break it. Redraw at about 10 Hz, or only while the widget is visible.
- Countdown: store the target as an absolute instant and compute `remaining = target − now` on each tick, so sleep or resume self-corrects. Notify when it reaches 0.
- Pomodoro "Focus 2/4": a state machine Focus(25) → Short break(5), repeated N=4 times, then Long break(15–30). The label is `Focus {k}/{N}`. Persist the phase and its end time so a restart resumes correctly. Each phase end triggers a toast (section 5).

### Gaps
- None material.

## 5. Water reminder every N minutes and Windows toast notifications from an unpackaged Rust app

### Takeaway
Toasts work without MSIX. Microsoft says the Windows App SDK local app-notification APIs work in unpackaged apps without package identity. The classic WinRT `ToastNotificationManager` route needs a registered AppUserModelID. The Windows Community Toolkit does this with `HKCU\Software\Classes\AppUserModelId\<AUMID>` plus `DisplayName` and `IconUri`. In Rust, the `tauri-winrt-notification` crate wraps the WinRT toast API with an AUMID argument. **[NO NEW HOST]**

### Cited Findings
- "The Windows App SDK app notifications APIs (local app notifications) work in both packaged and unpackaged apps and do **not** require package identity." — [Microsoft Learn: Features that require package identity](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/modernize-packaged-apps)
- The Windows Community Toolkit `ToastNotificationManagerCompat` "Works for all types of apps, even Win32 non-MSIX/sparse apps". For unpackaged apps it writes `Registry.CurrentUser.CreateSubKey(@"Software\Classes\AppUserModelId\" + win32Aumid)` with values `DisplayName` and `IconUri`. It also registers a COM activator under `SOFTWARE\Classes\CLSID\{GUID}\LocalServer32` so clicks on a toast can relaunch the app. — [CommunityToolkit source: ToastNotificationManagerCompat.cs](https://github.com/CommunityToolkit/WindowsCommunityToolkit/blob/main/Microsoft.Toolkit.Uwp.Notifications/Toasts/Compat/ToastNotificationManagerCompat.cs)
- The Rust crate `tauri-winrt-notification` (0.5.x) is "An incomplete wrapper over the WinRT toast api". It is used as `Toast::new("Your AppUserModeId").title(..).text1(..).sound(..).show()` and has a built-in `Toast::POWERSHELL_APP_ID` fallback. — [tauri-apps/winrt-notification README](https://github.com/tauri-apps/winrt-notification)

### Inferences
- Lightest path for CoolDock: on first run, write `HKCU\Software\Classes\AppUserModelId\CoolDock` (DisplayName=CoolDock, IconUri=path to a .png/.ico), then send toasts with that AUMID via `tauri-winrt-notification` or direct `windows`-crate WinRT calls. This needs no admin rights because it is HKCU only. Remove the key on uninstall.
- Skip the COM activator unless toast buttons such as "Snooze" or "Drank" must reach the app when it is closed. A widget app is resident anyway, so in-process handling of the `Activated` event is enough.
- Avoid the `POWERSHELL_APP_ID` fallback. The toast would show "Windows PowerShell" as the sender, which is confusing.
- Fallback if toasts fail (for example, Focus Assist or Do Not Disturb suppresses them): show an in-widget pulse or badge, or use a tray balloon via `Shell_NotifyIcon` (Win32, older style).
- Water reminder: use an interval timer from the last "drank" press or app start, with the next due time stored as an absolute instant. Optionally add quiet hours. One toast is sent per due time, with no catch-up flood after sleep.

### Gaps
- The Microsoft page that documented the older "Start menu shortcut with System.AppUserModel.ID" requirement for unpackaged toasts now returns 404. I could not re-verify that requirement from a primary source this session. The registry-AUMID method above is evidenced by the Toolkit source, and Microsoft's statement covers only the Windows App SDK API.
- Using the Windows App SDK `AppNotificationManager` from Rust requires the Windows App SDK runtime or bootstrapper. I did not research how to bundle it for an unpackaged Rust app.
- I did not verify which Windows build first supported the registry-only AUMID (without a shortcut). Windows 11 is the target, so it is likely fine but unverified.

## 6. Local calendar, agenda and reminders without an account

### Takeaway
Reading the Windows calendar store (`AppointmentStore`) from an unpackaged app is very likely **not** possible, because it requires the `appointments` manifest capability, and capabilities come from a package manifest. The realistic no-account paths are the app's own event or reminder list, or importing a local .ics file. **[NO NEW HOST]** A subscribed web ICS URL would be a new host per URL.

### Cited Findings
- `AppointmentManager.RequestStoreAsync(AppointmentStoreAccessType)` requires the capability `appointments`. — [Microsoft Learn: AppointmentManager.RequestStoreAsync](https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.appointments.appointmentmanager.requeststoreasync)
- "APIs that require package identity … are supported only in desktop apps that are packaged using MSIX". The page's list "might not be comprehensive". A grep of that page found no Appointments entry. — [Microsoft Learn: WinRT APIs not supported in desktop apps](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/winrt-api-desktop-app-support)

### Inferences
- Because declared capabilities live in a package manifest, an unpackaged app cannot declare `appointments`. That makes AppointmentStore unavailable without MSIX or sparse-package identity. This is an inference: the list is not comprehensive and I found no explicit statement either way. Even with identity, the store holds only calendars the Windows Calendar or Outlook apps sync, which usually means an account.
- Recommendation: build an app-own agenda (a local JSON or SQLite list of events and reminders) and optionally offer "Import .ics" as a file picker plus local parse (VEVENT DTSTART/DTEND/SUMMARY/RRULE). RRULE expansion is the hard part, so use a crate or support only simple rules at first.
- Reminders reuse the toast path from section 5.

### Gaps
- No primary source explicitly says "AppointmentStore fails without package identity". An empirical test with an unpackaged Rust build would settle it.
- I did not verify whether classic Outlook COM can enumerate calendar items. It is likely possible if classic Outlook is installed, but it is fragile; see section 7.

## 7. Mail unread count without login

### Takeaway
Not feasible in general. The only local route is classic Outlook desktop via COM (`Folder.UnReadItemCount`), and it works only if classic Outlook is installed and already signed in. The built-in Windows Mail app and new Outlook offer no local API that I could source. Recommendation: drop it or mark it "not supported". **[NO NEW HOST]** (No IMAP or Graph, which would need login.)

### Cited Findings
- The Outlook object model exposes `Folder.UnReadItemCount` (Outlook VBA/COM). — [Microsoft Learn: Folder.UnReadItemCount property (Outlook)](https://learn.microsoft.com/en-us/office/vba/api/outlook.folder.unreaditemcount)

### Inferences
- Classic Outlook COM automation from Rust is possible but triggers Outlook to start. It may show Outlook's programmatic-access security prompt depending on antivirus state, and it is useless for users of new Outlook or webmail. Its value is not worth its cost for a widget.

### Gaps
- I could not fetch a primary source stating that new Outlook for Windows has no COM object model (the FAQ URL 404'd). I also found no source on the Windows Mail app, which has been retired in favor of new Outlook. Both claims are unverified here.

## 8. Currency exchange rates and stock quotes without a key

### Takeaway
Currency is feasible without a key, but either option is a **new host**. The ECB publishes a free daily XML of about 30 currencies against EUR, and Frankfurter is a free, no-key, open-source JSON API over ECB and other central banks. Rates are once-daily reference rates. Stock quotes: I found no reliable, legal, no-key primary source. Mainstream free tiers all require an API key (an account). Recommendation: skip stocks.

### Cited Findings
- **[NEW HOST: www.ecb.europa.eu]** `https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml` returned (live) a `gesmes:Envelope` with `<Cube time='2026-12-01'>` and `<Cube currency='USD' rate='1.0907'/>` … (EUR base, about 30 currencies, one date per business day). — [ECB eurofxref-daily.xml](https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml)
- **[NEW HOST: api.frankfurter.dev]** `https://api.frankfurter.dev/v1/latest?base=USD&symbols=KRW,EUR,JPY` returned (live) `{"amount":1.0,"base":"USD","date":"2026-12-01","rates":{"EUR":0.91684,"JPY":159.87,"KRW":1327.45}}`. — [Frankfurter](https://frankfurter.dev/)
- Frankfurter: "No API key needed". It covers "219 currencies … from 112 central banks and other official sources". It is "rate-limited to prevent abuse, but there are no quotas". It is open source, "Free for commercial use", and self-hostable with Docker. "Provider endpoints and figures remain subject to that provider's terms." It has v2 endpoints such as `/v2/rates?base=usd`. — [Frankfurter](https://frankfurter.dev/) (summary extracted by an LLM scraper, so verify the v1/v2 details on the docs page)
- Stocks: comparison articles list Alpha Vantage (5 calls/min, 15-min delay), Finnhub (60 calls/min), and Twelve Data (800/day) as the free tiers. All of these are keyed services. — [dev.to comparison (secondary)](https://dev.to/nexgendata/best-free-stock-market-apis-and-data-tools-in-2026-a-developers-honest-comparison-1926). One vendor (Shibui Finance) claims "Free, no API key" end-of-day US equities. — [shibui.finance (vendor self-claim)](https://shibui.finance/guide-financial-data-api)

### Inferences
- If one currency host is accepted, Frankfurter gives a simpler JSON API and any base currency, including KRW-based views. The ECB is the primary source but is EUR-base only, needs cross-rate math (`USD→KRW = KRW/USD`), and lacks some currencies. Either way, refresh at most a few times a day and cache, because the data is daily.
- Show the rate date ("as of 2026-12-01") so users do not mistake reference rates for live rates.
- Stocks: Yahoo-style scraping is legally grey (against the terms of service) and breaks often. Keyed APIs require the user to create an account, and no-key vendors are small with unclear longevity. Keep stocks out of scope, or make it "bring your own key" later.

### Gaps
- I did not fetch the ECB's reuse or copyright terms for the reference-rate feed, so they are unverified here. ECB rates are generally free to reuse with source credit, but this was not checked this session.
- I did not read the Frankfurter docs page or its exact rate-limit numbers. The api.frankfurter.app legacy host's status was not checked.
- I did not verify any stock source's terms from a primary page.

## 9. Contributions/habit heatmap as a local habit tracker

### Takeaway
This is purely local. Store one record per habit per day and render a GitHub-style grid of 7 rows (weekdays) by about 53 columns (weeks). **[NO NEW HOST]**

### Cited Findings
- No external source is needed or was consulted.

### Inferences
- Data: `habit_id, date (local YYYY-MM-DD), count`. Store dates in local time so "today" matches the user's day.
- Grid: column = week index from (today − 52 weeks) aligned to the week start, row = weekday. Use 4–5 intensity buckets: 0, then quantiles or fixed thresholds of count. Show streak = consecutive days with count > 0 ending today or yesterday.
- The same store can back the water reminder (glasses per day) and Pomodoro (focus sessions per day), which gives free heatmaps for those.

### Gaps
- None material.
