# Apple/macOS conventions for keyboard-shaped controls and keyboard-cleaning lock apps

(Researched 2026-12-02. Apple Support pages fetched were the current "macOS 27" edition of the Mac User Guide; the version selector on those pages lists macOS 27, Tahoe 26, Sequoia 15 ... Big Sur 11. Citations marked "(snippet only)" were seen only as search-result excerpts, not read in full.)

## 1. macOS Control Center: keyboard-related modules, the Keyboard Brightness glyph, and availability

### Takeaway
Apple's "Keyboard Brightness" control in Control Center / menu bar is an optional, user-added module. Apple's help page draws it with the same image as the hardware "increase keyboard brightness" key. I rendered that image: it is a short horizontal dashed baseline with three short rays above it (a "light.max"-style sunrise/light glyph), with no keyboard outline. So Apple does not use a plain keyboard drawing for keyboard backlight. Keyboard Brightness is still the only keyboard-related module Apple documents for Control Center, alongside the same kind of neighbours (Wi-Fi, Bluetooth, display brightness). Keyboard-shaped concepts elsewhere in macOS are Keyboard settings, Accessibility Keyboard / Keyboard Viewer, and the Input menu.

### Cited Findings
- Control Center gives "quick access to key macOS settings—such as AirDrop, Wi-Fi, or Focus"; users can add items such as accessibility shortcuts, battery status, and fast user switching, and drag items to the menu bar. In the macOS 27 edition of this page, customization is via Control Center > "Edit Controls" (add, remove, rearrange, filter by category, resize). — [Apple Support: Use Control Center on Mac](https://support.apple.com/guide/mac-help/quickly-change-settings-mchl50f94f8f/mac)
- Keyboard backlight can be changed four ways: the System Settings > Keyboard "Keyboard brightness" slider (all Macs); the keyboard brightness keys "if your Mac has" them; a Keyboard Brightness menu-bar item "if you added" it; and a Keyboard Brightness button in Control Center "if you added" it (otherwise "you can add it"). — [Apple Support: Turn your Mac keyboard's backlighting on or off](https://support.apple.com/en-is/guide/mac-help/mchlp2265/mac)
- On that page, "the Keyboard Brightness button" in Control Center uses the same image asset (`be4f0330-...`) as "the increase brightness key". The decrease key uses another asset (`5f7f6e54-...`), and the menu-bar item may show either one. — [Apple Support: mchlp2265](https://support.apple.com/en-is/guide/mac-help/mchlp2265/mac)
- Rendered asset `be4f0330-...` (92×60 px): three short rays above a dashed horizontal baseline, with no keyboard shape (viewed directly). — [ipcdn-web.apple.com asset](https://ipcdn-web.apple.com/assets/v2/web/be4f0330-7e56-4d86-a26d-5c832f270fed)
- The same page documents automatic options: "Adjust keyboard brightness in low light" and "Turn keyboard backlight off after inactivity". — [Apple Support: mchlp2265](https://support.apple.com/en-is/guide/mac-help/mchlp2265/mac)
- Display brightness: if the keyboard lacks brightness keys, or for finer control, "open Control Center" and drag the Brightness slider. — [Apple Support: Adjust brightness and volume](https://support.apple.com/guide/mac-help/adjust-brightness-and-volume-mchlgtd_bright01/mac) (snippet only)
- Accessibility Shortcuts is available as an icon "in the menu bar or in Control Center"; Option-Command-F5 opens the Accessibility Shortcuts panel. — [Apple Support: Quickly turn accessibility features on or off](https://support.apple.com/guide/mac-help/quickly-turn-accessibility-features-on-or-off-mchlp2975/mac) (snippet only)
- Accessibility Keyboard is an onscreen keyboard for using the Mac "without a physical keyboard"; it can also be opened from the Input menu with "Show Keyboard Viewer". Full Keyboard Access, Sticky Keys, Slow Keys and Accessibility Keyboard can be toggled from the Accessibility Shortcuts panel. — [Apple Support: Use the Accessibility Keyboard](https://support.apple.com/guide/mac-help/use-the-accessibility-keyboard-mchlc74c1c9f/mac) (snippet only); [Apple Support: Keyboard settings for accessibility](https://support.apple.com/guide/mac-help/change-keyboard-settings-for-accessibility-mchlae61a6de/mac) (snippet only)
- Version note: on macOS 13 (Ventura), a user reported keyboard brightness disappearing from Control Center after the update. The fix there was a toggle under System Settings > Control Centre, not the "Edit Controls" flow in the macOS 27 guide. This is a community report, not Apple. — [Reddit r/macbook](https://www.reddit.com/r/macbook/comments/ykryee/i_updated_to_mac_os_130_now_the_keyboard/) (snippet only)
- Community reports say the new MacBook Air (Apple silicon era) replaced the keyboard-brightness keys with Dictation and Do Not Disturb keys. — [Reddit r/mac PSA](https://www.reddit.com/r/mac/comments/jws98u/psa_they_removed_the_keyboard_brightness_keys_and/) (snippet only); [judepereira.com](https://judepereira.com/blog/mac-m1-m2-keyboard-brightness-keys-remap-%C2%A7-to/) (snippet only)
- An Apple Community thread reports the "Adjust keyboard brightness" option missing after a Monterey update on a 2019 13" MacBook Pro. — [Apple Community 253837250](https://discussions.apple.com/thread/253837250) (snippet only)

### Inferences
- Reading A (keyboard backlight): Keyboard Brightness is the only keyboard-specific module Apple documents for Control Center, and it sits among display-type controls. A designer imitating macOS could plausibly use a keyboard icon for it. On Macs without brightness keys (per the community reports above), Control Center or Settings is the main way to change the backlight, which makes the module more prominent there.
- Reading B (not backlight): Apple's own glyph for that control is a light/rays glyph, not a keyboard outline. In Apple UI a plain keyboard outline usually stands for the keyboard as a device or input concept (Keyboard settings, Keyboard Viewer, input). Apple's naming conventions therefore do not settle what a plain keyboard icon means; the report writer should weigh both readings.
- If the module needs a backlit keyboard (see Section 4), a version with no backlit keyboard or no platform API could not implement Reading A.
- Likely mapping: Apple's increase/decrease keyboard brightness glyphs correspond to SF Symbols `light.max` / `light.min`. This is an inference from shape and names; I did not render the SF Symbols themselves.

### Gaps
- No primary Apple source found on which macOS versions showed Keyboard Brightness in Control Center by default (Big Sur 11 is commonly recalled as having it; not verified).
- Did not render the decrease-key asset (`5f7f6e54-...`) or the Control Center module at full size in macOS.

## 2. SF Symbols: keyboard-related symbols and their meanings

### Takeaway
SF Symbols has a family of keyboard glyphs (keyboard, keyboard.fill, keyboard.badge.ellipsis, keyboard.badge.eye, keyboard.chevron.compact.down/left, keyboard.onehanded.left/right) and separate light glyphs (light.min, light.max, lightbulb.*). Their exact Apple-intended meanings were not confirmed from Apple sources (see Inferences/Gaps).

### Cited Findings
- The SF Symbols 6 list includes `keyboard`, `keyboard.fill`, `keyboard.badge.ellipsis(.fill)`, `keyboard.badge.eye(.fill)`, `keyboard.chevron.compact.down`, `keyboard.chevron.compact.left(.fill)` and `keyboard.onehanded.left/right(.fill)`, plus `light.max`, `lightbulb.max(.fill)` and `lightbulb.min.badge.exclamationmark`. — [GitHub gist: SF Symbols 6 list](https://gist.github.com/applch/ff486f0d58f8a3d84fc3b03f44ba631d) (snippet only)
- `light.min` and `light.max` exist as named symbols. — [Pyto docs: sf_symbols](https://pyto.readthedocs.io/en/latest/library/sf_symbols.html) (snippet only)
- Category lists group `keyboard.badge.ellipsis` and `keyboard.chevron.compact.down` near `light.max`, `light.min` and `lightbulb`. — [GitHub gist: SF Symbols by category](https://gist.github.com/MasonSlover/9d43d15af808b7f2fe61c0e8ce3b86fc) (snippet only)
- The open-source Mac cleaning-lock app luce lets users choose its menu bar icon "from a set of SF Symbols" (which symbols is not stated). — [GitHub: arinltte/LUCE](https://github.com/arinltte/LUCE)

### Inferences
- From symbol names and common iOS usage, the `keyboard.*` family is for on-screen/software keyboard concepts (e.g., `keyboard.chevron.compact.down` = dismiss keyboard, `keyboard.onehanded.*` = one-handed keyboard), and `light.*` is for brightness levels. This is not confirmed by Apple text.
- None of the listed keyboard symbols carries a lock, light, or "disabled" meaning by itself. A "lock keyboard" meaning would need a composite glyph; I found no stock keyboard+lock symbol in the lists searched.

### Gaps
- Apple's SF Symbols app and HIG (developer.apple.com) were not fetched, so there are no Apple-authored symbol descriptions.
- Could not confirm whether SF Symbols 7 or later adds a keyboard+lock or keyboard+light symbol.

## 3. Keyboard-cleaning lock apps on macOS (category, mechanism, unlock, safety)

### Takeaway
"Lock the keyboard so you can wipe it" is a well-established Mac utility niche. It is led by Folivora's free KeyboardCleanTool, first submitted to the Mac App Store in 2011, with many small open-source clones in 2025–2026. These apps block input with a CoreGraphics event tap, which requires Accessibility permission. They deliberately unlock with the mouse or trackpad rather than a key combo. Common safety features are crash-safe unlock, timers, screen darkening or brightness checks, and event-tap health monitoring.

### Cited Findings
- KeyboardCleanTool (Folivora, the maker of BetterTouchTool) locks the keyboard "including modifier keys and the Touch Bar", and optionally the trackpad, mouse and touch display. — [folivora.ai/keyboardcleantool](https://folivora.ai/keyboardcleantool/)
- KeyboardCleanTool features:
  - Version 8 (rewrite): darkens all screens so smudges become visible, shows a status card with elapsed time, prevents display sleep, and can auto-unlock after a timer.
  - Unlock: "deliberately no keyboard shortcut"; you press and hold a trackpad or mouse button for a few seconds.
  - Version 9: adds blocking of touches on a "PROLED XDR Touch Display" on new MacBook Pros.
  — [folivora.ai/keyboardcleantool](https://folivora.ai/keyboardcleantool/)
- The current KeyboardCleanTool needs macOS 13+; legacy v7 (keyboard and Touch Bar only) runs on macOS 10.11–12. Apple rejected the app from the Mac App Store in 2011. — [folivora.ai/keyboardcleantool](https://folivora.ai/keyboardcleantool/); the Homebrew cask also lists macOS >= 13 — [formulae.brew.sh](https://formulae.brew.sh/cask/keyboardcleantool) (snippet only)
- luce (open source, macOS 14+):
  - Locks the keyboard "at the system level using a CGEvent tap", blocking key-down/up, modifier flags and media keys (brightness, volume, play/pause). Requires Accessibility permission.
  - Unlock is a click on Unlock, with mouse or trackpad only.
  - Refuses to lock if display brightness is below 20%, so the Unlock button stays visible.
  - `atexit` and `deinit` both call an emergency unlock, for crash safety.
  — [GitHub: arinltte/LUCE](https://github.com/arinltte/LUCE)
- Lock My Keyboard (open source, macOS 26+, Apple silicon):
  - A CoreGraphics event tap suppresses keyboard and media keys while the mouse and trackpad stay active. Accessibility permission required.
  - The author notes "macOS can disable event taps unexpectedly" and added tap-health monitoring, lost-permission detection and warnings.
  - The published release is unsigned and not notarized.
  — [DEV: Lock My Keyboard](https://dev.to/mahboobmonnamd/i-built-a-tiny-macos-app-so-i-could-clean-my-keyboard-without-accidental-typing-2dn0)
- Warden locks the keyboard, mouse and trackpad with CGEvent taps "at the event layer", toggled with ⌘⇧L. It is aimed at cleaning, kids and pets. — [Warden](https://www.getwarden.org/lock-mac-keyboard) (snippet only)
- Other examples:
  - Paws: a menu bar app that locks the keyboard with one click — [GitHub: mabd-dev/paws](https://github.com/mabd-dev/paws) (snippet only)
  - maclean: a CLI tool using CGEventTap to lock keyboard and mouse — [LinkedIn post](https://www.linkedin.com/posts/mann-uofg_github-mann-uofgmaclean-activity-7436086586401812480-Dj9b) (snippet only)
  - A Reddit developer notes that this kind of app requires users to grant accessibility permissions — [Reddit r/macapps](https://www.reddit.com/r/macapps/comments/1cb0ecz/created_a_keyboard_lock_app_for_safe/) (snippet only)
- Community workaround: power off the Mac before cleaning. — [Reddit r/apple](https://www.reddit.com/r/apple/comments/1ibqoc2/need_to_clean_your_keyboard_without_activating/) (snippet only)
- Press coverage: the OWC/MacSales blog covered KeyboardCleanTool as a cleaning aid. — [eshop.macsales.com](https://eshop.macsales.com/blog/91446-keyboardcleantool-locks-your-mac-keyboard-for-easy-cleaning/) (snippet only)

### Inferences
- Category convention: unlock is pointer-driven (a click, or click-and-hold), because any key combo could be hit while wiping. A timer auto-unlock is a common second way out. Warden's ⌘⇧L is used to lock; its unlock method was not seen.
- Event-tap locks presumably cannot block hardware handled below the event layer (for example the power/Touch ID button). No source makes this claim; it is my inference.

### Gaps
- Did not check which menu-bar or app icons these cleaning apps use, so there is no evidence on whether a keyboard glyph is a de facto icon for this category.
- No Apple source was found or searched for a built-in macOS "keyboard cleaning mode".
- Did not find an app literally named "CleanMyKeyboard", and did not check Mac App Store availability of any cleaning-lock app.
- Unverified whether macOS 26/27 requires Input Monitoring in addition to Accessibility for blocking event taps; the sources cite Accessibility only.

## 4. Can a third-party macOS app control keyboard backlight brightness via public API?

### Takeaway
No public API was found. Every third-party tool located uses Apple's private CoreBrightness framework (`KeyboardBrightnessClient`). Apple can change that interface without notice, and it is presumably unsuitable for Mac App Store distribution (inference).

### Cited Findings
- "macOS exposes keyboard backlight control through `KeyboardBrightnessClient` in the private `CoreBrightness` framework". The package calls it at runtime via `objc_msgSend` and warns that Apple "can change or remove that interface in any update without notice." It supports getting and setting brightness and toggling ambient-light auto mode. — [GitHub: noluyorAbi/macos-keyboard-backlight](https://github.com/noluyorAbi/macos-keyboard-backlight)
- MagicKey loads CoreBrightness.framework at runtime and uses KeyboardBrightnessClient to read and write a 0–255 brightness value. — [GitHub: XiaoSong1223/MagicKey](https://github.com/XiaoSong1223/MagicKey) (snippet only)
- claude-notch-notify describes `KeyboardBrightnessClient` as "the same API Control Centre uses". — [GitHub: eliwhi/claude-notch-notify](https://github.com/eliwhi/claude-notch-notify) (snippet only)
- Glow is a native Swift app for keyboard backlight brightness with hotkeys and an on-screen display (OSD). — [GitHub: amol6262/Glow](https://github.com/amol6262/Glow) (snippet only)
- keyglow claims control "beyond CoreBrightness" on headless Macs, with "No root, no SIP changes". — [GitHub: Escaper929/keyglow](https://github.com/Escaper929/keyglow/blob/main/docs/PROTOCOL.md) (snippet only)

### Inferences
- On a Mac, keyboard-backlight control by a third-party widget is only reachable through a private API. This limits what a "keyboard brightness" button in a third-party quick-toggle row could do reliably. It does not by itself decide what such a button means; see the two readings in Section 1.

### Gaps
- Did not check Apple Developer Forums for an official statement on public keyboard-backlight APIs.
