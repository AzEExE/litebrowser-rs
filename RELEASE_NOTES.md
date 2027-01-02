## What's New in v0.1.9.1 (Hotfix)

### Download Controls & UX Fixes
- **Cancel Active Downloads:** Added native WebView2 download cancellation (`ICoreWebView2DownloadOperation::Cancel()`) across every download surface — click **`Cancel`** in the floating dark download popup, click an active download in the Downloads toolbar dropdown, or click **`Cancel`** / **`×`** in `lite://downloads` (`Ctrl+J`) to immediately abort the transfer and clean up partial files.
- **Zero-Flash `lite://downloads` Live Progress:** Replaced full-page `NavigateToString` reloads on every download progress tick with smooth in-place DOM updates (`ExecuteScript`), eliminating all white flashing while preserving search input and scroll position.
- **Dark Default WebView2 Background:** Set `ICoreWebView2Controller2::SetDefaultBackgroundColor` to `#101016` on all tab controllers to prevent white flashes during initial tab/page painting across `lite://` pages and new tabs.
- **Live RAM Indicator Preserved:** Download start, completion, and cancellation notifications no longer overwrite the title-bar RAM usage pill — download status is shown cleanly via the floating download popup and Downloads toolbar icon.
