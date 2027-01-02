use crate::adblock_engine::AdblockService;
use crate::config::{extract_domain, strip_tracking_parameters, AppConfig};
use crate::dark_mode::{set_dark_mode_script, DARK_MODE_INIT_SCRIPT};
use crate::favicon::decode_istream_to_hbitmap;
use crate::importer::NetscapeCookie;
use crate::pages::{
    render_downloads_html, render_history_html, render_newtab_html, render_passwords_html,
    render_settings_html,
};
use crate::vault::{
    build_autofill_script, PasswordVault, PASSWORD_CAPTURE_SCRIPT, READER_MODE_TOGGLE_SCRIPT,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2, ICoreWebView2Controller,
    ICoreWebView2Controller2, ICoreWebView2Deferral, ICoreWebView2DownloadOperation,
    ICoreWebView2DownloadStartingEventArgs, ICoreWebView2Environment,
    ICoreWebView2Environment10, ICoreWebView2PermissionRequestedEventArgs, ICoreWebView2Profile,
    ICoreWebView2Settings4, ICoreWebView2_13,
    ICoreWebView2_15, ICoreWebView2_19, ICoreWebView2_2, ICoreWebView2_3, ICoreWebView2_4,
    ICoreWebView2_8, COREWEBVIEW2_COLOR, COREWEBVIEW2_DOWNLOAD_STATE,
    COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED, COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED,
    COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
    COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL, COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC, COREWEBVIEW2_PERMISSION_KIND,
    COREWEBVIEW2_PERMISSION_KIND_CAMERA, COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ,
    COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION, COREWEBVIEW2_PERMISSION_KIND_MICROPHONE,
    COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS, COREWEBVIEW2_PERMISSION_STATE_ALLOW,
    COREWEBVIEW2_PERMISSION_STATE_DENY, COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK,
    COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST,
};
use webview2_com::{
    AcceleratorKeyPressedEventHandler, BytesReceivedChangedEventHandler,
    CallDevToolsProtocolMethodCompletedHandler, CoreWebView2EnvironmentOptions,
    CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler,
    DOMContentLoadedEventHandler, DocumentTitleChangedEventHandler, DownloadStartingEventHandler,
    FaviconChangedEventHandler, GetFaviconCompletedHandler,
    IsDocumentPlayingAudioChangedEventHandler, IsMutedChangedEventHandler,
    NavigationCompletedEventHandler, NavigationStartingEventHandler,
    NewWindowRequestedEventHandler, PermissionRequestedEventHandler, SourceChangedEventHandler,
    StateChangedEventHandler, TrySuspendCompletedHandler, WebMessageReceivedEventHandler,
    WebResourceRequestedEventHandler,
};
use windows::core::{w, Interface, HSTRING, PWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VK_CONTROL, VK_F5, VK_LEFT, VK_MENU, VK_OEM_MINUS, VK_OEM_PLUS, VK_RIGHT,
    VK_SHIFT, VK_TAB,
};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

pub const WM_APP_ENV_READY: u32 = WM_APP + 1;
pub const WM_APP_TAB_UPDATED: u32 = WM_APP + 2;
pub const WM_APP_NEW_TAB_URL: u32 = WM_APP + 3;
pub const WM_APP_SHORTCUT: u32 = WM_APP + 4;
pub const WM_APP_ADBLOCK_UPDATED: u32 = WM_APP + 5;

pub const SHORTCUT_NEW_TAB: usize = 1;
pub const SHORTCUT_CLOSE_TAB: usize = 2;
pub const SHORTCUT_FOCUS_OMNIBOX: usize = 3;
pub const SHORTCUT_REOPEN_TAB: usize = 4;
pub const SHORTCUT_NEXT_TAB: usize = 5;
pub const SHORTCUT_PREV_TAB: usize = 6;
pub const SHORTCUT_RELOAD: usize = 7;
pub const SHORTCUT_FIND: usize = 8;
pub const SHORTCUT_ZOOM_IN: usize = 9;
pub const SHORTCUT_ZOOM_OUT: usize = 10;
pub const SHORTCUT_ZOOM_RESET: usize = 11;
pub const SHORTCUT_BACK: usize = 12;
pub const SHORTCUT_FORWARD: usize = 13;
pub const SHORTCUT_TOGGLE_BOOKMARKS: usize = 14;
pub const SHORTCUT_COMMAND_PALETTE: usize = 15;
pub const SHORTCUT_READER_MODE: usize = 16;
pub const SHORTCUT_NEW_PRIVATE_TAB: usize = 17;
pub const SHORTCUT_HISTORY: usize = 18;
pub const SHORTCUT_DOWNLOADS: usize = 19;

static NEXT_DOWNLOAD_ID: AtomicU64 = AtomicU64::new(1);

thread_local! {
    /// Keeps active WebView2 download COM objects alive until COMPLETED or INTERRUPTED
    /// so BytesReceivedChanged / StateChanged callbacks never drop prematurely.
    static ACTIVE_DOWNLOADS: RefCell<HashMap<u64, ICoreWebView2DownloadOperation>> =
        RefCell::new(HashMap::new());
}

/// Seeds the monotonic download ID counter past any IDs loaded from `config.json`
/// so new downloads after a restart never collide with previously completed records.
pub fn seed_download_id(max_existing_id: u64) {
    let next = max_existing_id.saturating_add(1).max(1);
    NEXT_DOWNLOAD_ID.fetch_max(next, Ordering::SeqCst);
}

/// Immediately cancels an active WebView2 download operation (aborting transfer and
/// cleaning up the partial file). Returns `true` if an active download was found.
pub fn cancel_active_download(dl_id: u64) -> bool {
    ACTIVE_DOWNLOADS.with(|m| {
        if let Some(op) = m.borrow_mut().remove(&dl_id) {
            unsafe {
                let _ = op.Cancel();
            }
            true
        } else {
            false
        }
    })
}

/// Hardened + lean Chromium flags (0 MB extra RAM):
/// - Strips Edge bloat, telemetry, sync, shopping, domain reliability
/// - Disables Back/Forward Cache & idle Spare Renderer so old pages don't hoard RAM across sessions
/// - Prevents WebRTC local IP leaks and `<a ping>` tracking beacons
/// - Allows WebView2 Component Updater (Widevine / PlayReady DRM) to work cleanly
/// - Caps disk cache at 50 MB
const LEAN_BROWSER_ARGS: &str = concat!(
    "--disable-features=msEdgeSidebarV2,msSmartScreenProtection,msEdgeShopping,",
    "msEdgeCollections,Translate,InterestFeedContentSuggestions,OptimizationHints,",
    "BackForwardCache,SpareRendererForSitePerProcess ",
    "--force-webrtc-ip-handling-policy=disable_non_proxied_udp ",
    "--disable-hyperlink-auditing ",
    "--disable-domain-reliability ",
    "--disable-sync ",
    "--metrics-recording-only ",
    "--no-first-run ",
    "--disk-cache-size=52428800"
);

const DANGEROUS_EXTENSIONS: &[&str] = &[
    ".exe", ".msi", ".bat", ".cmd", ".ps1", ".vbs", ".vbe", ".js", ".jse", ".scr", ".hta", ".com",
    ".pif", ".lnk", ".reg", ".dll",
];

