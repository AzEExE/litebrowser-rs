## What's New in v0.1.3

### Address Bar & Real-Time Search Suggestions
- **Live Search Engine Autocomplete:** Typing in the address bar now fetches real-time suggestions from your currently selected search engine (**Google**, **YouTube**, **Brave Search**, **Wikipedia**, and **DuckDuckGo** for DuckDuckGo/Startpage/custom engines) in a debounced background thread with zero extra dependencies and ~0 MB extra RAM. Automatically skipped in Private Tabs and when typing direct URLs.
- **Custom Dark Suggestion Dropdown:** Replaced the classic Win32 listbox with a custom-painted, flicker-free dark Win32/GDI popup matching the rest of the browser UI (Windows 11 DWM rounded corners, dark border, Remix Icons per result type, hover/selection pill, and right-aligned hints). Stays cleanly scoped to the browser window and never overlaps other apps.
- **`Tab` Key Autocomplete & `Ctrl+E` Shortcut:** Press `Tab` while navigating suggestions with the arrow keys to complete the highlighted search phrase or URL directly into the address bar; press `Ctrl+E` (alongside `Ctrl+L`) from anywhere to focus and select the address bar.
- **URL Deduplication:** Pasting or navigating to the same URL multiple times no longer creates stacked duplicate entries in history or address bar suggestions.

### Auto Picture-in-Picture & Taskbar Integration
- **Fixed Auto-PiP on Tab Switch & New Tab:** Awaits `requestPictureInPicture()` before hiding the previous tab so Auto-PiP triggers reliably when switching tabs or opening a new tab (`Ctrl+T` / `+`).
- **Auto-Dock Back on Return:** Returning to the tab that spawned Picture-in-Picture automatically exits PiP and docks the video back into its original player on the page (including same-origin iframes).
- **Grouped Under LiteBrowser RS in Taskbar:** WebView2 Picture-in-Picture windows are now tagged with LiteBrowser RS's `AppUserModelID` and browser icon so Windows 11 groups them as a 2nd active window under **LiteBrowser RS** instead of a separate `"Microsoft Edge WebView2"` taskbar entry.

### Silent Native UI Notifications
- **Custom In-Browser Permission & Save-Password Banners:** Replaced all remaining Windows `MessageBoxW` dialogs (Camera, Microphone, Location, Notifications, Clipboard, and Save Password prompts) with the silent, non-blocking dark in-browser banner.
- **Download-Finished Dot & Shake:** The Downloads icon now plays a brief damped shake animation when a file finishes downloading and shows a green completion dot until opened.
