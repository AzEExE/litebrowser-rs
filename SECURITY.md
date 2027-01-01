# Security Policy

## Supported Versions

Only the **latest release** of LiteBrowser RS receives security fixes. Because LiteBrowser RS includes a built-in auto-updater (`lite://settings` → **Check Now**), please update to the newest `v0.1.x` release before reporting an issue.

| Version | Supported |
| --- | --- |
| Latest (`v0.1.8+`) | :white_check_mark: |
| Older releases | :x: |

## Reporting a Vulnerability

**Please do not report security vulnerabilities in public GitHub issues.**

Instead, use GitHub's **Private Vulnerability Reporting** so the issue can be investigated and patched before public disclosure:

- Open a private report at: https://github.com/AzEExE/litebrowser-rs/security/advisories/new

### What to Include
- LiteBrowser RS version (visible in `lite://settings`) and Windows 11 build version.
- Step-by-step reproduction instructions or a minimal proof-of-concept.
- Potential impact (e.g., `lite://` message bridge bypass, DPAPI vault leak, auto-updater integrity issue, permission bypass, or crash).

> **Note:** LiteBrowser RS is a personal, community-shared project maintained on a best-effort basis. Reports are reviewed as soon as possible, and fixes are shipped via GitHub Releases and the built-in auto-updater once verified.

## Security Scope

### In Scope (LiteBrowser RS Shell)
- Strict origin isolation of the `lite://` WebMessage bridge (`src/main.rs`, `src/webview.rs`).
- DPAPI password vault encryption (`vault.bin`) and Windows Hello verification gate (`src/vault.rs`, `src/pages.rs`).
- Auto-updater download verification and atomic executable replacement (`src/updater.rs`, `src/http.rs`).
- Per-site permission prompts, dangerous download confirmation banner, HTTPS-Only upgrade, tracking parameter stripping, and `adblock-rust` / URLHaus / Phishing Army filtering.
- Multi-window tab transfer (`SetParentWindow` and `WM_COPYDATA` handler).

### Out of Scope (Upstream Components)
- Vulnerabilities inside the **Microsoft Edge WebView2 / Chromium** rendering or JavaScript engine itself should be reported directly to the [Microsoft Security Response Center (MSRC)](https://msrc.microsoft.com/). LiteBrowser RS relies on Windows 11's Evergreen WebView2 Runtime, which Microsoft updates automatically via Windows Update.
- Filter list false positives or missed ads inside third-party lists (EasyList, EasyPrivacy, uBlock Filters, AdGuard, HaGeZi, URLHaus, Phishing Army).
