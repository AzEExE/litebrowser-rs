## What's New in v0.1.7

### Startup Crash Hotfix
- **Fixed `v0.1.6` Startup Crash (`0xC000041D`):** Guarded `draw_text()` against calling Win32 `DrawTextW` on empty strings (which triggered an access violation inside `user32.dll` when Windows DWM painted the hidden layered tab-drag pill on launch).
- **Lightweight Crash Log Hook:** Added a zero-overhead panic hook writing any future panic details to `%LOCALAPPDATA%\LiteBrowserRS\crash.log`.

### Draggable Tabs (from v0.1.6)
- **Live Tab Reordering:** Click and drag tabs left/right in Horizontal mode or up/down in Vertical Sidebar mode.
- **Tear Off to New Browser Window:** Drag any tab out of the tab strip to spawn a new browser process right at the drop point.
- **Merge Into Another Browser Window:** Drag a tab over any other open LiteBrowser RS window and release to transfer it seamlessly via `WM_COPYDATA`.
