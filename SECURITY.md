# Security Policy

## Reporting a Vulnerability

If you discover a security issue in Full Föküs, please open a private security advisory through the GitHub repository Security tab or report it via GitHub Issues if it does not expose sensitive user data.

## Windows Binary Notice

Official release executables published on GitHub Releases are currently unsigned. Windows Defender SmartScreen may display an unrecognized app warning on first launch. Always download releases only from the official repository releases page and verify the file checksum against `SHA256SUMS.txt`:

```powershell
Get-FileHash .\FullFokus-v2.3.0-windows-x64.zip -Algorithm SHA256
```

## Privacy and Local Operation

Full Föküs works completely offline. It sends no telemetry, performs no background network requests, and stores all settings, tasks, notes, and session statistics locally in `%APPDATA%\FullFokus\`.

When the optional Windows notification mute toggle is turned on, only the current user's (`HKCU`) notification settings are modified temporarily. Original values are backed up locally to `%APPDATA%\FullFokus\dnd_backup.json` and restored automatically on exit or on the next launch after an unexpected termination.
