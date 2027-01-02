## What's New in v0.1.9

### Download Tracking Fixes & Native Dark Download Popup
- **Fixed Download ID Collisions After Restart:** Seeded the monotonic download ID counter past the highest saved ID in `config.json` on startup so new downloads after restarting never collide with older completed records, always appear at the top of the Downloads list (`Ctrl+J` and toolbar popup), and reliably trigger completion indicators. Also marks any stale in-progress records from crashed sessions as interrupted on startup.
- **Reliable Download Lifecycle & Completion Tracking:** Kept active `ICoreWebView2DownloadOperation` COM instances alive until `COMPLETED` / `INTERRUPTED`, handled instant/small/`blob:` downloads that finish immediately after starting, and ensured download updates are always processed even if the originating tab closes.
- **Native Dark Floating Download Popup:** Added a lightweight, non-activating (`WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`) dark download bubble anchored directly under the Downloads toolbar button (works in both horizontal and vertical tab modes):
  - Displays live download progress (`Downloading · XX% (X MB / Y MB)`) and a rounded progress bar while downloading.
  - Transitions on completion to a crisp emerald **`Downloaded`** card with checkmark, file size, and clickable **`Open File`** / **`Show in Folder`** buttons (auto-hides after 6 seconds while keeping the emerald badge dot and 480 ms shake animation on the Downloads icon).
  - Only pops up when LiteBrowser RS is the foreground window and hides automatically on Alt+Tab, move, or resize so it never overlaps other apps.
