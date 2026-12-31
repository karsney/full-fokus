# Full Föküs

A minimalist, offline native Windows focus timer built with Rust (`iced` and `rodio`).

Türkçe: Sade, tamamen çevrimdışı çalışan, Rust ile geliştirilmiş yerel Windows odak ve çalışma sayacı.

![Full Föküs](assets/screenshot-main.png)

## Download

Download from the latest release: https://github.com/karsney/full-fokus/releases/latest

- **Installer (recommended):** `FullFokus-Setup-v3.1.0-windows-x64.exe` (`Next > Install` wizard, clean `Full Föküs` Control Panel entry, Start Menu & optional Desktop shortcut, standard Windows uninstaller, no admin UAC prompt)
- **Portable:** `FullFokus.exe` (single standalone executable, run anywhere without installing)

Verify file integrity against `SHA256SUMS.txt`:

```powershell
Get-FileHash .\FullFokus-Setup-v3.1.0-windows-x64.exe -Algorithm SHA256
```

## Features

- **Custom frameless interface** with 4x MSAA antialiasing, vector window controls, dynamic panel-aware centering, and a taskbar icon tinted to match the active theme.
- **Flow mode**: keeps counting up past `00:00` so deep focus is never interrupted, logs your exact minutes, and suggests a fair proportional break.
- **System tray & global hotkey**: tray icon with live countdown tooltip and right-click menu (`Show / Hide`, `Start / Pause`, `Exit`), plus `Ctrl+Alt+Space` global shortcut to toggle the timer from any app.
- **Always-on-top Mini mode**: collapses into a compact `368 x 86` floating bar.
- **Tasks, Goals & Notes**:
  - **Tasks**: assign one of 8 colors to each subject or exam, set target session counts, filter (`All`, `Active`, `Done`), and check off items without stopping the timer.
  - **Goals**: set exam/milestone target dates and total study hours with automatic day countdowns and progress fed by matching focus sessions.
  - **Notes**: pin distraction notes and convert any note straight into a task.
- **Live pause saving**: pausing, resetting, switching modes, or exiting saves elapsed minutes cleanly without duplicate records.
- **Day, Week, Month & Year analytics**: stacked color-coded bar charts, interactive hover tooltips, 4 summary KPIs, 52-week activity heatmap with current/best streak counters, and local 400-day history.
- **Backup & export**: save/restore JSON backups and export Excel-friendly CSV logs in `Documents\FullFokus\`.
- **3-channel ambient mixer**: offline synthesized Rain, Brown noise, and Room ambience blended click-free.
- **Windows notification mute & auto-mute**: manual slide toggle on the main screen plus optional auto-mute during focus sessions, with crash-safe backup recovery.
- **6 themes & bilingual UI**: Lava (default), Paper, Linen, Ice, Charcoal, and Forest; live Turkish (`TR`) and English (`EN`) switching.
- **In-app update notifications**: checks GitHub Releases on startup (can be disabled in Settings) and lets you download and install updates in one click.

## Build from Source

Requires Rust (stable) on Windows.

```sh
cargo build --release
```

With the GNU/MinGW toolchain:

```sh
cargo +stable-x86_64-pc-windows-gnu build --release
```

To rebuild the installer, compile `installer/FullFokus.iss` with Inno Setup 6.

## Windows Notifications & Recovery

When you turn on **Mute notifications** (or enable **Auto-mute notifications during focus** in Settings), Full Föküs temporarily updates only the current user's (`HKCU`) notification settings:

- `HKCU\Software\Microsoft\Windows\CurrentVersion\PushNotifications\ToastEnabled`
- `HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\NOC_GLOBAL_SETTING_TOASTS_ENABLED`
- `HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\NOC_GLOBAL_SETTING_ALLOW_NOTIFICATION_SOUND`

Original values (including whether a key was unset) are backed up to `%APPDATA%\FullFokus\dnd_backup.json` before changing anything, and restored automatically on disable, break switch, normal exit, or next startup after an unexpected termination.

Manual restore: Windows **Settings > System > Notifications**.

## Security & SmartScreen

Prebuilt release executables are currently unsigned. Microsoft Defender SmartScreen may show an unrecognized publisher warning on first launch. Download only from the official GitHub Releases page, verify `SHA256SUMS.txt`, or build from source.

## Privacy & Local Storage

Full Föküs works completely offline with zero telemetry, ads, or tracking. The only optional network request is checking `api.github.com/repos/karsney/full-fokus/releases/latest` for new versions, which you can disable in Settings. Data is stored locally in `%APPDATA%\FullFokus\state_v2.json`.

## License & Notice

Licensed under the [MIT License](LICENSE). Third-party dependency licenses are listed in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).

Full Föküs is an independent open-source project and is not affiliated with, endorsed by, or sponsored by any third-party brand, company, or creator. The software is provided "as is", without warranty of any kind. Developers are not liable for missed notifications or any damages arising from the use of this software to the maximum extent permitted by applicable law.
