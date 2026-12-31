# Security Policy

## Reporting a Vulnerability

If you discover a security issue in Full Föküs, please open a private security advisory through the GitHub repository Security tab or report it via GitHub Issues if it does not expose sensitive user data.

## Windows Binary Notice

Official release executables published on GitHub Releases are currently unsigned. Windows Defender SmartScreen may display an unrecognized app warning on first launch. Always download releases only from the official repository releases page and verify the file checksum against `SHA256SUMS.txt`:

```powershell
Get-FileHash .\FullFokus-Setup-v3.1.4-windows-x64.exe -Algorithm SHA256
```

## Privacy and Local Operation

Full Föküs stores all settings, tasks, goals, notes, and session statistics locally in `%APPDATA%\FullFokus\FullFokus\config\state_v2.json`. The only optional network request is checking `api.github.com/repos/karsney/full-fokus/releases/latest` for new versions (can be disabled in Settings).

Starting with `v3.1.1`, Full Föküs does not modify Windows notification registry settings. The **Do Not Disturb** button opens the native Windows Notifications settings page (`ms-settings:notifications`). If an older `dnd_backup.json` from `v3.0.0` or `v3.1.0` exists, it is automatically restored and removed on startup.
