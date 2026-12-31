# Changelog

All notable changes to Full Föküs are documented here.

## v2.3.0 (2026-12-31)

- First public GitHub release of Full Föküs, a native desktop focus timer written in Rust using `iced` and `rodio`.
- Frameless custom window with 4x MSAA antialiasing, vector window controls, and multi-size embedded PNG-in-ICO icon synced to the active theme.
- Six built-in themes: Lava (default), Paper, Linen, Ice, Charcoal, Forest.
- Bilingual UI with instant Turkish (`TR`) and English (`EN`) switching.
- Flow mode that counts up past `00:00` and calculates a proportional break when you finish.
- Always-on-top Mini mode (`368 x 86`).
- Collapsible side panel with color-coded task queue, session targets, filters, and pinnable distraction notes convertible into tasks.
- Day, Week, Month, and Year analytics with stacked subject-colored bars, interactive hover tooltips, KPI cards, and local 400-day history retention.
- Automatic elapsed time saving when pausing, resetting, switching modes, or exiting.
- Pure Rust 3-channel ambient sound mixer (Rain, Brown noise, Room) and two-note completion chime.
- Optional Windows notification mute switch (`HKCU`) with backup file recovery on exit and next startup after crashes.
- Confirmation dialogs for destructive actions and non-intrusive toast notifications dynamically centered to the active canvas.
