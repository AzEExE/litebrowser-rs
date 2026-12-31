## What's New in v0.1.6

### Draggable Tabs (Reorder, Tear Off & Merge)
- **Live Tab Reordering:** Click and drag tabs left/right in Horizontal mode or up/down in Vertical Sidebar mode to reorder tabs in real time.
- **Tear Off to New Browser Window:** Drag any tab out of the tab strip to see a translucent dark floating drag pill (`New Window: <tab title>`); releasing outside any LiteBrowser RS window spawns a new browser process positioned right at the drop point with that tab (preserving Private status) and removes it from the original window.
- **Merge Into Another Browser Window:** Drag a tab over any other open LiteBrowser RS window (`Merge: <tab title>`) and release to transfer the tab seamlessly over native Win32 `WM_COPYDATA` IPC (automatically closing the source window if it was its last tab).