#[derive(Debug)]
pub enum WebViewEvent {
    TitleChanged {
        tab_id: u64,
        title: String,
    },
    UrlChanged {
        tab_id: u64,
        url: String,
    },
    NavigationStarting {
        tab_id: u64,
        url: String,
    },
    NavigationCompleted {
        tab_id: u64,
        can_back: bool,
        can_forward: bool,
        url: String,
    },
    ResourceBlocked {
        tab_id: u64,
    },
    OpenNewTab {
        tab_id: u64,
        url: String,
    },
    WebMessage {
        tab_id: u64,
        source_url: String,
        json: String,
    },
    AudioStateChanged {
        tab_id: u64,
        playing: bool,
        muted: bool,
    },
    PipStateChanged {
        tab_id: u64,
        active: bool,
    },
    FaviconReady {
        tab_id: u64,
        hbitmap_raw: isize,
    },
    DownloadUpdated {
        tab_id: u64,
        id: u64,
        filename: String,
        path: String,
        url: String,
        total_bytes: u64,
        received_bytes: u64,
        state: String,
    },
    DownloadConfirmRequested {
        tab_id: u64,
        site: String,
        filename: String,
        path: String,
        args: ICoreWebView2DownloadStartingEventArgs,
        deferral: ICoreWebView2Deferral,
    },
    PermissionConfirmRequested {
        tab_id: u64,
        site: String,
        domain: String,
        kind_name: String,
        is_private: bool,
        args: ICoreWebView2PermissionRequestedEventArgs,
        deferral: ICoreWebView2Deferral,
    },
    ControllerReady {
        tab_id: u64,
        controller: ICoreWebView2Controller,
        webview: ICoreWebView2,
    },
}

impl WebViewEvent {
    pub fn tab_id(&self) -> u64 {
        match self {
            WebViewEvent::TitleChanged { tab_id, .. }
            | WebViewEvent::UrlChanged { tab_id, .. }
            | WebViewEvent::NavigationStarting { tab_id, .. }
            | WebViewEvent::NavigationCompleted { tab_id, .. }
            | WebViewEvent::ResourceBlocked { tab_id }
            | WebViewEvent::OpenNewTab { tab_id, .. }
            | WebViewEvent::WebMessage { tab_id, .. }
            | WebViewEvent::AudioStateChanged { tab_id, .. }
            | WebViewEvent::PipStateChanged { tab_id, .. }
            | WebViewEvent::FaviconReady { tab_id, .. }
            | WebViewEvent::DownloadUpdated { tab_id, .. }
            | WebViewEvent::DownloadConfirmRequested { tab_id, .. }
            | WebViewEvent::PermissionConfirmRequested { tab_id, .. }
            | WebViewEvent::ControllerReady { tab_id, .. } => *tab_id,
        }
    }
}

#[inline]
fn owner_hwnd_val(owner: &Cell<isize>) -> HWND {
    HWND(owner.get() as _)
}

pub type EventQueue = Rc<RefCell<Vec<WebViewEvent>>>;

pub fn init_webview_environment(
    hwnd: HWND,
    env_slot: Rc<RefCell<Option<ICoreWebView2Environment>>>,
) -> windows::core::Result<()> {
    let options = CoreWebView2EnvironmentOptions::default();
    unsafe {
        options.set_additional_browser_arguments(LEAN_BROWSER_ARGS.to_string());
    }
    let user_data = HSTRING::from(AppConfig::webview_user_data_dir().to_string_lossy().as_ref());

    let handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
        move |result, env| {
            result?;
            if let Some(env) = env {
                *env_slot.borrow_mut() = Some(env);
                unsafe {
                    let _ = PostMessageW(hwnd, WM_APP_ENV_READY, WPARAM(0), LPARAM(0));
                }
            }
            Ok(())
        },
    ));

    unsafe {
        let env_opts: webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2EnvironmentOptions =
            options.into();
        CreateCoreWebView2EnvironmentWithOptions(None, &user_data, &env_opts, &handler)
    }
}

pub fn navigate_or_internal(
    webview: &ICoreWebView2,
    url: &str,
    cfg: &mut AppConfig,
    adblock: &AdblockService,
    vault: &PasswordVault,
) {
    unsafe {
        if url == "lite://newtab" {
            let html = render_newtab_html(cfg, adblock.total_blocked(), true);
            let h = HSTRING::from(html);
            let _ = webview.NavigateToString(&h);
        } else if url == "lite://settings" {
            let html = render_settings_html(
                cfg,
                adblock.loaded_rule_count(),
                adblock.total_blocked(),
                vault,
            );
            let h = HSTRING::from(html);
            let _ = webview.NavigateToString(&h);
        } else if url == "lite://history" {
            let html = render_history_html(cfg);
            let h = HSTRING::from(html);
            let _ = webview.NavigateToString(&h);
        } else if url == "lite://downloads" {
            let html = render_downloads_html(cfg);
            let h = HSTRING::from(html);
            let _ = webview.NavigateToString(&h);
        } else if url == "lite://passwords" {
            let html = render_passwords_html(vault);
            let h = HSTRING::from(html);
            let _ = webview.NavigateToString(&h);
        } else if !url.is_empty() {
            let hurl = HSTRING::from(url);
            let _ = webview.Navigate(&hurl);
        }
    }
}

