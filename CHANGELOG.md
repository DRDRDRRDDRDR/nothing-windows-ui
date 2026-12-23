# Changelog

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
