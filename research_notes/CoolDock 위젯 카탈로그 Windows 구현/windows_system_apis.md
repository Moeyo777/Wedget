# Windows 11 system-status and quick-control APIs for an unpackaged Rust widget app (windows-sys 0.61 / windows 0.62)

Scope note: Windows 11 24H2/25H2, unpackaged (no MSIX identity), standard user (no admin), no account. Labels used below:
- READ = only reads state. CHANGE = changes a system setting. PERSISTENT = survives reboot / is visible to the rest of the OS.
- UNDOCUMENTED = no public Microsoft contract. Per project rule, anything marked CHANGE+PERSISTENT or UNDOCUMENTED needs explicit user approval before it ships.
- SOURCE DISCLOSURE: pages actually opened this session were the Radio.RequestAccessAsync page, the WinRT desktop-support list, Launch Snipping Tool, Peak Meters, WmiSetBrightness, GetPhysicalMonitorsFromHMONITOR, the Wi-Fi/location changes page, the Win32 dark-mode page, SendInput, Clipboard Formats, the van Eerde archived blog and the Night-Light Q&A. Other links (search results) were seen as snippets only. Microsoft reference links in sections 1, 2, 3, 4 (SYSTEM_POWER_STATUS, Power Setting GUIDs), 6, 12 (GetKeyboardLayout, ActivateKeyboardLayout, ImmGetConversionStatus), 13 (search-ms, ShellExecuteW) and 14 point to canonical API pages, and the field and flag details there come from background knowledge. These pages were NOT opened this session. Treat those details as "standard API facts, verify before quoting".
- windows-rs feature names are from background knowledge of the windows-rs crate layout (not re-verified per item this session). Check each one with the official feature search at https://microsoft.github.io/windows-rs/features before adding to Cargo.toml. COM interfaces (IAudioEndpointVolume and others) need the `windows` crate. `windows-sys` has only flat functions, structs and constants.

## Cross-cutting finding: which WinRT APIs an unpackaged app can use

### Takeaway
Microsoft lists the WinRT APIs that need package identity or that desktop apps cannot use. Windows.Devices.Radios and Windows.Devices.Power.Battery are not on either list, so an unpackaged app can call them. SharedStorageAccessManager is on the identity list, and that limits the Snipping Tool integration.

### Cited Findings
- Microsoft keeps a reference list of WinRT APIs "not supported in desktop apps" and a section "APIs that require package identity"; these "are supported only in desktop apps that are packaged". `Windows.ApplicationModel.DataTransfer.SharedStorageAccessManager` is on the identity list. Radios and Power.Battery do not appear in either list (grep of the fetched page) — [WinRT APIs not supported in desktop apps](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/winrt-api-desktop-app-support)
- The page says the list "might not be comprehensive" — [same](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/winrt-api-desktop-app-support)

### Inferences
- An API missing from these lists is likely to work unpackaged, but it is not guaranteed. Run a quick smoke test on the target build.
- Any WinRT method that shows UI (consent prompts, launchers) from a desktop app may need `IInitializeWithWindow` with the widget's HWND. That is the general desktop-app pattern, as the Snipping Tool doc shows for `LauncherOptions`.
- Summary risk table for approval gating (synthesised from the sections below; see each section for sources):

| Item | READ/CHANGE | Persistent? | Documented? | Admin? | Notes |
|---|---|---|---|---|---|
| CPU (GetSystemTimes) | READ | – | Yes | No | cheapest |
| RAM (GlobalMemoryStatusEx) | READ | – | Yes | No | |
| Net (GetIfTable2/GetIfEntry2) | READ | – | Yes | No | filter virtual/filter rows |
| Battery (GetSystemPowerStatus / AggregateBattery) | READ | – | Yes | No | |
| CPU temp | – | – | No user-mode API | Yes / driver | drop or "N/A" |
| Volume/mute (IAudioEndpointVolume) | CHANGE | Yes (endpoint volume) | Yes | No | user-initiated |
| Default output switch (IPolicyConfig) | CHANGE | Yes, system-wide | **No (undocumented)** | No | needs approval; fallback ms-settings:sound |
| Mic meter (meter only) | READ | – | Yes | No | reads 0 without an active stream |
| Mic meter (open capture stream) | READ (records) | – | Yes | No | triggers mic indicator; opt-in |
| Brightness WMI / DDC-CI | CHANGE | Yes (panel policy / monitor NVRAM) | Yes | Probably no (unverified) | DDC slow |
| Radios SetStateAsync | CHANGE | Yes | Yes | No | RequestAccessAsync first |
| Wi-Fi SSID (wlanapi) | READ | – | Yes | No, but **location consent** on 24H2+ | prompt + location icon |
| Night light (CloudStore blob) | CHANGE | Yes | **No (undocumented)** | No | needs approval; fallback ms-settings:nightlight |
| Dark/light (Personalize regs) | CHANGE | Yes | Registry write undocumented | No | needs approval |
| Keyboard layout / IME | READ / transient CHANGE | No | Partly (cross-process IME trick undocumented) | No | UIPI |
| ms-screenclip / search-ms / https | launch | No | Yes | No | screenclip result needs identity |
| Recent / Downloads | READ | – | Yes | No | |
| Emoji panel / clipboard | transient | No (clipboard history) | Yes | No | focus/UIPI |

### Gaps
- No windows-rs-specific issue thread was found that confirms Radios or Battery work unpackaged. This is inferred from the Microsoft list only.

---

## 1. CPU usage % over time (GetSystemTimes vs PDH)