pub fn create_tab_webview(
    owner_hwnd: Rc<Cell<isize>>,
    env: ICoreWebView2Environment,
    tab_id: u64,
    initial_url: String,
    bounds: RECT,
    visible: bool,
    is_private: bool,
    adblock: Rc<RefCell<AdblockService>>,
    config_ref: Rc<RefCell<AppConfig>>,
    vault_ref: Rc<RefCell<PasswordVault>>,
    events: EventQueue,
) {
    let init_hwnd = owner_hwnd_val(&owner_hwnd);
    let env_clone = env.clone();
    let cached_source_url = Rc::new(RefCell::new(initial_url.clone()));

    let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
        move |result, controller| {
            result?;
            let Some(controller) = controller else {
                return Ok(());
            };
            unsafe {
                // Dark native default background prevents white flashes during page creation/navigation
                if let Ok(ctrl2) = controller.cast::<ICoreWebView2Controller2>() {
                    let _ = ctrl2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR {
                        A: 255,
                        R: 16,
                        G: 16,
                        B: 22,
                    });
                }
                let _ = controller.SetBounds(bounds);
                let _ = controller.SetIsVisible(visible);
                let _ = controller.NotifyParentWindowPositionChanged();
                let webview = controller.CoreWebView2()?;

                // Harden WebView2 settings (disable host objects & duplicate Edge password autosave)
                if let Ok(settings) = webview.Settings() {
                    let _ = settings.SetAreHostObjectsAllowed(false);
                    if let Ok(s4) = settings.cast::<ICoreWebView2Settings4>() {
                        let _ = s4.SetIsPasswordAutosaveEnabled(false);
                        let _ = s4.SetIsGeneralAutofillEnabled(false);
                    }
                }

                // Force native prefers-color-scheme: dark
                if let Ok(wv13) = webview.cast::<ICoreWebView2_13>() {
                    if let Ok(profile) = wv13.Profile() {
                        let profile_base: ICoreWebView2Profile = profile.cast()?;
                        let _ = profile_base
                            .SetPreferredColorScheme(COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK);
                    }
                }

                // Inject dark mode + password capture ONLY on top-level DOMContentLoaded
                // (avoids compiling/executing scripts inside hundreds of sub-iframes!)
                if let Ok(wv2_dom) = webview.cast::<ICoreWebView2_2>() {
                    let cfg_dom = Rc::clone(&config_ref);
                    let src_dom = Rc::clone(&cached_source_url);
                    let mut dom_token = std::mem::zeroed();
                    let _ = wv2_dom.add_DOMContentLoaded(
                        &DOMContentLoadedEventHandler::create(Box::new(move |wv, _| {
                            if let Some(wv) = wv {
                                let cur_url = src_dom.borrow().clone();
                                if !cur_url.is_empty()
                                    && cur_url != "about:blank"
                                    && !cur_url.starts_with("lite://")
                                {
                                    let dark_script_h = HSTRING::from(DARK_MODE_INIT_SCRIPT);
                                    let _ = wv.ExecuteScript(&dark_script_h, None);
                                    let domain = extract_domain(&cur_url);
                                    let dark_on =
                                        cfg_dom.borrow().is_dark_mode_enabled_for_domain(&domain);
                                    apply_dark_mode_live(&wv, dark_on);
                                    if !is_private {
                                        let pw_script_h = HSTRING::from(PASSWORD_CAPTURE_SCRIPT);
                                        let _ = wv.ExecuteScript(&pw_script_h, None);
                                    }
                                }
                            }
                            Ok(())
                        })),
                        &mut dom_token,
                    );
                }

                // Register WebResourceRequested filters only when adblock is enabled for this domain
                let init_dom = extract_domain(&initial_url);
                let init_ab = config_ref.borrow().is_adblock_enabled_for_domain(&init_dom);
                sync_adblock_resource_filters(&webview, init_ab);

                let adblock_net = Rc::clone(&adblock);
                let env_net = env_clone.clone();
                let events_net = Rc::clone(&events);
                let src_net = Rc::clone(&cached_source_url);
                let oh_net = Rc::clone(&owner_hwnd);
                let mut token = std::mem::zeroed();
                let _ = webview.add_WebResourceRequested(
                    &WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
                        let Some(args) = args else {
                            return Ok(());
                        };
                        let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
                        let _ = args.ResourceContext(&mut ctx);
                        if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT {
                            return Ok(());
                        }
                        let req = args.Request()?;
                        let mut uri_ptr = PWSTR::null();
                        req.Uri(&mut uri_ptr)?;
                        let uri = take_pwstr(uri_ptr);

                        let source_url = src_net.borrow();

                        // Fast-path: skip same-origin fonts/stylesheets to cut overhead on heavy SPAs & benchmarks
                        if (ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT
                            || ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET)
                            && same_origin_fast(&uri, &source_url)
                        {
                            return Ok(());
                        }

                        let is_mal = !same_origin_fast(&uri, &source_url)
                            && adblock_net.borrow().is_malware_or_phishing(&uri);
                        let req_type = map_resource_context(ctx);

                        let blocked = is_mal
                            || adblock_net
                                .borrow_mut()
                                .should_block(&uri, &source_url, req_type);
                        if blocked {
                            // Rewrite to port 1 (Chromium's hardcoded kRestrictedPorts -> instant
                            // synchronous ERR_UNSAFE_PORT with 0 DNS / 0 sockets). Unlike HTTP 403
                            // (which still resolves `fetch(..., { mode: 'no-cors' })`), a real
                            // network error rejects no-cors fetches and fires script/img onerror,
                            // matching uBlock Origin / ERR_BLOCKED_BY_CLIENT behavior.
                            if req.SetUri(w!("http://0.0.0.0:1/")).is_err() {
                                if let Ok(resp) = env_net.CreateWebResourceResponse(
                                    None,
                                    403,
                                    w!("Blocked"),
                                    w!("Content-Type: text/plain"),
                                ) {
                                    let _ = args.SetResponse(&resp);
                                }
                            }
                            events_net
                                .borrow_mut()
                                .push(WebViewEvent::ResourceBlocked { tab_id });
                            let _ = PostMessageW(
                                owner_hwnd_val(&oh_net),
                                WM_APP_TAB_UPDATED,
                                WPARAM(tab_id as usize),
                                LPARAM(0),
                            );
                        }
                        Ok(())
                    })),
                    &mut token,
                );

                // WebMessageReceived with source URL captured for strict origin validation
                let events_msg = Rc::clone(&events);
                let oh_msg = Rc::clone(&owner_hwnd);
                let _ = webview.add_WebMessageReceived(
                    &WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
                        if let Some(args) = args {
                            let mut src_ptr = PWSTR::null();
                            let source_url = if args.Source(&mut src_ptr).is_ok() {
                                take_pwstr(src_ptr)
                            } else {
                                String::new()
                            };
                            let mut ptr = PWSTR::null();
                            if args.TryGetWebMessageAsString(&mut ptr).is_ok() {
                                let json = take_pwstr(ptr);
                                events_msg.borrow_mut().push(WebViewEvent::WebMessage {
                                    tab_id,
                                    source_url,
                                    json,
                                });
                                let _ = PostMessageW(
                                    owner_hwnd_val(&oh_msg),
                                    WM_APP_TAB_UPDATED,
                                    WPARAM(tab_id as usize),
                                    LPARAM(0),
                                );
                            }
                        }
                        Ok(())
                    })),
                    &mut token,
                );

                // Native Per-Site Permission Manager (Camera, Mic, Location, Clipboard, Notifications)
                // Uses silent in-browser custom dark banner via ICoreWebView2Deferral (zero MessageBoxW popups!)
                let cfg_perm = Rc::clone(&config_ref);
                let events_perm = Rc::clone(&events);
                let oh_perm = Rc::clone(&owner_hwnd);
                let _ = webview.add_PermissionRequested(
                    &PermissionRequestedEventHandler::create(Box::new(move |_, args| {
                        let Some(args) = args else {
                            return Ok(());
                        };
                        let mut uri_ptr = PWSTR::null();
                        let uri = if args.Uri(&mut uri_ptr).is_ok() {
                            take_pwstr(uri_ptr)
                        } else {
                            String::new()
                        };
                        let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
                        let _ = args.PermissionKind(&mut kind);
                        let kind_name = permission_kind_label(kind).to_string();
                        let dom = extract_domain(&uri);
                        let key = format!("{}|{}", dom, kind_name);

                        let existing = cfg_perm.borrow().site_permissions.get(&key).copied();
                        if let Some(saved) = existing {
                            let _ = args.SetState(if saved {
                                COREWEBVIEW2_PERMISSION_STATE_ALLOW
                            } else {
                                COREWEBVIEW2_PERMISSION_STATE_DENY
                            });
                        } else if let Ok(deferral) = args.GetDeferral() {
                            let site = if dom.is_empty() { uri } else { dom.clone() };
                            events_perm
                                .borrow_mut()
                                .push(WebViewEvent::PermissionConfirmRequested {
                                    tab_id,
                                    site,
                                    domain: dom,
                                    kind_name,
                                    is_private,
                                    args,
                                    deferral,
                                });
                            let _ = PostMessageW(
                                owner_hwnd_val(&oh_perm),
                                WM_APP_TAB_UPDATED,
                                WPARAM(tab_id as usize),
                                LPARAM(0),
                            );
                        } else {
                            let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
                        }
                        Ok(())
                    })),
                    &mut token,
                );

                // Custom Downloads UI tracker + silent in-browser confirmation for executable files
                if let Ok(wv4) = webview.cast::<ICoreWebView2_4>() {
                    let events_dl = Rc::clone(&events);
                    let src_dl = Rc::clone(&cached_source_url);
                    let oh_dl = Rc::clone(&owner_hwnd);
                    let _ = wv4.add_DownloadStarting(
                        &DownloadStartingEventHandler::create(Box::new(move |_, args| {
                            if let Some(args) = args {
                                let mut ptr = PWSTR::null();
                                let path = if args.ResultFilePath(&mut ptr).is_ok() {
                                    take_pwstr(ptr)
                                } else {
                                    String::new()
                                };
                                let fname = std::path::Path::new(&path)
                                    .file_name()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or(&path)
                                    .to_string();
                                let low = path.to_lowercase();

                                // Always suppress WebView2's default white download popup
                                let _ = args.SetHandled(true);

                                if DANGEROUS_EXTENSIONS.iter().any(|ext| low.ends_with(ext)) {
                                    // Defer download cleanly and show our silent in-browser confirmation banner
                                    if let Ok(deferral) = args.GetDeferral() {
                                        let site = {
                                            let s = extract_domain(&src_dl.borrow());
                                            if s.is_empty() {
                                                "This website".to_string()
                                            } else {
                                                s
                                            }
                                        };
                                        events_dl.borrow_mut().push(
                                            WebViewEvent::DownloadConfirmRequested {
                                                tab_id,
                                                site,
                                                filename: fname,
                                                path,
                                                args: args.clone(),
                                                deferral,
                                            },
                                        );
                                        let _ = PostMessageW(
                                            owner_hwnd_val(&oh_dl),
                                            WM_APP_TAB_UPDATED,
                                            WPARAM(tab_id as usize),
                                            LPARAM(0),
                                        );
                                        return Ok(());
                                    }
                                }

                                attach_download_tracking(
                                    Rc::clone(&oh_dl),
                                    tab_id,
                                    &args,
                                    fname,
                                    path,
                                    Rc::clone(&events_dl),
                                );
                            }
                            Ok(())
                        })),
                        &mut token,
                    );
                }

                // Native WebView2 FaviconChanged -> decode PNG stream to HBITMAP for tab icons
                if let Ok(wv15) = webview.cast::<ICoreWebView2_15>() {
                    let events_fav = Rc::clone(&events);
                    let oh_fav = Rc::clone(&owner_hwnd);
                    let wv15_cb = wv15.clone();
                    let _ = wv15.add_FaviconChanged(
                        &FaviconChangedEventHandler::create(Box::new(move |_, _| {
                            let ev_inner = Rc::clone(&events_fav);
                            let oh_inner = Rc::clone(&oh_fav);
                            let _ = wv15_cb.GetFavicon(
                                COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG,
                                &GetFaviconCompletedHandler::create(Box::new(
                                    move |hr, stream_opt| {
                                        if hr.is_ok() {
                                            if let Some(stream) = stream_opt {
                                                if let Some(hbmp) =
                                                    decode_istream_to_hbitmap(&stream, 32)
                                                {
                                                    ev_inner.borrow_mut().push(
                                                        WebViewEvent::FaviconReady {
                                                            tab_id,
                                                            hbitmap_raw: hbmp.0 as isize,
                                                        },
                                                    );
                                                    let _ = PostMessageW(
                                                        owner_hwnd_val(&oh_inner),
                                                        WM_APP_TAB_UPDATED,
                                                        WPARAM(tab_id as usize),
                                                        LPARAM(0),
                                                    );
                                                }
                                            }
                                        }
                                        Ok(())
                                    },
                                )),
                            );
                            Ok(())
                        })),
                        &mut token,
                    );
                }

                // Document title changed
                let events_title = Rc::clone(&events);
                let oh_title = Rc::clone(&owner_hwnd);
                let _ = webview.add_DocumentTitleChanged(
                    &DocumentTitleChangedEventHandler::create(Box::new(move |wv, _| {
                        if let Some(wv) = wv {
                            let mut ptr = PWSTR::null();
                            if wv.DocumentTitle(&mut ptr).is_ok() {
                                let title = take_pwstr(ptr);
                                events_title
                                    .borrow_mut()
                                    .push(WebViewEvent::TitleChanged { tab_id, title });
                                let _ = PostMessageW(
                                    owner_hwnd_val(&oh_title),
                                    WM_APP_TAB_UPDATED,
                                    WPARAM(tab_id as usize),
                                    LPARAM(0),
                                );
                            }
                        }
                        Ok(())
                    })),
                    &mut token,
                );

                // Source (URL) changed
                let events_src = Rc::clone(&events);
                let src_changed = Rc::clone(&cached_source_url);
                let oh_src = Rc::clone(&owner_hwnd);
                let _ = webview.add_SourceChanged(
                    &SourceChangedEventHandler::create(Box::new(move |wv, _| {
                        if let Some(wv) = wv {
                            let mut ptr = PWSTR::null();
                            if wv.Source(&mut ptr).is_ok() {
                                let url = take_pwstr(ptr);
                                if url != "about:blank" {
                                    *src_changed.borrow_mut() = url.clone();
                                    events_src
                                        .borrow_mut()
                                        .push(WebViewEvent::UrlChanged { tab_id, url });
                                    let _ = PostMessageW(
                                        owner_hwnd_val(&oh_src),
                                        WM_APP_TAB_UPDATED,
                                        WPARAM(tab_id as usize),
                                        LPARAM(0),
                                    );
                                }
                            }
                        }
                        Ok(())
                    })),
                    &mut token,
                );

                // NavigationStarting: Malware/Phishing block + HTTPS-Only upgrade + Tracking Param Stripper
                let events_nav_start = Rc::clone(&events);
                let src_nav_start = Rc::clone(&cached_source_url);
                let adblock_nav = Rc::clone(&adblock);
                let cfg_nav_start = Rc::clone(&config_ref);
                let oh_nav_start = Rc::clone(&owner_hwnd);
                let _ = webview.add_NavigationStarting(
                    &NavigationStartingEventHandler::create(Box::new(move |wv, args| {
                        let Some(args) = args else {
                            return Ok(());
                        };
                        let mut ptr = PWSTR::null();
                        if args.Uri(&mut ptr).is_err() {
                            return Ok(());
                        }
                        let url = take_pwstr(ptr);
                        if url.starts_with("data:") || url == "about:blank" {
                            return Ok(());
                        }

                        // 1. Malware / Phishing domain block BEFORE connecting
                        if adblock_nav.borrow().is_malware_or_phishing(&url) {
                            let _ = args.SetCancel(true);
                            if let Some(wv) = wv {
                                let dom = extract_domain(&url);
                                let blocked_html = HSTRING::from(format!(
                                    r#"<!DOCTYPE html><html><head><title>Blocked Site</title>
                                    <style>body{{background:#140e12;color:#f4e6e8;font-family:"Segoe UI",sans-serif;display:flex;align-items:center;justify-content:center;min-height:100vh;margin:0}}.box{{max-width:520px;background:#1f141a;border:1px solid #6b2532;border-radius:12px;padding:28px}}h1{{color:#ff6b7a;font-size:20px;margin:0 0 10px}}p{{color:#d8c4c8;font-size:14px;line-height:1.5}}</style></head>
                                    <body><div class="box"><h1>Malicious / Phishing Site Blocked</h1>
                                    <p>LiteBrowser RS blocked <strong>{}</strong> because it appears on the URLHaus / Phishing Army security blocklist.</p>
                                    <p>No connection was made to this server.</p></div></body></html>"#,
                                    dom
                                ));
                                let _ = wv.NavigateToString(&blocked_html);
                            }
                            return Ok(());
                        }

                        // 2. HTTPS-Only upgrade (skip localhost / 127.0.0.1)
                        let (https_only, strip_trackers) = {
                            let c = cfg_nav_start.borrow();
                            (c.https_only_mode, c.strip_tracking_params)
                        };
                        if https_only && url.starts_with("http://") {
                            let dom = extract_domain(&url);
                            if dom != "localhost" && dom != "127.0.0.1" {
                                let upgraded = format!("https://{}", &url[7..]);
                                let _ = args.SetCancel(true);
                                if let Some(wv) = wv {
                                    let h = HSTRING::from(upgraded);
                                    let _ = wv.Navigate(&h);
                                }
                                return Ok(());
                            }
                        }

                        // 3. Strip tracking query parameters (utm_*, fbclid, gclid, etc.)
                        if strip_trackers {
                            if let Some(cleaned) = strip_tracking_parameters(&url) {
                                let _ = args.SetCancel(true);
                                if let Some(wv) = wv {
                                    let h = HSTRING::from(cleaned);
                                    let _ = wv.Navigate(&h);
                                }
                                return Ok(());
                            }
                        }

                        // 4. Dynamically sync WebResourceRequested filter for this site
                        //    (whitelisted sites get ZERO COM IPC overhead on subresources!)
                        if let Some(wv) = wv {
                            let nav_dom = extract_domain(&url);
                            let ab_for_site =
                                cfg_nav_start.borrow().is_adblock_enabled_for_domain(&nav_dom);
                            sync_adblock_resource_filters(&wv, ab_for_site);
                        }

                        *src_nav_start.borrow_mut() = url.clone();
                        events_nav_start
                            .borrow_mut()
                            .push(WebViewEvent::NavigationStarting { tab_id, url });
                        let _ = PostMessageW(
                            owner_hwnd_val(&oh_nav_start),
                            WM_APP_TAB_UPDATED,
                            WPARAM(tab_id as usize),
                            LPARAM(0),
                        );
                        Ok(())
                    })),
                    &mut token,
                );

                // Navigation completed
                let events_nav_done = Rc::clone(&events);
                let adblock_cos = Rc::clone(&adblock);
                let cfg_nav = Rc::clone(&config_ref);
                let oh_nav_done = Rc::clone(&owner_hwnd);
                let vault_nav = Rc::clone(&vault_ref);
                let src_nav_done = Rc::clone(&cached_source_url);
                let _ = webview.add_NavigationCompleted(
                    &NavigationCompletedEventHandler::create(Box::new(move |wv, _| {
                        if let Some(wv) = wv {
                            let mut ptr = PWSTR::null();
                            let raw_url = if wv.Source(&mut ptr).is_ok() {
                                take_pwstr(ptr)
                            } else {
                                String::new()
                            };
                            let is_internal = raw_url.is_empty() || raw_url == "about:blank";
                            let url = if is_internal {
                                String::new()
                            } else {
                                *src_nav_done.borrow_mut() = raw_url.clone();
                                raw_url
                            };

                            let mut can_back = windows::Win32::Foundation::BOOL(0);
                            let mut can_fwd = windows::Win32::Foundation::BOOL(0);
                            let _ = wv.CanGoBack(&mut can_back);
                            let _ = wv.CanGoForward(&mut can_fwd);

                            if !is_internal {
                                let domain = extract_domain(&url);
                                let dark_on =
                                    cfg_nav.borrow().is_dark_mode_enabled_for_domain(&domain);
                                apply_dark_mode_live(&wv, dark_on);

                                if cfg_nav.borrow().is_adblock_enabled_for_domain(&domain) {
                                    if let Some(cosmetic_js) =
                                        adblock_cos.borrow().cosmetic_injection_script(&url)
                                    {
                                        let cos_h = HSTRING::from(cosmetic_js);
                                        let _ = wv.ExecuteScript(&cos_h, None);
                                    }
                                }

                                // Only autofill encrypted passwords on HTTPS origins (and non-private tabs)
                                if !is_private && url.starts_with("https://") {
                                    if let Some(pw) = vault_nav.borrow().find_for_url(&url) {
                                        let af_js = HSTRING::from(build_autofill_script(
                                            &pw.username,
                                            &pw.password,
                                        ));
                                        let _ = wv.ExecuteScript(&af_js, None);
                                    }
                                }
                            }

                            events_nav_done
                                .borrow_mut()
                                .push(WebViewEvent::NavigationCompleted {
                                    tab_id,
                                    can_back: can_back.as_bool(),
                                    can_forward: can_fwd.as_bool(),
                                    url,
                                });
                            let _ = PostMessageW(
                                owner_hwnd_val(&oh_nav_done),
                                WM_APP_TAB_UPDATED,
                                WPARAM(tab_id as usize),
                                LPARAM(0),
                            );
                        }
                        Ok(())
                    })),
                    &mut token,
                );

                // Per-tab audio playing & mute status
                if let Ok(wv8) = webview.cast::<ICoreWebView2_8>() {
                    let events_aud = Rc::clone(&events);
                    let oh_aud = Rc::clone(&owner_hwnd);
                    let wv8_a = wv8.clone();
                    let _ = wv8.add_IsDocumentPlayingAudioChanged(
                        &IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |_, _| {
                            let mut playing = windows::Win32::Foundation::BOOL(0);
                            let mut muted = windows::Win32::Foundation::BOOL(0);
                            let _ = wv8_a.IsDocumentPlayingAudio(&mut playing);
                            let _ = wv8_a.IsMuted(&mut muted);
                            events_aud.borrow_mut().push(WebViewEvent::AudioStateChanged {
                                tab_id,
                                playing: playing.as_bool(),
                                muted: muted.as_bool(),
                            });
                            let _ = PostMessageW(
                                owner_hwnd_val(&oh_aud),
                                WM_APP_TAB_UPDATED,
                                WPARAM(tab_id as usize),
                                LPARAM(0),
                            );
                            Ok(())
                        })),
                        &mut token,
                    );

                    let events_mut = Rc::clone(&events);
                    let oh_mut = Rc::clone(&owner_hwnd);
                    let wv8_m = wv8.clone();
                    let _ = wv8.add_IsMutedChanged(
                        &IsMutedChangedEventHandler::create(Box::new(move |_, _| {
                            let mut playing = windows::Win32::Foundation::BOOL(0);
                            let mut muted = windows::Win32::Foundation::BOOL(0);
                            let _ = wv8_m.IsDocumentPlayingAudio(&mut playing);
                            let _ = wv8_m.IsMuted(&mut muted);
                            events_mut.borrow_mut().push(WebViewEvent::AudioStateChanged {
                                tab_id,
                                playing: playing.as_bool(),
                                muted: muted.as_bool(),
                            });
                            let _ = PostMessageW(
                                owner_hwnd_val(&oh_mut),
                                WM_APP_TAB_UPDATED,
                                WPARAM(tab_id as usize),
                                LPARAM(0),
                            );
                            Ok(())
                        })),
                        &mut token,
                    );
                }

                // Intercept target=_blank / window.open -> open as new tab
                let events_new_win = Rc::clone(&events);
                let oh_new_win = Rc::clone(&owner_hwnd);
                let _ = webview.add_NewWindowRequested(
                    &NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                        if let Some(args) = args {
                            let mut ptr = PWSTR::null();
                            if args.Uri(&mut ptr).is_ok() {
                                let url = take_pwstr(ptr);
                                let _ = args.SetHandled(true);
                                events_new_win
                                    .borrow_mut()
                                    .push(WebViewEvent::OpenNewTab { tab_id, url });
                                let _ = PostMessageW(
                                    owner_hwnd_val(&oh_new_win),
                                    WM_APP_NEW_TAB_URL,
                                    WPARAM(0),
                                    LPARAM(0),
                                );
                            }
                        }
                        Ok(())
                    })),
                    &mut token,
                );

                // Keyboard shortcuts while WebView2 has focus
                let oh_keys = Rc::clone(&owner_hwnd);
                let _ = controller.add_AcceleratorKeyPressed(
                    &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                        let Some(args) = args else {
                            return Ok(());
                        };
                        let mut kind = COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN;
                        let _ = args.KeyEventKind(&mut kind);
                        if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                            && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
                        {
                            return Ok(());
                        }
                        let mut vkey: u32 = 0;
                        let _ = args.VirtualKey(&mut vkey);
                        let ctrl = (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
                        let shift = (GetKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;
                        let alt = (GetKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0;

                        let shortcut = match (ctrl, shift, alt, vkey) {
                            (true, false, false, 0x54) => Some(SHORTCUT_NEW_TAB),
                            (true, true, false, 0x4E) => Some(SHORTCUT_NEW_PRIVATE_TAB), // Ctrl+Shift+N
                            (true, false, false, 0x57) => Some(SHORTCUT_CLOSE_TAB),
                            (true, false, false, 0x4C) | (true, false, false, 0x45) => {
                                Some(SHORTCUT_FOCUS_OMNIBOX)
                            }
                            (true, true, false, 0x54) => Some(SHORTCUT_REOPEN_TAB),
                            (true, false, false, k) if k == VK_TAB.0 as u32 => {
                                Some(SHORTCUT_NEXT_TAB)
                            }
                            (true, true, false, k) if k == VK_TAB.0 as u32 => {
                                Some(SHORTCUT_PREV_TAB)
                            }
                            (true, false, false, 0x52) => Some(SHORTCUT_RELOAD),
                            (false, false, false, k) if k == VK_F5.0 as u32 => {
                                Some(SHORTCUT_RELOAD)
                            }
                            (true, false, false, 0x46) => Some(SHORTCUT_FIND),
                            (true, false, false, 0x48) => Some(SHORTCUT_HISTORY),
                            (true, false, false, 0x4A) => Some(SHORTCUT_DOWNLOADS),
                            (true, false, false, k) if k == VK_OEM_PLUS.0 as u32 => {
                                Some(SHORTCUT_ZOOM_IN)
                            }
                            (true, false, false, k) if k == VK_OEM_MINUS.0 as u32 => {
                                Some(SHORTCUT_ZOOM_OUT)
                            }
                            (true, false, false, 0x30) => Some(SHORTCUT_ZOOM_RESET),
                            (true, true, false, 0x42) => Some(SHORTCUT_TOGGLE_BOOKMARKS),
                            (true, false, false, 0x4B) => Some(SHORTCUT_COMMAND_PALETTE),
                            (true, true, false, 0x50) => Some(SHORTCUT_COMMAND_PALETTE),
                            (true, false, true, 0x52) => Some(SHORTCUT_READER_MODE),
                            (false, false, true, k) if k == VK_LEFT.0 as u32 => Some(SHORTCUT_BACK),
                            (false, false, true, k) if k == VK_RIGHT.0 as u32 => {
                                Some(SHORTCUT_FORWARD)
                            }
                            _ => None,
                        };

                        if let Some(sc) = shortcut {
                            let _ = args.SetHandled(true);
                            let _ = PostMessageW(
                                owner_hwnd_val(&oh_keys),
                                WM_APP_SHORTCUT,
                                WPARAM(sc),
                                LPARAM(0),
                            );
                        }
                        Ok(())
                    })),
                    &mut token,
                );

                navigate_or_internal(
                    &webview,
                    &initial_url,
                    &mut config_ref.borrow_mut(),
                    &adblock.borrow(),
                    &vault_ref.borrow(),
                );

                events.borrow_mut().push(WebViewEvent::ControllerReady {
                    tab_id,
                    controller,
                    webview,
                });
                let _ = PostMessageW(
                    owner_hwnd_val(&owner_hwnd),
                    WM_APP_TAB_UPDATED,
                    WPARAM(tab_id as usize),
                    LPARAM(0),
                );
            }
            Ok(())
        },
    ));

    unsafe {
        if is_private {
            if let Ok(env10) = env.cast::<ICoreWebView2Environment10>() {
                if let Ok(opts) = env10.CreateCoreWebView2ControllerOptions() {
                    let _ = opts.SetIsInPrivateModeEnabled(true);
                    let _ = env10.CreateCoreWebView2ControllerWithOptions(init_hwnd, &opts, &handler);
                    return;
                }
            }
        }
        let _ = env.CreateCoreWebView2Controller(init_hwnd, &handler);
    }
}

