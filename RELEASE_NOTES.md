## What's New in v0.1.4

### Searchable Passwords Tab & Windows Hello Protection
- **Dedicated Passwords Tab (`lite://passwords`):** Search across **all** saved logins in your Windows DPAPI-encrypted `vault.bin` by website name, URL, or username with no 60-item limit. Includes an inline form to manually add new passwords and is accessible from the Hamburger Menu, Command Palette (`Ctrl+K`), or Settings.
- **Native Windows Hello / Windows Security Verification:** Revealing (**Show**) or copying (**Copy Pass**) any saved password now requires native Windows 11 OS authentication (Windows Hello PIN, Fingerprint, Face, or Windows Password) via `IUserConsentVerifierInterop` — matching Chrome and Edge.
- **Zero Plaintext Passwords in the DOM:** Plaintext passwords are never embedded into the `lite://passwords` HTML/JS. **Copy Pass** writes directly to the Windows clipboard from Rust, revealed passwords auto-hide after 30 seconds, and the vault stays unlocked for 2 minutes before auto-locking (or locks immediately when clicking **Lock Vault** or switching away from the Passwords tab).
- **Cleaner Settings Vault Section:** Replaced the truncated password list in `lite://settings` with an **Open Passwords Tab** button (showing the live saved count) alongside the quick manual-add form.
