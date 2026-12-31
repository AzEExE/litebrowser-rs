# LiteBrowser — Blood Edition (Experimental)

**Experimental Low-RAM Windows 11 browser rebuilt in the [Blood](https://github.com/anomalyco/blood) programming language + thin native Win32/WebView2 COM host.**

> **Personal Note:** This is the experimental **Blood** branch of [LiteBrowser (`AzEExE/litebrowser-rs`)](https://github.com/AzEExE/litebrowser-rs). It uses a separate profile folder (`%APPDATA%\LiteBrowserBlood` and `%LOCALAPPDATA%\LiteBrowserBlood`) so it never interferes with your main Rust LiteBrowser install. As with the main build, it is made for personal daily browsing — please don't rely on it for serious banking or critical personal vaults.

- **Estimated executable size:** `~1.2 MB` (`litebrowser-blood.exe`, including embedded Remix Icon 4.6.0 font and 7-size crimson icon)
- **Target OS:** Windows 11 / Windows 10 x64 (uses the built-in Microsoft Edge WebView2 Runtime)

## Highlights

- **Blood Core + Thin Native Win32/COM Host:** Adblock engine, config/history/bookmarks, fuzzy matcher, dark mode & YouTube adblock scripts, Netscape cookie parser, and internal `lite://` pages are written in Blood (`v0.0.28`) and exported over C ABI (`lb_*`) to a minimal Win32/WebView2 host (`native/win_host.c`).
- **Low-RAM Optimizations:**
  - Disabled `BackForwardCache`, `Prerender2`, `MediaRouter`, `DialMediaRouteProvider`, and `LiveCaption`, plus `--process-per-site` renderer sharing.
  - 64 KB 3-hash Bloom filter + 64-bit FNV-1a hashed domain set (`Set<u64>`) for EasyList/hosts adblocking with dynamic zero-IPC unhooking when adblock is disabled on a site.
  - Two-stage tab sleeping (`TrySuspend` + Hard Discard), OS `EmptyWorkingSet` trimming, and automatic Low-RAM Ceiling enforcement.
  - Task-Manager-accurate live Private Working Set RAM indicator (`NtQueryInformationProcess` `VM_COUNTERS_EX2`).
- **Productivity & UI:**
  - Borderless crimson dark theme with Horizontal Tabs & Draggable Vertical Sidebar Tabs (with 16th-tab suggestion banner).
  - **Draggable Tabs:** Live tab reordering (horizontal & vertical), tear-off to a new browser window at the drop cursor, and cross-window merge via `WM_COPYDATA`.
  - **Split View (`Ctrl+Shift+S`)** with draggable divider.
  - **Workspaces** (`Daily` / `Dev` / `Media`, `Ctrl+1/2/3`) with 0-MB auto-discard on switch.
  - **Fuzzy Command Palette (`Ctrl+K`)**, real-time search suggestions dropdown with `Tab` completion (`Ctrl+L` / `Ctrl+E`), Find in Page (`Ctrl+F`), Bookmarks Bar (`Ctrl+Shift+B`), Downloads tracking with completion dot & shake animation, Auto-PiP with taskbar grouping.
  - **Zero-RAM GitHub Auto-Updater:** Checks `blood-v*` releases on startup (or manually in `lite://settings`), shows a silent update banner, verifies the PE header, and atomically swaps + relaunches.
  - Silent in-browser dark banners for downloads, site permissions, updates, and HTTPS password capture (zero Windows popups).
- **Security & Data:**
  - Windows DPAPI encrypted password vault (`%APPDATA%\LiteBrowserBlood\vault.bin`) + searchable `lite://passwords` tab with **Windows Security / Hello OS verification gate** (plaintext passwords never embedded in the DOM, 30s auto-hide, Lock Vault button, direct Win32 clipboard copy).
  - WebView2 AES-256-GCM + DPAPI encrypted cookie store + Netscape `cookies.txt` importer (paste or file picker, supports `#HttpOnly_`, `Secure`, and expiry timestamps).
  - Built-in HTTPS-Only mode, tracking parameter stripping, and YouTube network + cosmetic adblocking.

## Building from Source

Requires **Blood (`v0.0.28+`)**, **LLVM/Clang**, and **Visual Studio Build Tools (x64)** on Windows:

```powershell
blood test
blood build litebrowser_blood.main -o litebrowser-blood.exe
```

Place `WebView2Loader.dll` (x64) next to `litebrowser-blood.exe` and launch.