pub fn show_webview(controller: &ICoreWebView2Controller, bounds: RECT, focus: bool) {
    unsafe {
        let _ = controller.SetBounds(bounds);
        let _ = controller.SetIsVisible(true);
        let _ = controller.NotifyParentWindowPositionChanged();
        if focus {
            let _ = controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
        }
    }
}

/// Hints WebView2/Chromium to aggressively shed V8/Blink/image caches (`low = true`)
/// or run at full normal speed (`low = false`). Never call with `low = true` on
/// an active, audio-playing, or Picture-in-Picture tab!
pub fn set_webview_memory_low(webview: &ICoreWebView2, low: bool) {
    if let Ok(wv19) = webview.cast::<ICoreWebView2_19>() {
        let level = if low {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
        } else {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
        };
        unsafe {
            let _ = wv19.SetMemoryUsageTargetLevel(level);
        }
    }
}

/// Non-destructive memory purge for idle background tabs: switches WebView2 to LOW
/// memory target and triggers a V8 garbage collection without reloading or breaking state.
pub fn purge_webview_memory(webview: &ICoreWebView2) {
    set_webview_memory_low(webview, true);
    unsafe {
        let _ = webview.CallDevToolsProtocolMethod(w!("HeapProfiler.collectGarbage"), w!("{}"), None);
    }
}

