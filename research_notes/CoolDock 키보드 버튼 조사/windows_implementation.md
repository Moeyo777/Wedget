# Windows implementation: keyboard lock for cleaning + keyboard backlight (Rust, no admin)

Scope: Windows 11 24H2/25H2 (this machine reports 10.0.26300), Rust with windows-sys 0.61 / windows 0.62.2, eframe/egui, no elevation, no drivers, never record or send key contents. Research date 2026-12-02. All conclusions below that are not tied to a URL are marked as inferences.

## Q1. WH_KEYBOARD_LL low-level keyboard hook: can it block keys, and what are its limits?

### Takeaway
Yes. A non-elevated process can install a global WH_KEYBOARD_LL hook and, by returning nonzero, stop a keystroke from reaching the rest of the hook chain and the target window. It is the only approach here that blocks the keyboard only (not the mouse) without admin. It has hard limits: Ctrl+Alt+Del can't be blocked, some Win+key shortcuts are reported as unblockable, elevated windows probably aren't covered, and the hook is silently removed if its procedure is slow.

### Cited Findings
**Blocking semantics**
- Microsoft's documentation for the hook procedure says that if it processed the message, it "may return a nonzero value." Doing so stops the system passing the message to the rest of the hook chain or the target window procedure. — [LowLevelKeyboardProc (MS Learn)](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)
- If nCode < 0, the procedure must return CallNextHookEx without further processing. — [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)
- The hook is called *before* the asynchronous key state is updated (so GetAsyncKeyState inside the hook is stale). — [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)
- wParam is one of WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN or WM_SYSKEYUP; lParam points to KBDLLHOOKSTRUCT. — [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)
- SetWindowsHookEx always inserts the new hook at the *beginning* of the chain, so a newly installed hook sees events before older hooks. — [Hooks Overview](https://learn.microsoft.com/windows/win32/winmsg/about-hooks)
- WH_KEYBOARD_LL can only be installed globally. A global hook covers threads "in the same desktop as the calling thread". — [SetWindowsHookExW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowshookexw)
- The LL hook is not injected into other processes; the system switches back to the installing process and calls the procedure there. — [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)

**Message loop / threading**
- "the thread that installed the hook must have a message loop" (the hook call is delivered by sending a message to that thread). — [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)
- Microsoft recommends running low-level hooks on a dedicated thread that hands work to a worker thread and returns immediately. — [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)
- Raymond Chen: low-level hooks have thread affinity. A hook installed on a thread-pool thread disappears when that thread is trimmed, and won't fire if the thread doesn't pump messages. His advice is to keep the callback under the timeout by posting work elsewhere and returning. — [The Old New Thing, 2015-05-14](https://devblogs.microsoft.com/oldnewthing/20150514-00/?p=45601)

**Timeout and silent removal**
- The procedure must finish within `LowLevelHooksTimeout` (HKCU\Control Panel\Desktop, milliseconds). If it times out, the system passes the message to the next hook. On Windows 7 and later, the hook is also silently removed, and the application has no way to know this happened. — [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)
- On Windows 10 1709 and later, the maximum allowed timeout is 1000 ms. Larger registry values are clamped to 1000 ms. — [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)
- (The doc does not say how many timeouts trigger removal, so no number is claimed here.)

**Keys that cannot be blocked**
- Ctrl+Alt+Del is the Secure Attention Sequence. According to a Stack Overflow answer and an NT-era Microsoft KB summary seen in search snippets, the LL hook can detect it but cannot disable it. — [SO mirror: how lock ctrl alt del using setwindowhookex](https://kiwix.lema.org/stackoverflow.com_en_all_2023-11/questions/40567026/how-lock-ctrl-alt-del-using-setwindowhookex-api) (snippet-level; page not opened)
- On Microsoft Q&A, an asker reported that returning nonzero did **not** block Win+L, Win+Alt+R, Win+G or Win+K, "and a few more" Win-key sequences. The accepted answer said some combinations "cannot be intercepted by a LL Keyboard Hook" and pointed to policy registry values instead (DisableLockWorkstation for Win+L; GameDVR AppCaptureEnabled for Game Bar keys). — [MS Q&A 1286619](https://learn.microsoft.com/en-us/answers/questions/1286619/blocking-windows-hotkeys-in-an-application)
- RAWINPUTDEVICE docs confirm that system hotkeys "for example, ALT+TAB and CTRL+ALT+DEL" are still handled even with RIDEV_NOHOTKEYS. This is evidence that system hotkeys sit on a separate path, though it is not LL-hook-specific. — [RAWINPUTDEVICE](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-rawinputdevice)

**Elevated windows (UIPI)**
- Microsoft's archived UIPI description lists what a lower-integrity process cannot do: send messages to higher-integrity windows, use *thread* hooks or *journal* hooks against them, or inject DLLs. It does not mention low-level hooks. — [What is UIPI on Vista (MS archive)](https://learn.microsoft.com/en-us/archive/blogs/vishalsi/what-is-user-interface-privilege-isolation-uipi-on-vista)
- AutoHotkey community reports say global keyboard hooks from a non-elevated script stop working while an elevated window has focus, and that UIAccess (signed exe installed in Program Files) fixes it. This is anecdotal. — [AHK forum: Enable interaction with administrative programs](https://www.autohotkey.com/board/topic/70449-enable-interaction-with-administrative-programs/)
- Search-summary text (page not opened) attributed to Google Project Zero says UIPI "would also block … windows hooks". — [Project Zero, Windows Administrator Protection](https://projectzero.google/2026/02/windows-administrator-protection.html) (snippet-level)

**Injected input flags**
- KBDLLHOOKSTRUCT.flags: LLKHF_INJECTED (0x10) is set for input injected by any process. LLKHF_LOWER_IL_INJECTED (0x02) is set when the injecting process runs at a lower integrity level, and bit 4 is always set when bit 1 is. LLKHF_UP (bit 7) is the transition state. — [KBDLLHOOKSTRUCT](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-kbdllhookstruct)
- Input from keybd_event/SendInput counts as "injected". — [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)

**Rust bindings (verified)**
- `SetWindowsHookExW(idhook: WINDOWS_HOOK_ID, lpfn: HOOKPROC, hmod: HINSTANCE, dwthreadid: u32) -> HHOOK` lives in `windows_sys::Win32::UI::WindowsAndMessaging`. — [docs.rs windows-sys 0.61.2](https://docs.rs/windows-sys/0.61.2/windows_sys/Win32/UI/WindowsAndMessaging/fn.SetWindowsHookExW.html)
- I checked the local registry source (windows-sys-0.61.2). `SetWindowsHookExW`, `CallNextHookEx`, `KBDLLHOOKSTRUCT`, `WH_KEYBOARD_LL` (=13) and `LLKHF_INJECTED` (=16) all sit in the `Win32_UI_WindowsAndMessaging` module. The project's `app/Cargo.toml` **already enables** `Win32_UI_WindowsAndMessaging` (and `Win32_Foundation`, `Win32_System_Threading`). `GetModuleHandleW` requires `Win32_System_LibraryLoader`, which is **not** enabled. — [docs.rs windows-sys](https://docs.rs/windows-sys/0.61.2/windows_sys/Win32/UI/WindowsAndMessaging/fn.SetWindowsHookExW.html) + local `~/.cargo/registry/src/.../windows-sys-0.61.2`
- SetWindowsHookExW notes that "An error may occur if the *hMod* parameter is NULL" with dwThreadId 0. Passing the module handle is therefore the documented-safe route. — [SetWindowsHookExW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowshookexw)

### Inferences
- **Desktop scope:** the hook only covers the caller's desktop. The UAC consent prompt and the lock and Ctrl+Alt+Del screens run on the secure desktop and stay outside the lock. In this use case that is a feature (an always-available exit), not a bug.
- **Elevated foreground window:** treat it as *probably not blocked*. Mitigation without admin: the user starts the lock by clicking the dock, so the (non-elevated) dock is foreground at that moment. Keep it foreground, for example with a full-screen or topmost "cleaning" overlay, so keystrokes are aimed at a medium-IL window.
- **Recommended Rust shape:** spawn a dedicated `std::thread` that calls `SetWindowsHookExW(WH_KEYBOARD_LL, proc, GetModuleHandleW(null), 0)`, then runs `GetMessageW` until `WM_QUIT`. Unlock from the egui thread with `PostThreadMessageW(tid, WM_QUIT)`; the hook thread then calls `UnhookWindowsHookEx` and exits. Do not install it on the winit/egui UI thread. A GPU stall or long frame there would delay every keystroke system-wide and risk silent removal.
- **Hook procedure body:** read only an `AtomicBool LOCKED`. If `nCode >= 0 && LOCKED`, return 1, otherwise return CallNextHookEx. The procedure has no allocation, no I/O, no logging, and no locking.
- **Not covered by the hook:** Fn-key combinations handled in laptop firmware or EC (backlight, brightness, airplane mode), the power button, touchpad and mouse, and touchscreens are not key events, so wiping the touchpad or pressing them still acts. Test items: Fn combos, media keys, Win+L, Ctrl+Shift+Esc, Alt+Tab, Win+G, the Copilot key, and the Korean Han/Yeong key.

### Gaps
- There is no Microsoft primary source on whether a medium-IL WH_KEYBOARD_LL hook is called for input headed to a high-IL (elevated) foreground window. Confirm empirically by focusing an elevated terminal or Task Manager while locked.
- Win+L, Ctrl+Shift+Esc, Alt+Tab and the Copilot key were not individually verified on 24H2/25H2. The MS Q&A list is one user's report. Test on the target machine.
- Whether a NULL hMod actually fails for WH_KEYBOARD_LL on current Windows was not verified. The safe path is to use GetModuleHandleW(NULL), which means adding the `Win32_System_LibraryLoader` feature.

## Q2. BlockInput: does it need elevation, does it block the mouse, and why is it unsuitable?

### Takeaway
BlockInput blocks keyboard **and** mouse together, so the user couldn't click the dock to unlock. In practice it fails without admin rights under UAC, and Ctrl+Alt+Del releases it. It is unsuitable on all three counts.

### Cited Findings
- BlockInput "Blocks keyboard and mouse input events from reaching applications". It has a single on/off parameter with no keyboard-only mode, and only the blocking thread can unblock. — [BlockInput (MS Learn)](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-blockinput)
- The system auto-unblocks in two cases. One is when the blocking thread exits without unblocking. The other is when the user presses Ctrl+Alt+Del or a Hard System Error message box appears. — [BlockInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-blockinput)
- Microsoft's page does **not** mention an elevation requirement. AutoHotkey's documentation says its BlockInput modes "might have no effect if UAC is enabled or the script has not been run as administrator", and that Ctrl+Alt+Del re-enables input. — [AutoHotkey v2 BlockInput](https://www.autohotkey.com/docs/v2/lib/BlockInput.htm)
- Forum and Stack Overflow reports describe BlockInput failing with error 5 (Access denied) under UAC unless the process runs elevated. — [CodeGuru thread](https://forums.codeguru.com/showthread.php?p=2063877); [SO mirror: call BlockInput without administrator account](https://kiwix.lema.org/stackoverflow.com_en_all_2023-11/questions/33146677/call-blockinput-without-administrator-account) (snippet-level)

### Inferences
- Even if elevated, blocking the mouse removes the user's main safe unlock path (clicking the dock), so BlockInput conflicts with the safety design regardless of rights.

### Gaps
- I found no official Microsoft statement of BlockInput's integrity-level requirement. The claim that it needs admin rests on AutoHotkey docs and forum reports.

## Q3. Raw Input with RIDEV_NOLEGACY: can it block keys for other apps?

### Takeaway
No. RIDEV_NOLEGACY suppresses legacy WM_KEYDOWN-style messages only for the registering application. It is a monitoring and receiving API, not a system-wide filter.

### Cited Findings
- With RIDEV_NOLEGACY set for the keyboard, "the system does not generate any legacy message for that device for the application". — [RAWINPUTDEVICE](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-rawinputdevice)
- By default raw input goes to the registered app only while it has focus. RIDEV_INPUTSINK and RIDEV_EXINPUTSINK let the app *receive* input in the background, which is observation, not suppression. — [RAWINPUTDEVICE](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-rawinputdevice)
- Microsoft recommends raw input over LL hooks for *monitoring* input aimed at other threads. — [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)

### Inferences
- Raw input cannot implement a lock. It is also unnecessary for this feature, since nothing needs to be observed.

### Gaps
- None material.

## Q4. Safety design: unlock paths, crash or hang behaviour, accessibility, IME

### Takeaway
The LL hook fails open. If the hook thread or process dies, the hook goes with it, and if it hangs, Windows passes keys through after at most 1 s and then silently drops the hook. Ctrl+Alt+Del and the secure desktop stay reachable. Required app-side safeguards are a mouse-click unlock on the dock, an automatic timeout, a visible locked-state overlay, and a dedicated hook thread. Accessibility tools and the on-screen keyboard are also blocked unless injected input is explicitly passed through.

### Cited Findings
- If the installing thread goes away, the low-level hook goes with it (thread affinity). — [The Old New Thing 2015-05-14](https://devblogs.microsoft.com/oldnewthing/20150514-00/?p=45601)
- Apps should still call UnhookWindowsHookEx before terminating. — [SetWindowsHookExW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowshookexw)
- Hang behaviour: on timeout the message goes to the next hook, and on Windows 7 and later the hook is silently removed. The timeout is capped at 1000 ms on Windows 10 1709 and later. — [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)
- Ctrl+Alt+Del cannot be blocked by an LL hook (see Q1). It also releases BlockInput. — [BlockInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-blockinput)
- New hooks go to the head of the chain, so a lock hook installed after a screen reader's hook sees and swallows keys before the screen reader does. — [Hooks Overview](https://learn.microsoft.com/windows/win32/winmsg/about-hooks)
- Software keyboards and automation using SendInput/keybd_event produce "injected" events, which the LLKHF_INJECTED flag identifies. — [KBDLLHOOKSTRUCT](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-kbdllhookstruct); [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)
- Existing Windows "keyboard cleaning" lockers exist as small open-source tools: Keyboard Blocker (C, MIT), Input Lock (full-screen overlay that also blocks the mouse), ahk-keyboard-locker (AutoHotkey) and a PyQt Keyboard Cleaner. The Keyboard Cleaner listing reports 4/70 VirusTotal detections. — [Keyboard Blocker (SourceForge)](https://sourceforge.net/projects/keyboard-blocker/); [input-lock](https://gh.r-mj.com/volkanncicek/input-lock); [ahk-keyboard-locker releases](https://github.com/sophice/ahk-keyboard-locker/releases); [Keyboard Cleaner page](https://naplons-projects.pages.dev/html/keyboard_cleaner.html) (search-snippet level; source not inspected)

### Inferences
- **Unlock paths, in order of reliance:**
  1. Clicking an "Unlock" control on the dock or overlay. The mouse is never hooked.
  2. An automatic timeout, for example 60–120 s with a visible countdown, enforced by a timer on the UI side that posts WM_QUIT to the hook thread.
  3. Ctrl+Alt+Del or the secure desktop. Not blockable, so always available.
  4. Process exit or crash, which removes the hook.
  5. The hang fail-open described above.
- **Avoid a keyboard unlock chord.** Recognising an unlock chord requires reading vkCode, which is key content. A mouse-only unlock plus timeout lets the hook stay content-blind.
- **Key-up policy:** consider passing WM_KEYUP and WM_SYSKEYUP through. This is decided from wParam (event type), not from the key identity. The aim is that a key held at lock start (Ctrl, Alt, Shift, Win) still sends its release to whoever saw the press, avoiding "stuck modifier" states after unlock. This is unverified; test it.
- **Injected-input policy:** passing through events with LLKHF_INJECTED set (a flag bit, not key content) keeps the on-screen keyboard and assistive or automation tools working. Blocking them makes the lock stricter. Pick one deliberately; passing injected events is the accessibility-friendly default.
- **Screen readers:** the lock will swallow Narrator and NVDA keyboard commands, because our hook is first in the chain. Announce the lock state through the overlay window (UI Automation name or live region) before engaging, and keep the mouse unlock reachable.
- **Korean IME:** the LL hook runs before input reaches the target thread's queue and IME, so swallowed keys, including the Han/Yeong and Hanja keys, never reach the IME. The IME's composition state should be unchanged after unlock. This is an inference to test (it depends on whether a press/release pair was split by the lock boundary).
- **Hook-removal detection:** the app cannot know if Windows dropped the hook. Keep the hook procedure trivially fast, and treat the lock as best effort in the UI. Wording such as "keyboard paused for cleaning" fits better than any security claim.

### Gaps
- Screen-reader interaction (NVDA and Narrator hook order and behaviour) and IME behaviour were **not searched**. The points above are reasoning from the hook-chain docs, so verify by hand.
- Whether swallowing a key-down but passing its key-up causes side effects in specific apps was not researched.

## Q5. Antivirus heuristics and the minimal-data approach

### Takeaway
The same API is used by keyloggers, but the lock can be fully content-blind. The hook never needs to dereference lParam (KBDLLHOOKSTRUCT) at all, unless the injected-flag pass-through is chosen, which reads one flag bit only. Nothing is stored or sent. Antivirus false-positive behaviour for such apps was **not searched**, apart from one locker's VirusTotal note.

### Cited Findings
- Swallowing needs only a nonzero return value. The decision can be made without reading KBDLLHOOKSTRUCT. — [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)
- One open-source Windows keyboard-cleaner tool is reported at 4/70 VirusTotal detections, which shows such tools can draw heuristic flags. — [Keyboard Cleaner page](https://naplons-projects.pages.dev/html/keyboard_cleaner.html) (snippet-level)

### Inferences
- **Minimal-data hook, in decreasing strictness:**
  - (a) Branch only on `nCode` and an `AtomicBool`, never touching wParam or lParam.
  - (b) Also read wParam for down/up, which reveals the event type but not the key.
  - (c) Also read `flags & LLKHF_INJECTED`.
  - None of these read vkCode or scanCode.
- **Lowering the heuristic surface:**
  - Install the hook only while locked and unhook immediately on unlock, rather than keeping a resident global hook.
  - Do no file or network I/O on the hook thread.
  - Code-sign the binary if possible.
  - Document the behaviour in the UI.

### Gaps
- No source was consulted on how Microsoft Defender or other AV engines score a short-lived WH_KEYBOARD_LL hook in an unsigned Rust binary. This was not searched; test by building and scanning.

## Q6. Keyboard backlight brightness: is there a public Windows API?

### Takeaway
There are three distinct Windows mechanisms, and none of them gives an unpackaged background desktop app a documented way to set a laptop's plain (single-level) keyboard backlight.
1. **Plain single-level backlights:** Windows 11 25H2 (build 26200.7922+) added *host-controlled* keyboard backlight for devices exposing the HID Consumer "Keyboard Backlight" collection. It is driven by Windows itself (Settings, autobrightness, Energy Saver), and the guide documents no app API.
2. **Zoned or RGB keyboards:** Dynamic Lighting (`Windows.Devices.Lights.LampArray`) covers HID LampArray devices and has `BrightnessLevel` (0.0–1.0). An app's lamp state applies only while that app is in focus. Background ("ambient") control needs package identity (MSIX or sparse package) plus an AppExtension.
3. **Vendor-specific routes:** OEM WMI/EC interfaces are vendor-specific and largely undocumented.

### Cited Findings
**Plain keyboard backlight (HID Consumer page 0x0C, usage 0x07)**
- The guide covers "simple global keyboard backlights only" and refers zoned or per-key RGB keyboards to Dynamic Lighting. — [Keyboard Backlight Implementation Guide](https://learn.microsoft.com/windows-hardware/design/component-guidelines/keyboard-backlight-implementation-guide)
- Support is available in Windows 11 25H2 build 26200.7922 or higher. — [same](https://learn.microsoft.com/windows-hardware/design/component-guidelines/keyboard-backlight-implementation-guide)
- The host sends a mandatory Set Level output report (in nits; 0 means off). Device buttons such as Increment, Decrement, On/Off, Auto and Next/Previous Level ask the *host* to change brightness. — [same](https://learn.microsoft.com/windows-hardware/design/component-guidelines/keyboard-backlight-implementation-guide)
- Host behaviours:
  - Energy Saver dimming, by default a 70% multiplier, toggled at Settings > System > Power & battery > Energy saver.
  - Keyboard backlight autobrightness driven by the ambient light sensor, toggled at Settings > Bluetooth & devices > Keyboard > Keyboard backlight.
  - Both are tunable via **HKLM**\SOFTWARE\Microsoft\Lighting\Backlight values, which need admin to write.
  - The guide describes no app-facing API.
  
  — [same](https://learn.microsoft.com/windows-hardware/design/component-guidelines/keyboard-backlight-implementation-guide)

**Dynamic Lighting / LampArray**
- Dynamic Lighting targets devices implementing the HID Lighting and Illumination (LampArray) standard. Supported kinds include keyboards, mice and chassis. — [Dynamic lighting (MS Learn)](https://learn.microsoft.com/windows/uwp/devices-sensors/lighting-dynamic-lamparray)
- Foreground control works for UWP and Win32 apps from Windows 10 1809. Background (ambient) control arrived in Windows 11 Build 23466 and later. — [same](https://learn.microsoft.com/windows/uwp/devices-sensors/lighting-dynamic-lamparray)
- LampArray remarks state that state set by an app is applied "only while application is in focus". — [LampArray class](https://learn.microsoft.com/en-us/uwp/api/windows.devices.lights.lamparray)
- `BrightnessLevel` gets and sets the overall brightness from 0.0 (off) to 1.0 (maximum), scaling every lamp equally. Other members include `IsAvailable` (whether this process can control the device), `IsEnabled`, the `AvailabilityChanged` event, `LampArrayKind`, `GetDeviceSelector()` and `FromIdAsync`. "Currently, only HID LampArrays are supported." — [LampArray class](https://learn.microsoft.com/en-us/uwp/api/windows.devices.lights.lamparray)
- A foreground app gets control by default unless the user changes that in Settings > Personalization > Dynamic lighting. That page also has a global on/off toggle and a user Brightness slider. — [Dynamic lighting](https://learn.microsoft.com/windows/uwp/devices-sensors/lighting-dynamic-lamparray)
- Ambient apps must declare the `com.microsoft.windows.lighting` AppExtension, and the AmbientLightingServer only accepts clients with package identity. Unpackaged apps need full MSIX or a sparse package with an external location, plus a side-by-side manifest. — [Dynamic lighting](https://learn.microsoft.com/windows/uwp/devices-sensors/lighting-dynamic-lamparray)

**Vendor-specific routes**
- Microsoft tells software developers not to use WMI or legacy IOCTLs for *display* brightness. The Backlight Control Interface is for the LCD panel, not the keyboard. — [Supporting brightness controls on integrated display panels](https://learn.microsoft.com/en-us/windows-hardware/drivers/display/supporting-brightness-controls-on-integrated-display-panels); [Backlight Control Interface](https://learn.microsoft.com/en-us/windows/win32/Power/backlight-control-interface) (snippet-level)
- OEM keyboard-backlight WMI interfaces are vendor-specific. One Linux driver doc notes its interface was reverse-engineered. — [Linux kernel docs: bitland-mifs-wmi](https://docs.kernel.org/next/wmi/devices/bitland-mifs-wmi.html) (snippet-level)

**Rust bindings (verified)**
- In the local windows-0.62.2 source, `Devices_Lights` is a feature that depends on `Devices`. In the same module, `LampArray::GetDeviceSelector() -> HSTRING`, `LampArray::FromIdAsync(&HSTRING) -> IAsyncOperation<LampArray>`, `LampArray::SetBrightnessLevel(f64)` and `LampArray::IsAvailable()` are present. Colour setters need the `UI` feature (`Windows.UI.Color`). Enumeration via DeviceWatcher or FindAllAsync needs `Devices_Enumeration`. Note that `Lamp` (with f32 brightness) is a different, irrelevant class. — local `~/.cargo/registry/src/.../windows-0.62.2/src/Windows/Devices/Lights/mod.rs` and `Cargo.toml`
- The project's `app/Cargo.toml` already enables `Foundation` and `Storage_Streams` on `windows`, but **not** `Devices_Lights`, `Devices_Enumeration` or `UI`.

### Inferences
- **For a typical laptop's built-in single-colour backlight:** an app can't set it via a documented Windows API. On 25H2 builds with compliant firmware, Windows owns it, and the user controls it in Settings > Bluetooth & devices > Keyboard. A reasonable feature is a button that opens `ms-settings:devices-keyboard`.
- **For RGB or LampArray keyboards:** an unpackaged eframe dock could call `SetBrightnessLevel(0.0)`, but it only takes effect while the dock is focused and reverts when focus leaves. That makes it useless as a persistent "backlight off while cleaning" control, and at best a momentary effect during the lock overlay. Persistent background control requires MSIX or sparse-package identity plus user prioritisation in Settings.
- **Dimming during the lock:** if the full-screen lock overlay holds focus, LampArray dimming would apply exactly for the lock's duration on LampArray keyboards. This is a narrow but coherent use case.

### Gaps
- No public app-facing API for the 25H2 HID keyboard-backlight host feature was found in the sources checked. Whether a WinRT or Win32 API exists for it (for example in Windows.Devices.Lights or a newer contract on build 26300) was not searched beyond these docs.
- I did not determine which laptop models expose their backlight as a HID Consumer Keyboard Backlight or LampArray device versus OEM WMI or EC only. Check this device's Device Manager (HID collections) or the Settings > Dynamic lighting device cards.
- Whether a HID feature or output report sent directly via `HidD_SetOutputReport` to the keyboard-backlight collection works without admin (and without conflicting with the Windows host) was not researched. It is also undocumented as an app path.
