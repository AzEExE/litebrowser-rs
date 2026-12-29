## What's New in v0.1.2

### Downloads & Security UX
- **Toolbar Downloads Icon & Popup:** Added a dedicated Downloads button (`↓`) next to the Hamburger menu (in both Horizontal and Vertical tab modes) that highlights while downloading and opens a sleek dark popup of recent downloads (click any completed file to open it directly, or open the full `lite://downloads` page with `Ctrl+J`).
- **Silent In-Browser Download Confirmation:** Replaced the Windows warning popup dialog with a non-blocking, silent dark banner right inside the browser chrome (`"<website> is trying to download <file.ext>, allow it?"`) with **Allow** and **Block** buttons.
- **Fixed 100% Download Status:** Downloads reaching 100% now reliably mark as **Downloaded** (never getting stuck on "Downloading" or downgrading back).

### UI & Navigation Fixes
- **Clickable Address Bar Suggestions:** Fixed `EN_KILLFOCUS` hiding the autocomplete dropdown before a mouse click registered — single-clicking any suggestion now navigates or switches tabs immediately.
- **Hamburger Menu Click-Again-to-Close:** Fixed clicking the Hamburger (or Downloads / Search Engine) button while its popup is open so it cleanly closes on the first click instead of re-opening.