pub fn soft_sleep_webview(webview: &ICoreWebView2, controller: &ICoreWebView2Controller) {
    set_webview_memory_low(webview, true);
    unsafe {
        let _ = controller.SetIsVisible(false);
        if let Ok(wv3) = webview.cast::<ICoreWebView2_3>() {
            let handler = TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())));
            let _ = wv3.TrySuspend(&handler);
        }
    }
}

pub fn resume_webview(webview: &ICoreWebView2, controller: &ICoreWebView2Controller, bounds: RECT) {
    set_webview_memory_low(webview, false);
    unsafe {
        if let Ok(wv3) = webview.cast::<ICoreWebView2_3>() {
            let _ = wv3.Resume();
        }
        show_webview(controller, bounds, true);
    }
}

pub fn sync_adblock_resource_filters(webview: &ICoreWebView2, enabled: bool) {
    unsafe {
        if enabled {
            let _ = webview.AddWebResourceRequestedFilter(
                w!("http://*"),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            );
            let _ = webview.AddWebResourceRequestedFilter(
                w!("https://*"),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            );
        } else {
            let _ = webview.RemoveWebResourceRequestedFilter(
                w!("http://*"),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            );
            let _ = webview.RemoveWebResourceRequestedFilter(
                w!("https://*"),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            );
        }
    }
}

