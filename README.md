<div align="center">

  <img src="assets/logo.png" alt="Full Föküs Logo" width="84" height="84">

  # Full Föküs

  **A minimalist, offline-first native focus timer for Windows and Android.**

  [![Latest Release](https://img.shields.io/github/v/release/karsney/full-fokus?style=flat-square&color=E5463E)](https://github.com/karsney/full-fokus/releases/latest)
  [![Downloads](https://img.shields.io/github/downloads/karsney/full-fokus/total?style=flat-square&color=3B82F6)](https://github.com/karsney/full-fokus/releases)
  [![Android Build](https://img.shields.io/github/actions/workflow/status/karsney/full-fokus/android.yml?style=flat-square&label=Android%20APK)](https://github.com/karsney/full-fokus/actions/workflows/android.yml)
  [![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20%26%20Android%208%2B-1F2937?style=flat-square)](#download-and-installation)
  [![Tech](https://img.shields.io/badge/tech-Rust%20%2B%20Kotlin-CE422B?style=flat-square)](#build-from-source)
  [![License](https://img.shields.io/github/license/karsney/full-fokus?style=flat-square&color=2E7D32)](LICENSE)

  <p>
    <a href="https://github.com/karsney/full-fokus/releases/latest"><strong>Download Latest</strong></a>
    &nbsp;&middot;&nbsp;
    <a href="CHANGELOG.md">Changelog</a>
    &nbsp;&middot;&nbsp;
    <a href="SECURITY.md">Security</a>
    &nbsp;&middot;&nbsp;
    <a href="https://github.com/karsney/full-fokus/issues">Report an Issue</a>
  </p>

  <br>

  <img src="assets/screenshot-main.png" alt="Full Föküs main screen in Lava theme with Tasks panel open" width="860">

</div>

## Overview

Full Föküs is a fast, native Pomodoro and flow timer designed for deep, uninterrupted work on both Windows and Android. It runs completely locally without accounts, ads, cloud sync, or browser overhead.

| Principle | What it means |
| :--- | :--- |
| **Native Speed** | Built directly in Rust (`iced` and `rodio`) on Windows and Kotlin (Jetpack Compose and Material 3) on Android with low resource usage. |
| **Offline and Private** | All tasks, goals, notes, and focus history stay on your device with zero telemetry or tracking. |
| **Flow Mode** | Keeps counting up past `00:00` when you are in the zone, logs every extra minute, and scales your next break fairly. |
| **Calm Interface** | Custom frameless window, dynamic panel-aware centering, and 7 balanced themes (including animated Winter Snow) with instant English and Turkish switching. |

## Screenshots

<table>
  <tr>
    <td align="center" width="33%">
      <img src="assets/screenshot-analytics.png" alt="Full Föküs analytics view with stacked bar chart and subject breakdown">
      <br>
      <sub><strong>Analytics</strong> (Day, Week, Month, Year)</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshot-light.png" alt="Full Föküs main screen in Paper light theme">
      <br>
      <sub><strong>Paper Light</strong> (clean daylight mode)</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshot-winter.png" alt="Full Föküs animated Winter Snow theme">
      <br>
      <sub><strong>Snow (Animated)</strong> (parallax winter theme)</sub>
    </td>
  </tr>
</table>

## Features

### Timer and Flow Mode
- **Focus, Short Break, and Long Break** cycles with configurable durations and long-break intervals.
- **Flow mode**: continues counting up past `00:00` (`+00:01`, `+00:02`...) instead of abruptly cutting off deep focus. When you switch to break, your configured break duration is preserved and every extra 5 minutes of flow focus adds 1 bonus minute.
- **Live pause saving**: pausing, resetting, switching modes, or closing the app saves elapsed minutes cleanly without duplicate records.
- **Always-on-top Mini mode**: collapses into a compact `368 x 86` floating timer bar.
- **Single-instance safety**: launching a second copy cleanly avoids conflicting timer state.

### Tasks, Goals, and Notes
- **Tasks**: assign one of 8 colors to each subject or project, set target session counts, filter by `All`, `Active`, or `Done`, and check off tasks without interrupting the timer.
- **Goals**: track exam or milestone dates and target study hours with automatic day countdowns and progress linked to matching focus sessions.
- **Notes**: capture quick distractions, pin important items, and convert any note directly into a task.

### Analytics and Backup
- **Day, Week, Month, and Year charts**: color-coded stacked bar charts with interactive hover tooltips and summary KPIs.
- **52-week activity heatmap**: tracks daily consistency with current and best streak counters over a 400-day local history.
- **Backup and Excel export**: create timestamped JSON backups, restore saved backups, and export CSV logs safe for Excel under `Documents\FullFokus\`.

### Ambient Audio and Windows Integration
- **3-channel offline ambient mixer**: blends synthesized Rain, Brown noise, and Room ambience without audio loops or clicks.
- **Distinct completion chimes**: separate audio cues for focus completion and break completion, with a test button in Settings.
- **System tray and global hotkey**: live countdown tooltip, tray context menu (`Show / Hide`, `Start / Pause`, `Exit`), and global `Ctrl+Alt+Space` toggle from any application.
- **In-app updates**: checks GitHub Releases on startup (optional toggle in Settings) and supports silent one-click updates with the installer.
- **7 themes and bilingual UI**: Lava (default), Paper, Linen, Ice, Charcoal, Forest, and animated Snow (New Year winter theme with parallax drifting snow, swirling gusts, crystal glints, and soft snowdrifts); live switching between English (`EN`) and Turkish (`TR`).

### Android App Highlights
- **Background countdown service**: keeps timing accurately when the screen is locked, with live notification controls (`Pause / Resume`, `Take break`, `Stop`).
- **Native Android Do Not Disturb**: silences notifications automatically during active focus sessions (once granted notification policy access) and restores your previous filter on pause or break.
- **Offline ambient mixer**: pure-Kotlin `AudioTrack` synthesizer for Rain, Brown noise, and Room ambience plus distinct completion chimes.
- **Material 3 navigation**: 4-tab layout (`Focus`, `Tasks`, `Stats`, `Settings`) with edge-to-edge support, haptic feedback, 16-week activity heatmap, all 7 themes (including animated Snow), live `TR / EN`, and JSON backup sharing.

## Download and Installation

Grab the latest release from the **[Releases Page](https://github.com/karsney/full-fokus/releases/latest)**.

| Package | File | Notes |
| :--- | :--- | :--- |
| **Windows Installer (Recommended)** | `FullFokus-Setup-v3.2.2-windows-x64.exe` | Per-user `Next > Install` wizard, Start Menu and optional Desktop shortcut, clean `Full Föküs` Control Panel entry, no admin UAC prompt, and silent in-app updates. |
| **Windows Portable** | `FullFokus.exe` | Single standalone executable that runs anywhere without installation. |
| **Android (APK)** | `FullFokus-Android-v3.2.2.apk` | Native Kotlin + Jetpack Compose app (Android 8.0+) with background countdown notification, real Do Not Disturb integration, offline ambient mixer, 7 themes, and TR/EN UI. |

Verify the downloaded file against `SHA256SUMS.txt` on the release page:

```powershell
Get-FileHash .\FullFokus-Setup-v3.2.2-windows-x64.exe -Algorithm SHA256
```

## Keyboard Shortcuts

| Shortcut | Scope | Action |
| :--- | :--- | :--- |
| `Ctrl+Alt+Space` | Global (any app) | Start or pause the active timer |
| `Esc` | In app | Close the active overlay or confirmation dialog |

## Build from Source

Requires stable Rust on Windows.

```sh
git clone https://github.com/karsney/full-fokus.git
cd full-fokus
cargo build --release
```

If using the GNU/MinGW toolchain instead of MSVC:

```sh
cargo +stable-x86_64-pc-windows-gnu build --release
```

To build the Windows installer, compile `installer/FullFokus.iss` with Inno Setup 6.

### Android

Requires JDK 17, Gradle 8.11+, and the Android SDK (API 35).

```sh
gradle -p android testDebugUnitTest assembleDebug
```

The debug APK is generated at `android/app/build/outputs/apk/debug/app-debug.apk`. Prebuilt APKs are also compiled automatically via GitHub Actions.

## Windows Do Not Disturb, SmartScreen, and Privacy

- **Windows Do Not Disturb**: modern Windows 11 builds restrict unpackaged desktop apps from toggling system Do Not Disturb programmatically. Full Föküs does not alter your Windows notification registry settings. Instead, the **Do Not Disturb** button opens **Settings > System > Notifications** (`ms-settings:notifications`) so you can toggle native Do Not Disturb directly (or use `Win+A` in Quick Settings). Users upgrading from `v3.0.0` or `v3.1.0` are automatically checked once on startup to restore any legacy `dnd_backup.json`.
- **SmartScreen notice**: prebuilt release binaries are currently unsigned, so Microsoft Defender SmartScreen may display an unrecognized publisher warning on first launch. Always download from the official GitHub Releases page, verify `SHA256SUMS.txt`, or compile from source.
- **Android privacy and Do Not Disturb**: the Android app sets `android:allowBackup="false"` and stores data strictly inside app-private storage (`state_v2.json`) with optional manual JSON sharing. Do Not Disturb access is only requested when you turn on Do Not Disturb features.
- **Local storage and privacy**: all Windows user data is stored locally in `%APPDATA%\FullFokus\FullFokus\config\state_v2.json`. There is zero telemetry, analytics, or account requirement. The only optional network request on Windows checks `api.github.com/repos/karsney/full-fokus/releases/latest` for updates and can be disabled in Settings.

## License and Notice

Distributed under the [MIT License](LICENSE). Third-party dependency notices are available in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).

Full Föküs is an independent open-source project and is not affiliated with, endorsed by, or sponsored by any third-party brand, company, or creator. The software is provided "as is", without warranty of any kind. Developers are not liable for missed notifications or any damages arising from the use of this software to the maximum extent permitted by applicable law.
