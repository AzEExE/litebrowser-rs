## What's New in v0.1.5

### Built-in Zero-RAM Auto-Updater
- **Automatic Update Checks:** Silently checks GitHub Releases 4.5 seconds after startup (zero startup slowdown, zero new dependencies, ~0 MB extra RAM) using semantic version comparison, plus a manual **Check Now** button and **Automatic Updates** toggle in `lite://settings`.
- **Silent Dark In-Browser Update Banner:** Displays `Update: from vX to vY` with a live headline preview of what changed, along with **What's New**, **Update & Restart**, and **Later** buttons matching the browser's native dark UI.
- **Scrollable "What's New" Changelog Popup:** Clicking **What's New** opens a dark native popup showing the version transition (`from vX to vY`), the full release changelog pulled directly from GitHub Releases, and a one-click **Update & Restart** button.
- **Safe Atomic Self-Update & Relaunch:** Streams the new binary with live download progress in the banner, validates the Windows PE header (`MZ` + size check), atomically swaps the running executable with automatic rollback on failure, preserves open tabs & window state, and relaunches directly into the new version.