/// Zero-allocation same-origin prefix check (`scheme://host[:port]/`).
fn same_origin_fast(uri: &str, source_url: &str) -> bool {
    let Some(s_scheme) = source_url.find("://") else {
        return false;
    };
    let s_rest = &source_url[s_scheme + 3..];
    let s_end = s_rest
        .find('/')
        .map(|i| s_scheme + 3 + i)
        .unwrap_or(source_url.len());
    let origin = &source_url[..s_end];
    uri.starts_with(origin)
        && uri
            .as_bytes()
            .get(origin.len())
            .map(|&b| b == b'/' || b == b'?' || b == b'#')
            .unwrap_or(true)
}

pub fn apply_dark_mode_live(webview: &ICoreWebView2, enabled: bool) {
    unsafe {
        if let Ok(wv13) = webview.cast::<ICoreWebView2_13>() {
            if let Ok(profile) = wv13.Profile() {
                if let Ok(profile_base) = profile.cast::<ICoreWebView2Profile>() {
                    let scheme = if enabled {
                        COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK
                    } else {
                        COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT
                    };
                    let _ = profile_base.SetPreferredColorScheme(scheme);
                }
            }
        }
        let js = HSTRING::from(set_dark_mode_script(enabled));
        let _ = webview.ExecuteScript(&js, None);
    }
}

