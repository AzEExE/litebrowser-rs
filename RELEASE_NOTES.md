## What's New in v0.2.0

### Windows 11 App Identity & Icon Recognition (SMTC Media Controls, Quick Settings & Shell)
- **Fixed "Unknown app" + Missing Icon in Windows 11 Media Controls (SMTC):** Automatically registers LiteBrowser RS's `AppUserModelId` (`LiteBrowserRS.Browser`), PNG icon (`%LOCALAPPDATA%\LiteBrowserRS\app_icon.png`), `Applications\litebrowser-rs.exe` friendly name, and a per-user Start Menu shortcut (`%APPDATA%\Microsoft\Windows\Start Menu\Programs\LiteBrowser RS.lnk`) tagged with `System.AppUserModel.ID` via native Win32 COM (`IShellLinkW` + `IPropertyStore` + `IPersistFile`) on first launch (or whenever the executable moves).
- **Zero Admin Rights / Portable-Friendly:** Everything is registered cleanly under `HKCU` and per-user AppData in ~1 ms with zero installer required, zero extra dependencies, and zero RAM overhead.
- **Updated Embedded PE Version Resource:** Bumped `assets/app.rc` `VERSIONINFO` to `0.2.0.0` so Windows File Explorer, Task Manager, and Shell metadata match the release version.
