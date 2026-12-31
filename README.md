<p align="center">
  <img src="assets/icon.png" alt="LiteBrowser RS Icon" width="96" height="96" />
</p>

<h1 align="center">LiteBrowser RS</h1>

<p align="center">
  A low-RAM native Windows 11 browser written in <strong>Rust</strong>, wrapping Windows 11's built-in <strong>WebView2</strong> runtime with <strong><code>adblock-rust</code></strong> compiled directly into a single ~5.1 MB executable.
</p>

> [!IMPORTANT]
> **Note from the author**
>
> Hello, hope you guys have really wonderfull day, just FYI this project built for my own personal use, browsing daily and etc. Main reason of this thing's existence solely based on me not finding any decent browser under 1 GB usage of ram in windows 11. If you somehow saw this and wanna use it, sure go ahead, since I have no idea what me and ai is doing, I wouldn't rely on this completely for serious banking or really important personal vault. But if you do have suggestion, I am open to it.

## Highlights

- **Low-RAM Architecture:** Native Win32/GDI dark UI (~4 MB shell private RAM) with zero Electron/CEF runtime bloat.
- **Built-in `adblock-rust` (Network + Cosmetic):** Auto-downloads 7 filter lists (EasyList, EasyPrivacy, uBlock Filters, uBlock Privacy, Peter Lowe, URLHaus Malware, Phishing Army) with a **per-site toggle** (left-click Shield) that unhooks `WebResourceRequested` on whitelisted sites for zero IPC overhead.
- **Smart Dark Mode Overrider:** Forces native `prefers-color-scheme: dark` and selectively inverts light-only pages while preserving images, videos, canvases, and SVGs — with a per-site Moon/Sun toggle.
- **Two-Stage Tab Sleeping & Low-RAM Ceiling:** Soft Sleep (`TrySuspend`) preserves page state; Hard Discard destroys background WebView2 instances (~0 MB per tab). Includes Lazy Session Restore and Task-Manager-accurate Private Working Set RAM monitor.
- **Zero-RAM Auto Picture-in-Picture:** Automatically pops playing videos into Chromium's native GPU PiP window when switching tabs and docks them back on return.
- **Full Media & DRM Compatibility:** Supports Widevine & PlayReady DRM alongside modern SPAs at native Edge/Chromium speed.
- **Privacy & Security Suite:**
  - Windows DPAPI-encrypted password vault (`vault.bin`) with HTTPS-only autofill
  - Multi-browser data importer (Chrome, Edge, Brave, Firefox, Opera, Vivaldi) + Netscape `cookies.txt` importer
  - HTTPS-Only mode, URL tracking parameter stripper, malware/phishing block page, WebRTC IP-leak protection, `<a ping>` blocking, dangerous download guard, native per-site permission prompts, and zero-trace Private Tabs (`Ctrl+Shift+N`)
- **Modern Native UX:** Borderless Windows 11 custom title bar, Remix Icon 4.6.0 UI, custom dark popup menus, native omnibox autocomplete with `!bang` shortcuts, Command Palette (`Ctrl+K`), Reader Mode (`Ctrl+Alt+R`), per-tab audio/mute indicator, and Windows Default Browser registration.

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+T` / `Ctrl+Shift+N` | New Tab / New Private Tab |
| `Ctrl+W` / `Ctrl+Shift+T` | Close Tab / Reopen Closed Tab |
| `Ctrl+L` / `Ctrl+E` | Focus Address Bar |
| `Ctrl+K` / `Ctrl+Shift+P` | Command Palette |
| `Ctrl+Alt+R` | Toggle Reader Mode |
| `Ctrl+H` | Open History (`lite://history`) |
| `Ctrl+J` | Open Downloads (`lite://downloads`) |
| `Ctrl+F` | Find in Page |
| `Ctrl+Shift+B` | Toggle Bookmarks Bar |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / Previous Tab |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | Zoom In / Out / Reset |

## Building from Source (Windows 11)

**Prerequisites:** Rust (`x86_64-pc-windows-msvc`), Visual Studio C++ Build Tools (with Windows SDK for `rc.exe`), and Windows 11's built-in Evergreen WebView2 Runtime.

```powershell
.\build.ps1
```

Or directly from a Visual Studio Developer Command Prompt:

```cmd
cargo build --release --locked
```

The self-contained binary is output to `target\release\litebrowser-rs.exe`.

## Setting as Windows Default Browser

Run `.\register-default-browser.ps1` (or click **Register as Default Browser** inside `lite://settings`).

## License

This project is licensed under the [LiteBrowser RS Source-Available License (No AI Training)](LICENSE). Using this repository, its source code, assets, or documentation for AI or machine learning training is strictly prohibited without prior written consent.
