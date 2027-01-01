# Contributing to LiteBrowser RS

Thanks for taking the time to contribute to **LiteBrowser RS**! Suggestions, bug reports, and pull requests are all welcome.

## Core Design Principles

Before proposing a feature or opening a pull request, keep the project's main priorities in mind:

1. **Low RAM First:** Keep the native Win32/GDI Rust shell lean (~4 MB private RAM) and avoid adding background threads, extra processes, or heavy UI frameworks.
2. **Minimal Binary & Dependencies:** Prefer Windows 11 built-in APIs (WinHTTP, DPAPI, GDI+, DWM, WebView2, Windows Hello) over adding large third-party crates.
3. **Zero Telemetry & Zero Bloat:** No analytics, crash uploaders, or unnecessary background services.
4. **Clean Native Dark UI:** New prompts, popups, and menus should use the built-in silent dark chrome/banner/menu components rather than classic Windows `MessageBoxW` dialogs.

## Building Locally (Windows 11)

**Prerequisites:**
- Rust (`x86_64-pc-windows-msvc`)
- Visual Studio C++ Build Tools (with Windows SDK for `rc.exe`)
- Windows 11 Evergreen WebView2 Runtime (pre-installed on Windows 11)

```powershell
.\build.ps1
```

Or from a Visual Studio x64 Developer Command Prompt:

```cmd
cargo build --release --locked
```

The single-file binary is built to `target\release\litebrowser-rs.exe`.

## Submitting Changes

1. Fork the repository and create a branch for your change (`git checkout -b fix/my-change`).
2. Keep changes focused and ensure `cargo build --release --locked` compiles with **0 warnings and 0 errors**.
3. If your change modifies dependencies or `Cargo.toml`, include the updated `Cargo.lock`.
4. Test your change locally (startup, RAM usage, horizontal & vertical tabs, and affected features).
5. Open a pull request describing what changed, why, and any impact on RAM or `.exe` size.

## Reporting Bugs & Security Issues

- For normal bugs or feature ideas, please use the **Issue Templates** in this repository.
- For **security vulnerabilities**, please **do not** open a public issue — see [SECURITY.md](SECURITY.md) to report privately.

## License

By contributing, you agree that your contributions will be licensed under the [GNU General Public License v3.0 (GPL-3.0-or-later)](LICENSE).
