#![windows_subsystem = "windows"]

mod adblock_engine;
mod config;
mod dark_menu;
mod dark_mode;
mod favicon;
mod http;
mod importer;
mod memory;
mod pages;
mod pip_group;
mod suggest;
mod tabs;
mod updater;
mod vault;
mod webview;

use crate::adblock_engine::AdblockService;
use crate::config::{
    extract_domain, normalize_url_key, urlencoding_simple, AppConfig, DownloadRecord, SessionTab,
};
use crate::dark_menu::{show_dark_menu, DarkMenuEntry};
use crate::favicon::draw_favicon;
use crate::importer::{
    detect_installed_browsers, import_browser_bookmarks, import_browser_history,
    import_html_bookmarks, import_passwords_csv, parse_netscape_cookies, pick_open_file,
};
use crate::memory::{
    disable_eco_qos, sample_memory_stats, trim_idle_working_sets, MemoryStats,
};
use crate::pip_group::{
    adopt_pip_windows, apply_app_identity_to_window, ensure_windows_app_identity,
    init_app_user_model_id,
};
use crate::suggest::{spawn_search_suggest, RemoteSuggestResult};
use crate::tabs::{ClosedTab, Tab, TabState};
use crate::updater::{
    cleanup_old_update_binary, spawn_update_check, spawn_update_download_and_apply, UpdateInfo,
    UpdateState, CURRENT_VERSION,
};
use crate::vault::{
    copy_text_to_clipboard, spawn_windows_hello_verify, PasswordVault, VAULT_AUTH_UNAVAILABLE,
    VAULT_AUTH_VERIFIED,
};
use crate::webview::{
    apply_dark_mode_live, attach_download_tracking, cancel_active_download, create_tab_webview,
    import_netscape_cookies, init_webview_environment, navigate_or_internal, purge_webview_memory,
    resume_webview, seed_download_id, set_webview_memory_low, show_webview, soft_sleep_webview,
    sync_adblock_resource_filters, toggle_reader_mode, toggle_tab_mute, try_enter_pip_then_hide,
    try_exit_pip_on_focus, EventQueue, WebViewEvent, SHORTCUT_BACK,
    SHORTCUT_CLOSE_TAB, SHORTCUT_COMMAND_PALETTE, SHORTCUT_DOWNLOADS, SHORTCUT_FIND,
    SHORTCUT_FOCUS_OMNIBOX, SHORTCUT_FORWARD, SHORTCUT_HISTORY, SHORTCUT_NEW_PRIVATE_TAB,
    SHORTCUT_NEW_TAB, SHORTCUT_NEXT_TAB, SHORTCUT_PREV_TAB, SHORTCUT_READER_MODE, SHORTCUT_RELOAD,
    SHORTCUT_REOPEN_TAB, SHORTCUT_TOGGLE_BOOKMARKS, SHORTCUT_ZOOM_IN, SHORTCUT_ZOOM_OUT,
    SHORTCUT_ZOOM_RESET, WM_APP_ADBLOCK_UPDATED, WM_APP_ENV_READY, WM_APP_NEW_TAB_URL,
    WM_APP_SHORTCUT, WM_APP_TAB_UPDATED,
};

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2Deferral, ICoreWebView2DownloadStartingEventArgs, ICoreWebView2Environment,
    ICoreWebView2PermissionRequestedEventArgs, COREWEBVIEW2_PERMISSION_STATE_ALLOW,
    COREWEBVIEW2_PERMISSION_STATE_DENY,
};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{
    BOOL, COLORREF, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE,
};
use windows::Win32::Graphics::Gdi::{
    AddFontMemResourceEx, BeginPaint, BitBlt, ClientToScreen, CreateCompatibleBitmap,
    CreateCompatibleDC, CreateFontW, CreatePen, CreateSolidBrush, DeleteDC, DeleteObject,
    DrawTextW, EndPaint, FillRect, GetMonitorInfoW, InvalidateRect, LineTo, MonitorFromPoint,
    MoveToEx, RemoveFontMemResourceEx, RoundRect, ScreenToClient, SelectObject, SetBkColor,
    SetBkMode, SetTextColor, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET,
    DEFAULT_PITCH, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
    DT_VCENTER, FF_SWISS, FW_MEDIUM, FW_NORMAL, FW_SEMIBOLD, HBITMAP, HBRUSH, HDC, HFONT,
    MONITORINFO, MONITOR_DEFAULTTONEAREST, OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID, SRCCOPY,
    TRANSPARENT,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, GetKeyState, ReleaseCapture, SetCapture, SetFocus, VK_BACK, VK_CONTROL, VK_DOWN,
    VK_ESCAPE, VK_F5, VK_LEFT, VK_MENU, VK_OEM_MINUS, VK_OEM_PLUS, VK_RETURN, VK_RIGHT, VK_SHIFT,
    VK_TAB, VK_UP,
};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, EnumWindows, GetClassNameW,
    GetClientRect, GetForegroundWindow, GetMessageW, GetSystemMetrics, GetWindowLongPtrW,
    GetWindowPlacement, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, IsIconic, IsWindow,
    IsWindowVisible, IsZoomed,
    KillTimer, LoadCursorW, LoadIconW, LoadImageW, MoveWindow, PostMessageW, PostQuitMessage,
    RegisterClassW, SendMessageW, SetCursor, SetForegroundWindow, SetLayeredWindowAttributes,
    SetTimer, SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow, TranslateMessage,
    CW_USEDEFAULT, EN_CHANGE, EN_KILLFOCUS, ES_AUTOHSCROLL, GWLP_USERDATA, HMENU, HTBOTTOM,
    HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION, HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT,
    HTTOPRIGHT, ICON_BIG, ICON_SMALL, IDC_ARROW, IDC_SIZEWE, IMAGE_ICON, LBN_DBLCLK,
    LBS_NOINTEGRALHEIGHT, LBS_NOTIFY, LR_DEFAULTCOLOR, LWA_ALPHA, MSG, NCCALCSIZE_PARAMS,
    SM_CXFRAME, SM_CXPADDEDBORDER, SIZE_MAXIMIZED, SIZE_MINIMIZED, SIZE_RESTORED, SWP_FRAMECHANGED, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SW_HIDE, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, SW_SHOW, SW_SHOWMAXIMIZED, SW_SHOWNOACTIVATE,
    WA_INACTIVE, WINDOWPLACEMENT, WINDOW_STYLE, WM_ACTIVATE, WM_APP, WM_CAPTURECHANGED, WM_CHAR,
    WM_CLOSE, WM_COMMAND, WM_COPYDATA, WM_CREATE, WM_CTLCOLOREDIT, WM_CTLCOLORLISTBOX, WM_DESTROY,
    WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_MOVE, WM_NCCALCSIZE, WM_NCHITTEST, WM_PAINT, WM_RBUTTONUP, WM_SETCURSOR,
    WM_SETFOCUS, WM_SETFONT, WM_SETICON, WM_SIZE, WM_SYSCHAR, WM_TIMER, WNDCLASSW, WS_BORDER,
    WS_CHILD, WS_CLIPCHILDREN, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_OVERLAPPEDWINDOW, WS_POPUP, WS_VISIBLE, WS_VSCROLL,
};

// Embedded Remix Icon 4.6.0 TrueType font
const REMIXICON_TTF: &[u8] = include_bytes!("../assets/remixicon.ttf");

// Official Remix Icon 4.6.0 codepoints
const RI_ADD: &str = "\u{EA13}";
const RI_ARROW_DOWN: &str = "\u{EA4E}";
const RI_ARROW_LEFT: &str = "\u{EA60}";
const RI_ARROW_RIGHT: &str = "\u{EA6C}";
const RI_ARROW_UP: &str = "\u{EA78}";
const RI_BOOK_OPEN: &str = "\u{EADB}";
const RI_LOCK: &str = "\u{EECE}";
const RI_LOCK_UNLOCK: &str = "\u{EED2}";
const RI_MAXIMIZE: &str = "\u{EB7F}";
const RI_CLOSE: &str = "\u{EB99}";
const RI_RESTORE: &str = "\u{ECD5}";
const RI_MENU: &str = "\u{EF3E}";
const RI_MOON: &str = "\u{EF72}";
const RI_REFRESH: &str = "\u{F064}";
const RI_SEARCH: &str = "\u{F0D1}";
const RI_SHIELD_CHECK: &str = "\u{F0FF}";
const RI_SHIELD_OFF: &str = "\u{F108}";
const RI_PRIVATE: &str = "\u{F17F}";
const RI_STAR_FILL: &str = "\u{F186}";
const RI_STAR_LINE: &str = "\u{F18B}";
const RI_MINIMIZE: &str = "\u{F1AF}";
const RI_SUN: &str = "\u{F1BF}";
const RI_VOLUME_MUTE: &str = "\u{F29E}";
const RI_VOLUME_UP: &str = "\u{F2A2}";

const TIMER_TAB_SLEEP: usize = 2;
const TIMER_PIP_ADOPT: usize = 3;
const TIMER_DL_SHAKE: usize = 4;
const TIMER_DL_POPUP: usize = 5;

const WM_APP_OMNIBOX_ENTER: u32 = WM_APP + 20;
const WM_APP_FIND_ENTER: u32 = WM_APP + 21;
const WM_APP_FIND_ESC: u32 = WM_APP + 22;
const WM_APP_OMNIBOX_NAV_LIST: u32 = WM_APP + 23;
const WM_APP_OMNIBOX_ESC: u32 = WM_APP + 24;
const WM_APP_PALETTE_ENTER: u32 = WM_APP + 25;
const WM_APP_PALETTE_ESC: u32 = WM_APP + 26;
const WM_APP_PALETTE_NAV_LIST: u32 = WM_APP + 27;
const WM_APP_RAM_UPDATED: u32 = WM_APP + 28;
const WM_APP_SUGGESTIONS_READY: u32 = WM_APP + 29;
const WM_APP_OMNIBOX_TAB: u32 = WM_APP + 30;
const WM_APP_VAULT_AUTH_DONE: u32 = WM_APP + 31;
const WM_APP_UPDATE_STATE: u32 = WM_APP + 32;
const COPYDATA_MERGE_TAB: usize = 0x4C54_4D47; // "LTMG"

const ID_OMNIBOX: u16 = 101;
const ID_FIND_EDIT: u16 = 102;
const ID_PALETTE_EDIT: u16 = 104;
const ID_PALETTE_LIST: u16 = 105;

const EM_GETSEL: u32 = 0x00B0;
const EM_SETSEL: u32 = 0x00B1;
const EM_REPLACESEL: u32 = 0x00C2;

const LB_ADDSTRING: u32 = 0x0180;
const LB_RESETCONTENT: u32 = 0x0184;
const LB_SETCURSEL: u32 = 0x0186;
const LB_GETCURSEL: u32 = 0x0188;
const LB_GETCOUNT: u32 = 0x018B;

// Menu command IDs
const CMD_NEW_TAB: u32 = 1001;
const CMD_REOPEN_TAB: u32 = 1002;
const CMD_FIND: u32 = 1003;
const CMD_TOGGLE_BOOKMARKS: u32 = 1004;
const CMD_DOWNLOADS: u32 = 1005;
const CMD_SLEEP_BG: u32 = 1006;
const CMD_DISCARD_BG: u32 = 1007;
const CMD_UPDATE_ADBLOCK: u32 = 1008;
const CMD_TOGGLE_ADBLOCK: u32 = 1009;
const CMD_TOGGLE_ADBLOCK_SITE: u32 = 1025;
const CMD_TOGGLE_AUTO_PIP: u32 = 1026;
const CMD_HISTORY_TAB: u32 = 1027;
const CMD_TOGGLE_VERTICAL_TABS: u32 = 1028;
const CMD_PASSWORDS: u32 = 1029;
const CMD_ZOOM_IN: u32 = 1010;
const CMD_ZOOM_OUT: u32 = 1011;
const CMD_ZOOM_RESET: u32 = 1012;
const CMD_SETTINGS: u32 = 1013;
const CMD_LOW_RAM_MODE: u32 = 1014;
const CMD_COMMAND_PALETTE: u32 = 1015;
const CMD_READER_MODE: u32 = 1016;
const CMD_NEW_PRIVATE_TAB: u32 = 1017;

const CMD_TAB_SLEEP: u32 = 1101;
const CMD_TAB_DISCARD: u32 = 1102;
const CMD_TAB_DUPLICATE: u32 = 1103;
const CMD_TAB_CLOSE: u32 = 1104;
const CMD_TAB_CLOSE_OTHERS: u32 = 1105;
const CMD_TAB_MUTE: u32 = 1106;

const CMD_SEARCH_ENGINE_BASE: u32 = 2000;
const CMD_BOOKMARK_BASE: u32 = 3000;
const CMD_HISTORY_BASE: u32 = 4000;
const CMD_DL_OPEN_BASE: u32 = 5000;
const CMD_DL_CANCEL_BASE: u32 = 5200;

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

const COL_TITLE_BG: COLORREF = rgb(16, 16, 22);
const COL_TAB_ACTIVE: COLORREF = rgb(34, 35, 45);
const COL_TAB_INACTIVE: COLORREF = rgb(23, 24, 31);
const COL_TAB_HOVER: COLORREF = rgb(44, 46, 58);
const COL_NAV_BG: COLORREF = rgb(28, 29, 38);
const COL_INPUT_BG: COLORREF = rgb(18, 19, 25);
const COL_BORDER: COLORREF = rgb(52, 54, 68);
const COL_TEXT: COLORREF = rgb(236, 237, 244);
const COL_TEXT_MUTED: COLORREF = rgb(148, 150, 168);
const COL_ACCENT_DARK: COLORREF = rgb(104, 78, 224);
const COL_ACCENT_ADBLOCK: COLORREF = rgb(30, 140, 94);
const COL_ACCENT_OFF: COLORREF = rgb(54, 56, 70);
const COL_CLOSE_HOVER: COLORREF = rgb(216, 36, 48);
const COL_PILL_BG: COLORREF = rgb(38, 40, 52);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HitTarget {
    None,
    Tab(usize),
    TabClose(usize),
    TabAudio(usize),
    NewTab,
    WinMin,
    WinMax,
    WinClose,
    Back,
    Forward,
    Reload,
    SearchEngine,
    ReaderMode,
    DarkMode,
    Adblock,
    BookmarkStar,
    Downloads,
    Menu,
    BookmarkItem(usize),
    FindPrev,
    FindNext,
    FindClose,
    BannerEnableVertical,
    BannerDismiss,
    BannerDontAskAgain,
    BannerAllowDownload,
    BannerCancelDownload,
    BannerAllowPermission,
    BannerDenyPermission,
    BannerSavePassword,
    BannerDismissPassword,
    BannerApplyUpdate,
    BannerUpdateNotes,
    BannerDismissUpdate,
}

struct PendingDownload {
    tab_id: u64,
    site: String,
    filename: String,
    path: String,
    args: ICoreWebView2DownloadStartingEventArgs,
    deferral: ICoreWebView2Deferral,
}

struct PendingPermission {
    site: String,
    domain: String,
    kind_name: String,
    is_private: bool,
    args: ICoreWebView2PermissionRequestedEventArgs,
    deferral: ICoreWebView2Deferral,
}

struct PendingPassword {
    domain: String,
    title: String,
    url: String,
    username: String,
    password: String,
}

#[derive(Clone, Copy)]
enum PendingVaultAction {
    Reveal { tab_id: u64, index: usize },
    Copy { tab_id: u64, index: usize },
}

#[derive(Clone, Copy)]
struct TabDragState {
    index: usize,
    start_client: POINT,
    active: bool,
    detached: bool,
    target_window: Option<HWND>,
}

#[derive(Clone, Copy)]
struct ButtonRect {
    target: HitTarget,
    rect: RECT,
}

#[derive(Clone)]
enum SuggestionAction {
    Navigate(String),
    SwitchTab(usize),
    Command(u32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SuggestKind {
    Tab,
    Bookmark,
    History,
    Search,
}

struct SuggestionItem {
    label: String,
    sublabel: String,
    kind: SuggestKind,
    action: SuggestionAction,
}

struct SharedRuntime {
    config: Rc<RefCell<AppConfig>>,
    vault: Rc<RefCell<PasswordVault>>,
    adblock: Rc<RefCell<AdblockService>>,
    env: Rc<RefCell<Option<ICoreWebView2Environment>>>,
    events: EventQueue,
    next_tab_id: Rc<Cell<u64>>,
    ram_shared: Arc<Mutex<MemoryStats>>,
    ram_stop: Arc<AtomicBool>,
    ram_hwnds: Arc<Mutex<Vec<isize>>>,
    webview_browser_pid: Arc<AtomicU32>,
    update_shared: Arc<Mutex<UpdateState>>,
    windows: Rc<RefCell<Vec<HWND>>>,
    font_mem_handle: HANDLE,
}

thread_local! {
    static SHARED_RUNTIME: RefCell<Option<Rc<SharedRuntime>>> = const { RefCell::new(None) };
}

impl SharedRuntime {
    fn get_or_init(hwnd: HWND) -> (Rc<Self>, bool) {
        SHARED_RUNTIME.with(|slot| {
            if let Some(existing) = slot.borrow().as_ref() {
                existing.windows.borrow_mut().push(hwnd);
                if let Ok(mut g) = existing.ram_hwnds.lock() {
                    g.push(hwnd.0 as isize);
                }
                return (Rc::clone(existing), false);
            }

            let mut config = AppConfig::load();
            let mut config_dirty = false;
            // Any download left in "downloading" from a previous closed/crashed session is no longer running
            for dl in &mut config.downloads {
                if dl.state == "downloading" {
                    dl.state = "interrupted".to_string();
                    config_dirty = true;
                }
            }
            seed_download_id(config.downloads.iter().map(|d| d.id).max().unwrap_or(0));
            let mut vault = PasswordVault::load();
            if !config.saved_passwords.is_empty() {
                let legacy = std::mem::take(&mut config.saved_passwords);
                vault.merge(legacy);
                config_dirty = true;
            }
            if config_dirty {
                config.save();
            }
            let adblock = AdblockService::new(
                config.adblock_enabled,
                config.malware_protection,
                config.adblock_total_blocked,
            );
            let env = Rc::new(RefCell::new(None));
            let _ = init_webview_environment(hwnd, Rc::clone(&env));
            let webview_browser_pid = Arc::new(AtomicU32::new(0));
            let ram_stats = sample_memory_stats(0);
            let ram_shared = Arc::new(Mutex::new(ram_stats));
            let ram_stop = Arc::new(AtomicBool::new(false));
            let ram_hwnds = Arc::new(Mutex::new(vec![hwnd.0 as isize]));

            // Single shared background RAM monitor thread across all browser windows
            {
                let shared = Arc::clone(&ram_shared);
                let stop = Arc::clone(&ram_stop);
                let wv_pid = Arc::clone(&webview_browser_pid);
                let hwnds = Arc::clone(&ram_hwnds);
                std::thread::spawn(move || {
                    let mut last_pair = (
                        ram_stats.shell_mb.round() as i64,
                        ram_stats.webview_mb.round() as i64,
                    );
                    while !stop.load(Ordering::Relaxed) {
                        std::thread::sleep(Duration::from_millis(2500));
                        if stop.load(Ordering::Relaxed) {
                            break;
                        }
                        let stats = sample_memory_stats(wv_pid.load(Ordering::Relaxed));
                        let cur_pair = (
                            stats.shell_mb.round() as i64,
                            stats.webview_mb.round() as i64,
                        );
                        if let Ok(mut g) = shared.lock() {
                            *g = stats;
                        }
                        if cur_pair != last_pair {
                            last_pair = cur_pair;
                            let targets: Vec<isize> =
                                hwnds.lock().map(|g| g.clone()).unwrap_or_default();
                            for raw in targets {
                                unsafe {
                                    let _ = PostMessageW(
                                        HWND(raw as _),
                                        WM_APP_RAM_UPDATED,
                                        WPARAM(0),
                                        LPARAM(0),
                                    );
                                }
                            }
                        }
                    }
                });
            }

            let font_mem_handle = unsafe {
                let mut installed: u32 = 0;
                AddFontMemResourceEx(
                    REMIXICON_TTF.as_ptr() as *const _,
                    REMIXICON_TTF.len() as u32,
                    None,
                    &mut installed,
                )
            };

            let rt = Rc::new(Self {
                config: Rc::new(RefCell::new(config)),
                vault: Rc::new(RefCell::new(vault)),
                adblock,
                env,
                events: Rc::new(RefCell::new(Vec::new())),
                next_tab_id: Rc::new(Cell::new(1)),
                ram_shared,
                ram_stop,
                ram_hwnds,
                webview_browser_pid,
                update_shared: Arc::new(Mutex::new(UpdateState::Idle)),
                windows: Rc::new(RefCell::new(vec![hwnd])),
                font_mem_handle,
            });
            *slot.borrow_mut() = Some(Rc::clone(&rt));
            (rt, true)
        })
    }
}

struct BrowserApp {
    hwnd: HWND,
    omnibox: HWND,
    find_edit: HWND,
    suggest_popup: HWND,
    download_popup: HWND,
    drag_ghost: HWND,
    palette_popup: HWND,
    palette_edit: HWND,
    palette_list: HWND,

    dpi: u32,
    font_ui: HFONT,
    font_small: HFONT,
    font_bold: HFONT,
    font_tiny: HFONT,
    font_icon: HFONT,
    font_icon_sm: HFONT,
    brush_input_bg: HBRUSH,
    brush_popup_bg: HBRUSH,

    config: Rc<RefCell<AppConfig>>,
    vault: Rc<RefCell<PasswordVault>>,
    adblock: Rc<RefCell<AdblockService>>,
    env: Rc<RefCell<Option<ICoreWebView2Environment>>>,
    events: EventQueue,

    tabs: Vec<Tab>,
    active_tab: usize,
    active_tab_id: Rc<Cell<u64>>,
    next_tab_id: Rc<Cell<u64>>,
    windows: Rc<RefCell<Vec<HWND>>>,
    ram_hwnds: Arc<Mutex<Vec<isize>>>,
    closed_tabs: Vec<ClosedTab>,

    suppress_omnibox_change: bool,
    suggest_items: Vec<SuggestionItem>,
    suggest_selected: Option<usize>,
    suggest_seq: Arc<AtomicU64>,
    suggest_remote: Arc<Mutex<RemoteSuggestResult>>,
    palette_items: Vec<SuggestionItem>,

    find_visible: bool,
    ram_stats: MemoryStats,
    ram_shared: Arc<Mutex<MemoryStats>>,
    ram_stop: Arc<AtomicBool>,
    webview_browser_pid: Arc<AtomicU32>,
    status_toast: Option<(String, Instant)>,

    hover_target: HitTarget,
    hit_rects: Vec<ButtonRect>,
    active_menu_target: Option<HitTarget>,
    last_menu_dismiss: Option<(HitTarget, Instant)>,
    vertical_tab_scroll: i32,
    dragging_sidebar: bool,
    tab_drag: Option<TabDragState>,
    show_vertical_tabs_banner: bool,
    pending_download: Option<PendingDownload>,
    pending_permission: Option<PendingPermission>,
    pending_password: Option<PendingPassword>,
    update_shared: Arc<Mutex<UpdateState>>,
    update_available: Option<UpdateInfo>,
    update_downloading: Option<(String, u8)>,
    icon_big_raw: isize,
    icon_small_raw: isize,
    adopted_pip_hwnds: std::collections::HashSet<isize>,
    pip_adopt_ticks: u8,
    was_minimized: bool,
    download_unread_dot: bool,
    download_shake_start: Option<Instant>,
    download_popup_id: Option<u64>,
    download_popup_hover: u8,
    vault_unlocked_until: Option<Instant>,
    pending_vault_action: Option<PendingVaultAction>,
    last_mouse_pos: POINT,
    near_tab_idx: Option<usize>,
}

impl BrowserApp {
    fn new(hwnd: HWND) -> Box<Self> {
        let (shared, is_primary) = SharedRuntime::get_or_init(hwnd);
        let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);

        let font_ui =
            unsafe { create_font(dpi, 14, FW_NORMAL.0 as i32, w!("Segoe UI Variable Text")) };
        let font_small =
            unsafe { create_font(dpi, 12, FW_MEDIUM.0 as i32, w!("Segoe UI Variable Text")) };
        let font_bold =
            unsafe { create_font(dpi, 12, FW_SEMIBOLD.0 as i32, w!("Segoe UI Variable Text")) };
        let font_tiny =
            unsafe { create_font(dpi, 9, FW_SEMIBOLD.0 as i32, w!("Segoe UI Variable Text")) };
        let font_icon = unsafe { create_font(dpi, 15, FW_NORMAL.0 as i32, w!("remixicon")) };
        let font_icon_sm = unsafe { create_font(dpi, 12, FW_NORMAL.0 as i32, w!("remixicon")) };
        let brush_input_bg = unsafe { CreateSolidBrush(COL_INPUT_BG) };
        let brush_popup_bg = unsafe { CreateSolidBrush(COL_TAB_ACTIVE) };
        let hinst = unsafe { GetModuleHandleW(None).unwrap_or_default() };

        let omnibox = unsafe {
            let h = CreateWindowExW(
                Default::default(),
                w!("EDIT"),
                w!(""),
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                0,
                0,
                100,
                18,
                hwnd,
                HMENU(ID_OMNIBOX as _),
                hinst,
                None,
            )
            .unwrap_or_default();
            SendMessageW(h, WM_SETFONT, WPARAM(font_ui.0 as usize), LPARAM(1));
            let _ = SetWindowSubclass(h, Some(omnibox_subclass_proc), 1, hwnd.0 as usize);
            h
        };

        let find_edit = unsafe {
            let h = CreateWindowExW(
                Default::default(),
                w!("EDIT"),
                w!(""),
                WS_CHILD | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                0,
                0,
                100,
                18,
                hwnd,
                HMENU(ID_FIND_EDIT as _),
                hinst,
                None,
            )
            .unwrap_or_default();
            SendMessageW(h, WM_SETFONT, WPARAM(font_ui.0 as usize), LPARAM(1));
            let _ = SetWindowSubclass(h, Some(find_subclass_proc), 2, hwnd.0 as usize);
            h
        };

        // Zero-RAM custom-painted dark floating autocomplete popup (owned by main window:
        // floats above WebView2 without ever overlapping other applications!)
        let suggest_popup = unsafe {
            let pop = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("LiteBrowserPopupClass"),
                w!(""),
                WS_POPUP,
                0,
                0,
                340,
                180,
                hwnd,
                None,
                hinst,
                None,
            )
            .unwrap_or_default();
            let corner_pref: u32 = 2; // DWMWCP_ROUND
            let _ = DwmSetWindowAttribute(
                pop,
                windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(33),
                &corner_pref as *const _ as *const _,
                std::mem::size_of::<u32>() as u32,
            );
            let border_col: u32 = COL_BORDER.0;
            let _ = DwmSetWindowAttribute(
                pop,
                windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(34),
                &border_col as *const _ as *const _,
                std::mem::size_of::<u32>() as u32,
            );
            pop
        };

        // Zero-RAM custom-painted dark floating download progress/completion bubble
        let download_popup = unsafe {
            let pop = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("LiteBrowserPopupClass"),
                w!(""),
                WS_POPUP,
                0,
                0,
                312,
                96,
                hwnd,
                None,
                hinst,
                None,
            )
            .unwrap_or_default();
            let corner_pref: u32 = 2; // DWMWCP_ROUND
            let _ = DwmSetWindowAttribute(
                pop,
                windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(33),
                &corner_pref as *const _ as *const _,
                std::mem::size_of::<u32>() as u32,
            );
            let border_col: u32 = COL_BORDER.0;
            let _ = DwmSetWindowAttribute(
                pop,
                windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(34),
                &border_col as *const _ as *const _,
                std::mem::size_of::<u32>() as u32,
            );
            pop
        };

        // Click-through floating pill shown when dragging a tab out of the tab strip
        let drag_ghost = unsafe {
            let g = CreateWindowExW(
                WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_LAYERED
                    | WS_EX_TRANSPARENT,
                w!("LiteBrowserPopupClass"),
                w!(""),
                WS_POPUP,
                0,
                0,
                240,
                34,
                hwnd,
                None,
                hinst,
                None,
            )
            .unwrap_or_default();
            let _ = SetLayeredWindowAttributes(g, COLORREF(0), 236, LWA_ALPHA);
            let corner_pref: u32 = 2; // DWMWCP_ROUND
            let _ = DwmSetWindowAttribute(
                g,
                windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(33),
                &corner_pref as *const _ as *const _,
                std::mem::size_of::<u32>() as u32,
            );
            g
        };

        // Zero-RAM native floating Command Palette (Ctrl+K / Ctrl+Shift+P)
        let palette_popup = unsafe {
            CreateWindowExW(
                Default::default(),
                w!("LiteBrowserPopupClass"),
                w!(""),
                WS_POPUP | WS_BORDER,
                0,
                0,
                520,
                300,
                hwnd,
                None,
                hinst,
                None,
            )
            .unwrap_or_default()
        };
        let palette_edit = unsafe {
            let ed = CreateWindowExW(
                Default::default(),
                w!("EDIT"),
                w!(""),
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                10,
                10,
                500,
                24,
                palette_popup,
                HMENU(ID_PALETTE_EDIT as _),
                hinst,
                None,
            )
            .unwrap_or_default();
            SendMessageW(ed, WM_SETFONT, WPARAM(font_ui.0 as usize), LPARAM(1));
            let _ = SetWindowSubclass(ed, Some(palette_subclass_proc), 3, hwnd.0 as usize);
            ed
        };
        let palette_list = unsafe {
            let lb = CreateWindowExW(
                Default::default(),
                w!("LISTBOX"),
                w!(""),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_VSCROLL
                    | WINDOW_STYLE((LBS_NOTIFY | LBS_NOINTEGRALHEIGHT) as u32),
                6,
                40,
                508,
                254,
                palette_popup,
                HMENU(ID_PALETTE_LIST as _),
                hinst,
                None,
            )
            .unwrap_or_default();
            SendMessageW(lb, WM_SETFONT, WPARAM(font_ui.0 as usize), LPARAM(1));
            lb
        };

        let ram_stats = shared
            .ram_shared
            .lock()
            .map(|g| *g)
            .unwrap_or_else(|_| sample_memory_stats(0));

        let (icon_big_raw, icon_small_raw) = unsafe {
            let big = LoadImageW(hinst, PCWSTR(1 as _), IMAGE_ICON, 32, 32, LR_DEFAULTCOLOR)
                .map(|h| h.0 as isize)
                .unwrap_or(0);
            let sm = LoadImageW(hinst, PCWSTR(1 as _), IMAGE_ICON, 16, 16, LR_DEFAULTCOLOR)
                .map(|h| h.0 as isize)
                .unwrap_or(0);
            (big, sm)
        };

        let mut app = Box::new(Self {
            hwnd,
            omnibox,
            find_edit,
            suggest_popup,
            download_popup,
            drag_ghost,
            palette_popup,
            palette_edit,
            palette_list,
            dpi,
            font_ui,
            font_small,
            font_bold,
            font_tiny,
            font_icon,
            font_icon_sm,
            brush_input_bg,
            brush_popup_bg,
            config: Rc::clone(&shared.config),
            vault: Rc::clone(&shared.vault),
            adblock: Rc::clone(&shared.adblock),
            env: Rc::clone(&shared.env),
            events: Rc::clone(&shared.events),
            tabs: Vec::new(),
            active_tab: 0,
            active_tab_id: Rc::new(Cell::new(0)),
            next_tab_id: Rc::clone(&shared.next_tab_id),
            windows: Rc::clone(&shared.windows),
            ram_hwnds: Arc::clone(&shared.ram_hwnds),
            closed_tabs: Vec::new(),
            suppress_omnibox_change: false,
            suggest_items: Vec::new(),
            suggest_selected: None,
            suggest_seq: Arc::new(AtomicU64::new(0)),
            suggest_remote: Arc::new(Mutex::new(RemoteSuggestResult::default())),
            palette_items: Vec::new(),
            find_visible: false,
            ram_stats,
            ram_shared: Arc::clone(&shared.ram_shared),
            ram_stop: Arc::clone(&shared.ram_stop),
            webview_browser_pid: Arc::clone(&shared.webview_browser_pid),
            status_toast: None,
            hover_target: HitTarget::None,
            hit_rects: Vec::new(),
            active_menu_target: None,
            last_menu_dismiss: None,
            vertical_tab_scroll: 0,
            dragging_sidebar: false,
            tab_drag: None,
            show_vertical_tabs_banner: false,
            pending_download: None,
            pending_permission: None,
            pending_password: None,
            update_shared: Arc::clone(&shared.update_shared),
            update_available: None,
            update_downloading: None,
            icon_big_raw,
            icon_small_raw,
            adopted_pip_hwnds: std::collections::HashSet::new(),
            pip_adopt_ticks: 0,
            was_minimized: false,
            download_unread_dot: false,
            download_shake_start: None,
            download_popup_id: None,
            download_popup_hover: 0,
            vault_unlocked_until: None,
            pending_vault_action: None,
            last_mouse_pos: POINT { x: -1000, y: -1000 },
            near_tab_idx: None,
        });

