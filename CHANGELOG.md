# Changelog

## 1.2.6

- Fixed the mix going completely silent after reconnecting when "Hands-Free AG Audio" is
  disabled in Windows sound settings (and the 16 kHz mono playback when it is enabled). Root
  cause: Elgato Wave Link 3.5 saves a mix's physical output as a render endpoint GUID in its
  `Settings.json`, and it had saved the Bluetooth Hands-Free (HFP) endpoint under the
  "CMF Buds Neo Stereo" name. With HFP disabled that endpoint is gone, so Wave Link's pipeline
  fails with `AUDCLNT_E_DEVICE_INVALIDATED` on every reconnect. On each earbud connect the app
  now looks for that misbinding (an output entry whose endpoint belongs to `BTHHFENUM` /
  "Hands-Free AG Audio" while the A2DP endpoint for the same headset is present), points it at
  the A2DP endpoint, and restarts Wave Link so it reloads the settings. The original file is
  kept as `Settings.json.nothing-ui.bak` and each repair is logged to
  `%APPDATA%\local.nothingwindowsui.app\audio-repair.log`. `--repair-audio` runs the same
  check from the command line.

## 1.2.5

- Chinese interface typography, done properly this time: one font stack per role with a CJK
  fallback built in (`--sans` / `--mono` / `--dot`), and `html:lang(zh)` only tunes metrics
  (tracking, size). No per-element overrides, no `!important`, no inline `--mono` writes. The
  dot-matrix heading, the percentage digits and the card numbers switch to the plain CJK face
  in Chinese, so no slashed zero (`⊕1`) and no dot-matrix mush.
- The UI build stamp is injected by `sync-ui.js` from `tauri.conf.json`, and `build.rs` fails
  the build when the embedded `ui/index.html` does not carry that exact version: a stale panel
  can no longer be baked into an installer.
- Card numbering is recomputed on every paint, so a disconnect (which hides the control cards)
  no longer leaves the last connected number behind.
- `Dirac OPTEO` is shown as `Dirac 音效` in Chinese; the time units (`2 分钟前` / `1 小时前` /
  `1 天前`) and `Bass Enhance` (`低音增强`) are translated too; still 151 keys in all 7 languages.
- Fixed noise control doing nothing on CMF Buds Neo: the earbuds answer `02 04 00 01 05 00`
  and the mode lives in byte 5, but the code read byte 2 (always `04`), so every mode parsed
  as `nc_adaptive` and the panel snapped back. Verified on the device: off / transparency /
  active NC now read back correctly.

## 1.2.1

- Chinese text is readable: the panel now asks for a CJK face (Microsoft YaHei / PingFang SC / Source Han Sans) instead of letting the Latin-only bundled fonts merge stray glyphs, drops the wide letter-spacing that made 9-10px text fuzzy, and keeps the dot-matrix heading and "01" card numbers only for Latin.
- Fixed gesture rows being duplicated and mislabelled in Chinese (a second "Double tap" row showed as "Double double").
- Fixed the spatial audio row landing outside the earbud card, which shifted the card numbering.
- Ring / fit buttons hide on models that have neither.
- Every switch now shows an On/Off word next to it.
- Simplified Chinese rewritten in Nothing X wording (这台电脑, 左耳响铃, 降噪, 通透, …).

## 1.2.0

- Chinese (Simplified) translation, picked automatically on Chinese Windows and available in the language menu.
- The other five translations now cover every label added for the newer CMF models (EQ presets, spatial audio, tap/case gestures, RFCOMM hint) instead of falling back to English.
- Installers are now named after the version they contain.

## Unreleased

- Added CMF Buds Neo (B193, Fast Pair id B9A055): battery, noise control, listening-mode EQ presets and custom EQ, Bass Enhance, spatial audio, gestures, dual connection and low latency.
- Added listening-mode EQ support with CMF presets (Dirac OPTEO, POP, Rock, Classical, Electronic, Enhance vocals, Custom) for CMF Buds 2 and CMF Buds Pro 2.
- Added custom EQ for CMF Buds 2 and CMF Buds Pro 2, and spatial audio selection on supported models.
- Added case gesture controls (single/double/triple press, hold, rotate) for CMF Buds Pro 2 and fixed gesture rows mixing case and earbud controls.
- Fixed dual connection showing disabled after enabling it on CMF Buds Pro 2 (state kept while the earbuds reboot).
- CMF models now label tap gestures as "tap" instead of "pinch".
- Ring buttons now sync their state from the earbuds; ring state is re-read after every toggle.
- Added an in-app hint when Bluetooth is connected but the Windows RFCOMM service refuses the connection.
- The panel now follows the Windows taskbar position (bottom, left, top, right) and slides in from the matching edge.
- Marked Nothing Ear (1) as tested (issue #2 model report).

## 1.1.1

- Installer is now in English.

## 1.1.0

- The app follows your Windows language, with a language picker (English, Portuguese, Spanish, French, German, Italian).
- The title shows the model reported by the earbuds themselves.
- Controls adapt to the detected model, with a warning on untested ones.
- New: custom EQ, dual connection, audio codec, Disconnect / Connect buttons.
- Prompt to open the Bluetooth settings when Bluetooth is off.
- The panel slides in and out from the bottom of the screen; a checker dissolve plays on language and screen changes.
- Dot-matrix artwork in the installer.

## 1.0.0

- First version: tray app with battery, noise control, EQ, Bass Enhance, gestures, in-ear detection, low latency, find my earbuds and fit test.
