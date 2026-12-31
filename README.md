# Full Föküs

A minimalist, offline native Windows focus timer built with Rust (`iced` and `rodio`).

Türkçe: Sade, tamamen çevrimdışı çalışan, Rust ile geliştirilmiş yerel Windows odak ve çalışma sayacı.

## Features

- **Custom frameless interface** with 4x MSAA antialiasing, crisp vector window controls, and a dynamic taskbar icon that matches the active theme.
- **Flow mode**: keeps counting up past `00:00` so deep focus is never interrupted, logs your exact minutes, and suggests a fair proportional break.
- **Always-on-top Mini mode**: collapses into a compact `368 x 86` floating bar while keeping your timer visible over other apps.
- **Task queue & notes**: assign one of 8 colors to each subject or exam, set target session counts, filter tasks, check off completed items without ending your active timer, pin quick notes, and convert any note straight into a task.
- **Live pause saving**: pausing, resetting, switching modes, or closing the app saves elapsed minutes cleanly without creating duplicate records.
- **Day, Week, Month, and Year analytics**: interactive stacked bar charts colored by subject, hover tooltips with per-subject breakdowns, 4 summary KPIs, percentage bars, and local 400-day history storage.
- **3-channel ambient sound mixer**: synthesized offline Rain, Brown noise, and Room ambience blended smoothly with zero external audio files.
- **Windows notification mute**: one-click slide toggle right on the main screen to silence Windows toast banners and notification sounds while studying.
- **Confirmation dialogs & toasts**: safe prompts before resetting progress or clearing records, plus subtle auto-dismissing notifications centered to the active workspace.
- **6 themes & bilingual UI**: Lava (default), Paper, Linen, Ice, Charcoal, and Forest; live Turkish (`TR`) and English (`EN`) switching.

## Download

Download the latest release package (`FullFokus-v2.3.0-windows-x64.zip`) from:

https://github.com/karsney/full-fokus/releases/latest

Verify the archive integrity against `SHA256SUMS.txt`:

```powershell
Get-FileHash .\FullFokus-v2.3.0-windows-x64.zip -Algorithm SHA256
```

## Build from Source

Requires Rust (stable) on Windows.

```sh
cargo build --release
```

On Windows with the GNU/MinGW toolchain:

```sh
cargo +stable-x86_64-pc-windows-gnu build --release
```

The compiled executable will be placed in `target/release/FullFokus.exe`.

## Windows Notifications & Recovery

When you turn on the **Mute notifications** toggle, Full Föküs temporarily updates only the current user's (`HKCU`) Windows notification registry keys:

- `HKCU\Software\Microsoft\Windows\CurrentVersion\PushNotifications\ToastEnabled`
- `HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\NOC_GLOBAL_SETTING_TOASTS_ENABLED`
- `HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\NOC_GLOBAL_SETTING_ALLOW_NOTIFICATION_SOUND`

This temporarily suppresses notification banners and sounds from other Windows apps while the toggle is active. Your original values (including whether a key was unset) are saved to `%APPDATA%\FullFokus\dnd_backup.json` before changing anything. Settings are restored automatically when you switch the toggle off, when you exit normally, or on the next launch if the app closed unexpectedly.

To restore notifications manually at any time in Windows: open **Settings > System > Notifications** and turn notifications back on.

Türkçe: **Bildirimleri sustur** anahtarı yalnızca sizin kullanıcı hesabınıza (`HKCU`) ait Windows bildirim ayarlarını geçici olarak kapatır. Önceki değerleriniz otomatik yedeklenir ve anahtarı kapattığınızda, uygulamadan çıktığınızda ya da beklenmedik kapanıştan sonraki ilk açılışta geri yüklenir. Elle açmak için Windows **Ayarlar > Sistem > Bildirimler** menüsünü kullanabilirsiniz.

## Security & SmartScreen

The prebuilt Windows executable is currently unsigned. Microsoft Defender SmartScreen may display an unrecognized publisher warning on first run. Download only from the official GitHub Releases page, verify `SHA256SUMS.txt`, or build directly from source.

## Privacy & Local Storage

Full Föküs works 100% offline. It collects no analytics, contains no ads, and makes no network requests. All settings, tasks, notes, and up to 400 days of focus history are stored locally in:

```text
%APPDATA%\FullFokus\state_v2.json
```

## License & Notice

Licensed under the [MIT License](LICENSE). Third-party dependency licenses are listed in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).

Full Föküs is an independent open-source project and is not affiliated with, endorsed by, or sponsored by any third-party brand, company, or creator. The software is provided "as is", without warranty of any kind. Developers are not liable for missed notifications or any damages arising from the use of this software to the maximum extent permitted by applicable law.