pub fn toggle_reader_mode(webview: &ICoreWebView2) {
    unsafe {
        let js = HSTRING::from(READER_MODE_TOGGLE_SCRIPT);
        let _ = webview.ExecuteScript(&js, None);
    }
}

/// Zero-RAM Auto Picture-in-Picture on tab switch:
/// Runs `await best.requestPictureInPicture()` via CDP `Runtime.evaluate` with
/// `userGesture: true` + `awaitPromise: true` BEFORE hiding `prev_controller`,
/// so Chromium's PiP window attaches while the document is still visible.
/// Reports `PipStateChanged { active: true }` if PiP is active (keeping the tab
/// at NORMAL memory target so video never breaks), otherwise switches the now-hidden
/// background tab to LOW memory target.
pub fn try_enter_pip_then_hide(
    webview: &ICoreWebView2,
    prev_controller: ICoreWebView2Controller,
    prev_tab_id: u64,
    active_tab_id: Rc<std::cell::Cell<u64>>,
    owner_hwnd: Rc<Cell<isize>>,
    events: EventQueue,
) {
    const ENTER_PIP_EXPR: &str = r#"(async function(){
        if (!document.pictureInPictureEnabled) return "no_pip";
        if (document.pictureInPictureElement) return "pip_active";
        function collectVideos(doc, out) {
            try {
                doc.querySelectorAll('video').forEach(v => out.push(v));
                doc.querySelectorAll('iframe').forEach(f => {
                    try { if (f.contentDocument) collectVideos(f.contentDocument, out); } catch(_) {}
                });
            } catch(_) {}
        }
        const vids = [];
        collectVideos(document, vids);
        let best = null, bestArea = 0;
        for (const v of vids) {
            if (!v.paused && !v.ended && v.readyState >= 2 && v.videoWidth > 0 && v.videoHeight > 0) {
                const r = v.getBoundingClientRect();
                const area = (r.width * r.height) || (v.videoWidth * v.videoHeight);
                if (area > bestArea) { best = v; bestArea = area; }
            }
        }
        if (best) {
            try { best.disablePictureInPicture = false; } catch(_) {}
            try { await best.requestPictureInPicture(); } catch(_) {}
            if (document.pictureInPictureElement) return "pip_active";
        }
        return "no_pip";
    })()"#;

    let params = serde_json::json!({
        "expression": ENTER_PIP_EXPR,
        "userGesture": true,
        "awaitPromise": true,
        "returnByValue": true
    })
    .to_string();
    let method = HSTRING::from("Runtime.evaluate");
    let params_h = HSTRING::from(params);
    let active_cb = Rc::clone(&active_tab_id);
    let ctrl_cb = prev_controller.clone();
    let wv_cb = webview.clone();
    let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(
        move |_, result_json| {
            let pip_active = result_json.contains("pip_active");
            if pip_active {
                // Keep PiP tab at NORMAL memory level so video playback never stalls/breaks
                set_webview_memory_low(&wv_cb, false);
                events.borrow_mut().push(WebViewEvent::PipStateChanged {
                    tab_id: prev_tab_id,
                    active: true,
                });
                unsafe {
                    let _ = PostMessageW(
                        owner_hwnd_val(&owner_hwnd),
                        WM_APP_TAB_UPDATED,
                        WPARAM(prev_tab_id as usize),
                        LPARAM(0),
                    );
                }
            }
            if active_cb.get() != prev_tab_id {
                unsafe {
                    let _ = ctrl_cb.SetIsVisible(false);
                }
                if !pip_active {
                    set_webview_memory_low(&wv_cb, true);
                }
            }
            Ok(())
        },
    ));
    unsafe {
        if webview
            .CallDevToolsProtocolMethod(&method, &params_h, &handler)
            .is_err()
            && active_tab_id.get() != prev_tab_id
        {
            let _ = prev_controller.SetIsVisible(false);
        }
    }
}

/// Smoothly returns a PiP video back into its tab when the user switches back to that tab.
/// Checks both the top document and any same-origin iframes via CDP `Runtime.evaluate`.
pub fn try_exit_pip_on_focus(webview: &ICoreWebView2) {
    const EXIT_PIP_EXPR: &str = r#"(function(){
        function exitInDoc(doc) {
            try {
                if (doc.pictureInPictureElement) {
                    doc.exitPictureInPicture().catch(()=>{});
                }
                doc.querySelectorAll('iframe').forEach(f => {
                    try { if (f.contentDocument) exitInDoc(f.contentDocument); } catch(_) {}
                });
            } catch(_) {}
        }
        exitInDoc(document);
    })()"#;
    let params = serde_json::json!({
        "expression": EXIT_PIP_EXPR,
        "userGesture": true,
        "awaitPromise": false
    })
    .to_string();
    let method = HSTRING::from("Runtime.evaluate");
    let params_h = HSTRING::from(params);
    let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(())));
    unsafe {
        let _ = webview.CallDevToolsProtocolMethod(&method, &params_h, &handler);
    }
}

pub fn toggle_tab_mute(webview: &ICoreWebView2) -> bool {
    if let Ok(wv8) = webview.cast::<ICoreWebView2_8>() {
        unsafe {
            let mut muted = windows::Win32::Foundation::BOOL(0);
            let _ = wv8.IsMuted(&mut muted);
            let next = !muted.as_bool();
            let _ = wv8.SetIsMuted(next);
            return next;
        }
    }
    false
}

#[inline]
fn download_state_str(
    st: COREWEBVIEW2_DOWNLOAD_STATE,
    rec_u: u64,
    tot_u: u64,
) -> &'static str {
    if st == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED || (tot_u > 0 && rec_u >= tot_u) {
        "completed"
    } else if st == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED {
        "interrupted"
    } else {
        "downloading"
    }
}