        let raw_ptr = (&mut *app as *mut BrowserApp) as isize;
        unsafe {
            SetWindowLongPtrW(suggest_popup, GWLP_USERDATA, raw_ptr);
            SetWindowLongPtrW(download_popup, GWLP_USERDATA, raw_ptr);
            SetWindowLongPtrW(drag_ghost, GWLP_USERDATA, raw_ptr);
            SetWindowLongPtrW(palette_popup, GWLP_USERDATA, raw_ptr);
        }

        if is_primary {
            if !AdblockService::has_downloaded_lists() {
                app.update_adblock_lists();
            }
            if app.config.borrow().auto_check_updates {
                spawn_update_check(
                    hwnd.0 as isize,
                    WM_APP_UPDATE_STATE,
                    Arc::clone(&app.update_shared),
                    4500,
                    false,
                );
            }
        }

        app
    }

    fn scale(&self, px: i32) -> i32 {
        (px * self.dpi as i32) / 96
    }

    fn tab_bar_height(&self) -> i32 {
        self.scale(40)
    }

    fn nav_bar_height(&self) -> i32 {
        if self.config.borrow().vertical_tabs {
            0
        } else {
            self.scale(40)
        }
    }

    fn nav_control_height(&self) -> i32 {
        self.scale(28)
    }

    fn bookmarks_bar_height(&self) -> i32 {
        if self.config.borrow().show_bookmarks_bar {
            self.scale(28)
        } else {
            0
        }
    }

    fn banner_height(&self) -> i32 {
        if self.pending_download.is_some()
            || self.pending_permission.is_some()
            || self.pending_password.is_some()
            || self.update_downloading.is_some()
            || self.update_available.is_some()
            || (self.show_vertical_tabs_banner && !self.config.borrow().vertical_tabs)
        {
            self.scale(34)
        } else {
            0
        }
    }

    fn on_update_state_changed(&mut self) {
        let state = self
            .update_shared
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();
        match state {
            UpdateState::Available(info) => {
                self.update_available = Some(info);
                self.update_downloading = None;
                self.update_layout();
                self.repaint();
            }
            UpdateState::Downloading { version, percent } => {
                self.update_downloading = Some((version, percent));
                self.update_layout();
                self.repaint();
            }
            UpdateState::ReadyToRestart => {
                self.update_downloading = None;
                self.update_available = None;
                self.save_window_state();
                // Persist current tabs before restarting into the updated binary
                {
                    let mut cfg = self.config.borrow_mut();
                    cfg.adblock_total_blocked = self.adblock.borrow().total_blocked();
                    cfg.session_tabs = self
                        .tabs
                        .iter()
                        .filter(|t| !t.is_private && !t.url.is_empty())
                        .map(|t| SessionTab {
                            url: t.url.clone(),
                            title: t.title.clone(),
                        })
                        .collect();
                    cfg.session_active_tab = self.active_tab;
                    cfg.save();
                }
                if let Ok(exe) = std::env::current_exe() {
                    let _ = std::process::Command::new(exe).spawn();
                }
                unsafe {
                    let _ = PostMessageW(self.hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                }
            }
            UpdateState::UpToDate => {
                self.set_toast(format!("Up to date (v{})", CURRENT_VERSION));
            }
            UpdateState::Error(msg) => {
                self.update_downloading = None;
                self.update_layout();
                self.set_toast(msg);
            }
            UpdateState::Idle => {}
        }
    }

    fn schedule_pip_adoption(&mut self) {
        self.pip_adopt_ticks = 12;
        unsafe {
            let _ = SetTimer(self.hwnd, TIMER_PIP_ADOPT, 250, None);
        }
    }

    fn tick_pip_adoption(&mut self) {
        let pid = self.webview_browser_pid.load(Ordering::Relaxed);
        let adopted = adopt_pip_windows(
            pid,
            self.icon_big_raw,
            self.icon_small_raw,
            &mut self.adopted_pip_hwnds,
        );
        if adopted || self.pip_adopt_ticks <= 1 {
            self.pip_adopt_ticks = 0;
            unsafe {
                let _ = KillTimer(self.hwnd, TIMER_PIP_ADOPT);
            }
        } else {
            self.pip_adopt_ticks -= 1;
        }
    }

    fn find_bar_height(&self) -> i32 {
        if self.find_visible {
            self.scale(34)
        } else {
            0
        }
    }

    fn chrome_height(&self) -> i32 {
        self.tab_bar_height()
            + self.nav_bar_height()
            + self.bookmarks_bar_height()
            + self.banner_height()
            + self.find_bar_height()
    }

    fn sidebar_width(&self) -> i32 {
        let cfg = self.config.borrow();
        if cfg.vertical_tabs {
            self.scale(cfg.vertical_sidebar_width.clamp(196, 440))
        } else {
            0
        }
    }

    fn is_on_sidebar_resize_edge(&self, x: i32, y: i32) -> bool {
        let sb_w = self.sidebar_width();
        sb_w > 0 && y >= self.tab_bar_height() && (x - sb_w).abs() <= self.scale(4)
    }

    fn is_mouse_near_rect(&self, r: RECT, margin: i32) -> bool {
        let mx = self.last_mouse_pos.x;
        let my = self.last_mouse_pos.y;
        mx >= r.left - margin
            && mx <= r.right + margin
            && my >= r.top - margin
            && my <= r.bottom + margin
    }

    fn find_near_tab(&self) -> Option<usize> {
        let m = self.scale(14);
        for br in &self.hit_rects {
            if let HitTarget::Tab(idx) = br.target {
                if self.is_mouse_near_rect(br.rect, m) {
                    return Some(idx);
                }
            }
        }
        None
    }

    fn content_rect(&self) -> RECT {
        let mut rc = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut rc);
        }
        rc.left = self.sidebar_width();
        rc.top = self.chrome_height();
        if rc.bottom < rc.top {
            rc.bottom = rc.top;
        }
        if rc.right < rc.left {
            rc.right = rc.left;
        }
        rc
    }

    fn set_toast(&mut self, msg: impl Into<String>) {
        self.status_toast = Some((msg.into(), Instant::now()));
        self.repaint();
    }

    fn repaint(&self) {
        unsafe {
            let _ = InvalidateRect(self.hwnd, None, false);
        }
    }

    fn hide_popups(&self) {
        unsafe {
            let _ = ShowWindow(self.suggest_popup, SW_HIDE);
            let _ = ShowWindow(self.palette_popup, SW_HIDE);
            let _ = ShowWindow(self.download_popup, SW_HIDE);
        }
    }

    fn hide_download_popup(&mut self) {
        self.download_popup_hover = 0;
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_DL_POPUP);
            let _ = ShowWindow(self.download_popup, SW_HIDE);
        }
    }

    fn push_download_update_to_tabs(&self, rec: &DownloadRecord) {
        let Ok(json) = serde_json::to_string(rec) else {
            return;
        };
        let script = HSTRING::from(format!(
            "if(window.__updateDownload){{window.__updateDownload({});}}",
            json
        ));
        for tab in &self.tabs {
            if tab.url == "lite://downloads" {
                if let Some(wv) = &tab.webview {
                    unsafe {
                        let _ = wv.ExecuteScript(&script, None);
                    }
                }
            }
        }
    }

    fn exec_on_downloads_tabs(&self, js: &str) {
        let script = HSTRING::from(js);
        for tab in &self.tabs {
            if tab.url == "lite://downloads" {
                if let Some(wv) = &tab.webview {
                    unsafe {
                        let _ = wv.ExecuteScript(&script, None);
                    }
                }
            }
        }
    }

    fn cancel_download_by_id(&mut self, id: u64) {
        let _ = cancel_active_download(id);
        let updated_rec = {
            let mut cfg = self.config.borrow_mut();
            let mut out = None;
            if let Some(dl) = cfg.downloads.iter_mut().find(|d| d.id == id) {
                if dl.state == "downloading" {
                    dl.state = "interrupted".to_string();
                    out = Some(dl.clone());
                }
            }
            if out.is_some() {
                cfg.save();
            }
            out
        };
        if let Some(rec) = updated_rec {
            self.push_download_update_to_tabs(&rec);
        }
        if self.download_popup_id == Some(id) {
            self.show_or_update_download_popup(id, true, Some(2500));
        }
        self.repaint();
    }

    fn download_popup_rects(&self, w: i32, h: i32, has_buttons: bool) -> (RECT, RECT, RECT) {
        let pad = self.scale(12);
        let close_sz = self.scale(22);
        let close_r = RECT {
            left: w - pad - close_sz,
            top: self.scale(10),
            right: w - pad,
            bottom: self.scale(10) + close_sz,
        };
        if !has_buttons {
            return (close_r, RECT::default(), RECT::default());
        }
        let btn_h = self.scale(26);
        let btn_y = h - self.scale(10) - btn_h;
        let gap = self.scale(8);
        let btn_w = (w - pad * 2 - gap) / 2;
        let btn1_r = RECT {
            left: pad,
            top: btn_y,
            right: pad + btn_w,
            bottom: btn_y + btn_h,
        };
        let btn2_r = RECT {
            left: btn1_r.right + gap,
            top: btn_y,
            right: w - pad,
            bottom: btn_y + btn_h,
        };
        (close_r, btn1_r, btn2_r)
    }

    fn show_or_update_download_popup(&mut self, dl_id: u64, force_show: bool, auto_hide_ms: Option<u32>) {
        let already_visible = unsafe { IsWindowVisible(self.download_popup).as_bool() };
        if !force_show && (!already_visible || self.download_popup_id != Some(dl_id)) {
            return;
        }
        let has_buttons = {
            let cfg = self.config.borrow();
            let Some(rec) = cfg.downloads.iter().find(|d| d.id == dl_id) else {
                return;
            };
            rec.state == "completed" || rec.state == "downloading"
        };

        self.download_popup_id = Some(dl_id);

        // Only float the popup when LiteBrowser RS is the active foreground window
        // (never overlap other applications; toolbar dot + shake still notify when returning!)
        let is_fg = unsafe {
            let fg = GetForegroundWindow();
            fg == self.hwnd || fg == self.download_popup || fg == self.suggest_popup
        };
        if !is_fg {
            self.hide_download_popup();
            return;
        }

        let pw = self.scale(316);
        let ph = if has_buttons {
            self.scale(104)
        } else {
            self.scale(72)
        };

        let anchor = self
            .hit_rects
            .iter()
            .find(|b| b.target == HitTarget::Downloads)
            .map(|b| b.rect);
        let mut pt = if let Some(ar) = anchor {
            POINT {
                x: ar.right,
                y: ar.bottom + self.scale(6),
            }
        } else {
            let mut cr = RECT::default();
            unsafe {
                let _ = GetClientRect(self.hwnd, &mut cr);
            }
            POINT {
                x: cr.right - self.scale(48),
                y: self.tab_bar_height() + self.nav_bar_height() + self.scale(6),
            }
        };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut pt);
        }
        let mut px = pt.x - pw;
        let mut py = pt.y;
        unsafe {
            let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(mon, &mut mi).as_bool() {
                let wa = mi.rcWork;
                if px + pw > wa.right - 8 {
                    px = wa.right - pw - 8;
                }
                if px < wa.left + 8 {
                    px = wa.left + 8;
                }
                if py + ph > wa.bottom - 8 {
                    py = (wa.bottom - ph - 8).max(wa.top + 8);
                }
            }
            let _ = MoveWindow(self.download_popup, px, py, pw, ph, true);
            let _ = ShowWindow(self.download_popup, SW_SHOWNOACTIVATE);
            let _ = InvalidateRect(self.download_popup, None, false);
            if let Some(ms) = auto_hide_ms {
                let _ = SetTimer(self.hwnd, TIMER_DL_POPUP, ms, None);
            } else {
                let _ = KillTimer(self.hwnd, TIMER_DL_POPUP);
            }
        }
    }

    fn paint_download_popup(&self) {
        let Some(dl_id) = self.download_popup_id else {
            return;
        };
        let dl_opt = self
            .config
            .borrow()
            .downloads
            .iter()
            .find(|d| d.id == dl_id)
            .cloned();
        let Some(dl) = dl_opt else {
            return;
        };

        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(self.download_popup, &mut ps);
            let mut rc = RECT::default();
            let _ = GetClientRect(self.download_popup, &mut rc);
            let w = (rc.right - rc.left).max(1);
            let h = (rc.bottom - rc.top).max(1);

            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, mem_bmp);
            SetBkMode(mem_dc, TRANSPARENT);

            let bg = rgb(24, 25, 34);
            fill_solid(mem_dc, rc, bg);

            // Crisp 1px outer border
            let border_pen = CreatePen(PS_SOLID, 1, COL_BORDER);
            let old_p = SelectObject(mem_dc, border_pen);
            let _ = MoveToEx(mem_dc, 0, 0, None);
            let _ = LineTo(mem_dc, w - 1, 0);
            let _ = LineTo(mem_dc, w - 1, h - 1);
            let _ = LineTo(mem_dc, 0, h - 1);
            let _ = LineTo(mem_dc, 0, 0);
            SelectObject(mem_dc, old_p);
            let _ = DeleteObject(border_pen);

            let completed = dl.state == "completed";
            let downloading = dl.state == "downloading";
            let interrupted = dl.state == "interrupted";
            let (close_r, btn1_r, btn2_r) =
                self.download_popup_rects(w, h, completed || downloading);

            // Left circular status badge
            let pad = self.scale(12);
            let badge_sz = self.scale(30);
            let badge_r = RECT {
                left: pad,
                top: self.scale(12),
                right: pad + badge_sz,
                bottom: self.scale(12) + badge_sz,
            };
            let badge_bg = if completed {
                rgb(32, 168, 102)
            } else if interrupted {
                rgb(176, 56, 68)
            } else {
                COL_ACCENT_DARK
            };
            draw_rounded_pill(mem_dc, badge_r, badge_bg, badge_bg, badge_sz);
            if completed {
                draw_text(
                    mem_dc,
                    "\u{2713}",
                    badge_r,
                    self.font_bold,
                    COL_TEXT,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
            } else if interrupted {
                draw_text(
                    mem_dc,
                    RI_CLOSE,
                    badge_r,
                    self.font_icon_sm,
                    COL_TEXT,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
            } else {
                draw_text(
                    mem_dc,
                    RI_ARROW_DOWN,
                    badge_r,
                    self.font_icon_sm,
                    COL_TEXT,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
            }

            // Close button (top-right)
            if self.download_popup_hover == 3 {
                draw_rounded_pill(mem_dc, close_r, COL_TAB_HOVER, COL_TAB_HOVER, self.scale(6));
            }
            draw_text(
                mem_dc,
                RI_CLOSE,
                close_r,
                self.font_icon_sm,
                COL_TEXT_MUTED,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );

            // Title (filename) + subtitle
            let text_l = badge_r.right + self.scale(10);
            let text_r = (close_r.left - self.scale(6)).max(text_l + self.scale(40));
            let title_r = RECT {
                left: text_l,
                top: self.scale(10),
                right: text_r,
                bottom: self.scale(28),
            };
            draw_text(
                mem_dc,
                &dl.filename,
                title_r,
                self.font_bold,
                COL_TEXT,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );

            let (sub_text, sub_col, pct) = if completed {
                let sz = if dl.total_bytes > 0 {
                    dl.total_bytes
                } else {
                    dl.received_bytes
                };
                let label = if sz > 0 {
                    format!("Downloaded  ·  {}", format_bytes_human(sz))
                } else {
                    "Downloaded".to_string()
                };
                (label, rgb(78, 220, 144), 1.0_f64)
            } else if interrupted {
                ("Download canceled".to_string(), rgb(240, 114, 122), 1.0_f64)
            } else if dl.total_bytes > 0 {
                let p = (dl.received_bytes as f64 / dl.total_bytes as f64).clamp(0.0, 1.0);
                (
                    format!(
                        "Downloading  ·  {:.0}% ({} / {})",
                        p * 100.0,
                        format_bytes_human(dl.received_bytes),
                        format_bytes_human(dl.total_bytes)
                    ),
                    COL_TEXT_MUTED,
                    p,
                )
            } else {
                let label = if dl.received_bytes > 0 {
                    format!("Downloading  ·  {}", format_bytes_human(dl.received_bytes))
                } else {
                    "Starting download...".to_string()
                };
                (label, COL_TEXT_MUTED, 0.35_f64)
            };

            let sub_r = RECT {
                left: text_l,
                top: self.scale(28),
                right: w - pad,
                bottom: self.scale(44),
            };
            draw_text(
                mem_dc,
                &sub_text,
                sub_r,
                self.font_small,
                sub_col,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );

            // Progress bar
            let bar_y = self.scale(52);
            let bar_h = self.scale(5).max(4);
            let track_r = RECT {
                left: pad,
                top: bar_y,
                right: w - pad,
                bottom: bar_y + bar_h,
            };
            draw_rounded_pill(mem_dc, track_r, rgb(42, 44, 58), rgb(42, 44, 58), bar_h);
            let fill_w = (((track_r.right - track_r.left) as f64 * pct).round() as i32)
                .max(if pct > 0.0 { bar_h } else { 0 });
            if fill_w > 0 {
                let fill_r = RECT {
                    left: track_r.left,
                    top: track_r.top,
                    right: (track_r.left + fill_w).min(track_r.right),
                    bottom: track_r.bottom,
                };
                let fill_col = if completed {
                    rgb(46, 213, 128)
                } else if interrupted {
                    rgb(214, 72, 82)
                } else {
                    COL_ACCENT_DARK
                };
                draw_rounded_pill(mem_dc, fill_r, fill_col, fill_col, bar_h);
            }

            // Action buttons: [Open File] [Show in Folder] when completed, or [Cancel] [All Downloads] while downloading
            if completed {
                let open_bg = if self.download_popup_hover == 1 {
                    rgb(38, 166, 112)
                } else {
                    COL_ACCENT_ADBLOCK
                };
                draw_rounded_pill(mem_dc, btn1_r, open_bg, open_bg, self.scale(6));
                draw_text(
                    mem_dc,
                    "Open File",
                    btn1_r,
                    self.font_small,
                    COL_TEXT,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );

                let folder_bg = if self.download_popup_hover == 2 {
                    COL_TAB_HOVER
                } else {
                    COL_PILL_BG
                };
                draw_rounded_pill(mem_dc, btn2_r, folder_bg, COL_BORDER, self.scale(6));
                draw_text(
                    mem_dc,
                    "Show in Folder",
                    btn2_r,
                    self.font_small,
                    COL_TEXT,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
            } else if downloading {
                let cancel_bg = if self.download_popup_hover == 1 {
                    rgb(86, 34, 46)
                } else {
                    rgb(58, 28, 36)
                };
                draw_rounded_pill(mem_dc, btn1_r, cancel_bg, rgb(107, 37, 50), self.scale(6));
                draw_text(
                    mem_dc,
                    "Cancel",
                    btn1_r,
                    self.font_small,
                    rgb(255, 146, 158),
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );

                let all_bg = if self.download_popup_hover == 2 {
                    COL_TAB_HOVER
                } else {
                    COL_PILL_BG
                };
                draw_rounded_pill(mem_dc, btn2_r, all_bg, COL_BORDER, self.scale(6));
                draw_text(
                    mem_dc,
                    "All Downloads",
                    btn2_r,
                    self.font_small,
                    COL_TEXT,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
            }

            let _ = BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            let _ = DeleteObject(mem_bmp);
            let _ = DeleteDC(mem_dc);
            let _ = EndPaint(self.download_popup, &ps);
        }
    }

    fn hit_test_download_popup(&self, x: i32, y: i32) -> u8 {
        let Some(dl_id) = self.download_popup_id else {
            return 0;
        };
        let has_buttons = self
            .config
            .borrow()
            .downloads
            .iter()
            .find(|d| d.id == dl_id)
            .map(|d| d.state == "completed" || d.state == "downloading")
            .unwrap_or(false);
        let mut rc = RECT::default();
        unsafe {
            let _ = GetClientRect(self.download_popup, &mut rc);
        }
        let w = (rc.right - rc.left).max(1);
        let h = (rc.bottom - rc.top).max(1);
        let (close_r, btn1_r, btn2_r) = self.download_popup_rects(w, h, has_buttons);
        if pt_in_rect(x, y, close_r) {
            3
        } else if has_buttons && pt_in_rect(x, y, btn1_r) {
            1
        } else if has_buttons && pt_in_rect(x, y, btn2_r) {
            2
        } else {
            4
        }
    }

    fn handle_download_popup_click(&mut self, x: i32, y: i32) {
        let zone = self.hit_test_download_popup(x, y);
        let dl_info = self.download_popup_id.and_then(|id| {
            self.config
                .borrow()
                .downloads
                .iter()
                .find(|d| d.id == id)
                .map(|d| (id, d.state.clone(), d.path.clone()))
        });
        let Some((id, state, p)) = dl_info else {
            self.hide_download_popup();
            return;
        };

        if state == "downloading" {
            match zone {
                3 => self.hide_download_popup(),
                1 => self.cancel_download_by_id(id),
                _ => {
                    self.hide_download_popup();
                    self.open_downloads_tab();
                }
            }
            return;
        }

        self.hide_download_popup();
        match zone {
            3 => {} // Dismiss only
            1 => {
                self.download_unread_dot = false;
                self.repaint();
                if !p.is_empty() && std::path::Path::new(&p).exists() {
                    let _ = std::process::Command::new("cmd")
                        .args(["/C", "start", "", &p])
                        .spawn();
                } else {
                    self.set_toast("File not found");
                }
            }
            2 => {
                self.download_unread_dot = false;
                self.repaint();
                if !p.is_empty() && std::path::Path::new(&p).exists() {
                    let _ = std::process::Command::new("explorer")
                        .arg(format!("/select,{}", p))
                        .spawn();
                } else {
                    self.open_downloads_tab();
                }
            }
            _ => {
                self.open_downloads_tab();
            }
        }
    }

    fn open_command_palette(&mut self) {
        self.hide_popups();
        let mut wr = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.hwnd, &mut wr);
        }
        let pw = self.scale(520);
        let ph = self.scale(320);
        let px = wr.left + ((wr.right - wr.left) - pw) / 2;
        let py = wr.top + self.scale(92);

        unsafe {
            let _ = MoveWindow(self.palette_popup, px, py, pw, ph, true);
            let _ = MoveWindow(
                self.palette_edit,
                self.scale(10),
                self.scale(10),
                pw - self.scale(20),
                self.scale(24),
                true,
            );
            let _ = MoveWindow(
                self.palette_list,
                self.scale(6),
                self.scale(42),
                pw - self.scale(12),
                ph - self.scale(48),
                true,
            );
            let _ = SetWindowTextW(self.palette_edit, w!(""));
            let _ = ShowWindow(self.palette_popup, SW_SHOW);
            let _ = SetFocus(self.palette_edit);
        }
        self.refresh_palette_results("");
    }

    fn refresh_palette_results(&mut self, query: &str) {
        let q = query.trim().to_lowercase();
        let mut items = Vec::new();

        // 1. Open tabs (including sleeping/discarded)
        for (i, t) in self.tabs.iter().enumerate() {
            let hay = format!("{} {}", t.title, t.url).to_lowercase();
            if q.is_empty() || hay.contains(&q) {
                items.push(SuggestionItem {
                    label: format!("[Tab] {} — {}", t.display_title(), truncate_str(&t.url, 48)),
                    sublabel: String::new(),
                    kind: SuggestKind::Tab,
                    action: SuggestionAction::SwitchTab(i),
                });
            }
        }

        // 2. Quick Actions
        let actions = [
            ("Action: New Private Tab (Zero Disk Trace)", CMD_NEW_PRIVATE_TAB),
            ("Action: Discard All Background Tabs (~0 MB)", CMD_DISCARD_BG),
            ("Action: Soft-Sleep Background Tabs", CMD_SLEEP_BG),
            ("Action: Toggle Low-RAM Mode", CMD_LOW_RAM_MODE),
            ("Action: Toggle Reader Mode", CMD_READER_MODE),
            ("Action: Toggle Vertical Tabs", CMD_TOGGLE_VERTICAL_TABS),
            ("Action: Open History (Ctrl+H)", CMD_HISTORY_TAB),
            ("Action: Open Passwords", CMD_PASSWORDS),
            ("Action: Open Settings / Import / Cookies", CMD_SETTINGS),
            ("Action: Update Adblock Filter Lists", CMD_UPDATE_ADBLOCK),
            ("Action: Open Downloads (Ctrl+J)", CMD_DOWNLOADS),
        ];
        for (lbl, cmd) in actions {
            if q.is_empty() || lbl.to_lowercase().contains(&q) {
                items.push(SuggestionItem {
                    label: lbl.to_string(),
                    sublabel: String::new(),
                    kind: SuggestKind::Search,
                    action: SuggestionAction::Command(cmd),
                });
            }
        }

        // 3. Bookmarks & History
        {
            let cfg = self.config.borrow();
            for b in &cfg.bookmarks {
                if !q.is_empty()
                    && (b.title.to_lowercase().contains(&q) || b.url.to_lowercase().contains(&q))
                {
                    items.push(SuggestionItem {
                        label: format!("[Bookmark] {} — {}", b.title, truncate_str(&b.url, 44)),
                        sublabel: String::new(),
                        kind: SuggestKind::Bookmark,
                        action: SuggestionAction::Navigate(b.url.clone()),
                    });
                }
            }
            for h in cfg.history.iter().take(40) {
                if !q.is_empty()
                    && (h.title.to_lowercase().contains(&q) || h.url.to_lowercase().contains(&q))
                {
                    items.push(SuggestionItem {
                        label: format!("[History] {} — {}", h.title, truncate_str(&h.url, 44)),
                        sublabel: String::new(),
                        kind: SuggestKind::History,
                        action: SuggestionAction::Navigate(h.url.clone()),
                    });
                }
            }
        }

        items.truncate(14);
        self.palette_items = items;
        unsafe {
            SendMessageW(self.palette_list, LB_RESETCONTENT, WPARAM(0), LPARAM(0));
            for item in &self.palette_items {
                let h = HSTRING::from(item.label.as_str());
                SendMessageW(
                    self.palette_list,
                    LB_ADDSTRING,
                    WPARAM(0),
                    LPARAM(h.as_ptr() as isize),
                );
            }
            if !self.palette_items.is_empty() {
                SendMessageW(self.palette_list, LB_SETCURSEL, WPARAM(0), LPARAM(0));
            }
        }
    }

    fn execute_palette_selection(&mut self) {
        let sel = unsafe { SendMessageW(self.palette_list, LB_GETCURSEL, WPARAM(0), LPARAM(0)).0 };
        let action = if sel >= 0 {
            self.palette_items.get(sel as usize).map(|s| s.action.clone())
        } else {
            None
        };
        self.hide_popups();
        if let Some(act) = action {
            self.run_suggestion_action(act);
        }
    }

    fn update_omnibox_suggestions(&mut self) {
        if self.suppress_omnibox_change {
            return;
        }
        let seq = self.suggest_seq.fetch_add(1, Ordering::Relaxed) + 1;

        // Only show autocomplete while the user is actively typing in the omnibox
        if unsafe { GetFocus() } != self.omnibox {
            self.suggest_items.clear();
            self.suggest_selected = None;
            unsafe {
                let _ = ShowWindow(self.suggest_popup, SW_HIDE);
            }
            return;
        }
        let raw = get_window_text(self.omnibox);
        let trimmed = raw.trim();
        let q = trimmed.to_lowercase();
        if q.is_empty() {
            self.suggest_items.clear();
            self.suggest_selected = None;
            unsafe {
                let _ = ShowWindow(self.suggest_popup, SW_HIDE);
            }
            return;
        }

        let mut items = Vec::new();
        let mut seen_urls = std::collections::HashSet::new();
        for (i, t) in self.tabs.iter().enumerate() {
            // Never suggest switching to the tab the user is already on
            if i == self.active_tab {
                continue;
            }
            if t.title.to_lowercase().contains(&q) || t.url.to_lowercase().contains(&q) {
                if seen_urls.insert(normalize_url_key(&t.url)) {
                    items.push(SuggestionItem {
                        label: t.display_title(),
                        sublabel: "Switch to tab".to_string(),
                        kind: SuggestKind::Tab,
                        action: SuggestionAction::SwitchTab(i),
                    });
                    if items.len() >= 2 {
                        break;
                    }
                }
            }
        }
        let engine_name = {
            let cfg = self.config.borrow();
            let mut bm_added = 0usize;
            for b in &cfg.bookmarks {
                if b.title.to_lowercase().contains(&q) || b.url.to_lowercase().contains(&q) {
                    if seen_urls.insert(normalize_url_key(&b.url)) {
                        let d = extract_domain(&b.url);
                        let host = if d.is_empty() {
                            truncate_str(&b.url, 32)
                        } else {
                            d
                        };
                        items.push(SuggestionItem {
                            label: if b.title.is_empty() {
                                host.clone()
                            } else {
                                b.title.clone()
                            },
                            sublabel: host,
                            kind: SuggestKind::Bookmark,
                            action: SuggestionAction::Navigate(b.url.clone()),
                        });
                        bm_added += 1;
                        if bm_added >= 2 {
                            break;
                        }
                    }
                }
            }
            let mut hist_added = 0usize;
            for h in cfg.history.iter().take(80) {
                if h.title.to_lowercase().contains(&q) || h.url.to_lowercase().contains(&q) {
                    if seen_urls.insert(normalize_url_key(&h.url)) {
                        let d = extract_domain(&h.url);
                        let host = if d.is_empty() {
                            truncate_str(&h.url, 32)
                        } else {
                            d
                        };
                        items.push(SuggestionItem {
                            label: if h.title.is_empty() {
                                host.clone()
                            } else {
                                h.title.clone()
                            },
                            sublabel: host,
                            kind: SuggestKind::History,
                            action: SuggestionAction::Navigate(h.url.clone()),
                        });
                        hist_added += 1;
                        if hist_added >= 3 {
                            break;
                        }
                    }
                }
            }
            cfg.current_search_engine().name.clone()
        };

        items.truncate(5);
        self.suggest_items = items;
        self.suggest_selected = None;

        // Kick off real-time search engine autocomplete in a debounced background thread
        // (skipped in Private tabs and when typing an explicit URL/protocol)
        let is_private = self
            .tabs
            .get(self.active_tab)
            .map(|t| t.is_private)
            .unwrap_or(false);
        let looks_like_url = q.contains("://")
            || q.starts_with("lite:")
            || q.starts_with("about:")
            || q.starts_with("edge:")
            || (q.contains('.') && !q.contains(' '));
        if !is_private && !looks_like_url && trimmed.chars().count() >= 2 {
            spawn_search_suggest(
                self.hwnd.0 as isize,
                WM_APP_SUGGESTIONS_READY,
                seq,
                Arc::clone(&self.suggest_seq),
                Arc::clone(&self.suggest_remote),
                trimmed.to_string(),
                engine_name,
            );
        }

        self.layout_and_paint_suggest_popup();
    }

    fn merge_remote_suggestions(&mut self, seq: u64) {
        if self.suggest_seq.load(Ordering::Relaxed) != seq {
            return;
        }
        if unsafe { GetFocus() } != self.omnibox {
            return;
        }
        let res = match self.suggest_remote.lock() {
            Ok(g) if g.seq == seq => g.clone(),
            _ => return,
        };
        if res.suggestions.is_empty() {
            return;
        }

        // Remove any previous remote search items and keep local items (max 4 so live suggestions fit)
        self.suggest_items.retain(|i| i.kind != SuggestKind::Search);
        self.suggest_items.truncate(4);

        let template = self
            .config
            .borrow()
            .current_search_engine()
            .url_template
            .clone();
        let mut seen_labels: std::collections::HashSet<String> = self
            .suggest_items
            .iter()
            .map(|i| i.label.to_lowercase())
            .collect();

        for s in res.suggestions {
            if self.suggest_items.len() >= 8 {
                break;
            }
            let key = s.to_lowercase();
            if seen_labels.insert(key) {
                let encoded = urlencoding_simple(&s);
                let search_url = template.replace("{query}", &encoded);
                self.suggest_items.push(SuggestionItem {
                    label: s,
                    sublabel: res.engine_name.clone(),
                    kind: SuggestKind::Search,
                    action: SuggestionAction::Navigate(search_url),
                });
            }
        }

        self.layout_and_paint_suggest_popup();
    }

    fn layout_and_paint_suggest_popup(&mut self) {
        if self.suggest_items.is_empty() {
            unsafe {
                let _ = ShowWindow(self.suggest_popup, SW_HIDE);
            }
            return;
        }

        let mut or = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.omnibox, &mut or);
        }
        let pad_v = self.scale(6);
        let row_h = self.scale(34);
        let ph = (self.suggest_items.len() as i32 * row_h + pad_v * 2).min(self.scale(292));
        let pw = ((or.right - or.left) + self.scale(36)).max(self.scale(340));
        let mut px = or.left - self.scale(28);
        let mut py = or.bottom + self.scale(8);

        // Clamp cleanly inside the current monitor work area
        unsafe {
            let mon = MonitorFromPoint(POINT { x: px, y: py }, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(mon, &mut mi).as_bool() {
                let wa = mi.rcWork;
                if px + pw > wa.right - 8 {
                    px = (wa.right - pw - 8).max(wa.left + 8);
                }
                if px < wa.left + 8 {
                    px = wa.left + 8;
                }
                if py + ph > wa.bottom - 8 {
                    py = (or.top - ph - self.scale(8)).max(wa.top + 8);
                }
            }
            let _ = MoveWindow(self.suggest_popup, px, py, pw, ph, true);
            let _ = ShowWindow(self.suggest_popup, SW_SHOWNOACTIVATE);
            let _ = InvalidateRect(self.suggest_popup, None, false);
        }
    }

    fn step_suggest_selection(&mut self, dir: isize) {
        if self.suggest_items.is_empty() {
            return;
        }
        let len = self.suggest_items.len() as isize;
        let next = match self.suggest_selected {
            None => {
                if dir > 0 {
                    0
                } else {
                    (len - 1) as usize
                }
            }
            Some(cur) => (cur as isize + dir).rem_euclid(len) as usize,
        };
        self.suggest_selected = Some(next);
        unsafe {
            let _ = InvalidateRect(self.suggest_popup, None, false);
        }
    }

    fn paint_suggest_popup(&self) {
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(self.suggest_popup, &mut ps);
            let mut rc = RECT::default();
            let _ = GetClientRect(self.suggest_popup, &mut rc);
            let w = (rc.right - rc.left).max(1);
            let h = (rc.bottom - rc.top).max(1);

            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, mem_bmp);
            SetBkMode(mem_dc, TRANSPARENT);

            let bg = rgb(24, 25, 34);
            let hover_bg = rgb(44, 46, 62);
            fill_solid(mem_dc, rc, bg);

            // Subtle outer 1px border
            let border_pen = CreatePen(PS_SOLID, 1, COL_BORDER);
            let old_p = SelectObject(mem_dc, border_pen);
            let _ = MoveToEx(mem_dc, 0, 0, None);
            let _ = LineTo(mem_dc, w - 1, 0);
            let _ = LineTo(mem_dc, w - 1, h - 1);
            let _ = LineTo(mem_dc, 0, h - 1);
            let _ = LineTo(mem_dc, 0, 0);
            SelectObject(mem_dc, old_p);
            let _ = DeleteObject(border_pen);

            let pad_v = self.scale(6);
            let pad_h = self.scale(6);
            let row_h = self.scale(34);
            let icon_w = self.scale(28);
            let sub_w = (w / 3).clamp(self.scale(72), self.scale(150));

            for (idx, item) in self.suggest_items.iter().enumerate() {
                let y = pad_v + idx as i32 * row_h;
                if y >= h {
                    break;
                }
                let row_rc = RECT {
                    left: pad_h,
                    top: y + self.scale(1),
                    right: w - pad_h,
                    bottom: y + row_h - self.scale(1),
                };
                let selected = self.suggest_selected == Some(idx);
                if selected {
                    draw_rounded_pill(mem_dc, row_rc, hover_bg, rgb(66, 70, 94), self.scale(8));
                    let accent_rc = RECT {
                        left: row_rc.left + self.scale(3),
                        top: row_rc.top + self.scale(7),
                        right: row_rc.left + self.scale(6),
                        bottom: row_rc.bottom - self.scale(7),
                    };
                    draw_rounded_pill(
                        mem_dc,
                        accent_rc,
                        COL_ACCENT_DARK,
                        COL_ACCENT_DARK,
                        self.scale(2),
                    );
                }

                let (icon, icon_col) = match item.kind {
                    SuggestKind::Tab => (RI_ARROW_RIGHT, rgb(146, 128, 255)),
                    SuggestKind::Bookmark => (RI_STAR_FILL, rgb(245, 194, 66)),
                    SuggestKind::History => (RI_REFRESH, COL_TEXT_MUTED),
                    SuggestKind::Search => (RI_SEARCH, rgb(110, 178, 255)),
                };

                let icon_rc = RECT {
                    left: row_rc.left + self.scale(8),
                    top: row_rc.top,
                    right: row_rc.left + self.scale(8) + icon_w,
                    bottom: row_rc.bottom,
                };
                draw_text(
                    mem_dc,
                    icon,
                    icon_rc,
                    self.font_icon_sm,
                    icon_col,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );

                let has_sub = !item.sublabel.is_empty();
                let label_right = if has_sub {
                    row_rc.right - sub_w - self.scale(12)
                } else {
                    row_rc.right - self.scale(12)
                };
                let label_rc = RECT {
                    left: icon_rc.right + self.scale(4),
                    top: row_rc.top,
                    right: label_right.max(icon_rc.right + self.scale(40)),
                    bottom: row_rc.bottom,
                };
                draw_text(
                    mem_dc,
                    &item.label,
                    label_rc,
                    self.font_ui,
                    COL_TEXT,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                );

                if has_sub {
                    let sub_rc = RECT {
                        left: label_rc.right + self.scale(8),
                        top: row_rc.top,
                        right: row_rc.right - self.scale(12),
                        bottom: row_rc.bottom,
                    };
                    draw_text(
                        mem_dc,
                        &item.sublabel,
                        sub_rc,
                        self.font_small,
                        if selected { rgb(184, 186, 206) } else { COL_TEXT_MUTED },
                        DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );
                }
            }

            let _ = BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            let _ = DeleteObject(mem_bmp);
            let _ = DeleteDC(mem_dc);
            let _ = EndPaint(self.suggest_popup, &ps);
        }
    }

    fn execute_suggest_selection(&mut self) -> bool {
        let Some(sel) = self.suggest_selected else {
            return false;
        };
        let action = self.suggest_items.get(sel).map(|s| s.action.clone());
        self.suggest_selected = None;
        self.hide_popups();
        if let Some(act) = action {
            self.run_suggestion_action(act);
            return true;
        }
        false
    }

    fn complete_suggest_into_omnibox(&mut self) {
        if self.suggest_items.is_empty() {
            return;
        }
        let idx = self.suggest_selected.unwrap_or(0);
        let Some(item) = self.suggest_items.get(idx) else {
            return;
        };
        let completion = match item.kind {
            SuggestKind::Search => item.label.clone(),
            SuggestKind::Bookmark | SuggestKind::History => match &item.action {
                SuggestionAction::Navigate(u) => u.clone(),
                _ => item.label.clone(),
            },
            SuggestKind::Tab => match &item.action {
                SuggestionAction::SwitchTab(ti) => self
                    .tabs
                    .get(*ti)
                    .map(|t| t.url.clone())
                    .unwrap_or_else(|| item.label.clone()),
                _ => item.label.clone(),
            },
        };
        let utf16_len = completion.encode_utf16().count();
        let h = HSTRING::from(completion);
        self.suppress_omnibox_change = true;
        unsafe {
            let _ = SetWindowTextW(self.omnibox, &h);
            SendMessageW(self.omnibox, EM_SETSEL, WPARAM(utf16_len), LPARAM(utf16_len as isize));
        }
        self.suppress_omnibox_change = false;
        self.update_omnibox_suggestions();
    }

    fn run_suggestion_action(&mut self, action: SuggestionAction) {
        match action {
            SuggestionAction::Navigate(u) => self.navigate_active(&u),
            SuggestionAction::SwitchTab(idx) => self.switch_to_tab(idx),
            SuggestionAction::Command(cmd) => self.run_menu_command(cmd),
        }
    }

    fn open_settings_tab(&mut self) {
        if let Some(idx) = self.tabs.iter().position(|t| t.url == "lite://settings") {
            self.switch_to_tab(idx);
            self.refresh_internal_tab(idx);
            return;
        }
        self.open_new_tab(Some("lite://settings".to_string()), false);
    }

    fn open_history_tab(&mut self) {
        if let Some(idx) = self.tabs.iter().position(|t| t.url == "lite://history") {
            self.switch_to_tab(idx);
            self.refresh_internal_tab(idx);
            return;
        }
        self.open_new_tab(Some("lite://history".to_string()), false);
    }

    fn open_downloads_tab(&mut self) {
        self.download_unread_dot = false;
        if let Some(idx) = self.tabs.iter().position(|t| t.url == "lite://downloads") {
            self.switch_to_tab(idx);
            self.refresh_internal_tab(idx);
            return;
        }
        self.open_new_tab(Some("lite://downloads".to_string()), false);
    }

    fn open_passwords_tab(&mut self) {
        if let Some(idx) = self.tabs.iter().position(|t| t.url == "lite://passwords") {
            self.switch_to_tab(idx);
            self.refresh_internal_tab(idx);
            return;
        }
        self.open_new_tab(Some("lite://passwords".to_string()), false);
    }

    fn is_vault_unlocked(&self) -> bool {
        self.vault_unlocked_until
            .map(|until| Instant::now() < until)
            .unwrap_or(false)
    }

    fn lock_vault(&mut self, show_toast: bool) {
        self.vault_unlocked_until = None;
        self.pending_vault_action = None;
        for tab in &self.tabs {
            if tab.url == "lite://passwords" {
                if let Some(wv) = &tab.webview {
                    unsafe {
                        let _ = wv.ExecuteScript(
                            w!("window.__liteLockPasswords && window.__liteLockPasswords();"),
                            None,
                        );
                    }
                }
            }
        }
        if show_toast {
            self.set_toast("Vault locked");
        }
    }

    fn request_vault_action(&mut self, action: PendingVaultAction) {
        if self.is_vault_unlocked() {
            self.execute_vault_action(action);
            return;
        }
        if self.pending_vault_action.is_some() {
            return;
        }
        self.pending_vault_action = Some(action);
        let reason = match action {
            PendingVaultAction::Reveal { .. } => {
                "LiteBrowser RS is verifying your identity to reveal a saved password."
            }
            PendingVaultAction::Copy { .. } => {
                "LiteBrowser RS is verifying your identity to copy a saved password."
            }
        };
        spawn_windows_hello_verify(
            self.hwnd.0 as isize,
            WM_APP_VAULT_AUTH_DONE,
            reason.to_string(),
        );
    }

    fn execute_vault_action(&mut self, action: PendingVaultAction) {
        match action {
            PendingVaultAction::Reveal { tab_id, index } => {
                let pass = self
                    .vault
                    .borrow()
                    .entries
                    .get(index)
                    .map(|e| e.password.clone());
                if let Some(pass) = pass {
                    if let Some(tab) = self
                        .tabs
                        .iter()
                        .find(|t| t.id == tab_id && t.url == "lite://passwords")
                    {
                        if let Some(wv) = &tab.webview {
                            let pass_js = serde_json::to_string(&pass)
                                .unwrap_or_else(|_| "\"\"".to_string());
                            let script = HSTRING::from(format!(
                                "window.__liteRevealPassword && window.__liteRevealPassword({}, {});",
                                index, pass_js
                            ));
                            unsafe {
                                let _ = wv.ExecuteScript(&script, None);
                            }
                        }
                    }
                }
            }
            PendingVaultAction::Copy { tab_id, index } => {
                let pass = self
                    .vault
                    .borrow()
                    .entries
                    .get(index)
                    .map(|e| e.password.clone());
                if let Some(pass) = pass {
                    if copy_text_to_clipboard(self.hwnd, &pass) {
                        self.set_toast("Password copied");
                        if let Some(tab) = self
                            .tabs
                            .iter()
                            .find(|t| t.id == tab_id && t.url == "lite://passwords")
                        {
                            if let Some(wv) = &tab.webview {
                                let script = HSTRING::from(format!(
                                    "window.__liteCopyDone && window.__liteCopyDone({});",
                                    index
                                ));
                                unsafe {
                                    let _ = wv.ExecuteScript(&script, None);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn on_vault_auth_done(&mut self, status: usize) {
        let pending = self.pending_vault_action.take();
        if status == VAULT_AUTH_VERIFIED {
            self.vault_unlocked_until = Some(Instant::now() + Duration::from_secs(120));
            if let Some(act) = pending {
                self.execute_vault_action(act);
            }
        } else {
            for tab in &self.tabs {
                if tab.url == "lite://passwords" {
                    if let Some(wv) = &tab.webview {
                        unsafe {
                            let _ = wv.ExecuteScript(
                                w!("window.__liteResetRevealButtons && window.__liteResetRevealButtons();"),
                                None,
                            );
                        }
                    }
                }
            }
            if status == VAULT_AUTH_UNAVAILABLE {
                self.set_toast("Set a Windows Hello PIN in Windows Settings to view passwords");
            } else {
                self.set_toast("Verification canceled");
            }
        }
    }

    fn refresh_internal_tab(&self, idx: usize) {
        if let Some(tab) = self.tabs.get(idx) {
            if tab.url.starts_with("lite://") {
                if let Some(wv) = &tab.webview {
                    navigate_or_internal(
                        wv,
                        &tab.url,
                        &mut self.config.borrow_mut(),
                        &self.adblock.borrow(),
                        &self.vault.borrow(),
                    );
                }
            }
        }
    }

    fn restore_lazy_session_or_home(&mut self) {
        // Check if Windows launched us with a URL/file argument (default browser click)
        let cli_url: Option<String> = std::env::args().skip(1).find(|a| !a.starts_with('-'));

        let (should_restore, saved_tabs, saved_active) = {
            let cfg = self.config.borrow();
            (
                cfg.restore_session,
                cfg.session_tabs.clone(),
                cfg.session_active_tab,
            )
        };

        if should_restore && !saved_tabs.is_empty() {
            for st in saved_tabs {
                let id = self.next_tab_id.get();
                self.next_tab_id.set(id + 1);
                let mut tab = Tab::new(id, st.url, self.hwnd.0 as isize);
                tab.title = st.title;
                tab.state = TabState::HardDiscarded;
                self.tabs.push(tab);
            }
            if let Some(u) = cli_url {
                let resolved = self.config.borrow().resolve_omnibox_input(&u);
                self.open_new_tab(Some(resolved), false);
            } else {
                let target = saved_active.min(self.tabs.len() - 1);
                self.active_tab = target;
                self.switch_to_tab(target);
            }
        } else if let Some(u) = cli_url {
            let resolved = self.config.borrow().resolve_omnibox_input(&u);
            self.open_new_tab(Some(resolved), false);
        } else {
            self.open_new_tab(None, false);
        }
    }

    fn open_new_tab(&mut self, url: Option<String>, focus_omnibox: bool) {
        self.open_new_tab_with_mode(url, focus_omnibox, false);
    }

    fn open_new_private_tab(&mut self) {
        self.open_new_tab_with_mode(None, true, true);
    }

    fn open_new_tab_with_mode(
        &mut self,
        url: Option<String>,
        focus_omnibox: bool,
        is_private: bool,
    ) {
        let target_url = url.unwrap_or_else(|| self.config.borrow().home_url.clone());
        let id = self.next_tab_id.get();
        self.next_tab_id.set(id + 1);
        self.active_tab_id.set(id);

        let auto_pip = self.config.borrow().auto_pip_on_tab_switch;
        let prev_idx = self.active_tab;
        if self
            .tabs
            .get(prev_idx)
            .map(|t| t.url == "lite://passwords")
            .unwrap_or(false)
        {
            self.lock_vault(false);
        }
        let mut pip_triggered = false;
        for (i, tab) in self.tabs.iter_mut().enumerate() {
            if i == prev_idx {
                tab.last_active = Instant::now();
                if auto_pip && tab.state == TabState::Active && !tab.url.starts_with("lite://") {
                    if let (Some(wv), Some(ctrl)) = (&tab.webview, &tab.controller) {
                        try_enter_pip_then_hide(
                            wv,
                            ctrl.clone(),
                            tab.id,
                            Rc::clone(&self.active_tab_id),
                            Rc::clone(&tab.owner_hwnd),
                            Rc::clone(&self.events),
                        );
                        pip_triggered = true;
                        continue;
                    }
                }
            }
            if let Some(ctrl) = &tab.controller {
                unsafe {
                    let _ = ctrl.SetIsVisible(false);
                }
            }
            if !tab.is_playing_audio && !tab.in_pip && tab.state == TabState::Active {
                if let Some(wv) = &tab.webview {
                    set_webview_memory_low(wv, true);
                }
            }
        }
        if pip_triggered {
            self.schedule_pip_adoption();
        }

        let mut tab = Tab::new(id, target_url.clone(), self.hwnd.0 as isize);
        let owner_hwnd = Rc::clone(&tab.owner_hwnd);
        tab.is_private = is_private;
        if target_url == "lite://settings" {
            tab.title = "Settings".to_string();
        } else if target_url == "lite://history" {
            tab.title = "History".to_string();
        } else if target_url == "lite://downloads" {
            tab.title = "Downloads".to_string();
        } else if target_url == "lite://passwords" {
            tab.title = "Passwords".to_string();
        } else if target_url == "lite://newtab" {
            tab.title = if is_private {
                "Private Tab".to_string()
            } else {
                "New Tab".to_string()
            };
        }
        self.tabs.push(tab);
        self.active_tab = self.tabs.len() - 1;
        self.sync_omnibox_from_active_tab();

        if let Some(env) = self.env.borrow().clone() {
            create_tab_webview(
                owner_hwnd,
                env,
                id,
                target_url,
                self.content_rect(),
                true,
                is_private,
                Rc::clone(&self.adblock),
                Rc::clone(&self.config),
                Rc::clone(&self.vault),
                Rc::clone(&self.events),
            );
        }

        if focus_omnibox {
            self.focus_omnibox();
        }
        self.update_layout();
        self.repaint();

        // Silent non-blocking custom UI suggestion banner on the 16th open tab,
        // then every 3rd tab after (19, 22, 25...), unless user clicked "Do not repeat".
        let tab_count = self.tabs.len();
        let (is_vertical, suppressed) = {
            let c = self.config.borrow();
            (c.vertical_tabs, c.suppress_vertical_tabs_suggestion)
        };
        if !is_vertical && !suppressed && tab_count >= 16 && (tab_count - 16) % 3 == 0 {
            self.show_vertical_tabs_banner = true;
            self.update_layout();
            self.repaint();
        }
    }

    fn toggle_vertical_tabs(&mut self) {
        let next = {
            let mut cfg = self.config.borrow_mut();
            cfg.vertical_tabs = !cfg.vertical_tabs;
            cfg.save();
            cfg.vertical_tabs
        };
        if next {
            self.show_vertical_tabs_banner = false;
        }
        self.vertical_tab_scroll = 0;
        self.update_layout();
        self.set_toast(format!("Vertical Tabs {}", if next { "ON" } else { "OFF" }));
    }

    fn switch_to_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        self.hide_popups();
        let prev_idx = self.active_tab;
        if prev_idx != index
            && self
                .tabs
                .get(prev_idx)
                .map(|t| t.url == "lite://passwords")
                .unwrap_or(false)
        {
            self.lock_vault(false);
        }
        let auto_pip = self.config.borrow().auto_pip_on_tab_switch;
        let new_tab_id = self.tabs[index].id;
        self.active_tab_id.set(new_tab_id);

        let mut deferred_hide_idx: Option<usize> = None;
        if prev_idx != index {
            if let Some(prev) = self.tabs.get_mut(prev_idx) {
                prev.last_active = Instant::now();
                if auto_pip && prev.state == TabState::Active && !prev.url.starts_with("lite://") {
                    if let (Some(wv), Some(ctrl)) = (&prev.webview, &prev.controller) {
                        try_enter_pip_then_hide(
                            wv,
                            ctrl.clone(),
                            prev.id,
                            Rc::clone(&self.active_tab_id),
                            Rc::clone(&prev.owner_hwnd),
                            Rc::clone(&self.events),
                        );
                        deferred_hide_idx = Some(prev_idx);
                    }
                } else if !prev.is_playing_audio && !prev.in_pip && prev.state == TabState::Active {
                    if let Some(wv) = &prev.webview {
                        set_webview_memory_low(wv, true);
                    }
                }
            }
        } else if let Some(prev) = self.tabs.get_mut(prev_idx) {
            prev.last_active = Instant::now();
        }

        if deferred_hide_idx.is_some() {
            self.schedule_pip_adoption();
        }

        self.active_tab = index;
        let bounds = self.content_rect();

        let need_recreate = {
            let tab = &mut self.tabs[index];
            tab.last_active = Instant::now();
            tab.mem_purged = false;
            match tab.state {
                TabState::Active => {
                    if let Some(wv) = &tab.webview {
                        set_webview_memory_low(wv, false);
                    }
                    if let Some(ctrl) = &tab.controller {
                        show_webview(ctrl, bounds, true);
                    }
                    if prev_idx != index {
                        tab.in_pip = false;
                        if let Some(wv) = &tab.webview {
                            try_exit_pip_on_focus(wv);
                        }
                    }
                    None
                }
                TabState::SoftSlept => {
                    if let (Some(wv), Some(ctrl)) = (&tab.webview, &tab.controller) {
                        resume_webview(wv, ctrl, bounds);
                        if prev_idx != index {
                            tab.in_pip = false;
                            try_exit_pip_on_focus(wv);
                        }
                    }
                    tab.state = TabState::Active;
                    None
                }
                TabState::HardDiscarded => {
                    tab.in_pip = false;
                    tab.state = TabState::Active;
                    Some((tab.id, tab.url.clone(), tab.is_private))
                }
            }
        };

        for (i, tab) in self.tabs.iter().enumerate() {
            if i != index && Some(i) != deferred_hide_idx {
                if let Some(ctrl) = &tab.controller {
                    unsafe {
                        let _ = ctrl.SetIsVisible(false);
                    }
                }
            }
        }

        if let Some((tab_id, url, is_private)) = need_recreate {
            let owner_hwnd = self
                .tabs
                .get(index)
                .map(|t| Rc::clone(&t.owner_hwnd))
                .unwrap_or_else(|| Rc::new(Cell::new(self.hwnd.0 as isize)));
            owner_hwnd.set(self.hwnd.0 as isize);
            if let Some(env) = self.env.borrow().clone() {
                create_tab_webview(
                    owner_hwnd,
                    env,
                    tab_id,
                    url,
                    bounds,
                    true,
                    is_private,
                    Rc::clone(&self.adblock),
                    Rc::clone(&self.config),
                    Rc::clone(&self.vault),
                    Rc::clone(&self.events),
                );
            }
        }

        self.sync_omnibox_from_active_tab();
        // Sync native prefers-color-scheme + smart dark mode to the newly focused tab's domain
        if let Some(tab) = self.tabs.get(self.active_tab) {
            if !tab.url.starts_with("lite://") {
                if let Some(wv) = &tab.webview {
                    let domain = extract_domain(&tab.url);
                    let dark_on = self
                        .config
                        .borrow()
                        .is_dark_mode_enabled_for_domain(&domain);
                    apply_dark_mode_live(wv, dark_on);
                }
            }
        }
        self.update_window_title();
        self.repaint();
    }

    fn close_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        let mut tab = self.tabs.remove(index);
        if let Some(ctrl) = tab.controller.take() {
            unsafe {
                let _ = ctrl.Close();
            }
        }
        tab.webview = None;
        if !tab.is_private && !tab.url.is_empty() && !tab.url.starts_with("lite://") {
            self.closed_tabs.push(ClosedTab { url: tab.url.clone() });
            if self.closed_tabs.len() > 25 {
                self.closed_tabs.remove(0);
            }
        }

        // Closing the last tab closes the browser!
        if self.tabs.is_empty() {
            unsafe {
                let _ = PostMessageW(self.hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            return;
        }

        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        } else if index < self.active_tab {
            self.active_tab -= 1;
        }
        let next_idx = self.active_tab;
        self.switch_to_tab(next_idx);
        let has_media = self.tabs.iter().any(|t| t.is_playing_audio || t.in_pip);
        trim_idle_working_sets(
            self.webview_browser_pid.load(Ordering::Relaxed),
            has_media,
        );
    }

    fn reopen_closed_tab(&mut self) {
        if let Some(closed) = self.closed_tabs.pop() {
            self.open_new_tab(Some(closed.url), false);
        }
    }

    fn soft_sleep_tab(&mut self, index: usize) {
        if index >= self.tabs.len() || index == self.active_tab {
            return;
        }
        let tab = &mut self.tabs[index];
        if tab.state == TabState::Active {
            if let (Some(wv), Some(ctrl)) = (&tab.webview, &tab.controller) {
                soft_sleep_webview(wv, ctrl);
                tab.state = TabState::SoftSlept;
            }
        }
        self.repaint();
    }

    fn hard_discard_tab(&mut self, index: usize) {
        if index >= self.tabs.len() || index == self.active_tab {
            return;
        }
        let tab = &mut self.tabs[index];
        if tab.state != TabState::HardDiscarded {
            if let Some(ctrl) = tab.controller.take() {
                unsafe {
                    let _ = ctrl.Close();
                }
            }
            tab.webview = None;
            tab.state = TabState::HardDiscarded;
        }
        self.repaint();
    }

    fn sleep_all_background_tabs(&mut self, hard: bool) {
        let mut count = 0usize;
        for i in 0..self.tabs.len() {
            if i == self.active_tab || self.tabs[i].is_playing_audio || self.tabs[i].in_pip {
                continue;
            }
            if hard {
                if self.tabs[i].state != TabState::HardDiscarded {
                    self.hard_discard_tab(i);
                    count += 1;
                }
            } else if self.tabs[i].state == TabState::Active {
                self.soft_sleep_tab(i);
                count += 1;
            }
        }
        let has_media = self.tabs.iter().any(|t| t.is_playing_audio || t.in_pip);
        trim_idle_working_sets(
            self.webview_browser_pid.load(Ordering::Relaxed),
            has_media,
        );
        if hard {
            self.set_toast(format!("Discarded {} tab(s)", count));
        } else {
            self.set_toast(format!("Slept {} tab(s)", count));
        }
    }

    fn on_window_minimized(&mut self) {
        self.was_minimized = true;
        let has_media = self.tabs.iter().any(|t| t.is_playing_audio || t.in_pip);
        for tab in &mut self.tabs {
            // Never throttle or purge a tab that is playing audio or hosting a live PiP video!
            if tab.is_playing_audio || tab.in_pip || tab.state != TabState::Active {
                continue;
            }
            if let Some(wv) = &tab.webview {
                purge_webview_memory(wv);
                tab.mem_purged = true;
            }
        }
        trim_idle_working_sets(
            self.webview_browser_pid.load(Ordering::Relaxed),
            has_media,
        );
    }

    fn on_window_restored(&mut self) {
        if !self.was_minimized {
            return;
        }
        self.was_minimized = false;
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            tab.mem_purged = false;
            if tab.state == TabState::Active {
                if let Some(wv) = &tab.webview {
                    set_webview_memory_low(wv, false);
                }
            }
        }
    }

    fn check_auto_sleep(&mut self) {
        // Prune closed PiP windows; if none remain alive and adoption isn't pending, clear `in_pip`.
        unsafe {
            self.adopted_pip_hwnds
                .retain(|&raw| IsWindow(HWND(raw as _)).as_bool());
        }
        if self.adopted_pip_hwnds.is_empty() && self.pip_adopt_ticks == 0 {
            for t in &mut self.tabs {
                t.in_pip = false;
            }
        }

        let (soft_secs, hard_secs) = {
            let cfg = self.config.borrow();
            if cfg.low_ram_mode {
                (60u64, 300u64)
            } else {
                (cfg.soft_sleep_secs, cfg.hard_discard_secs)
            }
        };
        let now = Instant::now();
        let mut purged_any = false;
        for i in 0..self.tabs.len() {
            if i == self.active_tab || self.tabs[i].is_playing_audio || self.tabs[i].in_pip {
                continue;
            }
            let idle = now.duration_since(self.tabs[i].last_active).as_secs();
            if idle >= hard_secs && self.tabs[i].state != TabState::HardDiscarded {
                self.hard_discard_tab(i);
                purged_any = true;
            } else if idle >= soft_secs && self.tabs[i].state == TabState::Active {
                self.soft_sleep_tab(i);
                purged_any = true;
            } else if idle >= 45 && self.tabs[i].state == TabState::Active && !self.tabs[i].mem_purged
            {
                if let Some(wv) = &self.tabs[i].webview {
                    purge_webview_memory(wv);
                }
                self.tabs[i].mem_purged = true;
                purged_any = true;
            }
        }
        if purged_any {
            let has_media = self.tabs.iter().any(|t| t.is_playing_audio || t.in_pip);
            trim_idle_working_sets(
                self.webview_browser_pid.load(Ordering::Relaxed),
                has_media,
            );
        }
    }

    fn enforce_ram_ceiling(&mut self) {
        let (low_ram, ceiling) = {
            let cfg = self.config.borrow();
            (cfg.low_ram_mode, cfg.ram_ceiling_mb as f64)
        };
        if !low_ram || self.ram_stats.total_mb() <= ceiling {
            return;
        }
        // Find oldest active background tab -> soft sleep; if none active, hard discard oldest soft-slept
        let oldest_active = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(i, t)| {
                *i != self.active_tab
                    && t.state == TabState::Active
                    && !t.is_playing_audio
                    && !t.in_pip
            })
            .min_by_key(|(_, t)| t.last_active)
            .map(|(i, _)| i);
        if let Some(idx) = oldest_active {
            self.soft_sleep_tab(idx);
            return;
        }
        let oldest_slept = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(i, t)| {
                *i != self.active_tab
                    && t.state == TabState::SoftSlept
                    && !t.is_playing_audio
                    && !t.in_pip
            })
            .min_by_key(|(_, t)| t.last_active)
            .map(|(i, _)| i);
        if let Some(idx) = oldest_slept {
            self.hard_discard_tab(idx);
        }
    }

    fn navigate_active(&mut self, raw_input: &str) {
        self.hide_popups();
        let url = self.config.borrow().resolve_omnibox_input(raw_input);
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            tab.url = url.clone();
            if url == "lite://settings" {
                tab.title = "Settings".to_string();
                tab.set_favicon(None);
            } else if url == "lite://history" {
                tab.title = "History".to_string();
                tab.set_favicon(None);
            } else if url == "lite://downloads" {
                tab.title = "Downloads".to_string();
                tab.set_favicon(None);
            } else if url == "lite://passwords" {
                tab.title = "Passwords".to_string();
                tab.set_favicon(None);
            } else if url == "lite://newtab" {
                tab.title = "New Tab".to_string();
                tab.set_favicon(None);
            } else {
                tab.set_favicon(None);
            }
            if let Some(wv) = &tab.webview {
                navigate_or_internal(
                    wv,
                    &url,
                    &mut self.config.borrow_mut(),
                    &self.adblock.borrow(),
                    &self.vault.borrow(),
                );
            }
        }
        self.sync_omnibox_from_active_tab();
        self.focus_active_webview();
        self.repaint();
    }

    fn focus_omnibox(&self) {
        unsafe {
            let _ = SetFocus(self.omnibox);
            SendMessageW(self.omnibox, EM_SETSEL, WPARAM(0), LPARAM(-1isize));
        }
    }

    fn focus_active_webview(&self) {
        if let Some(tab) = self.tabs.get(self.active_tab) {
            if let Some(ctrl) = &tab.controller {
                unsafe {
                    let _ = ctrl.MoveFocus(
                        webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC,
                    );
                }
            }
        }
    }

    fn sync_omnibox_from_active_tab(&mut self) {
        let text = self
            .tabs
            .get(self.active_tab)
            .map(|t| {
                if t.url == "lite://newtab" {
                    ""
                } else {
                    t.url.as_str()
                }
            })
            .unwrap_or("");
        let h = HSTRING::from(text);
        self.suppress_omnibox_change = true;
        unsafe {
            let _ = SetWindowTextW(self.omnibox, &h);
        }
        self.suppress_omnibox_change = false;
    }

    fn toggle_dark_mode_current_site(&mut self) {
        let Some(tab) = self.tabs.get(self.active_tab) else {
            return;
        };
        if tab.url.starts_with("lite://") {
            return;
        }
        let domain = extract_domain(&tab.url);
        let enabled = self.config.borrow_mut().toggle_dark_mode_for_domain(&domain);
        if let Some(wv) = &tab.webview {
            apply_dark_mode_live(wv, enabled);
        }
        self.set_toast(format!("Dark {}", if enabled { "ON" } else { "OFF" }));
    }

    fn sync_all_tab_adblock_filters(&self) {
        let cfg = self.config.borrow();
        for tab in &self.tabs {
            if let Some(wv) = &tab.webview {
                let dom = extract_domain(&tab.url);
                sync_adblock_resource_filters(wv, cfg.is_adblock_enabled_for_domain(&dom));
            }
        }
    }

    fn toggle_adblock_current_site(&mut self) {
        let domain = self
            .tabs
            .get(self.active_tab)
            .map(|t| {
                if t.url.starts_with("lite://") {
                    String::new()
                } else {
                    extract_domain(&t.url)
                }
            })
            .unwrap_or_default();

        if domain.is_empty() {
            self.toggle_adblock_global();
            return;
        }

        let enabled = self.config.borrow_mut().toggle_adblock_for_domain(&domain);
        let global_on = self.config.borrow().adblock_enabled;
        self.adblock.borrow_mut().set_enabled(global_on);
        self.sync_all_tab_adblock_filters();
        self.set_toast(format!(
            "Adblock {} on {}",
            if enabled { "ON" } else { "OFF" },
            domain
        ));
        self.reload_or_stop();
    }

    fn toggle_adblock_global(&mut self) {
        let next = {
            let mut ab = self.adblock.borrow_mut();
            let n = !ab.is_enabled();
            ab.set_enabled(n);
            n
        };
        {
            let mut cfg = self.config.borrow_mut();
            cfg.adblock_enabled = next;
            cfg.save();
        }
        // Dynamically add/remove WebResourceRequested filter across all live tabs
        // so disabling adblock gives ZERO COM IPC overhead on network requests!
        self.sync_all_tab_adblock_filters();
        self.set_toast(format!("Global Adblock {}", if next { "ON" } else { "OFF" }));
        self.reload_or_stop();
    }

    fn toggle_reader_active(&mut self) {
        if let Some(tab) = self.tabs.get(self.active_tab) {
            if !tab.url.starts_with("lite://") {
                if let Some(wv) = &tab.webview {
                    toggle_reader_mode(wv);
                }
            }
        }
    }

    fn toggle_mute_tab(&mut self, idx: usize) {
        if let Some(tab) = self.tabs.get_mut(idx) {
            if let Some(wv) = &tab.webview {
                tab.is_muted = toggle_tab_mute(wv);
                self.repaint();
            }
        }
    }

    fn adjust_zoom(&mut self, delta: Option<f64>) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            tab.zoom_factor = match delta {
                Some(d) => (tab.zoom_factor + d).clamp(0.5, 3.0),
                None => 1.0,
            };
            if let Some(ctrl) = &tab.controller {
                unsafe {
                    let _ = ctrl.SetZoomFactor(tab.zoom_factor);
                }
            }
            let pct = (tab.zoom_factor * 100.0).round() as i32;
            self.set_toast(format!("Zoom {}%", pct));
        }
    }

    fn trigger_find(&self, backwards: bool) {
        let query = get_window_text(self.find_edit);
        if query.is_empty() {
            return;
        }
        if let Some(tab) = self.tabs.get(self.active_tab) {
            if let Some(wv) = &tab.webview {
                if let Ok(q_json) = serde_json::to_string(&query) {
                    let js = format!(
                        "window.find({}, false, {}, true, false, false, false);",
                        q_json,
                        if backwards { "true" } else { "false" }
                    );
                    let h = HSTRING::from(js);
                    unsafe {
                        let _ = wv.ExecuteScript(&h, None);
                    }
                }
            }
        }
    }

    fn toggle_find_bar(&mut self, show: bool) {
        self.find_visible = show;
        unsafe {
            let _ = ShowWindow(self.find_edit, if show { SW_SHOW } else { SW_HIDE });
        }
        self.update_layout();
        if show {
            unsafe {
                let _ = SetFocus(self.find_edit);
                SendMessageW(self.find_edit, EM_SETSEL, WPARAM(0), LPARAM(-1isize));
            }
        } else {
            self.focus_active_webview();
        }
        self.repaint();
    }

    fn update_adblock_lists(&mut self) {
        if self.adblock.borrow().is_updating() {
            self.set_toast("Updating filters...");
            return;
        }
        self.set_toast("Downloading adblock lists...");
        let hwnd_raw = self.hwnd.0 as isize;
        self.adblock.borrow().spawn_update_lists(move |res| {
            let ok = if res.is_ok() { 1usize } else { 0usize };
            let count = res.unwrap_or(0);
            unsafe {
                let _ = PostMessageW(
                    HWND(hwnd_raw as _),
                    WM_APP_ADBLOCK_UPDATED,
                    WPARAM(ok),
                    LPARAM(count as isize),
                );
            }
        });
    }

    fn handle_web_message(&mut self, tab_id: u64, source_url: &str, raw_json: &str) {
        let Ok(val) = serde_json::from_str::<serde_json::Value>(raw_json) else {
            return;
        };
        let Some(msg_type) = val.get("type").and_then(|v| v.as_str()) else {
            return;
        };
        let tab_idx = self.tabs.iter().position(|t| t.id == tab_id);
        let (tab_url, tab_private) = tab_idx
            .and_then(|i| self.tabs.get(i))
            .map(|t| (t.url.as_str(), t.is_private))
            .unwrap_or(("", false));

        // STRICT ORIGIN LOCKDOWN:
        // Only internal `lite://` pages (rendered via NavigateToString -> source "about:blank")
        // may invoke privileged browser settings/importer/navigation messages!
        let is_internal_origin = tab_url.starts_with("lite://")
            && (source_url.is_empty() || source_url == "about:blank");

        if msg_type == "save_captured_password" {
            // Only accept login capture from HTTPS top-level origins on non-private tabs, with explicit confirmation
            if tab_private || !source_url.starts_with("https://") {
                return;
            }
            let url = val.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let title = val.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let username = val.get("username").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let password = val.get("password").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if url.starts_with("https://") && !password.is_empty() {
                let dom = extract_domain(&url);
                self.pending_password = Some(PendingPassword {
                    domain: if dom.is_empty() { url.clone() } else { dom },
                    title,
                    url,
                    username,
                    password,
                });
                self.update_layout();
                self.repaint();
            }
            return;
        }

        if !is_internal_origin {
            return;
        }

        match msg_type {
            "navigate" => {
                if let Some(target) = val.get("value").and_then(|v| v.as_str()) {
                    if let Some(idx) = tab_idx {
                        self.active_tab = idx;
                    }
                    self.navigate_active(target);
                }
            }
            "open_new_tab" => {
                if let Some(url) = val.get("url").and_then(|v| v.as_str()) {
                    self.open_new_tab(Some(url.to_string()), false);
                }
            }
            "delete_history_entry" => {
                if let Some(url) = val.get("url").and_then(|v| v.as_str()) {
                    {
                        let mut cfg = self.config.borrow_mut();
                        cfg.history.retain(|h| h.url != url);
                        cfg.save();
                    }
                    if let Some(idx) = tab_idx {
                        self.refresh_internal_tab(idx);
                    }
                }
            }
            "pin_site" => {
                let title = val.get("title").and_then(|v| v.as_str()).unwrap_or("");
                let url = val.get("url").and_then(|v| v.as_str()).unwrap_or("");
                if !url.is_empty() {
                    self.config.borrow_mut().pin_site(title, url);
                    if let Some(idx) = tab_idx {
                        self.refresh_internal_tab(idx);
                    }
                }
            }
            "remove_top_site" => {
                if let Some(url) = val.get("url").and_then(|v| v.as_str()) {
                    self.config.borrow_mut().remove_top_site(url);
                    if let Some(idx) = tab_idx {
                        self.refresh_internal_tab(idx);
                    }
                }
            }
            "set_search_engine" => {
                if let Some(idx) = val.get("index").and_then(|v| v.as_u64()) {
                    let mut cfg = self.config.borrow_mut();
                    if (idx as usize) < cfg.search_engines.len() {
                        cfg.selected_search_engine = idx as usize;
                        cfg.save();
                    }
                }
                self.repaint();
            }
            "add_search_engine" => {
                let name = val.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let short = val.get("short_label").and_then(|v| v.as_str()).unwrap_or("");
                let tpl = val.get("url_template").and_then(|v| v.as_str()).unwrap_or("");
                self.config.borrow_mut().add_search_engine(name, short, tpl);
                if let Some(idx) = tab_idx {
                    self.refresh_internal_tab(idx);
                }
                self.repaint();
            }
            "set_home_url" => {
                if let Some(url) = val.get("url").and_then(|v| v.as_str()) {
                    let mut cfg = self.config.borrow_mut();
                    cfg.home_url = if url.trim().is_empty() {
                        "lite://newtab".to_string()
                    } else {
                        url.trim().to_string()
                    };
                    cfg.save();
                }
                self.set_toast("Saved start page");
            }
            "set_bookmarks_bar" => {
                if let Some(en) = val.get("enabled").and_then(|v| v.as_bool()) {
                    {
                        let mut cfg = self.config.borrow_mut();
                        cfg.show_bookmarks_bar = en;
                        cfg.save();
                    }
                    self.update_layout();
                    self.repaint();
                }
            }
            "set_restore_session" => {
                if let Some(en) = val.get("enabled").and_then(|v| v.as_bool()) {
                    let mut cfg = self.config.borrow_mut();
                    cfg.restore_session = en;
                    cfg.save();
                }
            }
            "set_https_only" => {
                if let Some(en) = val.get("enabled").and_then(|v| v.as_bool()) {
                    let mut cfg = self.config.borrow_mut();
                    cfg.https_only_mode = en;
                    cfg.save();
                }
            }
            "set_malware_protection" => {
                if let Some(en) = val.get("enabled").and_then(|v| v.as_bool()) {
                    self.adblock.borrow_mut().set_malware_enabled(en);
                    let mut cfg = self.config.borrow_mut();
                    cfg.malware_protection = en;
                    cfg.save();
                }
            }
            "set_strip_tracking" => {
                if let Some(en) = val.get("enabled").and_then(|v| v.as_bool()) {
                    let mut cfg = self.config.borrow_mut();
                    cfg.strip_tracking_params = en;
                    cfg.save();
                }
            }
            "clear_permissions" => {
                {
                    let mut cfg = self.config.borrow_mut();
                    cfg.site_permissions.clear();
                    cfg.save();
                }
                self.set_toast("Permissions reset");
                if let Some(idx) = tab_idx {
                    self.refresh_internal_tab(idx);
                }
            }
            "register_default_browser" => {
                register_windows_default_browser();
                self.set_toast("Registered — pick LiteBrowser RS");
            }
            "set_low_ram_mode" => {
                if let Some(en) = val.get("enabled").and_then(|v| v.as_bool()) {
                    {
                        let mut cfg = self.config.borrow_mut();
                        cfg.low_ram_mode = en;
                        cfg.save();
                    }
                    self.set_toast(format!("Low-RAM {}", if en { "ON" } else { "OFF" }));
                }
            }
            "set_ram_ceiling" => {
                if let Some(mb) = val.get("mb").and_then(|v| v.as_u64()) {
                    let mut cfg = self.config.borrow_mut();
                    cfg.ram_ceiling_mb = mb.clamp(150, 4096);
                    cfg.save();
                }
            }
            "set_dark_default" => {
                if let Some(en) = val.get("enabled").and_then(|v| v.as_bool()) {
                    let mut cfg = self.config.borrow_mut();
                    cfg.dark_mode_default_on = en;
                    cfg.save();
                }
                self.repaint();
            }
            "remove_dark_exception" => {
                if let Some(domain) = val.get("domain").and_then(|v| v.as_str()) {
                    {
                        let mut cfg = self.config.borrow_mut();
                        cfg.dark_mode_disabled_domains.remove(domain);
                        cfg.save();
                    }
                    if let Some(idx) = tab_idx {
                        self.refresh_internal_tab(idx);
                    }
                }
            }
            "set_adblock" => {
                if let Some(en) = val.get("enabled").and_then(|v| v.as_bool()) {
                    self.adblock.borrow_mut().set_enabled(en);
                    {
                        let mut cfg = self.config.borrow_mut();
                        cfg.adblock_enabled = en;
                        cfg.save();
                    }
                    self.sync_all_tab_adblock_filters();
                    self.repaint();
                }
            }
            "update_adblock" => self.update_adblock_lists(),
            "set_sleep_timeouts" => {
                let soft = val.get("soft_mins").and_then(|v| v.as_u64()).unwrap_or(5).max(1);
                let hard = val
                    .get("hard_mins")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(20)
                    .max(soft + 1);
                {
                    let mut cfg = self.config.borrow_mut();
                    cfg.soft_sleep_secs = soft * 60;
                    cfg.hard_discard_secs = hard * 60;
                    cfg.save();
                }
                self.set_toast(format!("Sleep: {}m / {}m", soft, hard));
            }
            "clear_history" => {
                {
                    let mut cfg = self.config.borrow_mut();
                    cfg.history.clear();
                    cfg.save();
                }
                if let Some(idx) = self.tabs.iter().position(|t| t.url == "lite://history") {
                    self.refresh_internal_tab(idx);
                }
                self.set_toast("History cleared");
            }
            "open_download_file" => {
                if let Some(path) = val.get("path").and_then(|v| v.as_str()) {
                    if !path.is_empty() && std::path::Path::new(path).exists() {
                        let _ = std::process::Command::new("cmd")
                            .args(["/C", "start", "", path])
                            .spawn();
                    } else {
                        self.set_toast("File not found");
                    }
                }
            }
            "show_download_folder" => {
                if let Some(path) = val.get("path").and_then(|v| v.as_str()) {
                    if !path.is_empty() {
                        let arg = format!("/select,\"{}\"", path);
                        let _ = std::process::Command::new("explorer.exe").arg(arg).spawn();
                    }
                }
            }
            "cancel_download" => {
                if let Some(id) = val.get("id").and_then(|v| v.as_u64()) {
                    self.cancel_download_by_id(id);
                }
            }
            "delete_download_entry" => {
                if let Some(id) = val.get("id").and_then(|v| v.as_u64()) {
                    let _ = cancel_active_download(id);
                    {
                        let mut cfg = self.config.borrow_mut();
                        cfg.downloads.retain(|d| d.id != id);
                        cfg.save();
                    }
                    self.exec_on_downloads_tabs(&format!(
                        "if(window.__removeDownload){{window.__removeDownload({});}}",
                        id
                    ));
                }
            }
            "clear_downloads" => {
                {
                    let mut cfg = self.config.borrow_mut();
                    cfg.downloads.retain(|d| d.state == "downloading");
                    cfg.save();
                }
                self.exec_on_downloads_tabs(
                    "if(window.__clearDownloads){window.__clearDownloads();}",
                );
            }
            "import_browser" => {
                let bid = val.get("browser_id").and_then(|v| v.as_str()).unwrap_or("");
                let do_bm = val.get("bookmarks").and_then(|v| v.as_bool()).unwrap_or(true);
                let do_hist = val.get("history").and_then(|v| v.as_bool()).unwrap_or(true);
                if let Some(browser) = detect_installed_browsers().into_iter().find(|b| b.id == bid)
                {
                    let mut bm_added = 0usize;
                    let mut hist_added = 0usize;
                    if do_bm {
                        let bms = import_browser_bookmarks(&browser);
                        bm_added = self.config.borrow_mut().merge_bookmarks(bms);
                    }
                    if do_hist {
                        let hist = import_browser_history(&browser, 250);
                        hist_added = self.config.borrow_mut().merge_history(hist);
                    }
                    self.set_toast(format!(
                        "Imported {} bookmarks, {} history",
                        bm_added, hist_added
                    ));
                    self.repaint();
                }
            }
            "import_bookmarks_html_file" => {
                if let Some(path) = pick_open_file(
                    self.hwnd,
                    "Import Bookmarks HTML",
                    &[
                        ("HTML Bookmarks (*.html;*.htm)", "*.html;*.htm"),
                        ("All Files (*.*)", "*.*"),
                    ],
                ) {
                    if let Ok(raw) = std::fs::read_to_string(&path) {
                        let bms = import_html_bookmarks(&raw);
                        let added = self.config.borrow_mut().merge_bookmarks(bms);
                        self.set_toast(format!("Imported {} bookmarks", added));
                    }
                }
            }
            "import_passwords_csv_file" => {
                if let Some(path) = pick_open_file(
                    self.hwnd,
                    "Import Passwords CSV",
                    &[("CSV Files (*.csv)", "*.csv"), ("All Files (*.*)", "*.*")],
                ) {
                    if let Ok(raw) = std::fs::read_to_string(&path) {
                        let pws = import_passwords_csv(&raw);
                        let added = self.vault.borrow_mut().merge(pws);
                        self.set_toast(format!("Encrypted {} passwords", added));
                        if let Some(idx) = tab_idx {
                            self.refresh_internal_tab(idx);
                        }
                    }
                }
            }
            "open_passwords_tab" => {
                self.open_passwords_tab();
            }
            "set_auto_updates" => {
                if let Some(en) = val.get("enabled").and_then(|v| v.as_bool()) {
                    let mut cfg = self.config.borrow_mut();
                    cfg.auto_check_updates = en;
                    cfg.save();
                }
            }
            "check_for_updates" => {
                self.set_toast("Checking for updates...");
                spawn_update_check(
                    self.hwnd.0 as isize,
                    WM_APP_UPDATE_STATE,
                    Arc::clone(&self.update_shared),
                    0,
                    true,
                );
            }
            "reveal_password" => {
                if let Some(idx_pw) = val.get("index").and_then(|v| v.as_u64()) {
                    self.request_vault_action(PendingVaultAction::Reveal {
                        tab_id,
                        index: idx_pw as usize,
                    });
                }
            }
            "copy_password" => {
                if let Some(idx_pw) = val.get("index").and_then(|v| v.as_u64()) {
                    self.request_vault_action(PendingVaultAction::Copy {
                        tab_id,
                        index: idx_pw as usize,
                    });
                }
            }
            "lock_vault" => {
                self.lock_vault(true);
            }
            "add_password" => {
                let url = val.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let username = val
                    .get("username")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let password = val
                    .get("password")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let name = extract_domain(&url);
                self.vault
                    .borrow_mut()
                    .add_or_update(name, url, username, password);
                self.set_toast("Saved to DPAPI vault");
                for i in 0..self.tabs.len() {
                    if self.tabs[i].url == "lite://passwords" || self.tabs[i].url == "lite://settings" {
                        self.refresh_internal_tab(i);
                    }
                }
            }
            "delete_password" => {
                if let Some(idx_del) = val.get("index").and_then(|v| v.as_u64()) {
                    self.vault.borrow_mut().delete(idx_del as usize);
                    for i in 0..self.tabs.len() {
                        if self.tabs[i].url == "lite://passwords" || self.tabs[i].url == "lite://settings" {
                            self.refresh_internal_tab(i);
                        }
                    }
                }
            }
            "import_cookies_text" => {
                let text = val.get("text").and_then(|v| v.as_str()).unwrap_or("");
                let cookies = parse_netscape_cookies(text);
                let count = self
                    .tabs
                    .get(self.active_tab)
                    .and_then(|t| t.webview.as_ref())
                    .map(|wv| import_netscape_cookies(wv, &cookies))
                    .unwrap_or(0);
                self.set_toast(format!("Imported {} cookies", count));
            }
            "import_cookies_file" => {
                if let Some(path) = pick_open_file(
                    self.hwnd,
                    "Import Netscape cookies.txt",
                    &[("Cookies Files (*.txt)", "*.txt"), ("All Files (*.*)", "*.*")],
                ) {
                    if let Ok(raw) = std::fs::read_to_string(&path) {
                        let cookies = parse_netscape_cookies(&raw);
                        let count = self
                            .tabs
                            .get(self.active_tab)
                            .and_then(|t| t.webview.as_ref())
                            .map(|wv| import_netscape_cookies(wv, &cookies))
                            .unwrap_or(0);
                        self.set_toast(format!("Imported {} cookies", count));
                    }
                }
            }
            _ => {}
        }
    }

    fn process_webview_events(&mut self) {
        let mut mine = Vec::new();
        let mut others = Vec::new();
        {
            let mut q = self.events.borrow_mut();
            for ev in q.drain(..) {
                let tid = ev.tab_id();
                if self.tabs.iter().any(|t| t.id == tid)
                    || matches!(ev, WebViewEvent::DownloadUpdated { .. })
                {
                    mine.push(ev);
                } else {
                    others.push(ev);
                }
            }
            *q = others;
        }
        let mut need_repaint = false;

        for ev in mine {
            match ev {
                WebViewEvent::ControllerReady {
                    tab_id,
                    controller,
                    webview,
                } => {
                    let mut bp_id: u32 = 0;
                    unsafe {
                        let _ = webview.BrowserProcessId(&mut bp_id);
                    }
                    if bp_id != 0 {
                        self.webview_browser_pid.store(bp_id, Ordering::Relaxed);
                    }
                    let bounds = self.content_rect();
                    if let Some((idx, tab)) =
                        self.tabs.iter_mut().enumerate().find(|(_, t)| t.id == tab_id)
                    {
                        let is_active = idx == self.active_tab;
                        if is_active {
                            show_webview(&controller, bounds, false);
                        } else {
                            unsafe {
                                let _ = controller.SetBounds(bounds);
                                let _ = controller.SetIsVisible(false);
                            }
                        }
                        tab.controller = Some(controller);
                        tab.webview = Some(webview);
                        need_repaint = true;
                    }
                }
                WebViewEvent::TitleChanged { tab_id, title } => {
                    if let Some((idx, tab)) =
                        self.tabs.iter_mut().enumerate().find(|(_, t)| t.id == tab_id)
                    {
                        if !title.is_empty() && title != "about:blank" {
                            tab.title = title;
                            if idx == self.active_tab {
                                self.update_window_title();
                            }
                            need_repaint = true;
                        }
                    }
                }
                WebViewEvent::UrlChanged { tab_id, url } => {
                    if let Some((idx, tab)) =
                        self.tabs.iter_mut().enumerate().find(|(_, t)| t.id == tab_id)
                    {
                        tab.url = url;
                        if idx == self.active_tab {
                            self.sync_omnibox_from_active_tab();
                        }
                        need_repaint = true;
                    }
                }
                WebViewEvent::NavigationStarting { tab_id, url } => {
                    if let Some((idx, tab)) =
                        self.tabs.iter_mut().enumerate().find(|(_, t)| t.id == tab_id)
                    {
                        tab.is_loading = true;
                        tab.url = url;
                        tab.blocked_count = 0;
                        if idx == self.active_tab {
                            self.sync_omnibox_from_active_tab();
                        }
                        need_repaint = true;
                    }
                }
                WebViewEvent::NavigationCompleted {
                    tab_id,
                    can_back,
                    can_forward,
                    url,
                } => {
                    let mut history_item = None;
                    if let Some((idx, tab)) =
                        self.tabs.iter_mut().enumerate().find(|(_, t)| t.id == tab_id)
                    {
                        tab.is_loading = false;
                        tab.can_go_back = can_back;
                        tab.can_go_forward = can_forward;
                        if !url.is_empty() {
                            tab.url = url;
                            if !tab.is_private {
                                history_item = Some((tab.title.clone(), tab.url.clone()));
                            }
                        }
                        if idx == self.active_tab {
                            self.sync_omnibox_from_active_tab();
                            self.update_window_title();
                        }
                        need_repaint = true;
                    }
                    if let Some((title, url)) = history_item {
                        self.config.borrow_mut().record_history(&title, &url);
                    }
                }
                WebViewEvent::ResourceBlocked { tab_id } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.blocked_count += 1;
                        need_repaint = true;
                    }
                }
                WebViewEvent::AudioStateChanged {
                    tab_id,
                    playing,
                    muted,
                } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.is_playing_audio = playing;
                        tab.is_muted = muted;
                        if playing {
                            if let Some(wv) = &tab.webview {
                                set_webview_memory_low(wv, false);
                            }
                        }
                        need_repaint = true;
                    }
                    if playing {
                        self.schedule_pip_adoption();
                    }
                }
                WebViewEvent::PipStateChanged { tab_id, active } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.in_pip = active;
                        if active {
                            tab.mem_purged = false;
                            if let Some(wv) = &tab.webview {
                                set_webview_memory_low(wv, false);
                            }
                        }
                    }
                    if active {
                        self.schedule_pip_adoption();
                    }
                }
                WebViewEvent::FaviconReady {
                    tab_id,
                    hbitmap_raw,
                } => {
                    let hbmp = HBITMAP(hbitmap_raw as _);
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.set_favicon(Some(hbmp));
                        need_repaint = true;
                    } else {
                        unsafe {
                            let _ = DeleteObject(hbmp);
                        }
                    }
                }
                WebViewEvent::DownloadUpdated {
                    tab_id: _,
                    id,
                    filename,
                    path,
                    url,
                    total_bytes,
                    received_bytes,
                    state,
                } => {
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    let effective_state = if state == "downloading"
                        && total_bytes > 0
                        && received_bytes >= total_bytes
                    {
                        "completed".to_string()
                    } else {
                        state
                    };
                    let mut is_new = false;
                    let mut became_completed = false;
                    let snapshot = {
                        let mut cfg = self.config.borrow_mut();
                        if let Some(existing) = cfg.downloads.iter_mut().find(|d| d.id == id) {
                            existing.total_bytes = total_bytes;
                            existing.received_bytes = received_bytes;
                            // Never downgrade an already-completed download back to "downloading"
                            if existing.state != "completed" {
                                if effective_state == "completed" {
                                    became_completed = true;
                                }
                                existing.state = effective_state.clone();
                            }
                            let snap = existing.clone();
                            if became_completed || effective_state != "downloading" {
                                cfg.save();
                            }
                            snap
                        } else {
                            is_new = true;
                            if effective_state == "completed" {
                                became_completed = true;
                            }
                            let rec = DownloadRecord {
                                id,
                                filename: filename.clone(),
                                path,
                                url,
                                total_bytes,
                                received_bytes,
                                state: effective_state.clone(),
                                timestamp: now,
                            };
                            cfg.downloads.insert(0, rec.clone());
                            if cfg.downloads.len() > 100 {
                                cfg.downloads.truncate(100);
                            }
                            cfg.save();
                            rec
                        }
                    };
                    if became_completed {
                        self.download_unread_dot = true;
                        self.download_shake_start = Some(Instant::now());
                        unsafe {
                            let _ = SetTimer(self.hwnd, TIMER_DL_SHAKE, 16, None);
                        }
                        self.show_or_update_download_popup(id, true, Some(6000));
                    } else if is_new {
                        self.show_or_update_download_popup(id, true, None);
                    } else if effective_state == "interrupted" {
                        self.show_or_update_download_popup(id, true, Some(3000));
                    } else if unsafe { IsWindowVisible(self.download_popup).as_bool() }
                        && self.download_popup_id == Some(id)
                    {
                        self.show_or_update_download_popup(id, false, None);
                    }
                    self.push_download_update_to_tabs(&snapshot);
                    need_repaint = true;
                }
                WebViewEvent::DownloadConfirmRequested {
                    tab_id,
                    site,
                    filename,
                    path,
                    args,
                    deferral,
                } => {
                    // Cancel any previous unanswered prompt cleanly before showing the new one
                    if let Some(old) = self.pending_download.take() {
                        unsafe {
                            let _ = old.args.SetCancel(true);
                            let _ = old.deferral.Complete();
                        }
                    }
                    self.pending_download = Some(PendingDownload {
                        tab_id,
                        site,
                        filename,
                        path,
                        args,
                        deferral,
                    });
                    self.update_layout();
                    need_repaint = true;
                }
                WebViewEvent::PermissionConfirmRequested {
                    tab_id: _,
                    site,
                    domain,
                    kind_name,
                    is_private,
                    args,
                    deferral,
                } => {
                    if let Some(old) = self.pending_permission.take() {
                        unsafe {
                            let _ = old.args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
                            let _ = old.deferral.Complete();
                        }
                    }
                    self.pending_permission = Some(PendingPermission {
                        site,
                        domain,
                        kind_name,
                        is_private,
                        args,
                        deferral,
                    });
                    self.update_layout();
                    need_repaint = true;
                }
                WebViewEvent::OpenNewTab { tab_id: _, url } => {
                    self.open_new_tab(Some(url), false);
                    need_repaint = true;
                }
                WebViewEvent::WebMessage {
                    tab_id,
                    source_url,
                    json,
                } => {
                    self.handle_web_message(tab_id, &source_url, &json);
                    need_repaint = true;
                }
            }
        }

        if need_repaint {
            self.repaint();
        }
    }

    fn update_window_title(&self) {
        let tab_title = self
            .tabs
            .get(self.active_tab)
            .map(|t| t.title.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("LiteBrowser");
        let title = format!("{} - LiteBrowser RS", tab_title);
        let h = HSTRING::from(title);
        unsafe {
            let _ = SetWindowTextW(self.hwnd, &h);
        }
    }

    fn nav_right_metrics(&self, w: i32) -> (i32, i32) {
        let pad = self.scale(8);
        let btn_sq = self.nav_control_height();
        let gap = self.scale(4);
        let se_w = self.scale(48);

        let left_end = pad + btn_sq * 3 + gap * 3 + se_w + gap;
        // Right controls: [Reader] [Dark] [Ad] [Star] [Downloads] [Menu], all btn_sq × btn_sq
        let right_total = btn_sq * 6 + gap * 5 + pad;
        let right_start = (w - right_total - gap).max(left_end + self.scale(100));
        (left_end, right_start)
    }

    fn update_layout(&mut self) {
        let mut rc = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut rc);
        }
        let w = (rc.right - rc.left).max(400);
        let nav_top = self.tab_bar_height();
        let nav_h = self.nav_bar_height();
        let vertical = self.config.borrow().vertical_tabs;
        let sb_w = self.sidebar_width();

        if vertical {
            // Omnibox lives inside Row 2 of the left vertical sidebar
            let pad = self.scale(8);
            let omni_box_y = nav_top + self.scale(38);
            let omni_box_h = self.scale(28);
            let omni_h = self.scale(18);
            let se_w = self.scale(34);
            let omni_x = pad + se_w + self.scale(26);
            let omni_w = (sb_w - pad - omni_x - self.scale(6)).max(48);
            unsafe {
                let _ = MoveWindow(
                    self.omnibox,
                    omni_x,
                    omni_box_y + (omni_box_h - omni_h) / 2,
                    omni_w,
                    omni_h,
                    true,
                );
            }
        } else {
            let (left_end, right_start) = self.nav_right_metrics(w);
            let omni_w = (right_start - left_end).max(self.scale(100));
            let omni_h = self.scale(18);
            let omni_y = nav_top + (nav_h - omni_h) / 2;

            unsafe {
                let _ = MoveWindow(
                    self.omnibox,
                    left_end + self.scale(28),
                    omni_y,
                    (omni_w - self.scale(36)).max(60),
                    omni_h,
                    true,
                );
            }
        }

        if self.find_visible {
            let find_top = nav_top + nav_h + self.bookmarks_bar_height() + self.banner_height();
            let fh = self.find_bar_height();
            let eh = self.scale(18);
            unsafe {
                let _ = MoveWindow(
                    self.find_edit,
                    sb_w + self.scale(56),
                    find_top + (fh - eh) / 2,
                    self.scale(240),
                    eh,
                    true,
                );
            }
        }

        let content = self.content_rect();
        if let Some(tab) = self.tabs.get(self.active_tab) {
            if let Some(ctrl) = &tab.controller {
                unsafe {
                    let _ = ctrl.SetBounds(content);
                    let _ = ctrl.NotifyParentWindowPositionChanged();
                }
            }
        }
    }

    fn notify_webview_moved(&self) {
        self.hide_popups();
        if let Some(tab) = self.tabs.get(self.active_tab) {
            if let Some(ctrl) = &tab.controller {
                unsafe {
                    let _ = ctrl.NotifyParentWindowPositionChanged();
                }
            }
        }
    }

    fn handle_shortcut(&mut self, sc: usize) {
        match sc {
            SHORTCUT_NEW_TAB => self.open_new_tab(None, true),
            SHORTCUT_NEW_PRIVATE_TAB => self.open_new_private_tab(),
            SHORTCUT_CLOSE_TAB => {
                let idx = self.active_tab;
                self.close_tab(idx);
            }
            SHORTCUT_FOCUS_OMNIBOX => self.focus_omnibox(),
            SHORTCUT_REOPEN_TAB => self.reopen_closed_tab(),
            SHORTCUT_NEXT_TAB => {
                if !self.tabs.is_empty() {
                    let next = (self.active_tab + 1) % self.tabs.len();
                    self.switch_to_tab(next);
                }
            }
            SHORTCUT_PREV_TAB => {
                if !self.tabs.is_empty() {
                    let prev = if self.active_tab == 0 {
                        self.tabs.len() - 1
                    } else {
                        self.active_tab - 1
                    };
                    self.switch_to_tab(prev);
                }
            }
            SHORTCUT_RELOAD => self.reload_or_stop(),
            SHORTCUT_FIND => self.toggle_find_bar(!self.find_visible),
            SHORTCUT_HISTORY => self.open_history_tab(),
            SHORTCUT_DOWNLOADS => self.open_downloads_tab(),
            SHORTCUT_ZOOM_IN => self.adjust_zoom(Some(0.1)),
            SHORTCUT_ZOOM_OUT => self.adjust_zoom(Some(-0.1)),
            SHORTCUT_ZOOM_RESET => self.adjust_zoom(None),
            SHORTCUT_BACK => self.go_back(),
            SHORTCUT_FORWARD => self.go_forward(),
            SHORTCUT_TOGGLE_BOOKMARKS => {
                {
                    let mut cfg = self.config.borrow_mut();
                    cfg.show_bookmarks_bar = !cfg.show_bookmarks_bar;
                    cfg.save();
                }
                self.update_layout();
                self.repaint();
            }
            SHORTCUT_COMMAND_PALETTE => self.open_command_palette(),
            SHORTCUT_READER_MODE => self.toggle_reader_active(),
            _ => {}
        }
    }

    fn go_back(&self) {
        if let Some(tab) = self.tabs.get(self.active_tab) {
            if let Some(wv) = &tab.webview {
                unsafe {
                    let _ = wv.GoBack();
                }
            }
        }
    }

    fn go_forward(&self) {
        if let Some(tab) = self.tabs.get(self.active_tab) {
            if let Some(wv) = &tab.webview {
                unsafe {
                    let _ = wv.GoForward();
                }
            }
        }
    }

    fn reload_or_stop(&self) {
        if let Some(tab) = self.tabs.get(self.active_tab) {
            if tab.url.starts_with("lite://") {
                self.refresh_internal_tab(self.active_tab);
                return;
            }
            if let Some(wv) = &tab.webview {
                unsafe {
                    if tab.is_loading {
                        let _ = wv.Stop();
                    } else {
                        let _ = wv.Reload();
                    }
                }
            }
        }
    }

    fn run_menu_command(&mut self, id: u32) {
        match id {
            CMD_NEW_TAB => self.open_new_tab(None, true),
            CMD_NEW_PRIVATE_TAB => self.open_new_private_tab(),
            CMD_REOPEN_TAB => self.reopen_closed_tab(),
            CMD_FIND => self.toggle_find_bar(true),
            CMD_COMMAND_PALETTE => self.open_command_palette(),
            CMD_READER_MODE => self.toggle_reader_active(),
            CMD_TOGGLE_BOOKMARKS => self.handle_shortcut(SHORTCUT_TOGGLE_BOOKMARKS),
            CMD_DOWNLOADS => self.open_downloads_tab(),
            CMD_PASSWORDS => self.open_passwords_tab(),
            CMD_SLEEP_BG => self.sleep_all_background_tabs(false),
            CMD_DISCARD_BG => self.sleep_all_background_tabs(true),
            CMD_LOW_RAM_MODE => {
                let next = {
                    let mut cfg = self.config.borrow_mut();
                    cfg.low_ram_mode = !cfg.low_ram_mode;
                    cfg.save();
                    cfg.low_ram_mode
                };
                self.set_toast(format!("Low-RAM {}", if next { "ON" } else { "OFF" }));
            }
            CMD_TOGGLE_AUTO_PIP => {
                let next = {
                    let mut cfg = self.config.borrow_mut();
                    cfg.auto_pip_on_tab_switch = !cfg.auto_pip_on_tab_switch;
                    cfg.save();
                    cfg.auto_pip_on_tab_switch
                };
                self.set_toast(format!("Auto PiP {}", if next { "ON" } else { "OFF" }));
            }
            CMD_TOGGLE_VERTICAL_TABS => self.toggle_vertical_tabs(),
            CMD_UPDATE_ADBLOCK => self.update_adblock_lists(),
            CMD_ZOOM_IN => self.adjust_zoom(Some(0.1)),
            CMD_ZOOM_OUT => self.adjust_zoom(Some(-0.1)),
            CMD_ZOOM_RESET => self.adjust_zoom(None),
            CMD_SETTINGS => self.open_settings_tab(),
            CMD_HISTORY_TAB => self.open_history_tab(),
            x if x >= CMD_HISTORY_BASE => {
                let idx = (x - CMD_HISTORY_BASE) as usize;
                let url = self.config.borrow().history.get(idx).map(|h| h.url.clone());
                if let Some(u) = url {
                    self.open_new_tab(Some(u), false);
                }
            }
            x if x >= CMD_BOOKMARK_BASE => {
                let idx = (x - CMD_BOOKMARK_BASE) as usize;
                let url = self
                    .config
                    .borrow()
                    .bookmarks
                    .get(idx)
                    .map(|b| b.url.clone());
                if let Some(u) = url {
                    self.open_new_tab(Some(u), false);
                }
            }
            _ => {}
        }
    }

    fn show_search_engine_menu(&mut self, anchor: RECT) {
        let mut entries = Vec::new();
        {
            let cfg = self.config.borrow();
            for (i, se) in cfg.search_engines.iter().enumerate() {
                entries.push(DarkMenuEntry::check_item(
                    CMD_SEARCH_ENGINE_BASE + i as u32,
                    "",
                    format!("{} ({})", se.name, se.short_label),
                    "",
                    i == cfg.selected_search_engine,
                ));
            }
        }
        let mut pt = POINT {
            x: anchor.left,
            y: anchor.bottom + self.scale(4),
        };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut pt);
        }
        self.active_menu_target = Some(HitTarget::SearchEngine);
        let cmd_id = show_dark_menu(
            self.hwnd,
            pt.x,
            pt.y,
            false,
            210,
            self.dpi,
            self.font_ui,
            self.font_small,
            self.font_icon_sm,
            entries,
        );
        self.active_menu_target = None;
        if cmd_id == 0 {
            self.last_menu_dismiss = Some((HitTarget::SearchEngine, Instant::now()));
        } else if cmd_id >= CMD_SEARCH_ENGINE_BASE {
            let idx = (cmd_id - CMD_SEARCH_ENGINE_BASE) as usize;
            let name = {
                let mut cfg = self.config.borrow_mut();
                if idx < cfg.search_engines.len() {
                    cfg.selected_search_engine = idx;
                    cfg.save();
                    Some(cfg.search_engines[idx].name.clone())
                } else {
                    None
                }
            };
            if let Some(name) = name {
                self.set_toast(format!("Search: {}", name));
                self.refresh_internal_tab(self.active_tab);
            }
        }
    }

    fn show_adblock_menu(&mut self, anchor: RECT) {
        let (enabled, rules, total_blocked) = {
            let ab = self.adblock.borrow();
            (ab.is_enabled(), ab.loaded_rule_count(), ab.total_blocked())
        };
        let tab_blocked = self
            .tabs
            .get(self.active_tab)
            .map(|t| t.blocked_count)
            .unwrap_or(0);
        let cur_domain = self
            .tabs
            .get(self.active_tab)
            .map(|t| {
                if t.url.starts_with("lite://") {
                    String::new()
                } else {
                    extract_domain(&t.url)
                }
            })
            .unwrap_or_default();

        let mut entries = Vec::new();
        if !cur_domain.is_empty() {
            let site_on = self
                .config
                .borrow()
                .is_adblock_enabled_for_domain(&cur_domain);
            entries.push(DarkMenuEntry::check_item(
                CMD_TOGGLE_ADBLOCK_SITE,
                if site_on { RI_SHIELD_CHECK } else { RI_SHIELD_OFF },
                format!("Adblock on {}", cur_domain),
                "",
                site_on,
            ));
        }
        entries.push(DarkMenuEntry::check_item(
            CMD_TOGGLE_ADBLOCK,
            if enabled { RI_SHIELD_CHECK } else { RI_SHIELD_OFF },
            format!("Global Adblock ({} / {} blocked)", tab_blocked, total_blocked),
            "",
            enabled,
        ));
        entries.push(DarkMenuEntry::Separator);
        entries.push(DarkMenuEntry::item(
            CMD_UPDATE_ADBLOCK,
            RI_REFRESH,
            format!("Update Filter Lists ({} rules)", rules),
            "",
        ));

        let mut pt = POINT {
            x: anchor.right,
            y: anchor.bottom + self.scale(4),
        };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut pt);
        }
        let cmd = show_dark_menu(
            self.hwnd,
            pt.x,
            pt.y,
            true,
            290,
            self.dpi,
            self.font_ui,
            self.font_small,
            self.font_icon_sm,
            entries,
        );
        match cmd {
            CMD_TOGGLE_ADBLOCK_SITE => self.toggle_adblock_current_site(),
            CMD_TOGGLE_ADBLOCK => self.toggle_adblock_global(),
            CMD_UPDATE_ADBLOCK => self.update_adblock_lists(),
            _ => {}
        }
    }

    fn show_main_menu(&mut self, anchor: RECT) {
        let (show_bm, low_ram, auto_pip, vertical_tabs, bm_entries, hist_entries) = {
            let cfg = self.config.borrow();
            let bm: Vec<DarkMenuEntry> = cfg
                .bookmarks
                .iter()
                .take(40)
                .enumerate()
                .map(|(i, b)| {
                    DarkMenuEntry::item(
                        CMD_BOOKMARK_BASE + i as u32,
                        RI_STAR_FILL,
                        truncate_str(&b.title, 40),
                        "",
                    )
                })
                .collect();
            let hist: Vec<DarkMenuEntry> = cfg
                .history
                .iter()
                .take(30)
                .enumerate()
                .map(|(i, h)| {
                    DarkMenuEntry::item(
                        CMD_HISTORY_BASE + i as u32,
                        RI_REFRESH,
                        truncate_str(&h.title, 42),
                        "",
                    )
                })
                .collect();
            (
                cfg.show_bookmarks_bar,
                cfg.low_ram_mode,
                cfg.auto_pip_on_tab_switch,
                cfg.vertical_tabs,
                bm,
                hist,
            )
        };

        let entries = vec![
            DarkMenuEntry::item(CMD_NEW_TAB, RI_ADD, "New Tab", "Ctrl+T"),
            DarkMenuEntry::item(
                CMD_NEW_PRIVATE_TAB,
                RI_PRIVATE,
                "New Private Tab",
                "Ctrl+Shift+N",
            ),
            DarkMenuEntry::item(
                CMD_REOPEN_TAB,
                RI_REFRESH,
                "Reopen Closed Tab",
                "Ctrl+Shift+T",
            ),
            DarkMenuEntry::item(CMD_COMMAND_PALETTE, RI_MENU, "Command Palette", "Ctrl+K"),
            DarkMenuEntry::item(CMD_READER_MODE, RI_BOOK_OPEN, "Reader Mode", "Ctrl+Alt+R"),
            DarkMenuEntry::item(CMD_FIND, "", "Find in Page", "Ctrl+F"),
            DarkMenuEntry::Separator,
            DarkMenuEntry::check_item(
                CMD_TOGGLE_BOOKMARKS,
                RI_STAR_LINE,
                "Show Bookmarks Bar",
                "Ctrl+Shift+B",
                show_bm,
            ),
            DarkMenuEntry::check_item(
                CMD_TOGGLE_VERTICAL_TABS,
                RI_MENU,
                "Vertical Tabs Sidebar",
                "",
                vertical_tabs,
            ),
            DarkMenuEntry::submenu(RI_STAR_FILL, "Bookmarks", bm_entries),
            DarkMenuEntry::item(CMD_HISTORY_TAB, RI_REFRESH, "History", "Ctrl+H"),
            DarkMenuEntry::submenu(RI_REFRESH, "Recent History", hist_entries),
            DarkMenuEntry::item(CMD_DOWNLOADS, RI_ARROW_DOWN, "Downloads", "Ctrl+J"),
            DarkMenuEntry::item(CMD_PASSWORDS, RI_LOCK, "Passwords", ""),
            DarkMenuEntry::Separator,
            DarkMenuEntry::check_item(
                CMD_TOGGLE_AUTO_PIP,
                RI_VOLUME_UP,
                "Auto Picture-in-Picture on Tab Switch",
                "",
                auto_pip,
            ),
            DarkMenuEntry::check_item(
                CMD_LOW_RAM_MODE,
                RI_MOON,
                "Aggressive Low-RAM Mode",
                "",
                low_ram,
            ),
            DarkMenuEntry::item(CMD_SLEEP_BG, RI_MOON, "Soft-Sleep Background Tabs", ""),
            DarkMenuEntry::item(
                CMD_DISCARD_BG,
                RI_CLOSE,
                "Hard-Discard Background Tabs (~0 MB)",
                "",
            ),
            DarkMenuEntry::item(
                CMD_UPDATE_ADBLOCK,
                RI_SHIELD_CHECK,
                "Update Adblock Filter Lists",
                "",
            ),
            DarkMenuEntry::Separator,
            DarkMenuEntry::item(CMD_ZOOM_IN, RI_ADD, "Zoom In", "Ctrl++"),
            DarkMenuEntry::item(CMD_ZOOM_OUT, RI_MINIMIZE, "Zoom Out", "Ctrl+-"),
            DarkMenuEntry::item(CMD_ZOOM_RESET, "", "Reset Zoom", "Ctrl+0"),
            DarkMenuEntry::Separator,
            DarkMenuEntry::item(
                CMD_SETTINGS,
                RI_LOCK,
                "Settings, Passwords & Importers",
                "",
            ),
        ];

        let mut pt = POINT {
            x: anchor.right,
            y: anchor.bottom + self.scale(4),
        };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut pt);
        }
        self.active_menu_target = Some(HitTarget::Menu);
        let cmd = show_dark_menu(
            self.hwnd,
            pt.x,
            pt.y,
            true,
            290,
            self.dpi,
            self.font_ui,
            self.font_small,
            self.font_icon_sm,
            entries,
        );
        self.active_menu_target = None;
        if cmd == 0 {
            self.last_menu_dismiss = Some((HitTarget::Menu, Instant::now()));
        } else {
            self.run_menu_command(cmd);
        }
    }

    fn show_update_notes_popup(&mut self, anchor: RECT) {
        let Some(upd) = self.update_available.clone() else {
            return;
        };
        const CMD_UPD_APPLY: u32 = 9001;
        const CMD_UPD_LATER: u32 = 9002;

        let mut entries: Vec<DarkMenuEntry> = Vec::new();
        entries.push(DarkMenuEntry::item(
            0,
            RI_REFRESH,
            format!("Update: from v{} to {}", CURRENT_VERSION, upd.version),
            "",
        ));
        entries.push(DarkMenuEntry::Separator);

        let lines = format_release_notes_lines(&upd.notes, 54);
        if lines.is_empty() {
            entries.push(DarkMenuEntry::item(
                0,
                "",
                "Bug fixes, performance & security improvements.",
                "",
            ));
        } else {
            for (icon, line) in lines {
                entries.push(DarkMenuEntry::item(0, icon, line, ""));
            }
        }

        entries.push(DarkMenuEntry::Separator);
        entries.push(DarkMenuEntry::item(
            CMD_UPD_APPLY,
            RI_ARROW_DOWN,
            format!("Update & Restart (v{} -> {})", CURRENT_VERSION, upd.version),
            "",
        ));
        entries.push(DarkMenuEntry::item(CMD_UPD_LATER, RI_CLOSE, "Later", ""));

        let mut pt = POINT {
            x: anchor.right,
            y: anchor.bottom + self.scale(4),
        };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut pt);
        }
        let cmd = show_dark_menu(
            self.hwnd,
            pt.x,
            pt.y,
            true,
            420,
            self.dpi,
            self.font_ui,
            self.font_small,
            self.font_icon_sm,
            entries,
        );
        if cmd == CMD_UPD_APPLY {
            if let Some(info) = self.update_available.take() {
                self.update_downloading = Some((info.version.clone(), 0));
                spawn_update_download_and_apply(
                    self.hwnd.0 as isize,
                    WM_APP_UPDATE_STATE,
                    Arc::clone(&self.update_shared),
                    info,
                );
                self.repaint();
            }
        } else if cmd == CMD_UPD_LATER {
            self.update_available = None;
            self.update_layout();
            self.repaint();
        }
    }

    fn show_downloads_popup(&mut self, anchor: RECT) {
        let mut entries = Vec::new();
        {
            let cfg = self.config.borrow();
            if cfg.downloads.is_empty() {
                entries.push(DarkMenuEntry::item(0, "", "No downloads yet", ""));
            } else {
                for (i, dl) in cfg.downloads.iter().take(10).enumerate() {
                    let status = match dl.state.as_str() {
                        "downloading" => {
                            if dl.total_bytes > 0 {
                                let pct = ((dl.received_bytes as f64 / dl.total_bytes as f64) * 100.0)
                                    .min(100.0);
                                format!("{:.0}%", pct)
                            } else {
                                "...".to_string()
                            }
                        }
                        "interrupted" => "Canceled".to_string(),
                        _ => "Done".to_string(),
                    };
                    let sc: &'static str = match dl.state.as_str() {
                        "completed" => "Open",
                        "interrupted" => "Canceled",
                        _ => "Cancel",
                    };
                    let label = format!("{} ({})", truncate_str(&dl.filename, 26), status);
                    let id = if dl.state == "completed" {
                        CMD_DL_OPEN_BASE + i as u32
                    } else if dl.state == "downloading" {
                        CMD_DL_CANCEL_BASE + i as u32
                    } else {
                        CMD_DOWNLOADS
                    };
                    entries.push(DarkMenuEntry::check_item(
                        id,
                        if dl.state == "downloading" { RI_CLOSE } else { RI_ARROW_DOWN },
                        label,
                        sc,
                        dl.state == "completed",
                    ));
                }
            }
        }
        entries.push(DarkMenuEntry::Separator);
        entries.push(DarkMenuEntry::item(
            CMD_DOWNLOADS,
            RI_ARROW_DOWN,
            "All Downloads",
            "Ctrl+J",
        ));

        let mut pt = POINT {
            x: anchor.right,
            y: anchor.bottom + self.scale(4),
        };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut pt);
        }
        self.hide_download_popup();
        self.download_unread_dot = false;
        self.repaint();
        self.active_menu_target = Some(HitTarget::Downloads);
        let cmd = show_dark_menu(
            self.hwnd,
            pt.x,
            pt.y,
            true,
            300,
            self.dpi,
            self.font_ui,
            self.font_small,
            self.font_icon_sm,
            entries,
        );
        self.active_menu_target = None;
        if cmd == 0 {
            self.last_menu_dismiss = Some((HitTarget::Downloads, Instant::now()));
        } else if cmd >= CMD_DL_CANCEL_BASE {
            let idx = (cmd - CMD_DL_CANCEL_BASE) as usize;
            let dl_id = self.config.borrow().downloads.get(idx).map(|d| d.id);
            if let Some(id) = dl_id {
                self.cancel_download_by_id(id);
            }
        } else if cmd >= CMD_DL_OPEN_BASE {
            let idx = (cmd - CMD_DL_OPEN_BASE) as usize;
            let path = self.config.borrow().downloads.get(idx).map(|d| d.path.clone());
            if let Some(p) = path {
                if !p.is_empty() && std::path::Path::new(&p).exists() {
                    let _ = std::process::Command::new("cmd")
                        .args(["/C", "start", "", &p])
                        .spawn();
                } else {
                    self.open_downloads_tab();
                }
            }
        } else {
            self.run_menu_command(cmd);
        }
    }

    fn show_tab_context_menu(&mut self, tab_idx: usize, x: i32, y: i32) {
        if tab_idx >= self.tabs.len() {
            return;
        }
        let muted = self.tabs[tab_idx].is_muted;
        let entries = vec![
            DarkMenuEntry::item(
                CMD_TAB_MUTE,
                if muted { RI_VOLUME_UP } else { RI_VOLUME_MUTE },
                if muted { "Unmute Tab" } else { "Mute Tab" },
                "",
            ),
            DarkMenuEntry::item(
                CMD_TAB_SLEEP,
                RI_MOON,
                "Soft Sleep Tab (Preserve State)",
                "",
            ),
            DarkMenuEntry::item(CMD_TAB_DISCARD, RI_CLOSE, "Hard Discard Tab (~0 MB)", ""),
            DarkMenuEntry::Separator,
            DarkMenuEntry::item(CMD_TAB_DUPLICATE, RI_ADD, "Duplicate Tab", ""),
            DarkMenuEntry::item(CMD_TAB_CLOSE, RI_CLOSE, "Close Tab", "Ctrl+W"),
            DarkMenuEntry::item(CMD_TAB_CLOSE_OTHERS, RI_CLOSE, "Close Other Tabs", ""),
        ];

        let mut pt = POINT { x, y };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut pt);
        }
        let cmd = show_dark_menu(
            self.hwnd,
            pt.x,
            pt.y,
            false,
            240,
            self.dpi,
            self.font_ui,
            self.font_small,
            self.font_icon_sm,
            entries,
        );

        match cmd {
            CMD_TAB_MUTE => self.toggle_mute_tab(tab_idx),
            CMD_TAB_SLEEP => {
                if tab_idx == self.active_tab && self.tabs.len() > 1 {
                    let next = if tab_idx == 0 { 1 } else { tab_idx - 1 };
                    self.switch_to_tab(next);
                    }
                    self.soft_sleep_tab(tab_idx);
                }
                CMD_TAB_DISCARD => {
                    if tab_idx == self.active_tab && self.tabs.len() > 1 {
                        let next = if tab_idx == 0 { 1 } else { tab_idx - 1 };
                        self.switch_to_tab(next);
                    }
                    self.hard_discard_tab(tab_idx);
                }
                CMD_TAB_DUPLICATE => {
                    let url = self.tabs[tab_idx].url.clone();
                    self.open_new_tab(Some(url), false);
                }
                CMD_TAB_CLOSE => self.close_tab(tab_idx),
                CMD_TAB_CLOSE_OTHERS => {
                    self.switch_to_tab(tab_idx);
                    for i in (0..self.tabs.len()).rev() {
                        if i != self.active_tab {
                            self.close_tab(i);
                        }
                    }
                }
                _ => {}
            }
    }

    fn hit_test(&self, x: i32, y: i32) -> (HitTarget, RECT) {
        for br in self.hit_rects.iter().rev() {
            if x >= br.rect.left && x <= br.rect.right && y >= br.rect.top && y <= br.rect.bottom {
                return (br.target, br.rect);
            }
        }
        (HitTarget::None, RECT::default())
    }

    fn on_left_click(&mut self, x: i32, y: i32) {
        self.hide_popups();
        let (target, rect) = self.hit_test(x, y);
        // Clicking a toolbar menu button while its popup is open (or right as it dismissed) closes it cleanly
        if self.active_menu_target == Some(target) {
            return;
        }
        if let Some((prev_target, ts)) = self.last_menu_dismiss.take() {
            if prev_target == target && ts.elapsed() < Duration::from_millis(280) {
                return;
            }
        }
        match target {
            HitTarget::Tab(i) => {
                self.switch_to_tab(i);
                if i < self.tabs.len() {
                    self.tab_drag = Some(TabDragState {
                        index: i,
                        start_client: POINT { x, y },
                        active: false,
                        detached: false,
                        target_window: None,
                    });
                    unsafe {
                        SetCapture(self.hwnd);
                    }
                }
            }
            HitTarget::TabClose(i) => self.close_tab(i),
            HitTarget::TabAudio(i) => self.toggle_mute_tab(i),
            HitTarget::NewTab => self.open_new_tab(None, true),
            HitTarget::WinMin => unsafe {
                let _ = ShowWindow(self.hwnd, SW_MINIMIZE);
            },
            HitTarget::WinMax => unsafe {
                if IsZoomed(self.hwnd).as_bool() {
                    let _ = ShowWindow(self.hwnd, SW_RESTORE);
                } else {
                    let _ = ShowWindow(self.hwnd, SW_MAXIMIZE);
                }
            },
            HitTarget::WinClose => unsafe {
                let _ = PostMessageW(self.hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            },
            HitTarget::Back => self.go_back(),
            HitTarget::Forward => self.go_forward(),
            HitTarget::Reload => self.reload_or_stop(),
            HitTarget::SearchEngine => self.show_search_engine_menu(rect),
            HitTarget::ReaderMode => self.toggle_reader_active(),
            HitTarget::DarkMode => self.toggle_dark_mode_current_site(),
            HitTarget::Adblock => self.toggle_adblock_current_site(),
            HitTarget::BookmarkStar => {
                if let Some(tab) = self.tabs.get(self.active_tab) {
                    if !tab.url.starts_with("lite://") {
                        let added = self
                            .config
                            .borrow_mut()
                            .toggle_bookmark(&tab.title, &tab.url);
                        self.set_toast(if added { "Bookmarked" } else { "Unbookmarked" });
                    }
                }
            }
            HitTarget::Downloads => self.show_downloads_popup(rect),
            HitTarget::Menu => self.show_main_menu(rect),
            HitTarget::BookmarkItem(i) => {
                let url = self
                    .config
                    .borrow()
                    .bookmarks
                    .get(i)
                    .map(|b| b.url.clone());
                if let Some(u) = url {
                    self.navigate_active(&u);
                }
            }
            HitTarget::FindPrev => self.trigger_find(true),
            HitTarget::FindNext => self.trigger_find(false),
            HitTarget::FindClose => self.toggle_find_bar(false),
            HitTarget::BannerEnableVertical => {
                self.show_vertical_tabs_banner = false;
                self.toggle_vertical_tabs();
            }
            HitTarget::BannerDismiss => {
                self.show_vertical_tabs_banner = false;
                self.update_layout();
                self.repaint();
            }
            HitTarget::BannerDontAskAgain => {
                {
                    let mut cfg = self.config.borrow_mut();
                    cfg.suppress_vertical_tabs_suggestion = true;
                    cfg.save();
                }
                self.show_vertical_tabs_banner = false;
                self.update_layout();
                self.repaint();
            }
            HitTarget::BannerAllowDownload => {
                if let Some(pd) = self.pending_download.take() {
                    let oh = self
                        .tabs
                        .iter()
                        .find(|t| t.id == pd.tab_id)
                        .map(|t| Rc::clone(&t.owner_hwnd))
                        .unwrap_or_else(|| Rc::new(Cell::new(self.hwnd.0 as isize)));
                    attach_download_tracking(
                        oh,
                        pd.tab_id,
                        &pd.args,
                        pd.filename,
                        pd.path,
                        Rc::clone(&self.events),
                    );
                    unsafe {
                        let _ = pd.args.SetCancel(false);
                        let _ = pd.deferral.Complete();
                    }
                    self.update_layout();
                    self.repaint();
                }
            }
            HitTarget::BannerCancelDownload => {
                if let Some(pd) = self.pending_download.take() {
                    unsafe {
                        let _ = pd.args.SetCancel(true);
                        let _ = pd.deferral.Complete();
                    }
                    self.update_layout();
                    self.repaint();
                }
            }
            HitTarget::BannerAllowPermission => {
                if let Some(pp) = self.pending_permission.take() {
                    if !pp.is_private && !pp.domain.is_empty() {
                        let key = format!("{}|{}", pp.domain, pp.kind_name);
                        let mut cfg = self.config.borrow_mut();
                        cfg.site_permissions.insert(key, true);
                        cfg.save();
                    }
                    unsafe {
                        let _ = pp.args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW);
                        let _ = pp.deferral.Complete();
                    }
                    self.update_layout();
                    self.set_toast(format!("Allowed {}", pp.kind_name));
                }
            }
            HitTarget::BannerDenyPermission => {
                if let Some(pp) = self.pending_permission.take() {
                    if !pp.is_private && !pp.domain.is_empty() {
                        let key = format!("{}|{}", pp.domain, pp.kind_name);
                        let mut cfg = self.config.borrow_mut();
                        cfg.site_permissions.insert(key, false);
                        cfg.save();
                    }
                    unsafe {
                        let _ = pp.args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
                        let _ = pp.deferral.Complete();
                    }
                    self.update_layout();
                    self.set_toast(format!("Blocked {}", pp.kind_name));
                }
            }
            HitTarget::BannerSavePassword => {
                if let Some(pw) = self.pending_password.take() {
                    self.vault
                        .borrow_mut()
                        .add_or_update(pw.title, pw.url, pw.username, pw.password);
                    self.update_layout();
                    self.set_toast("Saved login to vault");
                }
            }
            HitTarget::BannerDismissPassword => {
                self.pending_password = None;
                self.update_layout();
                self.repaint();
            }
            HitTarget::BannerApplyUpdate => {
                if let Some(info) = self.update_available.take() {
                    self.update_downloading = Some((info.version.clone(), 0));
                    spawn_update_download_and_apply(
                        self.hwnd.0 as isize,
                        WM_APP_UPDATE_STATE,
                        Arc::clone(&self.update_shared),
                        info,
                    );
                    self.repaint();
                }
            }
            HitTarget::BannerUpdateNotes => {
                self.show_update_notes_popup(rect);
            }
            HitTarget::BannerDismissUpdate => {
                self.update_available = None;
                self.update_layout();
                self.repaint();
            }
            HitTarget::None => {}
        }
    }

    fn update_tab_drag(&mut self, x: i32, y: i32) {
        let Some(mut drag) = self.tab_drag else {
            return;
        };
        if drag.index >= self.tabs.len() {
            self.cancel_tab_drag();
            return;
        }
        if !drag.active {
            let thresh = self.scale(6);
            if (x - drag.start_client.x).abs() < thresh && (y - drag.start_client.y).abs() < thresh
            {
                return;
            }
            drag.active = true;
        }

        let mut cr = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut cr);
        }
        let w = cr.right - cr.left;
        let h = cr.bottom - cr.top;
        let vertical = self.config.borrow().vertical_tabs;

        let in_strip = if vertical {
            let sb_w = self.sidebar_width();
            x >= -self.scale(28)
                && x <= sb_w + self.scale(36)
                && y >= self.tab_bar_height() - self.scale(12)
                && y <= h + self.scale(24)
        } else {
            y >= -self.scale(28)
                && y <= self.tab_bar_height() + self.scale(34)
                && x >= -self.scale(24)
                && x <= w + self.scale(24)
        };

        if in_strip {
            drag.detached = false;
            drag.target_window = None;
            unsafe {
                let _ = ShowWindow(self.drag_ghost, SW_HIDE);
            }
            // Live reorder inside the tab strip
            let mut target_idx = None;
            for br in &self.hit_rects {
                if let HitTarget::Tab(idx) = br.target {
                    let hit = if vertical {
                        y >= br.rect.top && y <= br.rect.bottom
                    } else {
                        x >= br.rect.left && x <= br.rect.right
                    };
                    if hit {
                        target_idx = Some(idx);
                        break;
                    }
                }
            }
            if let Some(ti) = target_idx {
                if ti != drag.index && ti < self.tabs.len() {
                    let moved = self.tabs.remove(drag.index);
                    self.tabs.insert(ti, moved);
                    self.active_tab = ti;
                    drag.index = ti;
                    self.tab_drag = Some(drag);
                    self.repaint();
                    return;
                }
            }
            self.tab_drag = Some(drag);
        } else {
            drag.detached = true;
            let mut screen_pt = POINT { x, y };
            unsafe {
                let _ = ClientToScreen(self.hwnd, &mut screen_pt);
            }
            drag.target_window = find_other_browser_window_at(screen_pt, self.hwnd);
            self.tab_drag = Some(drag);

            let gw = self.scale(250);
            let gh = self.scale(34);
            unsafe {
                let _ = MoveWindow(
                    self.drag_ghost,
                    screen_pt.x + self.scale(14),
                    screen_pt.y + self.scale(14),
                    gw,
                    gh,
                    true,
                );
                let _ = ShowWindow(self.drag_ghost, SW_SHOWNOACTIVATE);
                let _ = InvalidateRect(self.drag_ghost, None, false);
            }
        }
    }

    /// Removes a tab from this window WITHOUT closing its WebView2 controller so it can be
    /// seamlessly reparented into another window in the same process with zero reload.
    fn detach_tab_for_transfer(&mut self, index: usize) -> Option<Tab> {
        if index >= self.tabs.len() {
            return None;
        }
        let tab = self.tabs.remove(index);
        if self.tabs.is_empty() {
            self.active_tab = 0;
            self.active_tab_id.set(0);
            unsafe {
                let _ = PostMessageW(self.hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        } else {
            let next_active = if index <= self.active_tab {
                self.active_tab.saturating_sub(1).min(self.tabs.len() - 1)
            } else {
                self.active_tab.min(self.tabs.len() - 1)
            };
            self.active_tab = next_active;
            self.switch_to_tab(next_active);
        }
        Some(tab)
    }

    /// Adopts a live `Tab` from another window in this process via `ICoreWebView2Controller::SetParentWindow`,
    /// preserving the exact DOM, playing video, scroll position, and form inputs with ZERO reload!
    fn adopt_live_tab(&mut self, mut tab: Tab) {
        for existing in &self.tabs {
            if let Some(ctrl) = &existing.controller {
                unsafe {
                    let _ = ctrl.SetIsVisible(false);
                }
            }
        }
        tab.owner_hwnd.set(self.hwnd.0 as isize);
        tab.last_active = Instant::now();
        let bounds = self.content_rect();
        if let Some(ctrl) = &tab.controller {
            unsafe {
                let _ = ctrl.SetParentWindow(self.hwnd);
                let _ = ctrl.SetBounds(bounds);
                let _ = ctrl.SetIsVisible(true);
                let _ = ctrl.NotifyParentWindowPositionChanged();
            }
        } else if tab.state == TabState::HardDiscarded {
            tab.state = TabState::Active;
            if let Some(env) = self.env.borrow().clone() {
                create_tab_webview(
                    Rc::clone(&tab.owner_hwnd),
                    env,
                    tab.id,
                    tab.url.clone(),
                    bounds,
                    true,
                    tab.is_private,
                    Rc::clone(&self.adblock),
                    Rc::clone(&self.config),
                    Rc::clone(&self.vault),
                    Rc::clone(&self.events),
                );
            }
        }
        let tid = tab.id;
        self.tabs.push(tab);
        self.active_tab = self.tabs.len() - 1;
        self.active_tab_id.set(tid);
        self.sync_omnibox_from_active_tab();
        self.update_window_title();
        self.update_layout();
        self.repaint();
    }

    fn finish_tab_drag(&mut self, x: i32, y: i32) {
        let Some(drag) = self.tab_drag.take() else {
            return;
        };
        unsafe {
            let _ = ReleaseCapture();
            let _ = ShowWindow(self.drag_ghost, SW_HIDE);
        }
        if !drag.active || !drag.detached || drag.index >= self.tabs.len() {
            self.repaint();
            return;
        }

        if let Some(target_hwnd) = drag.target_window {
            let is_same_process = self.windows.borrow().contains(&target_hwnd);
            if is_same_process {
                // ZERO-RELOAD live reparenting into the target window in this same process!
                if let Some(tab) = self.detach_tab_for_transfer(drag.index) {
                    unsafe {
                        let target_ptr =
                            GetWindowLongPtrW(target_hwnd, GWLP_USERDATA) as *mut BrowserApp;
                        if !target_ptr.is_null() {
                            (*target_ptr).adopt_live_tab(tab);
                            if IsIconic(target_hwnd).as_bool() {
                                let _ = ShowWindow(target_hwnd, SW_RESTORE);
                            }
                            let _ = SetForegroundWindow(target_hwnd);
                        }
                    }
                }
            } else {
                // Cross-process fallback if the user manually launched a second .exe
                let url = self.tabs[drag.index].url.clone();
                let is_private = self.tabs[drag.index].is_private;
                let payload = format!("{}|{}", if is_private { 1 } else { 0 }, url);
                let bytes = payload.as_bytes();
                let cds = COPYDATASTRUCT {
                    dwData: COPYDATA_MERGE_TAB,
                    cbData: bytes.len() as u32,
                    lpData: bytes.as_ptr() as *mut _,
                };
                let accepted = unsafe {
                    SendMessageW(
                        target_hwnd,
                        WM_COPYDATA,
                        WPARAM(self.hwnd.0 as usize),
                        LPARAM(&cds as *const COPYDATASTRUCT as isize),
                    )
                    .0 != 0
                };
                if accepted {
                    self.close_tab(drag.index);
                }
            }
        } else if self.tabs.len() > 1 {
            // ZERO-RELOAD tear-off into a new in-process browser window positioned at drop point!
            let mut screen_pt = POINT { x, y };
            let mut wr = RECT::default();
            unsafe {
                let _ = ClientToScreen(self.hwnd, &mut screen_pt);
                let _ = GetWindowRect(self.hwnd, &mut wr);
            }
            let win_w = (wr.right - wr.left).clamp(720, 1280);
            let win_h = (wr.bottom - wr.top).clamp(520, 860);
            let drop_x = (screen_pt.x - 140).max(0);
            let drop_y = (screen_pt.y - 20).max(0);

            if let Some(tab) = self.detach_tab_for_transfer(drag.index) {
                unsafe {
                    let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
                    if let Some(new_hwnd) =
                        create_browser_window_hwnd(hinst, drop_x, drop_y, win_w, win_h, false)
                    {
                        let new_ptr =
                            GetWindowLongPtrW(new_hwnd, GWLP_USERDATA) as *mut BrowserApp;
                        if !new_ptr.is_null() {
                            (*new_ptr).adopt_live_tab(tab);
                        }
                        let _ = SetForegroundWindow(new_hwnd);
                    }
                }
            }
        }
        self.repaint();
    }

    fn cancel_tab_drag(&mut self) {
        if self.tab_drag.take().is_some() {
            unsafe {
                let _ = ShowWindow(self.drag_ghost, SW_HIDE);
            }
            self.repaint();
        }
    }

    fn paint_drag_ghost(&self) {
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(self.drag_ghost, &mut ps);
            let mut rc = RECT::default();
            let _ = GetClientRect(self.drag_ghost, &mut rc);
            let w = (rc.right - rc.left).max(1);
            let h = (rc.bottom - rc.top).max(1);

            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, mem_bmp);
            SetBkMode(mem_dc, TRANSPARENT);

            let (border_col, icon, label) = if let Some(drag) = self.tab_drag {
                let title = self
                    .tabs
                    .get(drag.index)
                    .map(|t| t.display_title())
                    .unwrap_or_else(|| "Tab".to_string());
                if drag.target_window.is_some() {
                    (COL_ACCENT_ADBLOCK, RI_ADD, format!("Merge: {}", title))
                } else if self.tabs.len() > 1 {
                    (COL_ACCENT_DARK, RI_MAXIMIZE, format!("New Window: {}", title))
                } else {
                    (COL_BORDER, RI_ARROW_RIGHT, "Drop on another window to merge".to_string())
                }
            } else {
                (COL_BORDER, RI_ARROW_RIGHT, String::new())
            };

            fill_solid(mem_dc, rc, rgb(24, 25, 34));
            draw_rounded_pill(
                mem_dc,
                RECT { left: 0, top: 0, right: w, bottom: h },
                rgb(24, 25, 34),
                border_col,
                self.scale(8),
            );

            let icon_r = RECT {
                left: self.scale(8),
                top: 0,
                right: self.scale(28),
                bottom: h,
            };
            draw_text(
                mem_dc,
                icon,
                icon_r,
                self.font_icon_sm,
                border_col,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
            let txt_r = RECT {
                left: self.scale(30),
                top: 0,
                right: w - self.scale(10),
                bottom: h,
            };
            draw_text(
                mem_dc,
                &label,
                txt_r,
                self.font_small,
                COL_TEXT,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );

            let _ = BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            let _ = DeleteObject(mem_bmp);
            let _ = DeleteDC(mem_dc);
            let _ = EndPaint(self.drag_ghost, &ps);
        }
    }

    fn on_middle_click(&mut self, x: i32, y: i32) {
        let (target, _) = self.hit_test(x, y);
        match target {
            HitTarget::Tab(i) | HitTarget::TabClose(i) | HitTarget::TabAudio(i) => {
                self.close_tab(i)
            }
            _ => {}
        }
    }

    fn on_right_click(&mut self, x: i32, y: i32) {
        let (target, rect) = self.hit_test(x, y);
        match target {
            HitTarget::Tab(i) | HitTarget::TabClose(i) | HitTarget::TabAudio(i) => {
                self.show_tab_context_menu(i, x, y)
            }
            HitTarget::Adblock => self.show_adblock_menu(rect),
            _ => {}
        }
    }

    fn nc_hittest(&self, screen_x: i32, screen_y: i32) -> isize {
        unsafe {
            let mut wr = RECT::default();
            let _ = GetWindowRect(self.hwnd, &mut wr);
            let border = self.scale(6);
            let maximized = IsZoomed(self.hwnd).as_bool();

            if !maximized {
                let left = screen_x < wr.left + border;
                let right = screen_x >= wr.right - border;
                let top = screen_y < wr.top + border;
                let bottom = screen_y >= wr.bottom - border;
                if top && left {
                    return HTTOPLEFT as isize;
                }
                if top && right {
                    return HTTOPRIGHT as isize;
                }
                if bottom && left {
                    return HTBOTTOMLEFT as isize;
                }
                if bottom && right {
                    return HTBOTTOMRIGHT as isize;
                }
                if top {
                    return HTTOP as isize;
                }
                if bottom {
                    return HTBOTTOM as isize;
                }
                if left {
                    return HTLEFT as isize;
                }
                if right {
                    return HTRIGHT as isize;
                }
            }

            let mut pt = POINT {
                x: screen_x,
                y: screen_y,
            };
            let _ = ScreenToClient(self.hwnd, &mut pt);

            if pt.y >= 0 && pt.y < self.tab_bar_height() {
                let (hit, _) = self.hit_test(pt.x, pt.y);
                if hit == HitTarget::None {
                    return HTCAPTION as isize;
                }
            }
            HTCLIENT as isize
        }
    }

    fn paint(&mut self) {
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(self.hwnd, &mut ps);
            let mut client = RECT::default();
            let _ = GetClientRect(self.hwnd, &mut client);
            let w = (client.right - client.left).max(1);
            let h = (client.bottom - client.top).max(1);
            let chrome_h = self.chrome_height().max(1);

            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bmp = CreateCompatibleBitmap(hdc, w, chrome_h);
            let old_bmp = SelectObject(mem_dc, mem_bmp);

            self.hit_rects.clear();
            SetBkMode(mem_dc, TRANSPARENT);

            // 1. Custom Title + Horizontal Tab Bar
            let tab_h = self.tab_bar_height();
            fill_solid(
                mem_dc,
                RECT {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: tab_h,
                },
                COL_TITLE_BG,
            );

            let close_w = self.scale(46);
            let win_btn_w = self.scale(44);
            let close_r = RECT { left: w - close_w, top: 0, right: w, bottom: tab_h };
            let max_r = RECT {
                left: close_r.left - win_btn_w,
                top: 0,
                right: close_r.left,
                bottom: tab_h,
            };
            let min_r = RECT {
                left: max_r.left - win_btn_w,
                top: 0,
                right: max_r.left,
                bottom: tab_h,
            };

            if self.hover_target == HitTarget::WinMin {
                fill_solid(mem_dc, min_r, COL_TAB_HOVER);
            }
            draw_text(
                mem_dc,
                RI_MINIMIZE,
                min_r,
                self.font_icon,
                COL_TEXT,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
            self.hit_rects.push(ButtonRect { target: HitTarget::WinMin, rect: min_r });

            if self.hover_target == HitTarget::WinMax {
                fill_solid(mem_dc, max_r, COL_TAB_HOVER);
            }
            let max_glyph = if IsZoomed(self.hwnd).as_bool() {
                RI_RESTORE
            } else {
                RI_MAXIMIZE
            };
            draw_text(
                mem_dc,
                max_glyph,
                max_r,
                self.font_icon_sm,
                COL_TEXT,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
            self.hit_rects.push(ButtonRect { target: HitTarget::WinMax, rect: max_r });

            if self.hover_target == HitTarget::WinClose {
                fill_solid(mem_dc, close_r, COL_CLOSE_HOVER);
            }
            draw_text(
                mem_dc,
                RI_CLOSE,
                close_r,
                self.font_icon,
                COL_TEXT,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
            self.hit_rects.push(ButtonRect { target: HitTarget::WinClose, rect: close_r });

            // Live RAM pill
            let ram_text = if let Some((msg, ts)) = &self.status_toast {
                if ts.elapsed().as_secs() < 4 {
                    msg.clone()
                } else {
                    self.ram_stats.format_compact()
                }
            } else {
                self.ram_stats.format_compact()
            };
            let ram_w = self.scale(152);
            let ram_rect = RECT {
                left: min_r.left - ram_w - self.scale(10),
                top: self.scale(8),
                right: min_r.left - self.scale(10),
                bottom: tab_h - self.scale(8),
            };
            let ram_border = if self.config.borrow().low_ram_mode {
                COL_ACCENT_ADBLOCK
            } else {
                COL_BORDER
            };
            draw_rounded_pill(mem_dc, ram_rect, COL_PILL_BG, ram_border, self.scale(8));
            draw_text(
                mem_dc,
                &ram_text,
                ram_rect,
                self.font_small,
                COL_TEXT_MUTED,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );

            let vertical_tabs = self.config.borrow().vertical_tabs;
            if vertical_tabs {
                let brand = format!("LiteBrowser RS  ·  {} tabs", self.tabs.len());
                let brand_r = RECT {
                    left: self.scale(14),
                    top: self.scale(4),
                    right: (ram_rect.left - self.scale(12)).max(self.scale(160)),
                    bottom: tab_h - self.scale(4),
                };
                draw_text(
                    mem_dc,
                    &brand,
                    brand_r,
                    self.font_bold,
                    COL_TEXT_MUTED,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                );
            } else {
            // Horizontal tabs
            let drag_reserve = self.scale(48);
            let tabs_max_right =
                (ram_rect.left - drag_reserve - self.scale(32)).max(self.scale(140));
            let tab_count = self.tabs.len().max(1) as i32;
            let avail_w = (tabs_max_right - self.scale(8)).max(self.scale(80));
            let tab_w = (avail_w / tab_count).clamp(self.scale(76), self.scale(204));

            let tab_top = self.scale(6);
            let tab_bottom = tab_h - self.scale(4);
            let mut x = self.scale(8);
            for (i, tab) in self.tabs.iter().enumerate() {
                let is_active = i == self.active_tab;
                let tr = RECT {
                    left: x,
                    top: tab_top,
                    right: (x + tab_w - self.scale(4)).min(tabs_max_right),
                    bottom: tab_bottom,
                };
                if tr.right <= tr.left + self.scale(28) {
                    break;
                }
                let bg = if is_active {
                    COL_TAB_ACTIVE
                } else if self.hover_target == HitTarget::Tab(i)
                    || self.hover_target == HitTarget::TabClose(i)
                    || self.hover_target == HitTarget::TabAudio(i)
                {
                    COL_TAB_HOVER
                } else {
                    COL_TAB_INACTIVE
                };
                let border_col = if is_active { COL_BORDER } else { bg };
                draw_rounded_pill(mem_dc, tr, bg, border_col, self.scale(8));
                self.hit_rects.push(ButtonRect { target: HitTarget::Tab(i), rect: tr });

                let show_close = self.hover_target == HitTarget::Tab(i)
                    || self.hover_target == HitTarget::TabClose(i)
                    || self.hover_target == HitTarget::TabAudio(i)
                    || self.is_mouse_near_rect(tr, self.scale(14));

                let close_sz = self.scale(18);
                let close_r = RECT {
                    left: tr.right - close_sz - self.scale(6),
                    top: tr.top + (tr.bottom - tr.top - close_sz) / 2,
                    right: tr.right - self.scale(6),
                    bottom: tr.top + (tr.bottom - tr.top + close_sz) / 2,
                };
                if show_close {
                    self.hit_rects.push(ButtonRect { target: HitTarget::TabClose(i), rect: close_r });
                }

                let mut text_right = if show_close {
                    close_r.left - self.scale(4)
                } else {
                    tr.right - self.scale(8)
                };

                // Per-tab audio / mute speaker button
                if tab.is_playing_audio || tab.is_muted {
                    let aud_right = if show_close {
                        close_r.left - self.scale(2)
                    } else {
                        tr.right - self.scale(6)
                    };
                    let aud_r = RECT {
                        left: aud_right - close_sz,
                        top: close_r.top,
                        right: aud_right,
                        bottom: close_r.bottom,
                    };
                    let aud_glyph = if tab.is_muted {
                        RI_VOLUME_MUTE
                    } else {
                        RI_VOLUME_UP
                    };
                    let aud_col = if tab.is_muted {
                        rgb(228, 108, 108)
                    } else {
                        rgb(122, 184, 255)
                    };
                    draw_text(
                        mem_dc,
                        aud_glyph,
                        aud_r,
                        self.font_icon_sm,
                        aud_col,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    self.hit_rects.push(ButtonRect {
                        target: HitTarget::TabAudio(i),
                        rect: aud_r,
                    });
                    text_right = aud_r.left - self.scale(3);
                }

                // Website favicon (16x16) or subtle internal icon on the left of each tab
                let fav_sz = self.scale(15);
                let fav_x = tr.left + self.scale(8);
                let fav_y = tr.top + (tr.bottom - tr.top - fav_sz) / 2;
                let mut text_left = tr.left + self.scale(10);
                if text_right - fav_x > fav_sz + self.scale(18) {
                    if let Some(hbmp) = tab.favicon {
                        draw_favicon(mem_dc, hbmp, fav_x, fav_y, fav_sz, 32);
                    } else {
                        let (fallback_glyph, fallback_col) = if tab.is_private {
                            (RI_PRIVATE, rgb(186, 152, 255))
                        } else if tab.url == "lite://downloads" {
                            (RI_ARROW_DOWN, rgb(110, 198, 160))
                        } else if tab.url == "lite://passwords" {
                            (RI_LOCK, rgb(164, 146, 255))
                        } else if tab.url == "lite://history" {
                            (RI_REFRESH, rgb(146, 164, 232))
                        } else if tab.url == "lite://settings" {
                            (RI_LOCK, COL_TEXT_MUTED)
                        } else {
                            (RI_STAR_LINE, COL_TEXT_MUTED)
                        };
                        let fav_r = RECT {
                            left: fav_x,
                            top: fav_y,
                            right: fav_x + fav_sz,
                            bottom: fav_y + fav_sz,
                        };
                        draw_text(
                            mem_dc,
                            fallback_glyph,
                            fav_r,
                            self.font_icon_sm,
                            fallback_col,
                            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                        );
                    }
                    text_left = fav_x + fav_sz + self.scale(6);
                }

                let text_r = RECT {
                    left: text_left,
                    top: tr.top + self.scale(1),
                    right: text_right,
                    bottom: tr.bottom - self.scale(1),
                };
                let title_col = if is_active {
                    COL_TEXT
                } else if tab.state != TabState::Active {
                    rgb(120, 152, 200)
                } else {
                    COL_TEXT_MUTED
                };
                draw_text(
                    mem_dc,
                    &tab.display_title(),
                    text_r,
                    if is_active { self.font_bold } else { self.font_small },
                    title_col,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                );

                if show_close {
                    let close_col = if self.hover_target == HitTarget::TabClose(i) {
                        COL_TEXT
                    } else {
                        COL_TEXT_MUTED
                    };
                    draw_text(
                        mem_dc,
                        RI_CLOSE,
                        close_r,
                        self.font_icon_sm,
                        close_col,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                }

                x += tab_w;
            }

            // "+" New Tab button
            let plus_sz = self.scale(26);
            let plus_r = RECT {
                left: x + self.scale(2),
                top: tab_top + (tab_bottom - tab_top - plus_sz) / 2,
                right: x + self.scale(2) + plus_sz,
                bottom: tab_top + (tab_bottom - tab_top + plus_sz) / 2,
            };
            let plus_bg = if self.hover_target == HitTarget::NewTab {
                COL_TAB_HOVER
            } else {
                COL_TITLE_BG
            };
            draw_rounded_pill(mem_dc, plus_r, plus_bg, plus_bg, self.scale(7));
            draw_text(
                mem_dc,
                RI_ADD,
                plus_r,
                self.font_icon,
                COL_TEXT,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
            self.hit_rects.push(ButtonRect { target: HitTarget::NewTab, rect: plus_r });
            }

            // 2. Navigation Bar (only across top in Horizontal Tabs mode;
            //    in Vertical Tabs mode all controls live cleanly on top of the sidebar!)
            let nav_top = tab_h;
            let nav_h = self.nav_bar_height();
            let pad = self.scale(8);
            let btn_h = self.nav_control_height();
            let btn_sq = btn_h;
            let btn_y = nav_top + (nav_h - btn_h) / 2;
            let gap = self.scale(4);

            let (can_back, can_fwd, is_loading, cur_url, blocked_tab) = self
                .tabs
                .get(self.active_tab)
                .map(|t| {
                    (
                        t.can_go_back,
                        t.can_go_forward,
                        t.is_loading,
                        t.url.clone(),
                        t.blocked_count,
                    )
                })
                .unwrap_or((false, false, false, String::new(), 0));

            if !vertical_tabs {
            fill_solid(
                mem_dc,
                RECT { left: 0, top: nav_top, right: w, bottom: nav_top + nav_h },
                COL_NAV_BG,
            );

            let mut nx = pad;
            let back_r = RECT { left: nx, top: btn_y, right: nx + btn_sq, bottom: btn_y + btn_h };
            self.draw_icon_button(mem_dc, back_r, RI_ARROW_LEFT, HitTarget::Back, can_back, None, None);
            nx += btn_sq + gap;

            let fwd_r = RECT { left: nx, top: btn_y, right: nx + btn_sq, bottom: btn_y + btn_h };
            self.draw_icon_button(mem_dc, fwd_r, RI_ARROW_RIGHT, HitTarget::Forward, can_fwd, None, None);
            nx += btn_sq + gap;

            let rel_r = RECT { left: nx, top: btn_y, right: nx + btn_sq, bottom: btn_y + btn_h };
            self.draw_icon_button(
                mem_dc,
                rel_r,
                if is_loading { RI_CLOSE } else { RI_REFRESH },
                HitTarget::Reload,
                true,
                None,
                None,
            );
            nx += btn_sq + gap;

            let se_w = self.scale(48);
            let se_r = RECT { left: nx, top: btn_y, right: nx + se_w, bottom: btn_y + btn_h };
            let se_label = self
                .config
                .borrow()
                .current_search_engine()
                .short_label
                .clone();
            self.draw_text_button(
                mem_dc,
                se_r,
                &format!("{} ▾", se_label),
                HitTarget::SearchEngine,
                true,
                Some(COL_PILL_BG),
            );
            nx += se_w + gap;

            let (_, right_start) = self.nav_right_metrics(w);
            let omni_pill = RECT {
                left: nx,
                top: btn_y,
                right: right_start,
                bottom: btn_y + btn_h,
            };
            let is_priv = self
                .tabs
                .get(self.active_tab)
                .map(|t| t.is_private)
                .unwrap_or(false);
            let omni_border = if is_priv {
                COL_ACCENT_DARK
            } else {
                COL_BORDER
            };
            draw_rounded_pill(mem_dc, omni_pill, COL_INPUT_BG, omni_border, self.scale(8));

            // Security indicator icon inside left edge of address bar
            let lock_r = RECT {
                left: omni_pill.left + self.scale(4),
                top: omni_pill.top,
                right: omni_pill.left + self.scale(24),
                bottom: omni_pill.bottom,
            };
            let (sec_glyph, sec_col) = if is_priv {
                (RI_PRIVATE, rgb(168, 140, 255))
            } else if cur_url.starts_with("https://") {
                (RI_LOCK, rgb(64, 198, 134))
            } else if cur_url.starts_with("http://") {
                (RI_LOCK_UNLOCK, rgb(235, 178, 72))
            } else {
                (RI_SHIELD_CHECK, COL_TEXT_MUTED)
            };
            draw_text(
                mem_dc,
                sec_glyph,
                lock_r,
                self.font_icon_sm,
                sec_col,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );

            let mut rx = omni_pill.right + gap;

            // Reader Mode button
            let reader_r = RECT { left: rx, top: btn_y, right: rx + btn_sq, bottom: btn_y + btn_h };
            self.draw_icon_button(
                mem_dc,
                reader_r,
                RI_BOOK_OPEN,
                HitTarget::ReaderMode,
                !cur_url.starts_with("lite://"),
                Some(COL_PILL_BG),
                None,
            );
            rx += btn_sq + gap;

            // Dark Mode button
            let domain = extract_domain(&cur_url);
            let dark_on = self
                .config
                .borrow()
                .is_dark_mode_enabled_for_domain(&domain);
            let dark_r = RECT { left: rx, top: btn_y, right: rx + btn_sq, bottom: btn_y + btn_h };
            self.draw_icon_button(
                mem_dc,
                dark_r,
                if dark_on { RI_MOON } else { RI_SUN },
                HitTarget::DarkMode,
                true,
                Some(if dark_on { COL_ACCENT_DARK } else { COL_PILL_BG }),
                Some(if dark_on { COL_TEXT } else { rgb(235, 195, 92) }),
            );
            rx += btn_sq + gap;

            // Adblock Shield button (reflects per-site + global state)
            let ad_on = self
                .config
                .borrow()
                .is_adblock_enabled_for_domain(&domain);
            let ad_r = RECT { left: rx, top: btn_y, right: rx + btn_sq, bottom: btn_y + btn_h };
            self.draw_icon_button(
                mem_dc,
                ad_r,
                if ad_on { RI_SHIELD_CHECK } else { RI_SHIELD_OFF },
                HitTarget::Adblock,
                true,
                Some(if ad_on { COL_ACCENT_ADBLOCK } else { COL_ACCENT_OFF }),
                Some(if ad_on { COL_TEXT } else { COL_TEXT_MUTED }),
            );
            if ad_on && blocked_tab > 0 {
                let badge_txt = if blocked_tab > 99 {
                    "99".to_string()
                } else {
                    blocked_tab.to_string()
                };
                let badge_r = RECT {
                    left: ad_r.right - self.scale(13),
                    top: ad_r.top + self.scale(1),
                    right: ad_r.right - self.scale(1),
                    bottom: ad_r.top + self.scale(11),
                };
                draw_rounded_pill(mem_dc, badge_r, COL_TITLE_BG, COL_BORDER, self.scale(4));
                draw_text(
                    mem_dc,
                    &badge_txt,
                    badge_r,
                    self.font_tiny,
                    COL_TEXT,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
            }
            rx += btn_sq + gap;

            // Bookmark star
            let bookmarked = self.config.borrow().is_bookmarked(&cur_url);
            let star_r = RECT { left: rx, top: btn_y, right: rx + btn_sq, bottom: btn_y + btn_h };
            self.draw_icon_button(
                mem_dc,
                star_r,
                if bookmarked { RI_STAR_FILL } else { RI_STAR_LINE },
                HitTarget::BookmarkStar,
                true,
                None,
                Some(if bookmarked { rgb(245, 200, 76) } else { COL_TEXT }),
            );
            rx += btn_sq + gap;

            // Downloads button (with active-download highlight)
            let has_active_dl = self
                .config
                .borrow()
                .downloads
                .iter()
                .any(|d| d.state == "downloading");
            let dl_r = RECT { left: rx, top: btn_y, right: rx + btn_sq, bottom: btn_y + btn_h };
            self.draw_downloads_button(mem_dc, dl_r, has_active_dl);
            rx += btn_sq + gap;

            // Hamburger menu
            let menu_r = RECT { left: rx, top: btn_y, right: rx + btn_sq, bottom: btn_y + btn_h };
            self.draw_icon_button(mem_dc, menu_r, RI_MENU, HitTarget::Menu, true, None, None);
            } // end horizontal nav bar

            // 3. Optional Bookmarks Bar
            let sb_x0 = self.sidebar_width();
            let mut cur_y = nav_top + nav_h;
            let bm_h = self.bookmarks_bar_height();
            if bm_h > 0 {
                fill_solid(
                    mem_dc,
                    RECT { left: sb_x0, top: cur_y, right: w, bottom: cur_y + bm_h },
                    COL_TAB_INACTIVE,
                );
                let mut bx = sb_x0 + pad;
                let bms: Vec<(String, String)> = self
                    .config
                    .borrow()
                    .bookmarks
                    .iter()
                    .map(|b| (b.title.clone(), b.url.clone()))
                    .collect();
                for (i, (title, _)) in bms.iter().enumerate() {
                    let item_w = self.scale(112);
                    if bx + item_w > w - pad {
                        break;
                    }
                    let br = RECT {
                        left: bx,
                        top: cur_y + self.scale(3),
                        right: bx + item_w,
                        bottom: cur_y + bm_h - self.scale(3),
                    };
                    let bg = if self.hover_target == HitTarget::BookmarkItem(i) {
                        COL_TAB_HOVER
                    } else {
                        COL_TAB_INACTIVE
                    };
                    draw_rounded_pill(mem_dc, br, bg, bg, self.scale(6));
                    draw_text(
                        mem_dc,
                        title,
                        RECT {
                            left: br.left + self.scale(6),
                            top: br.top,
                            right: br.right - self.scale(6),
                            bottom: br.bottom,
                        },
                        self.font_small,
                        COL_TEXT_MUTED,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );
                    self.hit_rects.push(ButtonRect {
                        target: HitTarget::BookmarkItem(i),
                        rect: br,
                    });
                    bx += item_w + self.scale(4);
                }
                cur_y += bm_h;
            }

            // 3b. Silent Custom UI Banner (Download confirmation takes priority over Vertical Tabs suggestion)
            let ban_h = self.banner_height();
            if ban_h > 0 {
                let ban_bg = rgb(28, 26, 46);
                fill_solid(
                    mem_dc,
                    RECT { left: sb_x0, top: cur_y, right: w, bottom: cur_y + ban_h },
                    ban_bg,
                );
                let by = cur_y + self.scale(4);
                let bh = ban_h - self.scale(8);
                let bgap = self.scale(6);

                if let Some(pd) = &self.pending_download {
                    let block_w = self.scale(72);
                    let allow_w = self.scale(84);
                    let block_r = RECT {
                        left: w - pad - block_w,
                        top: by,
                        right: w - pad,
                        bottom: by + bh,
                    };
                    let allow_r = RECT {
                        left: block_r.left - bgap - allow_w,
                        top: by,
                        right: block_r.left - bgap,
                        bottom: by + bh,
                    };
                    let msg = format!(
                        "{} is trying to download \"{}\", allow it?",
                        pd.site, pd.filename
                    );
                    let msg_r = RECT {
                        left: sb_x0 + self.scale(12),
                        top: cur_y,
                        right: (allow_r.left - self.scale(10)).max(sb_x0 + self.scale(80)),
                        bottom: cur_y + ban_h,
                    };
                    draw_text(
                        mem_dc,
                        &msg,
                        msg_r,
                        self.font_small,
                        COL_TEXT,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );

                    let allow_bg = if self.hover_target == HitTarget::BannerAllowDownload {
                        rgb(38, 166, 112)
                    } else {
                        COL_ACCENT_ADBLOCK
                    };
                    draw_rounded_pill(mem_dc, allow_r, allow_bg, allow_bg, self.scale(6));
                    draw_text(
                        mem_dc,
                        "Allow",
                        allow_r,
                        self.font_small,
                        COL_TEXT,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    self.hit_rects.push(ButtonRect {
                        target: HitTarget::BannerAllowDownload,
                        rect: allow_r,
                    });

                    let block_bg = if self.hover_target == HitTarget::BannerCancelDownload {
                        COL_CLOSE_HOVER
                    } else {
                        COL_PILL_BG
                    };
                    draw_rounded_pill(mem_dc, block_r, block_bg, COL_BORDER, self.scale(6));
                    draw_text(
                        mem_dc,
                        "Block",
                        block_r,
                        self.font_small,
                        COL_TEXT,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    self.hit_rects.push(ButtonRect {
                        target: HitTarget::BannerCancelDownload,
                        rect: block_r,
                    });
                } else if let Some(pp) = &self.pending_permission {
                    let block_w = self.scale(72);
                    let allow_w = self.scale(84);
                    let block_r = RECT {
                        left: w - pad - block_w,
                        top: by,
                        right: w - pad,
                        bottom: by + bh,
                    };
                    let allow_r = RECT {
                        left: block_r.left - bgap - allow_w,
                        top: by,
                        right: block_r.left - bgap,
                        bottom: by + bh,
                    };
                    let msg = format!(
                        "{} wants to access your {} — allow this site?",
                        pp.site, pp.kind_name
                    );
                    let msg_r = RECT {
                        left: sb_x0 + self.scale(12),
                        top: cur_y,
                        right: (allow_r.left - self.scale(10)).max(sb_x0 + self.scale(80)),
                        bottom: cur_y + ban_h,
                    };
                    draw_text(
                        mem_dc,
                        &msg,
                        msg_r,
                        self.font_small,
                        COL_TEXT,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );

                    let allow_bg = if self.hover_target == HitTarget::BannerAllowPermission {
                        rgb(38, 166, 112)
                    } else {
                        COL_ACCENT_ADBLOCK
                    };
                    draw_rounded_pill(mem_dc, allow_r, allow_bg, allow_bg, self.scale(6));
                    draw_text(
                        mem_dc,
                        "Allow",
                        allow_r,
                        self.font_small,
                        COL_TEXT,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    self.hit_rects.push(ButtonRect {
                        target: HitTarget::BannerAllowPermission,
                        rect: allow_r,
                    });

                    let block_bg = if self.hover_target == HitTarget::BannerDenyPermission {
                        COL_CLOSE_HOVER
                    } else {
                        COL_PILL_BG
                    };
                    draw_rounded_pill(mem_dc, block_r, block_bg, COL_BORDER, self.scale(6));
                    draw_text(
                        mem_dc,
                        "Block",
                        block_r,
                        self.font_small,
                        COL_TEXT,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    self.hit_rects.push(ButtonRect {
                        target: HitTarget::BannerDenyPermission,
                        rect: block_r,
                    });
                } else if let Some(pw) = &self.pending_password {
                    let dismiss_w = self.scale(82);
                    let save_w = self.scale(84);
                    let dismiss_r = RECT {
                        left: w - pad - dismiss_w,
                        top: by,
                        right: w - pad,
                        bottom: by + bh,
                    };
                    let save_r = RECT {
                        left: dismiss_r.left - bgap - save_w,
                        top: by,
                        right: dismiss_r.left - bgap,
                        bottom: by + bh,
                    };
                    let user_lbl = if pw.username.is_empty() {
                        "no username"
                    } else {
                        pw.username.as_str()
                    };
                    let msg = format!(
                        "Save login for {} ({}) to your encrypted vault?",
                        pw.domain, user_lbl
                    );
                    let msg_r = RECT {
                        left: sb_x0 + self.scale(12),
                        top: cur_y,
                        right: (save_r.left - self.scale(10)).max(sb_x0 + self.scale(80)),
                        bottom: cur_y + ban_h,
                    };
                    draw_text(
                        mem_dc,
                        &msg,
                        msg_r,
                        self.font_small,
                        COL_TEXT,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );

                    let save_bg = if self.hover_target == HitTarget::BannerSavePassword {
                        rgb(124, 98, 244)
                    } else {
                        COL_ACCENT_DARK
                    };
                    draw_rounded_pill(mem_dc, save_r, save_bg, save_bg, self.scale(6));
                    draw_text(
                        mem_dc,
                        "Save",
                        save_r,
                        self.font_small,
                        COL_TEXT,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    self.hit_rects.push(ButtonRect {
                        target: HitTarget::BannerSavePassword,
                        rect: save_r,
                    });

                    let dismiss_bg = if self.hover_target == HitTarget::BannerDismissPassword {
                        COL_TAB_HOVER
                    } else {
                        COL_PILL_BG
                    };
                    draw_rounded_pill(mem_dc, dismiss_r, dismiss_bg, COL_BORDER, self.scale(6));
                    draw_text(
                        mem_dc,
                        "Not now",
                        dismiss_r,
                        self.font_small,
                        COL_TEXT,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    self.hit_rects.push(ButtonRect {
                        target: HitTarget::BannerDismissPassword,
                        rect: dismiss_r,
                    });
                } else if let Some((ver, pct)) = &self.update_downloading {
                    let badge_w = self.scale(108);
                    let badge_r = RECT {
                        left: w - pad - badge_w,
                        top: by,
                        right: w - pad,
                        bottom: by + bh,
                    };
                    let msg = if *pct > 0 {
                        format!("Downloading LiteBrowser RS {}... {}%", ver, pct)
                    } else {
                        format!("Downloading LiteBrowser RS {}...", ver)
                    };
                    let msg_r = RECT {
                        left: sb_x0 + self.scale(12),
                        top: cur_y,
                        right: (badge_r.left - self.scale(10)).max(sb_x0 + self.scale(80)),
                        bottom: cur_y + ban_h,
                    };
                    draw_text(
                        mem_dc,
                        &msg,
                        msg_r,
                        self.font_small,
                        COL_TEXT,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );
                    draw_rounded_pill(mem_dc, badge_r, COL_ACCENT_DARK, COL_ACCENT_DARK, self.scale(6));
                    draw_text(
                        mem_dc,
                        "Updating...",
                        badge_r,
                        self.font_small,
                        COL_TEXT,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                } else if let Some(upd) = &self.update_available {
                    let later_w = self.scale(66);
                    let apply_w = self.scale(124);
                    let notes_w = self.scale(96);
                    let later_r = RECT {
                        left: w - pad - later_w,
                        top: by,
                        right: w - pad,
                        bottom: by + bh,
                    };
                    let apply_r = RECT {
                        left: later_r.left - bgap - apply_w,
                        top: by,
                        right: later_r.left - bgap,
                        bottom: by + bh,
                    };
                    let notes_r = RECT {
                        left: apply_r.left - bgap - notes_w,
                        top: by,
                        right: apply_r.left - bgap,
                        bottom: by + bh,
                    };
                    let summary = first_release_highlight(&upd.notes);
                    let msg = if summary.is_empty() {
                        format!(
                            "Update available: from v{} to {}",
                            CURRENT_VERSION, upd.version
                        )
                    } else {
                        format!(
                            "Update: from v{} to {}  •  {}",
                            CURRENT_VERSION, upd.version, summary
                        )
                    };
                    let msg_r = RECT {
                        left: sb_x0 + self.scale(12),
                        top: cur_y,
                        right: (notes_r.left - self.scale(10)).max(sb_x0 + self.scale(80)),
                        bottom: cur_y + ban_h,
                    };
                    draw_text(
                        mem_dc,
                        &msg,
                        msg_r,
                        self.font_small,
                        COL_TEXT,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );

                    let notes_bg = if self.hover_target == HitTarget::BannerUpdateNotes {
                        COL_TAB_HOVER
                    } else {
                        COL_PILL_BG
                    };
                    draw_rounded_pill(mem_dc, notes_r, notes_bg, COL_BORDER, self.scale(6));
                    draw_text(
                        mem_dc,
                        "What's New",
                        notes_r,
                        self.font_small,
                        COL_TEXT,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    self.hit_rects.push(ButtonRect {
                        target: HitTarget::BannerUpdateNotes,
                        rect: notes_r,
                    });

                    let apply_bg = if self.hover_target == HitTarget::BannerApplyUpdate {
                        rgb(38, 166, 112)
                    } else {
                        COL_ACCENT_ADBLOCK
                    };
                    draw_rounded_pill(mem_dc, apply_r, apply_bg, apply_bg, self.scale(6));
                    draw_text(
                        mem_dc,
                        "Update & Restart",
                        apply_r,
                        self.font_small,
                        COL_TEXT,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    self.hit_rects.push(ButtonRect {
                        target: HitTarget::BannerApplyUpdate,
                        rect: apply_r,
                    });

                    let later_bg = if self.hover_target == HitTarget::BannerDismissUpdate {
                        COL_TAB_HOVER
                    } else {
                        COL_PILL_BG
                    };
                    draw_rounded_pill(mem_dc, later_r, later_bg, COL_BORDER, self.scale(6));
                    draw_text(
                        mem_dc,
                        "Later",
                        later_r,
                        self.font_small,
                        COL_TEXT,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    self.hit_rects.push(ButtonRect {
                        target: HitTarget::BannerDismissUpdate,
                        rect: later_r,
                    });
                } else {
                let dont_w = self.scale(158);
                let later_w = self.scale(72);
                let yes_w = self.scale(134);

                let dont_r = RECT {
                    left: w - pad - dont_w,
                    top: by,
                    right: w - pad,
                    bottom: by + bh,
                };
                let later_r = RECT {
                    left: dont_r.left - bgap - later_w,
                    top: by,
                    right: dont_r.left - bgap,
                    bottom: by + bh,
                };
                let yes_r = RECT {
                    left: later_r.left - bgap - yes_w,
                    top: by,
                    right: later_r.left - bgap,
                    bottom: by + bh,
                };

                let msg = format!(
                    "You have {} tabs open — try Vertical Tabs for a cleaner sidebar?",
                    self.tabs.len()
                );
                let msg_r = RECT {
                    left: sb_x0 + self.scale(12),
                    top: cur_y,
                    right: (yes_r.left - self.scale(10)).max(sb_x0 + self.scale(80)),
                    bottom: cur_y + ban_h,
                };
                draw_text(
                    mem_dc,
                    &msg,
                    msg_r,
                    self.font_small,
                    COL_TEXT,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                );

                // "Switch to Vertical" primary pill
                let yes_bg = if self.hover_target == HitTarget::BannerEnableVertical {
                    rgb(122, 98, 240)
                } else {
                    COL_ACCENT_DARK
                };
                draw_rounded_pill(mem_dc, yes_r, yes_bg, yes_bg, self.scale(6));
                draw_text(
                    mem_dc,
                    "Switch to Vertical",
                    yes_r,
                    self.font_small,
                    COL_TEXT,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
                self.hit_rects.push(ButtonRect {
                    target: HitTarget::BannerEnableVertical,
                    rect: yes_r,
                });

                // "Not now" pill
                let later_bg = if self.hover_target == HitTarget::BannerDismiss {
                    COL_TAB_HOVER
                } else {
                    COL_PILL_BG
                };
                draw_rounded_pill(mem_dc, later_r, later_bg, COL_BORDER, self.scale(6));
                draw_text(
                    mem_dc,
                    "Not now",
                    later_r,
                    self.font_small,
                    COL_TEXT,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
                self.hit_rects.push(ButtonRect {
                    target: HitTarget::BannerDismiss,
                    rect: later_r,
                });

                // "Do not repeat" pill
                let dont_bg = if self.hover_target == HitTarget::BannerDontAskAgain {
                    COL_TAB_HOVER
                } else {
                    ban_bg
                };
                draw_rounded_pill(mem_dc, dont_r, dont_bg, COL_BORDER, self.scale(6));
                draw_text(
                    mem_dc,
                    "Do not repeat this suggestion",
                    dont_r,
                    self.font_tiny,
                    COL_TEXT_MUTED,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
                self.hit_rects.push(ButtonRect {
                    target: HitTarget::BannerDontAskAgain,
                    rect: dont_r,
                });
                }

                cur_y += ban_h;
            }

            // 4. Optional Find-in-Page Bar
            let find_h = self.find_bar_height();
            if find_h > 0 {
                fill_solid(
                    mem_dc,
                    RECT { left: sb_x0, top: cur_y, right: w, bottom: cur_y + find_h },
                    COL_TAB_ACTIVE,
                );
                draw_text(
                    mem_dc,
                    "Find:",
                    RECT {
                        left: sb_x0 + self.scale(10),
                        top: cur_y,
                        right: sb_x0 + self.scale(52),
                        bottom: cur_y + find_h,
                    },
                    self.font_small,
                    COL_TEXT_MUTED,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
                let fy = cur_y + self.scale(4);
                let fbh = find_h - self.scale(8);
                let prev_r = RECT { left: sb_x0 + self.scale(306), top: fy, right: sb_x0 + self.scale(334), bottom: fy + fbh };
                self.draw_icon_button(mem_dc, prev_r, RI_ARROW_UP, HitTarget::FindPrev, true, Some(COL_PILL_BG), None);
                let next_r = RECT { left: sb_x0 + self.scale(338), top: fy, right: sb_x0 + self.scale(366), bottom: fy + fbh };
                self.draw_icon_button(mem_dc, next_r, RI_ARROW_DOWN, HitTarget::FindNext, true, Some(COL_PILL_BG), None);
                let close_r = RECT { left: sb_x0 + self.scale(370), top: fy, right: sb_x0 + self.scale(398), bottom: fy + fbh };
                self.draw_icon_button(mem_dc, close_r, RI_CLOSE, HitTarget::FindClose, true, Some(COL_PILL_BG), None);
                cur_y += find_h;
            }

            let pen = CreatePen(PS_SOLID, 1, COL_BORDER);
            let old_pen = SelectObject(mem_dc, pen);
            let _ = MoveToEx(mem_dc, 0, cur_y - 1, None);
            let _ = LineTo(mem_dc, w, cur_y - 1);
            SelectObject(mem_dc, old_pen);
            let _ = DeleteObject(pen);

            let _ = BitBlt(hdc, 0, 0, w, chrome_h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            let _ = DeleteObject(mem_bmp);
            let _ = DeleteDC(mem_dc);

            // Double-buffered Vertical Tabs Sidebar (with all nav controls + address bar on top!)
            if vertical_tabs && h > tab_h {
                let sb_w = self.sidebar_width();
                let sb_top = tab_h;
                let sb_h = h - sb_top;
                let sb_dc = CreateCompatibleDC(hdc);
                let sb_bmp = CreateCompatibleBitmap(hdc, sb_w, sb_h);
                let old_sb_bmp = SelectObject(sb_dc, sb_bmp);
                SetBkMode(sb_dc, TRANSPARENT);

                fill_solid(
                    sb_dc,
                    RECT { left: 0, top: 0, right: sb_w, bottom: sb_h },
                    COL_TITLE_BG,
                );

                // Sidebar Header Panel (Row 1: Controls, Row 2: Search Engine + Omnibox)
                let hdr_h = self.scale(74);
                fill_solid(
                    sb_dc,
                    RECT { left: 0, top: 0, right: sb_w - 1, bottom: hdr_h },
                    COL_NAV_BG,
                );

                // Helper to register sidebar hit rects translated by sb_top
                let hit_before = self.hit_rects.len();

                // Row 1: Back, Forward, Reload | [spacer] | Dark, Adblock, Star, Downloads, Menu
                let sb_pad = self.scale(6);
                let c_sz = self.scale(22);
                let c_y = self.scale(7);
                let c_gap = self.scale(2);

                let back_r = RECT { left: sb_pad, top: c_y, right: sb_pad + c_sz, bottom: c_y + c_sz };
                self.draw_icon_button(sb_dc, back_r, RI_ARROW_LEFT, HitTarget::Back, can_back, None, None);
                let fwd_r = RECT { left: back_r.right + c_gap, top: c_y, right: back_r.right + c_gap + c_sz, bottom: c_y + c_sz };
                self.draw_icon_button(sb_dc, fwd_r, RI_ARROW_RIGHT, HitTarget::Forward, can_fwd, None, None);
                let rel_r = RECT { left: fwd_r.right + c_gap, top: c_y, right: fwd_r.right + c_gap + c_sz, bottom: c_y + c_sz };
                self.draw_icon_button(
                    sb_dc,
                    rel_r,
                    if is_loading { RI_CLOSE } else { RI_REFRESH },
                    HitTarget::Reload,
                    true,
                    None,
                    None,
                );

                let domain = extract_domain(&cur_url);
                let dark_on = self.config.borrow().is_dark_mode_enabled_for_domain(&domain);
                let ad_on = self.config.borrow().is_adblock_enabled_for_domain(&domain);
                let bookmarked = self.config.borrow().is_bookmarked(&cur_url);
                let has_active_dl = self
                    .config
                    .borrow()
                    .downloads
                    .iter()
                    .any(|d| d.state == "downloading");

                let menu_r = RECT { left: sb_w - sb_pad - c_sz, top: c_y, right: sb_w - sb_pad, bottom: c_y + c_sz };
                let dl_r = RECT { left: menu_r.left - c_gap - c_sz, top: c_y, right: menu_r.left - c_gap, bottom: c_y + c_sz };
                let star_r = RECT { left: dl_r.left - c_gap - c_sz, top: c_y, right: dl_r.left - c_gap, bottom: c_y + c_sz };
                let ad_r = RECT { left: star_r.left - c_gap - c_sz, top: c_y, right: star_r.left - c_gap, bottom: c_y + c_sz };
                let dark_r = RECT { left: ad_r.left - c_gap - c_sz, top: c_y, right: ad_r.left - c_gap, bottom: c_y + c_sz };

                self.draw_icon_button(
                    sb_dc,
                    dark_r,
                    if dark_on { RI_MOON } else { RI_SUN },
                    HitTarget::DarkMode,
                    true,
                    Some(if dark_on { COL_ACCENT_DARK } else { COL_PILL_BG }),
                    Some(if dark_on { COL_TEXT } else { rgb(235, 195, 92) }),
                );
                self.draw_icon_button(
                    sb_dc,
                    ad_r,
                    if ad_on { RI_SHIELD_CHECK } else { RI_SHIELD_OFF },
                    HitTarget::Adblock,
                    true,
                    Some(if ad_on { COL_ACCENT_ADBLOCK } else { COL_ACCENT_OFF }),
                    Some(if ad_on { COL_TEXT } else { COL_TEXT_MUTED }),
                );
                self.draw_icon_button(
                    sb_dc,
                    star_r,
                    if bookmarked { RI_STAR_FILL } else { RI_STAR_LINE },
                    HitTarget::BookmarkStar,
                    true,
                    None,
                    Some(if bookmarked { rgb(245, 200, 76) } else { COL_TEXT }),
                );
                self.draw_downloads_button(sb_dc, dl_r, has_active_dl);
                self.draw_icon_button(sb_dc, menu_r, RI_MENU, HitTarget::Menu, true, None, None);

                // Row 2: Search Engine button + Omnibox pill (native EDIT floats inside)
                let o_y = self.scale(38);
                let o_h = self.scale(28);
                let se_w = self.scale(34);
                let se_r = RECT { left: sb_pad, top: o_y, right: sb_pad + se_w, bottom: o_y + o_h };
                let se_bg = if self.hover_target == HitTarget::SearchEngine {
                    COL_TAB_HOVER
                } else {
                    COL_PILL_BG
                };
                draw_rounded_pill(sb_dc, se_r, se_bg, COL_BORDER, self.scale(7));
                let se_lbl = self.config.borrow().current_search_engine().short_label.clone();
                draw_text(
                    sb_dc,
                    &se_lbl,
                    se_r,
                    self.font_tiny,
                    COL_TEXT,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
                self.hit_rects.push(ButtonRect { target: HitTarget::SearchEngine, rect: se_r });

                let omni_r = RECT {
                    left: se_r.right + self.scale(4),
                    top: o_y,
                    right: sb_w - sb_pad,
                    bottom: o_y + o_h,
                };
                draw_rounded_pill(sb_dc, omni_r, COL_INPUT_BG, COL_BORDER, self.scale(8));
                let lock_r = RECT {
                    left: omni_r.left + self.scale(4),
                    top: omni_r.top,
                    right: omni_r.left + self.scale(20),
                    bottom: omni_r.bottom,
                };
                let (lock_glyph, lock_col) = if cur_url.starts_with("https://") {
                    (RI_LOCK, rgb(86, 206, 138))
                } else if cur_url.starts_with("http://") {
                    (RI_LOCK_UNLOCK, rgb(235, 118, 108))
                } else {
                    (RI_SHIELD_CHECK, COL_TEXT_MUTED)
                };
                draw_text(
                    sb_dc,
                    lock_glyph,
                    lock_r,
                    self.font_icon_sm,
                    lock_col,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );

                // Shift header hit_rects by sb_top into main window coordinates
                for br in &mut self.hit_rects[hit_before..] {
                    br.rect.top += sb_top;
                    br.rect.bottom += sb_top;
                }

                // Divider below sidebar header + right resize border
                let sep_pen = CreatePen(PS_SOLID, 1, COL_BORDER);
                let old_sp = SelectObject(sb_dc, sep_pen);
                let _ = MoveToEx(sb_dc, 0, hdr_h - 1, None);
                let _ = LineTo(sb_dc, sb_w - 1, hdr_h - 1);
                let _ = MoveToEx(sb_dc, sb_w - 1, 0, None);
                let _ = LineTo(sb_dc, sb_w - 1, sb_h);
                SelectObject(sb_dc, old_sp);
                let _ = DeleteObject(sep_pen);

                let row_h = self.scale(32);
                let row_gap = self.scale(4);
                let mut sy = hdr_h + sb_pad - self.vertical_tab_scroll;

                for (i, tab) in self.tabs.iter().enumerate() {
                    let tr_local = RECT {
                        left: sb_pad,
                        top: sy,
                        right: sb_w - sb_pad,
                        bottom: sy + row_h,
                    };
                    if tr_local.bottom >= hdr_h && tr_local.top <= sb_h {
                        let tr_win = RECT {
                            left: tr_local.left,
                            top: tr_local.top + sb_top,
                            right: tr_local.right,
                            bottom: tr_local.bottom + sb_top,
                        };
                        let is_active = i == self.active_tab;
                        let bg = if is_active {
                            COL_TAB_ACTIVE
                        } else if self.hover_target == HitTarget::Tab(i)
                            || self.hover_target == HitTarget::TabClose(i)
                            || self.hover_target == HitTarget::TabAudio(i)
                        {
                            COL_TAB_HOVER
                        } else {
                            COL_TAB_INACTIVE
                        };
                        let border_col = if is_active { COL_BORDER } else { bg };
                        draw_rounded_pill(sb_dc, tr_local, bg, border_col, self.scale(8));
                        self.hit_rects.push(ButtonRect { target: HitTarget::Tab(i), rect: tr_win });

                        let show_close = self.hover_target == HitTarget::Tab(i)
                            || self.hover_target == HitTarget::TabClose(i)
                            || self.hover_target == HitTarget::TabAudio(i)
                            || self.is_mouse_near_rect(tr_win, self.scale(14));

                        let close_sz = self.scale(18);
                        let close_local = RECT {
                            left: tr_local.right - close_sz - self.scale(6),
                            top: tr_local.top + (row_h - close_sz) / 2,
                            right: tr_local.right - self.scale(6),
                            bottom: tr_local.top + (row_h + close_sz) / 2,
                        };
                        if show_close {
                            self.hit_rects.push(ButtonRect {
                                target: HitTarget::TabClose(i),
                                rect: RECT {
                                    left: close_local.left,
                                    top: close_local.top + sb_top,
                                    right: close_local.right,
                                    bottom: close_local.bottom + sb_top,
                                },
                            });
                        }

                        let mut text_right = if show_close {
                            close_local.left - self.scale(4)
                        } else {
                            tr_local.right - self.scale(8)
                        };
                        if tab.is_playing_audio || tab.is_muted {
                            let aud_right = if show_close {
                                close_local.left - self.scale(2)
                            } else {
                                tr_local.right - self.scale(6)
                            };
                            let aud_local = RECT {
                                left: aud_right - close_sz,
                                top: close_local.top,
                                right: aud_right,
                                bottom: close_local.bottom,
                            };
                            draw_text(
                                sb_dc,
                                if tab.is_muted { RI_VOLUME_MUTE } else { RI_VOLUME_UP },
                                aud_local,
                                self.font_icon_sm,
                                if tab.is_muted { rgb(228, 108, 108) } else { rgb(122, 184, 255) },
                                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                            );
                            self.hit_rects.push(ButtonRect {
                                target: HitTarget::TabAudio(i),
                                rect: RECT {
                                    left: aud_local.left,
                                    top: aud_local.top + sb_top,
                                    right: aud_local.right,
                                    bottom: aud_local.bottom + sb_top,
                                },
                            });
                            text_right = aud_local.left - self.scale(3);
                        }

                        let fav_sz = self.scale(15);
                        let fav_x = tr_local.left + self.scale(8);
                        let fav_y = tr_local.top + (row_h - fav_sz) / 2;
                        if let Some(hbmp) = tab.favicon {
                            draw_favicon(sb_dc, hbmp, fav_x, fav_y, fav_sz, 32);
                        } else {
                            let (fg, fc) = if tab.is_private {
                                (RI_PRIVATE, rgb(186, 152, 255))
                            } else if tab.url == "lite://downloads" {
                                (RI_ARROW_DOWN, rgb(110, 198, 160))
                            } else if tab.url == "lite://passwords" {
                                (RI_LOCK, rgb(164, 146, 255))
                            } else if tab.url == "lite://history" {
                                (RI_REFRESH, rgb(146, 164, 232))
                            } else if tab.url == "lite://settings" {
                                (RI_LOCK, COL_TEXT_MUTED)
                            } else {
                                (RI_STAR_LINE, COL_TEXT_MUTED)
                            };
                            draw_text(
                                sb_dc,
                                fg,
                                RECT { left: fav_x, top: fav_y, right: fav_x + fav_sz, bottom: fav_y + fav_sz },
                                self.font_icon_sm,
                                fc,
                                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                            );
                        }

                        let text_r = RECT {
                            left: fav_x + fav_sz + self.scale(6),
                            top: tr_local.top + self.scale(1),
                            right: text_right,
                            bottom: tr_local.bottom - self.scale(1),
                        };
                        draw_text(
                            sb_dc,
                            &tab.display_title(),
                            text_r,
                            if is_active { self.font_bold } else { self.font_small },
                            if is_active { COL_TEXT } else { COL_TEXT_MUTED },
                            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                        );
                        if show_close {
                            draw_text(
                                sb_dc,
                                RI_CLOSE,
                                close_local,
                                self.font_icon_sm,
                                if self.hover_target == HitTarget::TabClose(i) { COL_TEXT } else { COL_TEXT_MUTED },
                                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                            );
                        }
                    }
                    sy += row_h + row_gap;
                }

                // "+ New Tab" button at bottom of vertical tab list
                let new_local = RECT {
                    left: sb_pad,
                    top: sy + self.scale(2),
                    right: sb_w - sb_pad,
                    bottom: sy + self.scale(2) + row_h,
                };
                if new_local.bottom >= hdr_h && new_local.top <= sb_h {
                    let nb_bg = if self.hover_target == HitTarget::NewTab {
                        COL_TAB_HOVER
                    } else {
                        COL_PILL_BG
                    };
                    draw_rounded_pill(sb_dc, new_local, nb_bg, COL_BORDER, self.scale(8));
                    draw_text(
                        sb_dc,
                        "+  New Tab",
                        new_local,
                        self.font_small,
                        COL_TEXT,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    self.hit_rects.push(ButtonRect {
                        target: HitTarget::NewTab,
                        rect: RECT {
                            left: new_local.left,
                            top: new_local.top + sb_top,
                            right: new_local.right,
                            bottom: new_local.bottom + sb_top,
                        },
                    });
                }

                let _ = BitBlt(hdc, 0, sb_top, sb_w, sb_h, sb_dc, 0, 0, SRCCOPY);
                SelectObject(sb_dc, old_sb_bmp);
                let _ = DeleteObject(sb_bmp);
                let _ = DeleteDC(sb_dc);
            }

            if h > chrome_h {
                fill_solid(
                    hdc,
                    RECT { left: self.sidebar_width(), top: chrome_h, right: w, bottom: h },
                    COL_TITLE_BG,
                );
            }

            let _ = EndPaint(self.hwnd, &ps);
        }
    }

    unsafe fn draw_icon_button(
        &mut self,
        hdc: HDC,
        rect: RECT,
        glyph: &str,
        target: HitTarget,
        enabled: bool,
        base_bg: Option<COLORREF>,
        icon_color: Option<COLORREF>,
    ) {
        let hovered = self.hover_target == target && enabled;
        let bg = if hovered {
            if let Some(b) = base_bg {
                brighten(b, 18)
            } else {
                COL_TAB_HOVER
            }
        } else {
            base_bg.unwrap_or(COL_NAV_BG)
        };
        if hovered || base_bg.is_some() {
            draw_rounded_pill(hdc, rect, bg, bg, self.scale(7));
        }
        let col = if enabled {
            icon_color.unwrap_or(COL_TEXT)
        } else {
            rgb(86, 88, 104)
        };
        draw_text(
            hdc,
            glyph,
            rect,
            self.font_icon,
            col,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        self.hit_rects.push(ButtonRect { target, rect });
    }

    unsafe fn draw_downloads_button(&mut self, hdc: HDC, rect: RECT, has_active_dl: bool) {
        let hovered = self.hover_target == HitTarget::Downloads;
        let base_bg = if has_active_dl {
            Some(COL_ACCENT_DARK)
        } else {
            None
        };
        let bg = if hovered {
            if let Some(b) = base_bg {
                brighten(b, 18)
            } else {
                COL_TAB_HOVER
            }
        } else {
            base_bg.unwrap_or(COL_NAV_BG)
        };
        if hovered || base_bg.is_some() {
            draw_rounded_pill(hdc, rect, bg, bg, self.scale(7));
        }

        // Brief damped shake animation when a download completes (480ms, 0% idle CPU)
        let dx = if let Some(t0) = self.download_shake_start {
            let secs = t0.elapsed().as_secs_f32();
            if secs < 0.48 {
                let decay = 1.0 - (secs / 0.48);
                ((secs * 40.0).sin() * decay * self.scale(3) as f32).round() as i32
            } else {
                0
            }
        } else {
            0
        };
        let glyph_rc = RECT {
            left: rect.left + dx,
            top: rect.top,
            right: rect.right + dx,
            bottom: rect.bottom,
        };
        draw_text(
            hdc,
            RI_ARROW_DOWN,
            glyph_rc,
            self.font_icon,
            COL_TEXT,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );

        // Crisp emerald notification dot in top-right corner until opened
        if self.download_unread_dot && !has_active_dl {
            let d = self.scale(7).max(6);
            let dot_r = RECT {
                left: rect.right - d - self.scale(2),
                top: rect.top + self.scale(2),
                right: rect.right - self.scale(2),
                bottom: rect.top + self.scale(2) + d,
            };
            draw_rounded_pill(hdc, dot_r, rgb(46, 213, 128), COL_NAV_BG, d);
        }

        self.hit_rects.push(ButtonRect {
            target: HitTarget::Downloads,
            rect,
        });
    }

    unsafe fn draw_text_button(
        &mut self,
        hdc: HDC,
        rect: RECT,
        label: &str,
        target: HitTarget,
        enabled: bool,
        base_bg: Option<COLORREF>,
    ) {
        let hovered = self.hover_target == target && enabled;
        let bg = if hovered {
            COL_TAB_HOVER
        } else {
            base_bg.unwrap_or(COL_NAV_BG)
        };
        if hovered || base_bg.is_some() {
            draw_rounded_pill(hdc, rect, bg, bg, self.scale(7));
        }
        let col = if enabled { COL_TEXT } else { rgb(86, 88, 104) };
        draw_text(
            hdc,
            label,
            rect,
            self.font_small,
            col,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        self.hit_rects.push(ButtonRect { target, rect });
    }
    fn save_window_state(&self) {
        unsafe {
            let mut wp = WINDOWPLACEMENT {
                length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            if GetWindowPlacement(self.hwnd, &mut wp).is_ok() {
                let is_max =
                    wp.showCmd == SW_SHOWMAXIMIZED.0 as u32 || IsZoomed(self.hwnd).as_bool();
                let nr = wp.rcNormalPosition;
                let w = (nr.right - nr.left).max(640);
                let h = (nr.bottom - nr.top).max(480);
                let mut cfg = self.config.borrow_mut();
                cfg.window_maximized = is_max;
                cfg.window_x = nr.left;
                cfg.window_y = nr.top;
                cfg.window_w = w;
                cfg.window_h = h;
                cfg.save();
            }
        }
    }
}

impl Drop for BrowserApp {
    fn drop(&mut self) {
        self.windows.borrow_mut().retain(|&h| h != self.hwnd);
        if let Ok(mut g) = self.ram_hwnds.lock() {
            let me = self.hwnd.0 as isize;
            g.retain(|&raw| raw != me);
        }
        let is_last_window = self.windows.borrow().is_empty();
        if is_last_window {
            self.ram_stop.store(true, Ordering::Relaxed);
        }
        if let Some(pd) = self.pending_download.take() {
            unsafe {
                let _ = pd.args.SetCancel(true);
                let _ = pd.deferral.Complete();
            }
        }
        if let Some(pp) = self.pending_permission.take() {
            unsafe {
                let _ = pp.args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
                let _ = pp.deferral.Complete();
            }
        }
        // Only save session tabs when the last window closes (so closing a merged/empty window
        // never wipes out the tabs still open in your remaining window!)
        if is_last_window {
            let mut cfg = self.config.borrow_mut();
            cfg.adblock_total_blocked = self.adblock.borrow().total_blocked();
            cfg.session_tabs = self
                .tabs
                .iter()
                .filter(|t| !t.is_private && !t.url.is_empty())
                .map(|t| SessionTab {
                    title: t.title.clone(),
                    url: t.url.clone(),
                })
                .collect();
            cfg.session_active_tab = self.active_tab;
            cfg.save();
        }
        for tab in &mut self.tabs {
            if let Some(ctrl) = tab.controller.take() {
                unsafe {
                    let _ = ctrl.Close();
                }
            }
            tab.webview = None;
        }
        unsafe {
            let _ = DestroyWindow(self.suggest_popup);
            let _ = DestroyWindow(self.download_popup);
            let _ = DestroyWindow(self.drag_ghost);
            let _ = DestroyWindow(self.palette_popup);
            let _ = DeleteObject(self.font_ui);
            let _ = DeleteObject(self.font_small);
            let _ = DeleteObject(self.font_bold);
            let _ = DeleteObject(self.font_tiny);
            let _ = DeleteObject(self.font_icon);
            let _ = DeleteObject(self.font_icon_sm);
            let _ = DeleteObject(self.brush_input_bg);
            let _ = DeleteObject(self.brush_popup_bg);
            if is_last_window {
                SHARED_RUNTIME.with(|slot| {
                    if let Some(rt) = slot.borrow_mut().take() {
                        if !rt.font_mem_handle.is_invalid() {
                            let _ = RemoveFontMemResourceEx(rt.font_mem_handle);
                        }
                    }
                });
            }
        }
    }
}

fn brighten(col: COLORREF, delta: u8) -> COLORREF {
    let r = ((col.0 & 0xFF) as u8).saturating_add(delta);
    let g = (((col.0 >> 8) & 0xFF) as u8).saturating_add(delta);
    let b = (((col.0 >> 16) & 0xFF) as u8).saturating_add(delta);
    rgb(r, g, b)
}

unsafe fn create_browser_window_hwnd(
    hinstance: HINSTANCE,
    win_x: i32,
    win_y: i32,
    win_w: i32,
    win_h: i32,
    maximized: bool,
) -> Option<HWND> {
    let hwnd = CreateWindowExW(
        Default::default(),
        w!("LiteBrowserRSWindowClass"),
        w!("LiteBrowser RS"),
        WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
        win_x,
        win_y,
        win_w,
        win_h,
        None,
        None,
        hinstance,
        None,
    )
    .ok()?;

    if let Ok(big_ico) = LoadImageW(hinstance, PCWSTR(1 as _), IMAGE_ICON, 32, 32, LR_DEFAULTCOLOR)
    {
        SendMessageW(
            hwnd,
            WM_SETICON,
            WPARAM(ICON_BIG as usize),
            LPARAM(big_ico.0 as isize),
        );
    }
    if let Ok(sm_ico) = LoadImageW(hinstance, PCWSTR(1 as _), IMAGE_ICON, 16, 16, LR_DEFAULTCOLOR) {
        SendMessageW(
            hwnd,
            WM_SETICON,
            WPARAM(ICON_SMALL as usize),
            LPARAM(sm_ico.0 as isize),
        );
    }
    apply_app_identity_to_window(hwnd);

    let dark_mode: i32 = 1;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        &dark_mode as *const _ as *const _,
        std::mem::size_of::<i32>() as u32,
    );

    let margins = MARGINS {
        cxLeftWidth: 0,
        cxRightWidth: 0,
        cyTopHeight: 1,
        cyBottomHeight: 0,
    };
    let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);

    let _ = SetWindowPos(
        hwnd,
        None,
        0,
        0,
        0,
        0,
        SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
    );

    let _ = ShowWindow(hwnd, if maximized { SW_MAXIMIZE } else { SW_SHOW });
    Some(hwnd)
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("PANIC: {}\n", info);
        let _ = std::fs::write(AppConfig::data_dir().join("crash.log"), &msg);
    }));
    cleanup_old_update_binary();
    disable_eco_qos();
    init_app_user_model_id();
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        ensure_windows_app_identity();

        let hinstance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class_name = w!("LiteBrowserRSWindowClass");

        let app_icon = LoadIconW(hinstance, PCWSTR(1 as _)).unwrap_or_default();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance,
            lpszClassName: class_name,
            hIcon: app_icon,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let popup_wc = WNDCLASSW {
            lpfnWndProc: Some(popup_wnd_proc),
            hInstance: hinstance,
            lpszClassName: w!("LiteBrowserPopupClass"),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&popup_wc);

        let init_cfg = AppConfig::load();
        let win_w = init_cfg.window_w.max(640);
        let win_h = init_cfg.window_h.max(480);
        let (win_x, win_y) = if init_cfg.window_x != i32::MIN && init_cfg.window_y != i32::MIN {
            let pt = POINT {
                x: init_cfg.window_x + 40,
                y: init_cfg.window_y + 40,
            };
            let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(mon, &mut mi).as_bool() {
                let work = mi.rcWork;
                let cx = init_cfg.window_x.clamp(work.left, (work.right - 200).max(work.left));
                let cy = init_cfg.window_y.clamp(work.top, (work.bottom - 120).max(work.top));
                (cx, cy)
            } else {
                (CW_USEDEFAULT, CW_USEDEFAULT)
            }
        } else {
            (CW_USEDEFAULT, CW_USEDEFAULT)
        };

        let _hwnd = create_browser_window_hwnd(
            hinstance,
            win_x,
            win_y,
            win_w,
            win_h,
            init_cfg.window_maximized,
        )
        .expect("Failed to create main window");

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        CoUninitialize();
    }
}

unsafe extern "system" fn popup_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut BrowserApp;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let app = &mut *ptr;
    match msg {
        WM_ERASEBKGND => {
            if hwnd == app.suggest_popup
                || hwnd == app.download_popup
                || hwnd == app.drag_ghost
            {
                return LRESULT(1);
            }
            let hdc = HDC(wparam.0 as _);
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            fill_solid(hdc, rc, COL_TAB_ACTIVE);
            LRESULT(1)
        }
        WM_PAINT if hwnd == app.suggest_popup => {
            app.paint_suggest_popup();
            LRESULT(0)
        }
        WM_PAINT if hwnd == app.download_popup => {
            app.paint_download_popup();
            LRESULT(0)
        }
        WM_PAINT if hwnd == app.drag_ghost => {
            app.paint_drag_ghost();
            LRESULT(0)
        }
        WM_MOUSEMOVE if hwnd == app.download_popup => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let hit = app.hit_test_download_popup(x, y);
            if hit != app.download_popup_hover {
                app.download_popup_hover = hit;
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN if hwnd == app.download_popup => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            app.handle_download_popup_click(x, y);
            LRESULT(0)
        }
        WM_MOUSEMOVE if hwnd == app.suggest_popup => {
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let pad_v = app.scale(6);
            let row_h = app.scale(34);
            let hit = if y >= pad_v {
                let idx = ((y - pad_v) / row_h) as usize;
                if idx < app.suggest_items.len() {
                    Some(idx)
                } else {
                    None
                }
            } else {
                None
            };
            if hit != app.suggest_selected {
                app.suggest_selected = hit;
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN if hwnd == app.suggest_popup => {
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let pad_v = app.scale(6);
            let row_h = app.scale(34);
            if y >= pad_v {
                let idx = ((y - pad_v) / row_h) as usize;
                if idx < app.suggest_items.len() {
                    app.suggest_selected = Some(idx);
                    app.execute_suggest_selection();
                }
            }
            LRESULT(0)
        }
        WM_CTLCOLOREDIT => {
            let hdc = HDC(wparam.0 as _);
            SetTextColor(hdc, COL_TEXT);
            SetBkColor(hdc, COL_INPUT_BG);
            LRESULT(app.brush_input_bg.0 as isize)
        }
        WM_CTLCOLORLISTBOX => {
            let hdc = HDC(wparam.0 as _);
            SetTextColor(hdc, COL_TEXT);
            SetBkColor(hdc, COL_TAB_ACTIVE);
            LRESULT(app.brush_popup_bg.0 as isize)
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as u16;
            let code = ((wparam.0 >> 16) & 0xFFFF) as u32;
            if id == ID_PALETTE_EDIT && code == EN_CHANGE {
                let q = get_window_text(app.palette_edit);
                app.refresh_palette_results(&q);
            } else if id == ID_PALETTE_LIST && code == LBN_DBLCLK {
                app.execute_palette_selection();
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_CREATE {
        let app = BrowserApp::new(hwnd);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(app) as isize);
        let _ = SetTimer(hwnd, TIMER_TAB_SLEEP, 15000, None);
        return LRESULT(0);
    }

    if msg == WM_NCCALCSIZE && wparam.0 != 0 {
        let params = &mut *(lparam.0 as *mut NCCALCSIZE_PARAMS);
        let border = GetSystemMetrics(SM_CXFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER);
        if IsZoomed(hwnd).as_bool() {
            params.rgrc[0].left += border;
            params.rgrc[0].top += border;
            params.rgrc[0].right -= border;
            params.rgrc[0].bottom -= border;
        } else {
            params.rgrc[0].left += border;
            params.rgrc[0].right -= border;
            params.rgrc[0].bottom -= border;
        }
        return LRESULT(0);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut BrowserApp;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let app = &mut *ptr;

    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_NCHITTEST => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            LRESULT(app.nc_hittest(x, y))
        }
        WM_MOVE => {
            app.notify_webview_moved();
            LRESULT(0)
        }
        WM_SIZE => {
            app.hide_popups();
            if wparam.0 == SIZE_MINIMIZED as usize {
                app.on_window_minimized();
            } else if wparam.0 == SIZE_RESTORED as usize || wparam.0 == SIZE_MAXIMIZED as usize {
                app.on_window_restored();
            }
            app.update_layout();
            app.repaint();
            LRESULT(0)
        }
        WM_PAINT => {
            app.paint();
            LRESULT(0)
        }
        WM_CTLCOLOREDIT => {
            let hdc = HDC(wparam.0 as _);
            SetTextColor(hdc, COL_TEXT);
            SetBkColor(hdc, COL_INPUT_BG);
            LRESULT(app.brush_input_bg.0 as isize)
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as u16;
            let code = ((wparam.0 >> 16) & 0xFFFF) as u32;
            if id == ID_OMNIBOX {
                if code == EN_CHANGE {
                    app.update_omnibox_suggestions();
                } else if code == EN_KILLFOCUS {
                    // Don't hide the suggestion popup if the user just clicked inside it!
                    let mut pt = POINT::default();
                    let mut prc = RECT::default();
                    let clicked_popup =
                        windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut pt).is_ok()
                            && GetWindowRect(app.suggest_popup, &mut prc).is_ok()
                            && pt.x >= prc.left
                            && pt.x <= prc.right
                            && pt.y >= prc.top
                            && pt.y <= prc.bottom;
                    if !clicked_popup {
                        let _ = ShowWindow(app.suggest_popup, SW_HIDE);
                    }
                }
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            if app.config.borrow().vertical_tabs {
                let mut pt = POINT {
                    x: (lparam.0 & 0xFFFF) as i16 as i32,
                    y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
                };
                let _ = ScreenToClient(hwnd, &mut pt);
                let tabs_top = app.tab_bar_height() + app.scale(74);
                if pt.x < app.sidebar_width() && pt.y >= tabs_top {
                    let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as i32;
                    let mut rc = RECT::default();
                    let _ = GetClientRect(hwnd, &mut rc);
                    let visible_h = (rc.bottom - tabs_top).max(60);
                    let total_h = (app.tabs.len() as i32 + 1) * app.scale(36) + app.scale(24);
                    let max_scroll = (total_h - visible_h).max(0);
                    app.vertical_tab_scroll =
                        (app.vertical_tab_scroll - (delta / 120) * app.scale(36))
                            .clamp(0, max_scroll);
                    app.repaint();
                }
            }
            LRESULT(0)
        }
        WM_SETCURSOR => {
            if (lparam.0 & 0xFFFF) as u32 == HTCLIENT {
                let mut pt = POINT::default();
                if windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut pt).is_ok() {
                    let _ = ScreenToClient(hwnd, &mut pt);
                    if app.dragging_sidebar || app.is_on_sidebar_resize_edge(pt.x, pt.y) {
                        if let Ok(cur) = LoadCursorW(None, IDC_SIZEWE) {
                            SetCursor(cur);
                            return LRESULT(1);
                        }
                    }
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            app.last_mouse_pos = POINT { x, y };
            if app.dragging_sidebar {
                let logical_w = ((x * 96) / app.dpi.max(96) as i32).clamp(196, 440);
                {
                    let mut cfg = app.config.borrow_mut();
                    cfg.vertical_sidebar_width = logical_w;
                }
                app.update_layout();
                app.repaint();
                return LRESULT(0);
            }
            if app.tab_drag.is_some() {
                app.update_tab_drag(x, y);
                return LRESULT(0);
            }
            let (hit, _) = app.hit_test(x, y);
            let near = app.find_near_tab();
            if hit != app.hover_target || near != app.near_tab_idx {
                app.hover_target = hit;
                app.near_tab_idx = near;
                app.repaint();
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            if app.is_on_sidebar_resize_edge(x, y) {
                app.dragging_sidebar = true;
                SetCapture(hwnd);
                return LRESULT(0);
            }
            app.on_left_click(x, y);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            if app.dragging_sidebar {
                app.dragging_sidebar = false;
                let _ = ReleaseCapture();
                app.config.borrow().save();
                return LRESULT(0);
            }
            if app.tab_drag.is_some() {
                app.finish_tab_drag(x, y);
                return LRESULT(0);
            }
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            if app.tab_drag.is_some() {
                app.cancel_tab_drag();
            }
            LRESULT(0)
        }
        WM_COPYDATA => {
            let cds = &*(lparam.0 as *const COPYDATASTRUCT);
            if cds.dwData == COPYDATA_MERGE_TAB && !cds.lpData.is_null() && cds.cbData > 0 {
                let slice =
                    std::slice::from_raw_parts(cds.lpData as *const u8, cds.cbData as usize);
                if let Ok(payload) = std::str::from_utf8(slice) {
                    if let Some((priv_flag, url)) = payload.split_once('|') {
                        let is_priv = priv_flag == "1";
                        app.open_new_tab(Some(url.to_string()), is_priv);
                        if IsIconic(hwnd).as_bool() {
                            let _ = ShowWindow(hwnd, SW_RESTORE);
                        }
                        let _ = SetForegroundWindow(hwnd);
                        return LRESULT(1);
                    }
                }
            }
            LRESULT(0)
        }
        WM_MBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            app.on_middle_click(x, y);
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            app.on_right_click(x, y);
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_TAB_SLEEP {
                app.check_auto_sleep();
                if app.tabs.iter().any(|t| t.is_playing_audio) {
                    let pid = app.webview_browser_pid.load(Ordering::Relaxed);
                    let _ = adopt_pip_windows(
                        pid,
                        app.icon_big_raw,
                        app.icon_small_raw,
                        &mut app.adopted_pip_hwnds,
                    );
                }
            } else if wparam.0 == TIMER_PIP_ADOPT {
                app.tick_pip_adoption();
            } else if wparam.0 == TIMER_DL_SHAKE {
                let done = app
                    .download_shake_start
                    .map(|t| t.elapsed() >= Duration::from_millis(480))
                    .unwrap_or(true);
                if done {
                    app.download_shake_start = None;
                    let _ = KillTimer(hwnd, TIMER_DL_SHAKE);
                }
                app.repaint();
            } else if wparam.0 == TIMER_DL_POPUP {
                app.hide_download_popup();
            }
            LRESULT(0)
        }
        WM_APP_RAM_UPDATED => {
            if let Ok(g) = app.ram_shared.lock() {
                app.ram_stats = *g;
            }
            app.enforce_ram_ceiling();
            app.repaint();
            LRESULT(0)
        }
        WM_APP_ENV_READY => {
            if app.tabs.is_empty() {
                app.restore_lazy_session_or_home();
            }
            LRESULT(0)
        }
        WM_APP_TAB_UPDATED | WM_APP_NEW_TAB_URL => {
            app.process_webview_events();
            LRESULT(0)
        }
        WM_APP_SHORTCUT => {
            app.handle_shortcut(wparam.0);
            LRESULT(0)
        }
        WM_APP_OMNIBOX_ENTER => {
            if !app.execute_suggest_selection() {
                let text = get_window_text(app.omnibox);
                app.navigate_active(&text);
            }
            LRESULT(0)
        }
        WM_APP_OMNIBOX_NAV_LIST => {
            app.step_suggest_selection(wparam.0 as isize);
            LRESULT(0)
        }
        WM_APP_OMNIBOX_TAB => {
            app.complete_suggest_into_omnibox();
            LRESULT(0)
        }
        WM_APP_SUGGESTIONS_READY => {
            app.merge_remote_suggestions(wparam.0 as u64);
            LRESULT(0)
        }
        WM_APP_VAULT_AUTH_DONE => {
            app.on_vault_auth_done(wparam.0);
            LRESULT(0)
        }
        WM_APP_UPDATE_STATE => {
            app.on_update_state_changed();
            LRESULT(0)
        }
        WM_APP_OMNIBOX_ESC => {
            let _ = ShowWindow(app.suggest_popup, SW_HIDE);
            app.focus_active_webview();
            LRESULT(0)
        }
        WM_APP_PALETTE_ENTER => {
            app.execute_palette_selection();
            LRESULT(0)
        }
        WM_APP_PALETTE_ESC => {
            app.hide_popups();
            app.focus_active_webview();
            LRESULT(0)
        }
        WM_APP_PALETTE_NAV_LIST => {
            step_listbox(app.palette_list, wparam.0 as isize);
            LRESULT(0)
        }
        WM_APP_FIND_ENTER => {
            let shift = (GetKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;
            app.trigger_find(shift);
            LRESULT(0)
        }
        WM_APP_FIND_ESC => {
            app.toggle_find_bar(false);
            LRESULT(0)
        }
        WM_APP_ADBLOCK_UPDATED => {
            if wparam.0 == 1 {
                let count = lparam.0 as usize;
                let rules = {
                    let mut ab = app.adblock.borrow_mut();
                    ab.reload_from_disk();
                    ab.loaded_rule_count()
                };
                app.set_toast(format!("{} lists ({}k rules)", count, rules / 1000));
                if let Some(idx) = app.tabs.iter().position(|t| t.url == "lite://settings") {
                    app.refresh_internal_tab(idx);
                }
            } else {
                app.set_toast("Filter update failed");
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            let state = (wparam.0 & 0xFFFF) as u32;
            let minimized = ((wparam.0 >> 16) & 0xFFFF) != 0;
            if state == WA_INACTIVE {
                let other = HWND(lparam.0 as _);
                if other != app.suggest_popup
                    && other != app.palette_popup
                    && other != app.download_popup
                {
                    app.hide_popups();
                }
            } else if !minimized {
                let focused = GetFocus();
                if focused != app.omnibox
                    && focused != app.find_edit
                    && focused != app.palette_edit
                {
                    app.focus_active_webview();
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_SETFOCUS => {
            app.focus_active_webview();
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let ctrl = (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
            let shift = (GetKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;
            let alt = (GetKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0;
            match (ctrl, shift, alt, wparam.0 as u32) {
                (true, false, false, 0x54) => app.handle_shortcut(SHORTCUT_NEW_TAB),
                (true, true, false, 0x4E) => app.handle_shortcut(SHORTCUT_NEW_PRIVATE_TAB),
                (true, false, false, 0x57) => app.handle_shortcut(SHORTCUT_CLOSE_TAB),
                (true, false, false, 0x4C) | (true, false, false, 0x45) => {
                    app.handle_shortcut(SHORTCUT_FOCUS_OMNIBOX)
                }
                (true, true, false, 0x54) => app.handle_shortcut(SHORTCUT_REOPEN_TAB),
                (true, false, false, 0x4B) | (true, true, false, 0x50) => {
                    app.handle_shortcut(SHORTCUT_COMMAND_PALETTE)
                }
                (true, false, false, k) if k == VK_TAB.0 as u32 => {
                    app.handle_shortcut(SHORTCUT_NEXT_TAB)
                }
                (true, true, false, k) if k == VK_TAB.0 as u32 => {
                    app.handle_shortcut(SHORTCUT_PREV_TAB)
                }
                (true, false, false, 0x52) => app.handle_shortcut(SHORTCUT_RELOAD),
                (false, false, false, k) if k == VK_F5.0 as u32 => {
                    app.handle_shortcut(SHORTCUT_RELOAD)
                }
                (true, false, false, 0x46) => app.handle_shortcut(SHORTCUT_FIND),
                (true, false, false, 0x48) => app.handle_shortcut(SHORTCUT_HISTORY),
                (true, false, false, 0x4A) => app.handle_shortcut(SHORTCUT_DOWNLOADS),
                (true, true, false, 0x42) => app.handle_shortcut(SHORTCUT_TOGGLE_BOOKMARKS),
                (true, false, true, 0x52) => app.handle_shortcut(SHORTCUT_READER_MODE),
                (true, false, false, k) if k == VK_OEM_PLUS.0 as u32 => {
                    app.handle_shortcut(SHORTCUT_ZOOM_IN)
                }
                (true, false, false, k) if k == VK_OEM_MINUS.0 as u32 => {
                    app.handle_shortcut(SHORTCUT_ZOOM_OUT)
                }
                (true, false, false, 0x30) => app.handle_shortcut(SHORTCUT_ZOOM_RESET),
                (false, false, true, k) if k == VK_LEFT.0 as u32 => {
                    app.handle_shortcut(SHORTCUT_BACK)
                }
                (false, false, true, k) if k == VK_RIGHT.0 as u32 => {
                    app.handle_shortcut(SHORTCUT_FORWARD)
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            app.save_window_state();
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            let windows_ref = Rc::clone(&app.windows);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ptr));
            if windows_ref.borrow().is_empty() {
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn step_listbox(lb: HWND, dir: isize) {
    let count = SendMessageW(lb, LB_GETCOUNT, WPARAM(0), LPARAM(0)).0;
    if count <= 0 {
        return;
    }
    let cur = SendMessageW(lb, LB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
    let next = if cur < 0 {
        if dir > 0 { 0 } else { count - 1 }
    } else {
        (cur + dir).clamp(0, count - 1)
    };
    SendMessageW(lb, LB_SETCURSEL, WPARAM(next as usize), LPARAM(0));
}

/// Clean Ctrl+Backspace word deletion for Win32 EDIT controls (eliminates the `▯` 0x7F box!).
unsafe fn delete_prev_word(hwnd: HWND) {
    let mut start: u32 = 0;
    let mut end: u32 = 0;
    SendMessageW(
        hwnd,
        EM_GETSEL,
        WPARAM(&mut start as *mut u32 as usize),
        LPARAM(&mut end as *mut u32 as isize),
    );
    if start != end {
        let empty = w!("");
        SendMessageW(hwnd, EM_REPLACESEL, WPARAM(1), LPARAM(empty.as_ptr() as isize));
        return;
    }
    if start == 0 {
        return;
    }
    let text = get_window_text(hwnd);
    let chars: Vec<char> = text.chars().collect();
    let mut pos = (start as usize).min(chars.len());
    while pos > 0 && !chars[pos - 1].is_alphanumeric() {
        pos -= 1;
    }
    while pos > 0 && chars[pos - 1].is_alphanumeric() {
        pos -= 1;
    }
    SendMessageW(hwnd, EM_SETSEL, WPARAM(pos), LPARAM(start as isize));
    let empty = w!("");
    SendMessageW(hwnd, EM_REPLACESEL, WPARAM(1), LPARAM(empty.as_ptr() as isize));
}

fn is_allowed_edit_control_char(ch: usize) -> bool {
    matches!(ch, 0x08 | 0x03 | 0x16 | 0x18 | 0x1A)
}

unsafe extern "system" fn omnibox_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _uid: usize,
    ref_data: usize,
) -> LRESULT {
    let parent = HWND(ref_data as _);
    match msg {
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            let ctrl = (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
            if ctrl && vk == VK_BACK.0 {
                delete_prev_word(hwnd);
                return LRESULT(0);
            }
            if vk == VK_RETURN.0 {
                let _ = PostMessageW(parent, WM_APP_OMNIBOX_ENTER, WPARAM(0), LPARAM(0));
                return LRESULT(0);
            }
            if vk == VK_ESCAPE.0 {
                let _ = PostMessageW(parent, WM_APP_OMNIBOX_ESC, WPARAM(0), LPARAM(0));
                return LRESULT(0);
            }
            if vk == VK_DOWN.0 {
                let _ = PostMessageW(parent, WM_APP_OMNIBOX_NAV_LIST, WPARAM(1), LPARAM(0));
                return LRESULT(0);
            }
            if vk == VK_UP.0 {
                let _ = PostMessageW(parent, WM_APP_OMNIBOX_NAV_LIST, WPARAM((-1isize) as usize), LPARAM(0));
                return LRESULT(0);
            }
            if !ctrl && vk == VK_TAB.0 {
                let _ = PostMessageW(parent, WM_APP_OMNIBOX_TAB, WPARAM(0), LPARAM(0));
                return LRESULT(0);
            }
            if ctrl && vk == 0x41 {
                SendMessageW(hwnd, EM_SETSEL, WPARAM(0), LPARAM(-1isize));
                return LRESULT(0);
            }
            let shift = (GetKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;
            let global_sc = match (ctrl, shift, vk as u32) {
                (true, false, 0x54) => Some(SHORTCUT_NEW_TAB),
                (true, true, 0x54) => Some(SHORTCUT_REOPEN_TAB),
                (true, true, 0x4E) => Some(SHORTCUT_NEW_PRIVATE_TAB),
                (true, false, 0x57) => Some(SHORTCUT_CLOSE_TAB),
                (true, false, 0x48) => Some(SHORTCUT_HISTORY),
                (true, false, 0x4A) => Some(SHORTCUT_DOWNLOADS),
                (true, false, 0x4B) | (true, true, 0x50) => Some(SHORTCUT_COMMAND_PALETTE),
                (true, false, 0x4C) | (true, false, 0x45) => Some(SHORTCUT_FOCUS_OMNIBOX),
                (true, false, 0x52) => Some(SHORTCUT_RELOAD),
                (false, false, k) if k == VK_F5.0 as u32 => Some(SHORTCUT_RELOAD),
                (true, false, k) if k == VK_TAB.0 as u32 => Some(SHORTCUT_NEXT_TAB),
                (true, true, k) if k == VK_TAB.0 as u32 => Some(SHORTCUT_PREV_TAB),
                (true, true, 0x42) => Some(SHORTCUT_TOGGLE_BOOKMARKS),
                _ => None,
            };
            if let Some(sc) = global_sc {
                let _ = PostMessageW(parent, WM_APP_SHORTCUT, WPARAM(sc), LPARAM(0));
                return LRESULT(0);
            }
        }
        WM_CHAR => {
            // Swallow 0x7F (Ctrl+Backspace DEL tofu box) and non-editing control chars
            if wparam.0 == 0x7F || (wparam.0 < 0x20 && !is_allowed_edit_control_char(wparam.0)) {
                return LRESULT(0);
            }
        }
        WM_SYSCHAR => return LRESULT(0),
        _ => {}
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn palette_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _uid: usize,
    ref_data: usize,
) -> LRESULT {
    let parent = HWND(ref_data as _);
    match msg {
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            let ctrl = (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
            if ctrl && vk == VK_BACK.0 {
                delete_prev_word(hwnd);
                return LRESULT(0);
            }
            if vk == VK_RETURN.0 {
                let _ = PostMessageW(parent, WM_APP_PALETTE_ENTER, WPARAM(0), LPARAM(0));
                return LRESULT(0);
            }
            if vk == VK_ESCAPE.0 {
                let _ = PostMessageW(parent, WM_APP_PALETTE_ESC, WPARAM(0), LPARAM(0));
                return LRESULT(0);
            }
            if vk == VK_DOWN.0 {
                let _ = PostMessageW(parent, WM_APP_PALETTE_NAV_LIST, WPARAM(1), LPARAM(0));
                return LRESULT(0);
            }
            if vk == VK_UP.0 {
                let _ = PostMessageW(parent, WM_APP_PALETTE_NAV_LIST, WPARAM((-1isize) as usize), LPARAM(0));
                return LRESULT(0);
            }
        }
        WM_CHAR => {
            if wparam.0 == 0x7F || (wparam.0 < 0x20 && !is_allowed_edit_control_char(wparam.0)) {
                return LRESULT(0);
            }
        }
        WM_SYSCHAR => return LRESULT(0),
        _ => {}
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn find_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _uid: usize,
    ref_data: usize,
) -> LRESULT {
    let parent = HWND(ref_data as _);
    match msg {
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            let ctrl = (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
            if ctrl && vk == VK_BACK.0 {
                delete_prev_word(hwnd);
                return LRESULT(0);
            }
            if vk == VK_RETURN.0 {
                let _ = PostMessageW(parent, WM_APP_FIND_ENTER, WPARAM(0), LPARAM(0));
                return LRESULT(0);
            }
            if vk == VK_ESCAPE.0 {
                let _ = PostMessageW(parent, WM_APP_FIND_ESC, WPARAM(0), LPARAM(0));
                return LRESULT(0);
            }
        }
        WM_CHAR => {
            if wparam.0 == 0x7F || (wparam.0 < 0x20 && !is_allowed_edit_control_char(wparam.0)) {
                return LRESULT(0);
            }
        }
        WM_SYSCHAR => return LRESULT(0),
        _ => {}
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

unsafe fn create_font(dpi: u32, px: i32, weight: i32, face: PCWSTR) -> HFONT {
    let height = -((px * dpi as i32) / 96);
    CreateFontW(
        height,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        DEFAULT_CHARSET.0 as u32,
        OUT_DEFAULT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        CLEARTYPE_QUALITY.0 as u32,
        (DEFAULT_PITCH.0 | FF_SWISS.0) as u32,
        face,
    )
}

unsafe fn fill_solid(hdc: HDC, rect: RECT, color: COLORREF) {
    let brush = CreateSolidBrush(color);
    FillRect(hdc, &rect, brush);
    let _ = DeleteObject(brush);
}

unsafe fn draw_rounded_pill(hdc: HDC, rect: RECT, fill: COLORREF, border: COLORREF, radius: i32) {
    let brush = CreateSolidBrush(fill);
    let pen = CreatePen(PS_SOLID, 1, border);
    let old_b = SelectObject(hdc, brush);
    let old_p = SelectObject(hdc, pen);
    let _ = RoundRect(hdc, rect.left, rect.top, rect.right, rect.bottom, radius, radius);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    let _ = DeleteObject(brush);
    let _ = DeleteObject(pen);
}

unsafe fn draw_text(
    hdc: HDC,
    text: &str,
    mut rect: RECT,
    font: HFONT,
    color: COLORREF,
    flags: windows::Win32::Graphics::Gdi::DRAW_TEXT_FORMAT,
) {
    if text.is_empty() {
        return;
    }
    let old_f = SelectObject(hdc, font);
    SetTextColor(hdc, color);
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    let _ = DrawTextW(hdc, &mut wide, &mut rect, flags);
    SelectObject(hdc, old_f);
}

fn get_window_text(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let written = GetWindowTextW(hwnd, &mut buf);
        String::from_utf16_lossy(&buf[..written as usize])
    }
}

fn register_windows_default_browser() {
    let Ok(exe_path) = std::env::current_exe() else {
        return;
    };
    let exe = exe_path.to_string_lossy().replace('\'', "''");
    let script = format!(
        r#"$e='{exe}'; $id='LiteBrowserRS'; $p='LiteBrowserRSHTML';
$c="HKCU:\Software\Clients\StartMenuInternet\$id"; $cap="$c\Capabilities"; $pr="HKCU:\Software\Classes\$p";
New-Item -Path "$c\DefaultIcon","$c\shell\open\command","$cap\URLAssociations","$cap\FileAssociations","$cap\Startmenu","$pr\DefaultIcon","$pr\shell\open\command","HKCU:\Software\RegisteredApplications" -Force | Out-Null;
Set-ItemProperty $c '(Default)' 'LiteBrowser RS';
Set-ItemProperty "$c\DefaultIcon" '(Default)' "$e,0";
Set-ItemProperty "$c\shell\open\command" '(Default)' "`"$e`" `"%1`"";
Set-ItemProperty $cap 'ApplicationName' 'LiteBrowser RS';
Set-ItemProperty $cap 'ApplicationDescription' 'Low-RAM native Rust + WebView2 browser';
Set-ItemProperty $cap 'ApplicationIcon' "$e,0";
Set-ItemProperty "$cap\Startmenu" 'StartMenuInternet' $id;
Set-ItemProperty "$cap\URLAssociations" 'http' $p;
Set-ItemProperty "$cap\URLAssociations" 'https' $p;
foreach($x in '.htm','.html','.shtml','.xhtml','.webp','.svg','.pdf'){{ Set-ItemProperty "$cap\FileAssociations" $x $p }};
Set-ItemProperty $pr '(Default)' 'LiteBrowser RS HTML Document';
Set-ItemProperty "$pr\DefaultIcon" '(Default)' "$e,0";
Set-ItemProperty "$pr\shell\open\command" '(Default)' "`"$e`" `"%1`"";
Set-ItemProperty 'HKCU:\Software\RegisteredApplications' $id "Software\Clients\StartMenuInternet\$id\Capabilities";
Start-Process 'ms-settings:defaultapps'"#
    );
    let _ = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .spawn();
}

struct FindBrowserWinCtx {
    self_hwnd: HWND,
    pt: POINT,
    found: Option<HWND>,
}

unsafe extern "system" fn enum_browser_win_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam.0 as *mut FindBrowserWinCtx);
    if hwnd == ctx.self_hwnd || !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
        return BOOL(1);
    }
    let mut rc = RECT::default();
    if GetWindowRect(hwnd, &mut rc).is_err() {
        return BOOL(1);
    }
    if ctx.pt.x < rc.left || ctx.pt.x > rc.right || ctx.pt.y < rc.top || ctx.pt.y > rc.bottom {
        return BOOL(1);
    }
    let mut cls_buf = [0u16; 64];
    let len = GetClassNameW(hwnd, &mut cls_buf);
    if len > 0 {
        let cls = String::from_utf16_lossy(&cls_buf[..len as usize]);
        if cls == "LiteBrowserRSWindowClass" {
            ctx.found = Some(hwnd);
            return BOOL(0); // Stop on topmost matching LiteBrowser RS window
        }
    }
    BOOL(1)
}

fn find_other_browser_window_at(pt: POINT, self_hwnd: HWND) -> Option<HWND> {
    let mut ctx = FindBrowserWinCtx {
        self_hwnd,
        pt,
        found: None,
    };
    unsafe {
        let _ = EnumWindows(
            Some(enum_browser_win_proc),
            LPARAM(&mut ctx as *mut FindBrowserWinCtx as isize),
        );
    }
    ctx.found
}

fn clean_md_line(s: &str) -> String {
    s.replace("**", "")
        .replace('`', "")
        .replace("&mdash;", "—")
        .replace("&amp;", "&")
        .trim()
        .to_string()
}

fn first_release_highlight(notes: &str) -> String {
    for raw in notes.lines() {
        let t = raw.trim();
        if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
            let cleaned = clean_md_line(rest);
            if !cleaned.is_empty() {
                // Take the short headline before ':' if present, else truncate cleanly
                let head = cleaned.split(':').next().unwrap_or(&cleaned).trim();
                return truncate_str(head, 56);
            }
        }
    }
    String::new()
}

fn format_release_notes_lines(notes: &str, max_chars: usize) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    for raw in notes.lines() {
        let t = raw.trim();
        if t.is_empty() || t.starts_with("## ") {
            continue;
        }
        if let Some(heading) = t.strip_prefix("### ") {
            let h = clean_md_line(heading);
            if !h.is_empty() {
                out.push((RI_STAR_FILL, truncate_str(&h, max_chars)));
            }
            continue;
        }
        let body = t
            .strip_prefix("- ")
            .or_else(|| t.strip_prefix("* "))
            .unwrap_or(t);
        let cleaned = clean_md_line(body);
        if cleaned.is_empty() {
            continue;
        }
        // Word-wrap into tidy readable lines inside the dark popup
        let mut cur = String::new();
        let mut first = true;
        for word in cleaned.split_whitespace() {
            if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > max_chars {
                out.push((if first { "•" } else { "" }, cur));
                cur = String::new();
                first = false;
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        if !cur.is_empty() {
            out.push((if first { "•" } else { "" }, cur));
        }
    }
    out
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let prefix: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{}...", prefix)
    } else {
        prefix
    }
}

fn pt_in_rect(x: i32, y: i32, r: RECT) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

fn format_bytes_human(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}
