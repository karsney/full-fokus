# Changelog

All notable changes to Full Föküs are documented here.

## v3.2.2 (2027-01-01)

- Standardized confirmation dialogs across the entire app on both Windows and Android (`FullFokusConfirmDialog` on Android, unified `view_confirm_modal` on Windows).
- Every delete action (session record, task, goal, note, clear completed tasks, clear period records) now prompts with a matching confirmation dialog showing context details and a distinct destructive action button.

## v3.2.1 (2027-01-01)

- Added single-record delete (`x`) buttons in **Stats > Records** on both Windows and Android. Deleting a session automatically rolls back the timer dial counter (for example, `3/4` back to `2/4`), today's summary, and the matching task's total minutes and completed session count.
- Clearing a period in Stats now also rolls back the matching tasks' totals and counters cleanly.

## v3.2.0 (2027-01-01)

- Added the animated New Year Winter theme (**Snow** / **Kar**) on both Windows (Rust `iced`) and Android (Kotlin + Jetpack Compose). Features a calm midnight navy palette, 3-layer parallax falling snow, periodic swirling breeze gusts, rotating 6-ray crystal glints on near flakes, and soft translucent bottom snowdrifts.
- Runs at ~30 fps only when the Snow theme is active, with zero overhead on all other 6 themes.

## v3.1.4 (2026-12-31)

- Added the native Android edition (`FullFokus-Android-v3.1.4.apk`, Kotlin + Jetpack Compose + Material 3) with a background foreground timer service, native Android Do Not Disturb with automatic restoration, offline 3-channel ambient mixer, Tasks/Goals/Notes/Stats with 16-week heatmap, 6 themes, live TR/EN switching, JSON backup sharing, and automated GitHub Actions APK builds.
- Fixed Flow mode break calculation so transitioning to break always respects your configured short or long break duration and adds 1 bonus minute per full 5 minutes of extra flow focus (with unit tests).
- Increased analytics chart left padding so Y-axis labels such as `2 h 30 min` render cleanly without clipping.
- Refreshed the GitHub repository page with updated English screenshots, logo, and verified documentation (`README.md`, `SECURITY.md`).

## v3.1.3 (2026-12-31)

- Seamless silent in-app updates: skips the language selector and Next > Install wizard (`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /SP-`) and automatically relaunches **Full Föküs** once the update finishes.

## v3.1.2 (2026-12-31)

- Upgraded completion chimes: crisp ascending 4-note chord (`C5-E5-G5-C6`) when a focus session finishes, distinct brisk 2-note cue (`G5-C6`) when a break ends, and higher clarity over ambient sounds.
- Added a **Test** button next to the chime toggle in Settings to preview the alert immediately.

## v3.1.1 (2026-12-31)

- Replaced the registry-based notification mute toggle (which Windows 11 Build 26300 does not enforce immediately) with a reliable 1-click **Do Not Disturb** button that opens native Windows Notifications settings (`ms-settings:notifications`).
- Removed ongoing Windows notification registry mutations and kept one-time legacy `dnd_backup.json` recovery for users upgrading from `v3.0.0` / `v3.1.0`.
- Updated `README.md` and `SECURITY.md` to match the new behavior accurately.

## v3.1.0 (2026-12-31)

- **In-app update notifications**: checks GitHub Releases in the background via native WinHTTP, displays a sleek toast and topbar update badge when a newer version is available, and supports one-click download & install (toggleable in Settings).
- **Control Panel polish**: clean `Full Föküs` display name (removed trailing version text), `karsney` publisher name, upgraded vibrant Lava-crimson app icon, and seamless in-place upgrades (`CloseApplications=yes`).

## v3.0.0 (2026-12-31)

- **Windows System Tray**: live countdown tooltip and right-click quick menu (`Show / Hide`, `Start / Pause`, `Exit`).
- **Global Hotkey**: `Ctrl+Alt+Space` toggles Start / Pause from any application.
- **Auto-Mute Notifications**: optional setting to automatically mute Windows notifications during focus sessions and restore them on breaks or exit.
- **Exam & Goal Tracker**: new `Goals` tab in the side panel with exam date countdowns, target study hours, and live progress linked to matching focus sessions.
- **365-Day Activity Heatmap & Streaks**: GitHub-style 52-week intensity heatmap with hover tooltips plus current and best streak counters in the Year analytics view.
- **Backup & Export**: one-click JSON backup, latest backup restore with confirmation modal, Excel-friendly UTF-8 CSV export, and open-folder shortcut (`Documents\FullFokus\`).
- **Windows Installer**: classic per-user setup wizard (`FullFokus-Setup-v3.0.0-windows-x64.exe`, Turkish & English, Start Menu & optional Desktop shortcut, clean uninstaller) built with Inno Setup 6, alongside the standalone portable `FullFokus.exe`.
- **README Screenshot**: added live screenshot preview of the Lava theme interface.

## v2.3.0 (2026-12-31)

- First public GitHub release with Flow mode, 6 themes (Lava default), bilingual TR/EN UI, Day/Week/Month/Year stacked analytics, live pause saving, 3-channel ambient mixer, Mini mode, crash-safe Windows notification mute, confirmation dialogs, and toast notifications.