### Takeaway
Use `GetSystemTimes` (kernel32) and take deltas between ticks. It is one cheap call, needs no setup or admin, and is READ only. Use PDH only if the number must match Task Manager exactly ("% Processor Utility"). PDH costs more setup, needs two samples, and counter names are localized on Korean Windows unless you use `PdhAddEnglishCounterW`.

### Cited Findings
- `GetSystemTimes(lpIdleTime, lpKernelTime, lpUserTime)` returns system-wide idle, kernel and user FILETIMEs. Kernel time includes idle time. (kernel32.dll, processthreadsapi.h) — [GetSystemTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getsystemtimes)
- PDH: `PdhOpenQuery` / `PdhAddEnglishCounterW` / `PdhCollectQueryData` / `PdhGetFormattedCounterValue`. A rate counter needs two collections before it returns a valid value. `PdhAddEnglishCounter` exists so that counter paths work on non-English systems — [PdhAddEnglishCounterW](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhaddenglishcounterw)

### Inferences
- Formula: `busy% = 1 - Δidle / (Δkernel + Δuser)`, because kernel already includes idle.
- Per-tick cost: GetSystemTimes is one syscall, negligible even at 1 Hz. PDH collection is heavier, with a perflib provider round trip. Neither needs admin.
- Win8+ Task Manager shows "% Processor Utility" (frequency-scaled), which can read higher than the "% Processor Time" you get from GetSystemTimes. This is background knowledge and not verified this session.
- windows-sys feature: `Win32_System_Threading` (GetSystemTimes), `Win32_Foundation` (FILETIME); PDH: `Win32_System_Performance`.

### Gaps
- No benchmark numbers were found for the per-call cost of either API.

---

## 2. RAM usage % (GlobalMemoryStatusEx)

### Takeaway
Call `GlobalMemoryStatusEx`, setting `dwLength = size_of::<MEMORYSTATUSEX>()` first. `dwMemoryLoad` is a ready-made 0–100 %. It is READ only, costs almost nothing and needs no admin.

### Cited Findings
- `MEMORYSTATUSEX.dwMemoryLoad` is the approximate percentage of physical memory in use. `ullTotalPhys` and `ullAvailPhys` are in bytes. The caller must set `dwLength` before the call. (kernel32.dll, sysinfoapi.h) — [GlobalMemoryStatusEx](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-globalmemorystatusex)

### Inferences
- Pitfall: if `dwLength` is left at 0, the call fails. windows-sys feature: `Win32_System_SystemInformation`.
- Task Manager's "In use" figure can differ slightly from `(Total - Avail)` because of compressed and standby memory. This is background knowledge.

### Gaps
- None material.

---

## 3. Network throughput up/down (GetIfTable2 / GetIfEntry2)

### Takeaway
Poll `GetIfEntry2` for the chosen interface, or `GetIfTable2` and free the table with `FreeMibTable`. Take deltas of the 64-bit `InOctets`/`OutOctets` per second. To pick the active adapter, filter to hardware interfaces that are up, then prefer the interface the route table uses (`GetBestInterfaceEx` to a public IP, which sends no packets). READ only, no admin.

### Cited Findings
- `GetIfTable2` returns a `MIB_IF_TABLE2` of `MIB_IF_ROW2`, which the caller must free with `FreeMibTable` (iphlpapi.dll, netioapi.h) — [GetIfTable2](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/nf-netioapi-getiftable2)
- `MIB_IF_ROW2` has `InOctets`/`OutOctets` (ULONG64), `Type`, `OperStatus`, `MediaConnectState` and `InterfaceAndOperStatusFlags` (including `HardwareInterface`, `FilterInterface`) — [MIB_IF_ROW2](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/ns-netioapi-mib_if_row2)
- `GetIfEntry2` refreshes a single row by `InterfaceLuid` or `InterfaceIndex` — [GetIfEntry2](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/nf-netioapi-getifentry2)

