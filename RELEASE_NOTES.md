## What's New in v0.1.8

### Major Binary Size & RAM Diet (−35% Smaller Executable, −12–16 MB Shell RAM)
- **Native Windows WinHTTP (`winhttp.dll`):** Replaced the bundled `ureq` / `ring` / `rustls` / duplicate `webpki-roots` HTTP+TLS stack with a lean native WinHTTP client (`src/http.rs`) using Windows 11's built-in Schannel TLS, system root certificates, system proxy, and transparent gzip/deflate decompression. Eliminated all duplicate runtime crates and cut **~1.2 MB** off the executable.
- **Subsetted Remix Icon Font (`570 KB` → `4.2 KB`):** Trimmed the embedded `remixicon.ttf` down to only the 24 UI glyphs actually used (**−565 KB**) and shared a single process-wide GDI font handle across all browser windows instead of loading a new copy per torn-off window.
- **Compact Hashed Malware Blocklist (−12–16 MB Shell RAM):** Replaced `HashSet<String>` (~150k+ heap-allocated domain strings) with a sorted, deduplicated `Vec<u64>` of 64-bit FNV-1a hashes (~1.2 MB) with `binary_search` parent-domain matching, and fixed double-counting in the loaded rule counter.
- **Final Binary Size:** Dropped from **~5.1 MB** down to **~3.3 MB** (`3.32 MB`).

### Security & Cleanup Fixes
- **Fixed URLHaus False-Positive Domain Blocks (e.g., `github.com`):** Path-specific malicious URLs in `urlhaus-filter-online.txt` (such as `||github.com/attacker/payload.exe^`) are now routed to `adblock-rust` for exact URL/path matching instead of stripping the path and blocking the entire platform domain.
- **Dead Code & Duplicate Cleanup:** Removed unreachable duplicate shortcut branches in `omnibox_subclass_proc`, unused `last_anim_boot_time` config field, leftover `--detach`/`--window-x=`/`--window-y=` CLI flags, and unified 3 duplicate URL-encoding helpers into one shared function.