/// Hooks BytesReceivedChanged + StateChanged on an approved download operation
/// and marks it `"completed"` cleanly as soon as 100% is reached or StateChanged fires.
pub fn attach_download_tracking(
    owner_hwnd: Rc<Cell<isize>>,
    tab_id: u64,
    args: &ICoreWebView2DownloadStartingEventArgs,
    mut fname: String,
    mut path: String,
    events_dl: EventQueue,
) {
    unsafe {
        let Ok(op) = args.DownloadOperation() else {
            return;
        };
        let dl_id = NEXT_DOWNLOAD_ID.fetch_add(1, Ordering::SeqCst);
        let mut uri_ptr = PWSTR::null();
        let dl_url = if op.Uri(&mut uri_ptr).is_ok() {
            take_pwstr(uri_ptr)
        } else {
            String::new()
        };
        if path.is_empty() {
            let mut p_ptr = PWSTR::null();
            if op.ResultFilePath(&mut p_ptr).is_ok() {
                path = take_pwstr(p_ptr);
            }
        }
        if fname.is_empty() {
            fname = std::path::Path::new(&path)
                .file_name()
                .and_then(|s| s.to_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .or_else(|| {
                    dl_url
                        .split('?')
                        .next()
                        .and_then(|u| u.rsplit('/').next())
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_string())
                })
                .unwrap_or_else(|| "download".to_string());
        }

        let mut total_i: i64 = 0;
        let mut rec_i: i64 = 0;
        let mut init_st = COREWEBVIEW2_DOWNLOAD_STATE::default();
        let _ = op.TotalBytesToReceive(&mut total_i);
        let _ = op.BytesReceived(&mut rec_i);
        let _ = op.State(&mut init_st);
        let total_u = total_i.max(0) as u64;
        let rec_u = rec_i.max(0) as u64;
        let init_state = download_state_str(init_st, rec_u, total_u);

        events_dl.borrow_mut().push(WebViewEvent::DownloadUpdated {
            tab_id,
            id: dl_id,
            filename: fname.clone(),
            path: path.clone(),
            url: dl_url.clone(),
            total_bytes: total_u,
            received_bytes: rec_u,
            state: init_state.to_string(),
        });
        let _ = PostMessageW(
            owner_hwnd_val(&owner_hwnd),
            WM_APP_TAB_UPDATED,
            WPARAM(tab_id as usize),
            LPARAM(0),
        );

        if init_state != "downloading" {
            return;
        }

        ACTIVE_DOWNLOADS.with(|m| {
            m.borrow_mut().insert(dl_id, op.clone());
        });

        let mut dl_tok = std::mem::zeroed();
        let ev_bytes = Rc::clone(&events_dl);
        let oh_bytes = Rc::clone(&owner_hwnd);
        let fn_b = fname.clone();
        let p_b = path.clone();
        let u_b = dl_url.clone();
        let _ = op.add_BytesReceivedChanged(
            &BytesReceivedChangedEventHandler::create(Box::new(move |op_opt, _| {
                if let Some(o) = op_opt {
                    let mut rec_i: i64 = 0;
                    let mut tot_i: i64 = 0;
                    let mut st = COREWEBVIEW2_DOWNLOAD_STATE::default();
                    let _ = o.BytesReceived(&mut rec_i);
                    let _ = o.TotalBytesToReceive(&mut tot_i);
                    let _ = o.State(&mut st);
                    let rec_u = rec_i.max(0) as u64;
                    let tot_u = tot_i.max(0) as u64;
                    let st_str = download_state_str(st, rec_u, tot_u);
                    if st_str != "downloading" {
                        ACTIVE_DOWNLOADS.with(|m| {
                            m.borrow_mut().remove(&dl_id);
                        });
                    }
                    ev_bytes.borrow_mut().push(WebViewEvent::DownloadUpdated {
                        tab_id,
                        id: dl_id,
                        filename: fn_b.clone(),
                        path: p_b.clone(),
                        url: u_b.clone(),
                        total_bytes: tot_u,
                        received_bytes: rec_u,
                        state: st_str.to_string(),
                    });
                    let _ = PostMessageW(
                        owner_hwnd_val(&oh_bytes),
                        WM_APP_TAB_UPDATED,
                        WPARAM(tab_id as usize),
                        LPARAM(0),
                    );
                }
                Ok(())
            })),
            &mut dl_tok,
        );

        let ev_state = Rc::clone(&events_dl);
        let oh_state = Rc::clone(&owner_hwnd);
        let fn_s = fname.clone();
        let p_s = path.clone();
        let u_s = dl_url.clone();
        let _ = op.add_StateChanged(
            &StateChangedEventHandler::create(Box::new(move |op_opt, _| {
                if let Some(o) = op_opt {
                    let mut st = COREWEBVIEW2_DOWNLOAD_STATE::default();
                    let _ = o.State(&mut st);
                    let mut rec_i: i64 = 0;
                    let mut tot_i: i64 = 0;
                    let _ = o.BytesReceived(&mut rec_i);
                    let _ = o.TotalBytesToReceive(&mut tot_i);
                    let rec_u = rec_i.max(0) as u64;
                    let tot_u = tot_i.max(0) as u64;
                    let st_str = download_state_str(st, rec_u, tot_u);
                    if st_str != "downloading" {
                        ACTIVE_DOWNLOADS.with(|m| {
                            m.borrow_mut().remove(&dl_id);
                        });
                    }
                    ev_state.borrow_mut().push(WebViewEvent::DownloadUpdated {
                        tab_id,
                        id: dl_id,
                        filename: fn_s.clone(),
                        path: p_s.clone(),
                        url: u_s.clone(),
                        total_bytes: tot_u,
                        received_bytes: rec_u,
                        state: st_str.to_string(),
                    });
                    let _ = PostMessageW(
                        owner_hwnd_val(&oh_state),
                        WM_APP_TAB_UPDATED,
                        WPARAM(tab_id as usize),
                        LPARAM(0),
                    );
                }
                Ok(())
            })),
            &mut dl_tok,
        );

        // Guard against instant completion occurring between initial read and callback registration
        let mut post_st = COREWEBVIEW2_DOWNLOAD_STATE::default();
        let mut post_rec: i64 = 0;
        let mut post_tot: i64 = 0;
        let _ = op.State(&mut post_st);
        let _ = op.BytesReceived(&mut post_rec);
        let _ = op.TotalBytesToReceive(&mut post_tot);
        let post_rec_u = post_rec.max(0) as u64;
        let post_tot_u = post_tot.max(0) as u64;
        let post_state = download_state_str(post_st, post_rec_u, post_tot_u);
        if post_state != "downloading" {
            ACTIVE_DOWNLOADS.with(|m| {
                m.borrow_mut().remove(&dl_id);
            });
            events_dl.borrow_mut().push(WebViewEvent::DownloadUpdated {
                tab_id,
                id: dl_id,
                filename: fname,
                path,
                url: dl_url,
                total_bytes: post_tot_u,
                received_bytes: post_rec_u,
                state: post_state.to_string(),
            });
            let _ = PostMessageW(
                owner_hwnd_val(&owner_hwnd),
                WM_APP_TAB_UPDATED,
                WPARAM(tab_id as usize),
                LPARAM(0),
            );
        }
    }
}

pub fn import_netscape_cookies(webview: &ICoreWebView2, cookies: &[NetscapeCookie]) -> usize {
    let Ok(wv2) = webview.cast::<ICoreWebView2_2>() else {
        return 0;
    };
    let Ok(mgr) = (unsafe { wv2.CookieManager() }) else {
        return 0;
    };
    let mut imported = 0usize;
    for c in cookies {
        let name = HSTRING::from(c.name.as_str());
        let value = HSTRING::from(c.value.as_str());
        let domain = HSTRING::from(c.domain.as_str());
        let path = HSTRING::from(c.path.as_str());
        unsafe {
            if let Ok(cookie) = mgr.CreateCookie(&name, &value, &domain, &path) {
                let _ = cookie.SetIsSecure(c.secure);
                let _ = cookie.SetIsHttpOnly(c.http_only);
                if c.expires > 0.0 {
                    let _ = cookie.SetExpires(c.expires);
                }
                if mgr.AddOrUpdateCookie(&cookie).is_ok() {
                    imported += 1;
                }
            }
        }
    }
    imported
}

fn permission_kind_label(kind: COREWEBVIEW2_PERMISSION_KIND) -> &'static str {
    if kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE {
        "Microphone"
    } else if kind == COREWEBVIEW2_PERMISSION_KIND_CAMERA {
        "Camera"
    } else if kind == COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION {
        "Location"
    } else if kind == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS {
        "Notifications"
    } else if kind == COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ {
        "Clipboard"
    } else {
        "Device / Sensor"
    }
}

fn map_resource_context(ctx: COREWEBVIEW2_WEB_RESOURCE_CONTEXT) -> &'static str {
    if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT {
        "document"
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET {
        "stylesheet"
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE {
        "image"
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA {
        "media"
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT {
        "font"
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT {
        "script"
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST
        || ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH
    {
        "xmlhttprequest"
    } else {
        "other"
    }
}

unsafe fn take_pwstr(ptr: PWSTR) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let s = ptr.to_string().unwrap_or_default();
    windows::Win32::System::Com::CoTaskMemFree(Some(ptr.0 as *const _));
    s
}