### Inferences
- Adapter choice: skip loopback (`IF_TYPE_SOFTWARE_LOOPBACK`), skip rows where `HardwareInterface == false` or `FilterInterface == true`, because filter and LWF rows duplicate the counters of the real NIC. Require `OperStatus == IfOperStatusUp`. Among the rest, prefer the index returned by `GetBestInterfaceEx`. Otherwise sum the qualifying rows.
- Pitfall: VPN and Hyper-V vSwitch adapters duplicate traffic. Summing every row double-counts.
- windows-sys features: `Win32_NetworkManagement_IpHelper`, `Win32_NetworkManagement_Ndis` (NET_LUID, IF_OPER_STATUS), `Win32_Networking_WinSock` (for GetBestInterfaceEx's SOCKADDR).

### Gaps
- No Microsoft statement on the cost of a GetIfTable2 call was found. At 1 Hz it is commonly treated as cheap, but that is not verified.

---

## 4. Battery % and charging state

### Takeaway
Use `GetSystemPowerStatus` (kernel32). It is the simplest, READ only, and cheap. Use WinRT `Battery.AggregateBattery.GetReport()` when you need mWh and charge rate. It is not on the desktop-unsupported list. Register `RegisterPowerSettingNotification(GUID_BATTERY_PERCENTAGE_REMAINING / GUID_ACDC_POWER_SOURCE)` instead of fast polling.

### Cited Findings
- `SYSTEM_POWER_STATUS`: `ACLineStatus` (0 offline, 1 online, 255 unknown), `BatteryFlag` (8 = charging, 128 = no system battery, 255 = unknown), `BatteryLifePercent` (0–100, 255 = unknown), `SystemStatusFlag` (1 = battery saver on) — [SYSTEM_POWER_STATUS](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-system_power_status); [GetSystemPowerStatus](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getsystempowerstatus)
- `Battery.AggregateBattery` "represents an aggregate of all battery controllers connected to the device". `GetReport()` returns a `BatteryReport` with `RemainingCapacityInMilliwattHours`, `FullChargeCapacityInMilliwattHours`, `ChargeRateInMilliwatts` and `Status`. The values are nullable, and the level is remaining/full — [Get battery information](https://learn.microsoft.com/en-us/windows/uwp/devices-sensors/get-battery-info); [Battery.AggregateBattery](https://learn.microsoft.com/en-us/uwp/api/windows.devices.power.battery.aggregatebattery)
- A Q&A thread reports inconsistent GetReport values on HoloLens 2 — [Q&A](https://learn.microsoft.com/fr-fr/answers/questions/1555449/issue-with-values-returned-by-battery-getreport())
- Power-setting notifications: `RegisterPowerSettingNotification` with `GUID_BATTERY_PERCENTAGE_REMAINING` delivers `WM_POWERBROADCAST/PBT_POWERSETTINGCHANGE` — [Power Setting GUIDs](https://learn.microsoft.com/en-us/windows/win32/power/power-setting-guids)

### Inferences
- Desktops return `BatteryFlag = 128`. Hide the widget, or show "AC", in that case.
- windows-sys feature: `Win32_System_Power`. windows feature: `Devices_Power` (+ `Foundation`).

### Gaps
- No primary source was found confirming that `Battery.AggregateBattery` works unpackaged (inferred from the unsupported-list absence only).

---

## 5. CPU/GPU temperature without admin or driver

### Takeaway
There is no reliable non-admin, driverless way to read the CPU temperature. `MSAcpi_ThermalZoneTemperature` (root\WMI) usually needs elevation, is firmware-dependent, and often reports an ACPI zone rather than the CPU die. Real CPU die temperatures need ring-0 MSR access through a kernel driver, as in LibreHardwareMonitor/WinRing0. GPU is a partial exception, through vendor user-mode SDKs (NVAPI/NVML, AMD ADLX), which are not a Windows API.

### Cited Findings
- Users report that querying MSAcpi_ThermalZoneTemperature (root\WMI) gives access denied unless elevated, that some OEMs block it, and that the value comes from a board zone, not the CPU — [yomotherboard thread](https://yomotherboard.com/?p=465037); [Microsoft Q&A](https://learn.microsoft.com/en-ca/answers/questions/4323807/how-do-i-get-exact-cpu-temps-using-cmd-wmic)
- The class can list several zones (for example CPUZ, GFXZ), so mapping a zone to the CPU is machine-specific — [HP forum](https://h30434.www3.hp.com/t5/Unanswered-Topics-Notebook/Thermal-Zone/td-p/8067486)
- ACPI thermal zones report temperature through firmware plus OS/driver cooperation — [ACPI-defined devices](https://learn.microsoft.com/windows-hardware/drivers/bringup/acpi-defined-devices)

### Inferences
- Confirmed expectation: drop CPU temperature from the MVP, or show "not available".
- Background knowledge, not verified this session: the PDH counter `\Thermal Zone Information(*)\Temperature` exists on many machines and can be read without admin, but it carries the same ACPI-zone values (in Kelvin), so it is a weak fallback. On NVIDIA, NVML `nvmlDeviceGetTemperature` works without admin when the driver is installed. Both need validation on the target hardware.
- WinRing0-style drivers are flagged by Defender as vulnerable drivers. Do not ship one.

### Gaps
- No Microsoft-documented user-mode CPU temperature API was found.

---

## 6. Master volume, mute, output device name, default-device switching

### Takeaway
Master volume and mute use the documented `IAudioEndpointVolume` on the default render `IMMDevice`. The device name comes from `IMMDevice::OpenPropertyStore` plus `PKEY_Device_FriendlyName`. Both work without admin. Setting volume or mute is a CHANGE to user-visible audio state, and that state persists for the endpoint. Switching the default output device has no public API. Only the UNDOCUMENTED `IPolicyConfig` COM interface does it, which is high-risk and PERSISTENT.

### Cited Findings
- `IAudioEndpointVolume`: `GetMasterVolumeLevelScalar`/`SetMasterVolumeLevelScalar(0.0–1.0, eventContext)`, `GetMute`/`SetMute`, `RegisterControlChangeNotify` (callback `IAudioEndpointVolumeCallback`). Obtained through `IMMDevice::Activate` — [IAudioEndpointVolume](https://learn.microsoft.com/en-us/windows/win32/api/endpointvolume/nn-endpointvolume-iaudioendpointvolume)
- `IMMDeviceEnumerator::GetDefaultAudioEndpoint(eRender, eConsole)` and `RegisterEndpointNotificationCallback` (`IMMNotificationClient::OnDefaultDeviceChanged`) — [IMMDeviceEnumerator](https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nn-mmdeviceapi-immdeviceenumerator)
- `PKEY_Device_FriendlyName` is read from the endpoint property store opened with `STGM_READ` — [PKEY_Device_FriendlyName](https://learn.microsoft.com/en-us/windows/win32/coreaudio/pkey-device-friendlyname)
- Searches for an official `IPolicyConfig` reference returned nothing. No Microsoft documentation exists — (search returned no Microsoft page; see Gaps)

### Inferences
- Pass your own GUID as `eventContext` in `SetMasterVolumeLevelScalar`. That lets the change callback ignore echoes of your own changes.
- COM must be initialized on the calling thread (`CoInitializeEx`). `IAudioEndpointVolumeCallback` fires on an audio-service thread, so marshal results to the UI thread.
- windows crate features: `Win32_Media_Audio`, `Win32_Media_Audio_Endpoints`, `Win32_System_Com`, `Win32_System_Com_StructuredStorage`, `Win32_UI_Shell_PropertiesSystem`, `Win32_Devices_FunctionDiscovery` (PKEY_Device_FriendlyName), `Win32_Foundation`.
- IPolicyConfig (background knowledge, unverified this session): CLSID `{870af99c-171d-4f9e-af0d-e63df40c2bc9}` (PolicyConfigClient), method `SetDefaultEndpoint(deviceId, ERole)`. Open-source switchers such as EarTrumpet and SoundSwitch use it. The vtable has changed across Windows versions in the past. Flag it UNDOCUMENTED + PERSISTENT (it changes the system default device for every app) and gate it behind user approval. The safe alternative is to open `ms-settings:sound` or the Win+Ctrl+V quick-settings flyout.

### Gaps
- Not verified whether the IPolicyConfig vtable is unchanged on 24H2/25H2.

---

## 7. Microphone input level meter (IAudioMeterInformation on the capture endpoint)

### Takeaway
`IAudioMeterInformation` activated on the default `eCapture` endpoint is a documented READ API. On most consumer microphones (no hardware peak meter) it reads 0.0 unless some client has an active capture stream on that device. Reading the meter by itself does not open a capture stream, so it most likely does not show the mic-in-use indicator. It also gives no live level when nobody else is recording. To get a live meter you must open a capture stream (`IAudioClient` in shared mode), and that is real microphone access. Expect the taskbar mic icon, an entry in "Recent activity", and dependence on "Let desktop apps access your microphone".

### Cited Findings
- "For a capture device, the value retrieved from the peak meter represents the maximum sample value encountered in the input stream from the device." With a hardware peak meter it works in shared and exclusive mode. A software meter is active only in shared mode and "always reports a peak value of 0.0" in exclusive mode. The sample uses eRender and notes that you can switch to eCapture — [Peak Meters](https://learn.microsoft.com/en-us/windows/win32/coreaudio/peak-meters)
- A comment (2014-03-12, shown as "Anonymous" in the archive, likely the blog author answering a reader) on Microsoft audio dev Matthew van Eerde's archived blog: "If there are no active streams on a device without hardware peak metering, the meter value is always 0. For playback devices this is correct! But for recording devices this is a pain." Hardware-metered devices are "always accurate" — [van Eerde blog archive (comments)](https://learn.microsoft.com/en-us/archive/blogs/matthew_van_eerde/getting-peak-meters-and-volume-settings-for-all-apps-and-audio-devices-on-the-system). Note: a 2014 blog comment, not current reference documentation.
- `IAudioMeterInformation::QueryHardwareSupport` reports whether metering is in hardware — [IAudioMeterInformation](https://learn.microsoft.com/en-us/windows/win32/api/endpointvolume/nn-endpointvolume-iaudiometerinformation)
- The mic icon appears in the taskbar notification area "when an app on Windows 11 begins recording audio", for both desktop and Store apps. Settings > Privacy & security > App permissions has "Recent activity" (last 7 days). Desktop apps need "Let desktop apps access your microphone" — [Microsoft Support: microphone permissions](https://support.microsoft.com/en-us/windows/turn-on-app-permissions-for-your-microphone-94991183-f69d-b4cf-4679-c98ca45f577a); [MakeUseOf](https://www.makeuseof.com/windows-11-apps-camera-microphone-use/)
- Per-app desktop privacy controls for mic, camera and location are rolling out through Insider builds (2025–2026) — [BleepingComputer](https://bleepingcomputer.com/news/microsoft/microsoft-tests-new-privacy-controls-for-windows-11-desktop-apps); [Windows Latest, Aug 2026](https://windowslatest.com/2026/08/19/windows-11-is-getting-a-major-privacy-upgrade-blocks-apps-spying-on-your-camera-and-mic-with-new-controls)

### Inferences
- Design choice: (a) a passive meter (meter-only, which shows activity only while another app records). That is privacy-clean and most likely triggers no indicator. (b) An active meter (open IAudioClient capture, discard samples). This counts as recording from the OS's point of view. Tell the user, and make it opt-in.
- Opening a capture stream only to meter it should be treated as "recording" for consent purposes even if samples are discarded. The OS cannot tell the difference.

### Gaps
- No primary source explicitly states whether activating `IAudioMeterInformation` alone on a capture endpoint registers with CapabilityAccessManager (the in-use indicator). Verify locally: activate the meter only, poll for 10 s, then check the taskbar icon and Settings > Microphone > Recent activity.

---

## 8. Display brightness (laptop panel vs external DDC/CI)

### Takeaway
For the internal panel, use WMI `root\wmi`: `WmiMonitorBrightness` (READ: `CurrentBrightness`, `Level[]`) and `WmiMonitorBrightnessMethods.WmiSetBrightness(Timeout, Brightness%)` (CHANGE, persists as the current power-plan brightness). External monitors use the Monitor Configuration API (dxva2.dll: `GetPhysicalMonitorsFromHMONITOR` → `GetMonitorBrightness`/`SetMonitorBrightness`) over DDC/CI. That writes to the monitor's own settings (PERSISTENT on the monitor) and is slow per call.

### Cited Findings
- `WmiSetBrightness(uint32 Timeout /*seconds*/, uint8 Brightness /*percent*/)`, namespace Root\wmi, WmiProv.dll, returns 0 on success. The page does not mention privileges — [WmiSetBrightness](https://learn.microsoft.com/en-us/windows/win32/wmicoreprov/wmisetbrightness-method-in-class-wmimonitorbrightnessmethods); [WmiMonitorBrightness](https://learn.microsoft.com/en-us/windows/win32/wmicoreprov/wmimonitorbrightness)
- A community gist claims WmiSetBrightness "requires administrative privileges" and notes that some displays do not support WMI brightness. This is not an official source — [gist](https://gist.github.com/ErikPlachta/01030475999503e89abf4790dad65191)
- With two monitors, WMI can return several instances, and "Not supported" errors come from calling on the wrong one — [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/1190063/trying-to-change-brightness-on-my-desktop-screens)
- `GetPhysicalMonitorsFromHMONITOR` (Dxva2.dll, desktop apps only). One HMONITOR can map to several physical monitors. Handles must be released with `DestroyPhysicalMonitors` — [GetPhysicalMonitorsFromHMONITOR](https://learn.microsoft.com/en-us/windows/win32/api/physicalmonitorenumerationapi/nf-physicalmonitorenumerationapi-getphysicalmonitorsfromhmonitor); [SetMonitorBrightness](https://learn.microsoft.com/en-us/windows/win32/api/highlevelmonitorconfigurationapi/nf-highlevelmonitorconfigurationapi-setmonitorbrightness)

### Inferences
- The admin claim conflicts with common practice. `Get-CimInstance -Namespace root/wmi WmiMonitorBrightnessMethods | Invoke-CimMethod WmiSetBrightness` is widely run from a normal PowerShell. Treat it as "probably works non-admin, verify on target". In Rust, use the `wmi` crate or `windows` `Win32_System_Wmi` (IWbemServices::ExecMethod).
- DDC/CI pitfalls (background knowledge): each call can take tens of ms or more, so never call it on the UI thread. Some monitors or docks/KVMs do not pass DDC/CI. Repeated writes go to monitor NVRAM, so debounce slider drags.
- windows features: `Win32_Devices_Display` (monitor configuration), `Win32_Graphics_Gdi` (EnumDisplayMonitors/HMONITOR).

### Gaps
- No primary Microsoft statement about the WMI root\wmi ACL for WmiSetBrightness under a standard user. Test locally.

---

## 9. Wi-Fi and Bluetooth radio on/off; Wi-Fi SSID

### Takeaway
`Windows.Devices.Radios.Radio` (`GetRadiosAsync`, `Kind`, `State`, `StateChanged`, `RequestAccessAsync`, `SetStateAsync`) is probably usable from an unpackaged app. The only evidence is that it is absent from Microsoft's non-comprehensive "not supported / needs identity" lists, and no direct confirmation was found, so smoke-test it first. Enumerating and reading state "are always allowed regardless of access status". Changing state needs `RequestAccessAsync() == Allowed` and is a CHANGE to the device radio, which persists like an Action Center toggle. Important 24H2+ pitfall: Microsoft documents (in future tense, as planned for the fall-2024 feature release, with "details might change") that reading the SSID through `WlanQueryInterface(wlan_intf_opcode_current_connection)` returns `ERROR_ACCESS_DENIED` unless the user granted precise location. The first call shows a one-time system location prompt, and calls show up in the location in-use icon and recent activity.

### Cited Findings
- `RequestAccessAsync` "may prompt the user the first time access is requested". Permission "is only required for radio state changes via SetStateAsync. Radio enumeration and state reading are always allowed regardless of access status". Call it once per session and cache the result — [Radio.RequestAccessAsync](https://learn.microsoft.com/en-us/uwp/api/windows.devices.radios.radio.requestaccessasync)
- Radio docs: call RequestAccessAsync from the UI thread before SetStateAsync. `DeniedBySystem` commonly means the user lacks permission over that radio. `DeniedByUser` means the radio privacy setting is off. `GetRadiosAsync` returns radios that existed at launch — [Radio class](https://learn.microsoft.com/en-us/uwp/api/windows.devices.radios.radio?view=winrt-18362); [RadioAccessStatus](https://learn.microsoft.com/en-us/uwp/api/windows.devices.radios.radioaccessstatus?view=winrt-22621)
- windows-rs exposes `Radio::RequestAccessAsync() -> Result<IAsyncOperation<RadioAccessStatus>>` and `GetRadiosAsync` — [windows-docs-rs Radio](https://microsoft.github.io/windows-docs-rs/doc/windows/Devices/Radios/struct.Radio.html)
- Wi-Fi/location change: without precise-location consent, `WlanGetAvailableNetworkList`, `WlanGetNetworkBssList`, `WlanScan` and `WlanQueryInterface` (opcode `wlan_intf_opcode_current_connection`) return `ERROR_ACCESS_DENIED`. A one-time-per-app prompt appears if the process runs in user context outside System32. "Calls to these APIs will appear in the in-use system tray and location recent activity." To get the SSID, Microsoft recommends `WlanConnectionProfileDetails.GetConnectedSsid`. Rollout went to the fall-2024 feature release (24H2) — [Changes to API behavior for Wi-Fi access and location](https://learn.microsoft.com/en-us/windows/win32/nativewifi/wi-fi-access-location-changes)

### Inferences
- SSID path for the widget: `NetworkInformation.GetInternetConnectionProfile()` → `WlanConnectionProfileDetails.GetConnectedSsid()` (WinRT, windows feature `Networking_Connectivity`). This is Microsoft's recommended route. It is not on the identity-required list, but whether it is location-gated for unpackaged apps is not stated. Test it. Fallback: show the profile name (`ConnectionProfile.ProfileName`, usually equal to the SSID) without SSID APIs.
- Radios via windows crate features: `Devices_Radios`, `Foundation`, `Foundation_Collections`. Block on `.get()` on a worker thread. The consent prompt may need a foreground window.
- Hardware/airplane-mode switches can make `SetStateAsync` return `RadioAccessStatus`/state errors. Reflect the actual `State` after the call rather than assuming success.
- Radio toggles are system-wide and persistent until changed. Mark them as CHANGE (user action required, which is natural for a toggle).

### Gaps
- No Stack Overflow or GitHub report was found confirming the actual `RequestAccessAsync` result for an unpackaged Rust process on 24H2. Smoke-test it.
- Not confirmed whether `GetConnectedSsid` also triggers the location prompt for unpackaged apps.

---

## 10. Night light toggle

### Takeaway
There is no public API. The only programmatic toggle is to rewrite an UNDOCUMENTED binary blob in HKCU CloudStore (`...\CloudStore\Store\DefaultAccount\Current\default$windows.data.bluelightreduction.bluelightreductionstate\windows.data.bluelightreduction.bluelightreductionstate`, value `Data`). It is PERSISTENT, can break on any Windows update, and needs explicit user approval. The safe documented alternative is to launch `ms-settings:nightlight`.

### Cited Findings
- A Microsoft Q&A answer locates the on/off state under the HKCU CloudStore DefaultAccount\Current `default$windows.data.bluelightreduction.bluelightreductionstate` key — [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/a/5723085)
- A developer asking for a "Night Light API" on Microsoft Q&A received no Microsoft answer. Only a community member pointed to registry hacks via AutoHotkey. The asker notes that "the values are different all the time" (the blob embeds timestamps) — [Q&A: Night Light API](https://learn.microsoft.com/en-us/answers/questions/5599912/night-light-api-im-building-wpf-application-and-wa)
- nightlight-cli reverse-engineered the binary format and exposes `enabled()`/`toggle()`. It was tested on Windows 11 22H2 — [nightlight-cli](https://github.com/nathanbabcock/nightlight-cli)
- A Rust crate `sem-reg` implements reading and writing Night Light through the CloudStore blob (`cloud_store/night_light.rs`) — [docs.rs sem-reg](https://docs.rs/sem-reg/0.1.1/src/sem_reg/cloud_store/night_light.rs.html)
- Microsoft support uses deleting the bluelightreduction cache keys as a repair for a greyed-out toggle, not as a control method — [Microsoft Support](https://support.microsoft.com/en-us/windows/night-light-is-grayed-out-edit-registry-6f3b108d-9a30-4a55-bd9c-32e929a933ba)

### Inferences
- If approved anyway: read the blob, flip only the state bytes, bump the timestamp, and write it back. The shell picks up the change through a registry watch. Always keep a backup of the original bytes. Study `sem-reg` rather than reimplementing the format.
- Recommended default: READ the state for display only (parse the blob in read-only mode), and make the button open `ms-settings:nightlight`.

### Gaps
- Not verified that the blob format is unchanged on 24H2/25H2.

---

## 11. Dark/light mode toggle

### Takeaway
READ is documented: `UISettings.GetColorValue(UIColorType::Foreground)`, and the `ColorValuesChanged` event for changes (windows feature `UI_ViewManagement`). WRITE means setting HKCU `Software\Microsoft\Windows\CurrentVersion\Themes\Personalize` DWORDs `AppsUseLightTheme` and `SystemUsesLightTheme`, then broadcasting `WM_SETTINGCHANGE` with lParam `"ImmersiveColorSet"`. That write path is not a documented API (UNDOCUMENTED-ish), and it is a PERSISTENT CHANGE to the user's personalization. No admin is needed.

### Cited Findings
- Microsoft's Win32 guidance detects dark mode with `UISettings().GetColorValue(UIColorType::Foreground)` (a light foreground means dark mode) and tracks changes with `settings.ColorValuesChanged(...)`. It also shows `DwmSetWindowAttribute(DWMWA_USE_IMMERSIVE_DARK_MODE = 20)` for dark title bars. The page does NOT mention the registry values, `WM_SETTINGCHANGE` or "ImmersiveColorSet", and documents no way to *set* the mode — [Support Dark and Light themes in Win32 apps](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-windows-themes)
- A community article toggles theme by writing the Personalize registry values — [DEV Community](https://dev.to/vast-cow/toggle-windows-light-and-dark-mode-with-python-277g) (search result, not opened)

### Inferences
- Registry value names `AppsUseLightTheme` / `SystemUsesLightTheme` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize`, and the `WM_SETTINGCHANGE` "ImmersiveColorSet" broadcast, are widely used community knowledge (background knowledge), not Microsoft-documented.
- Use `SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, "ImmersiveColorSet", SMTO_ABORTIFHUNG, ~100ms)`, never plain `SendMessage`, because one hung window would block the widget.
- The taskbar and Explorer usually update live. Some Win32 apps only update on restart.
- windows-sys features: `Win32_System_Registry`, `Win32_UI_WindowsAndMessaging`.

### Gaps
- No Microsoft page documents the registry write as a supported way to change the theme.

---

## 12. Keyboard layout / input language indicator and switching; Korean Han/Eng state

### Takeaway
Indicator (READ): `GetKeyboardLayout(GetWindowThreadProcessId(GetForegroundWindow()))`. Calling `GetKeyboardLayout(0)` returns only your own thread's layout. Switching (CHANGE, per-window and non-persistent): `ActivateKeyboardLayout` only affects the calling thread or process, so to switch another app, post `WM_INPUTLANGCHANGEREQUEST` to its foreground window, or synthesize Win+Space. Korean Han/Eng: `ImmGetConversionStatus` needs an HIMC that `ImmGetContext` only returns for your own thread. For other apps, send `WM_IME_CONTROL` with `IMC_GETCONVERSIONMODE` to `ImmGetDefaultIMEWnd(foregroundHwnd)` and test the `IME_CMODE_HANGUL` (=NATIVE, 0x1) bit.

### Cited Findings
- `GetKeyboardLayout(idThread)` returns the input locale identifier for the given thread. 0 means the current thread — [GetKeyboardLayout](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getkeyboardlayout)
- `ActivateKeyboardLayout` sets the input locale identifier for the calling thread or the current process (KLF_SETFORPROCESS) — [ActivateKeyboardLayout](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-activatekeyboardlayout)
- "The operating system creates a default IME window for every thread", and apps can send `WM_IME_CONTROL` to it — [ImmGetDefaultIMEWnd](https://learn.microsoft.com/en-us/windows/win32/api/imm/nf-imm-immgetdefaultimewnd)
- `IMC_GETCONVERSIONMODE` asks an IME window for its current conversion mode — [IMC_GETCONVERSIONMODE](https://learn.microsoft.com/en-us/previous-versions/windows/embedded/ee491896(v=winembedded.80))
- `ImmGetContext` returns 0 for another process's window. The (AI-generated, non-authoritative) answer suggests IPC instead — [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/a/1885356)
- `ImmGetConversionStatus` returns `IME_CMODE_*` flags for an input context — [ImmGetConversionStatus](https://learn.microsoft.com/en-us/windows/win32/api/imm/nf-imm-immgetconversionstatus)

### Inferences
- Pitfall: when the user clicks the widget, the widget becomes the foreground window and the indicator shows the widget's own state. Use `WS_EX_NOACTIVATE` on the widget, and remember the last non-self foreground HWND.
- The `WM_IME_CONTROL` cross-process trick is widely used (AutoHotkey IME scripts) and works for the Microsoft Korean IME on Win10/11. Results differ for TSF-only apps, UWP/WinUI windows (which may return 0) and elevated targets (UIPI). This is not verified from a primary source this session.
- Toggling Han/Eng in another app means sending `VK_HANGUL` via `SendInput`, or `IMC_SETCONVERSIONMODE`. It is a CHANGE, transient, per input context.
- Polling `GetKeyboardLayout` at 2–4 Hz is cheap. No event exists for other apps' layout changes short of a hook.
- windows-sys features: `Win32_UI_Input_KeyboardAndMouse`, `Win32_UI_Input_Ime`, `Win32_UI_WindowsAndMessaging`.

### Gaps
- No primary source confirms that `WM_IME_CONTROL`/`IMC_GETCONVERSIONMODE` is supported cross-process on Windows 11's new Korean IME.

---

## 13. Snipping Tool capture, screen recording, Windows Search, web search

### Takeaway
The new `ms-screenclip://capture/image?rectangle|freeform|window` and `ms-screenclip://capture/video` protocol is documented. However, delivering the result back requires package identity (redirect-uri callback, or a `SharedStorageAccessManager` token). For an unpackaged widget, the practical use is fire-and-forget: launch the overlay and let Snipping Tool copy, save or auto-save. Whether the overlay shows without a redirect-uri is unverified (see Gaps). `search-ms:` opens an Explorer search-results window, not the taskbar/Start search. A web search is just `ShellExecuteW("open", "https://...?q=<urlencoded>")` into the default browser. All of these are READ/launch-only and change no settings.

### Cited Findings
- URI format `ms-screenclip://{capture|discover}/{image|video}?...`. `/image` needs exactly one bare mode parameter (`rectangle`, `freeform`, `window`). `/video` "always uses rectangle mode". The `enabledModes` values are `RectangleSnip, WindowSnip, FreeformSnip, FullscreenSnip, SnippingAllModes, RectangleRecord, RecordAllModes, All`. There is also an optional `auto-save` flag that respects the user's setting, and the default `api-version` is 1.2 — [Launch Snipping Tool](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-snipping-tool)
- "Unpackaged (Win32) callers cannot receive responses via redirect-uri." `LaunchUriForResultsAsync` works from unpackaged apps, but "unpackaged apps without identity can't redeem the returned file token". Direct results support only `capture/image`. Video returns 501. For the callback flow, "Process.Start or shell execution … will not provide your app's identity, and Snipping Tool will not deliver the response." The new protocol "replaces … Launch screen snipping (Deprecated)" — [Launch Snipping Tool](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-snipping-tool)
- `SharedStorageAccessManager` requires package identity — [WinRT APIs not supported in desktop apps](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/winrt-api-desktop-app-support)
- Legacy `ms-screenclip:` doc page is marked deprecated — [Launch screen snipping (Deprecated)](https://learn.microsoft.com/en-us/windows/uwp/launch-resume/launch-screen-snipping)
- `search-ms:` protocol syntax (`search-ms:query=...&crumb=location:...`) opens Windows Explorer search — [search-ms protocol](https://learn.microsoft.com/en-us/windows/win32/search/-search-3x-wds-qryidx-searchms)
- `ShellExecuteW` with an http(s) URL opens it in the user's default browser — [ShellExecuteW](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shellexecutew)

### Inferences
- Fallback: synthesize Win+Shift+S (snip) or Win+Shift+R (record, recent Snipping Tool builds; binding is background knowledge) via `SendInput`. These are identity-free and change no settings. Per the SendInput doc, shell-shortcut injection "is not guaranteed to work" for non-accessibility apps, although the doc's own sample sends Win+D. Test on the target build and keep the URI path as the primary option.
- The taskbar Windows Search with a pre-filled query has no documented launch API. The options are Win+S via SendInput followed by typing (fragile), or `search-ms:` (an Explorer window instead).
- Web search: URL-encode the query (UTF-8 percent-encoding), whitelist the `https` scheme, and never pass user text as a raw command line.
- windows-sys feature: `Win32_UI_Shell` (ShellExecuteW).

### Gaps
- Not verified whether `ms-screenclip://capture/image?rectangle` with no `redirect-uri`, launched via ShellExecute from an unpackaged app, still shows the overlay (with clipboard copy) or errors out. Sources conflict. A search-result summary claimed that without `redirect-uri` "Snipping Tool doesn't display the capture UI". The fetched English page says "If omitted, Snipping Tool doesn't return a response" only for the `discover` host. For `capture` it marks `redirect-uri` as "Callback only" and says to omit it when using `LaunchUriForResultsAsync`. Test locally.
- No documented URI was found for opening the taskbar search with a query.

---

## 14. Recent files list and newest file in Downloads

### Takeaway
Recent: enumerate `.lnk` files in `FOLDERID_Recent` (`%APPDATA%\Microsoft\Windows\Recent`), sort by last-write time, and resolve them with `IShellLinkW`. Downloads: `SHGetKnownFolderPath(FOLDERID_Downloads)`, then read the directory and take the newest `ftLastWriteTime`, skipping `*.crdownload`/`*.part`/`*.tmp`. Both are READ only, no admin. Do not call `SHAddToRecentDocs` unless you want to *add* entries (a CHANGE).

### Cited Findings
- `SHGetKnownFolderPath` with `FOLDERID_Recent` / `FOLDERID_Downloads` returns the per-user folder path (the caller frees it with `CoTaskMemFree`) — [SHGetKnownFolderPath](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shgetknownfolderpath); [KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- `SHAddToRecentDocs` notifies the system that an item was accessed, for Recent and Jump Lists — [SHAddToRecentDocs](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shaddtorecentdocs)

### Inferences
- Pitfalls: Recent can be empty if the user disabled "Show recently opened items" (policy or Settings). Respect that and show nothing. The Downloads folder may be redirected to OneDrive or another drive, so always use the KnownFolder API, never a hard-coded path. Watch with `ReadDirectoryChangesW` or poll every few seconds.
- windows-sys features: `Win32_UI_Shell`, `Win32_Storage_FileSystem`; the windows crate for `IShellLinkW` (`Win32_UI_Shell`, `Win32_System_Com`).

### Gaps
- None material.

---

## 15. Emoji: opening the emoji panel vs copying an emoji

### Takeaway
To open the panel, synthesize Win + `.` (VK_LWIN + VK_OEM_PERIOD) with `SendInput`. The panel types into whatever control has keyboard focus, so the widget must not steal focus (`WS_EX_NOACTIVATE`). Copying an emoji means `OpenClipboard`/`EmptyClipboard`/`SetClipboardData(CF_UNICODETEXT)`. It is deterministic, but it overwrites the user's clipboard and lands in clipboard history (Win+V), which is a user-visible side effect. Neither changes persistent settings.

### Cited Findings
- `SendInput`: "This function is subject to UIPI. Applications are permitted to inject input only into applications that are at an equal or lesser integrity level." It also says "neither GetLastError nor the return value will indicate the failure was caused by UIPI blocking". Crucially for Win+. / Win+Shift+S: "An accessibility application can use SendInput to inject keystrokes corresponding to application launch shortcut keys that are handled by the shell. This functionality is not guaranteed to work for other types of applications." (The doc's own example sends Win+D.) — [SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput)
- `SetClipboardData` with `CF_UNICODETEXT` needs a global memory handle (`GlobalAlloc(GMEM_MOVEABLE)`) and an open clipboard — [SetClipboardData](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setclipboarddata); [Using the Clipboard](https://learn.microsoft.com/en-us/windows/win32/dataxchg/using-the-clipboard)
- Registered formats (obtained via `RegisterClipboardFormatW`) control history and sync. Any data in `ExcludeClipboardContentFromMonitorProcessing` keeps the item out of both history and sync. A serialized DWORD 0 in `CanIncludeInClipboardHistory` keeps it out of history only. A DWORD 0 in `CanUploadToCloudClipboard` stops sync only — [Clipboard Formats](https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard-formats)

### Inferences
- Recommended: a built-in emoji grid that copies to the clipboard, with optional "paste into last window" (restore the previous foreground window, then SendInput Ctrl+V). Keep Win+. as a secondary "open Windows panel" button.
- If the target app is elevated, both Win+. and Ctrl+V injection fail silently. Show a hint.
- windows-sys features: `Win32_UI_Input_KeyboardAndMouse`, `Win32_System_DataExchange`, `Win32_System_Memory`, `Win32_System_Ole` (CF_UNICODETEXT constant).

### Gaps
- No primary source documents the emoji panel's behavior when invoked via SendInput while no text field has focus. Background knowledge says it opens but inserts nothing.
