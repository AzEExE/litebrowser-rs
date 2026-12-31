## What's New in v0.1.7.1

### Zero-Reload Single-Process Multi-Window Draggable Tabs
- **Preserve Live Pages When Detaching or Merging:** Tearing a tab out into a new window or dragging it back into another LiteBrowser RS window now reparents the live WebView2 controller directly via `ICoreWebView2Controller::SetParentWindow` — **zero page reload** (playing videos, typed form text, scroll position, and live WebSockets stay completely intact).
- **Single-Process Multi-Window (Lower RAM):** Torn-off windows now run inside the same `litebrowser-rs.exe` process, sharing one `ICoreWebView2Environment`, one `AdblockService`, one `AppConfig`/`PasswordVault`, and one background RAM monitor (~50–100 MB less RAM per extra window).
- **Dynamic Tab Ownership & Routing:** Each tab tracks its active window dynamically so title/URL updates, downloads, permissions, `target="_blank"` links, and keyboard shortcuts (`Ctrl+T`, `Ctrl+W`, `Ctrl+L`, `Ctrl+E`) always route to whichever window currently owns the tab.
- **Clean Window Lifecycle:** Merging the last tab out of a secondary window closes that window automatically without wiping the session tabs still open in your remaining browser window(s).
