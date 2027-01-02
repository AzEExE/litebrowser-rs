use crate::config::AppConfig;
use std::collections::HashSet;
use std::path::PathBuf;
use windows::core::{w, GUID, HRESULT, HSTRING, Interface, PCWSTR, PROPVARIANT};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, PROPERTYKEY};
use windows::Win32::UI::Shell::{
    IShellLinkW, SHChangeNotify, SetCurrentProcessExplicitAppUserModelID, ShellLink,
    SHCNE_ASSOCCHANGED, SHCNF_IDLIST,
};

const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

const HKEY_CURRENT_USER: isize = 0x8000_0001u32 as i32 as isize;
const KEY_WRITE: u32 = 0x20006;
const REG_SZ: u32 = 1;
const REG_DWORD: u32 = 4;

#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(
        hkey: isize,
        lp_sub_key: *const u16,
        reserved: u32,
        lp_class: *const u16,
        dw_options: u32,
        sam_desired: u32,
        lp_security_attributes: *const std::ffi::c_void,
        phk_result: *mut isize,
        lpdw_disposition: *mut u32,
    ) -> i32;
    fn RegSetValueExW(
        hkey: isize,
        lp_value_name: *const u16,
        reserved: u32,
        dw_type: u32,
        lp_data: *const u8,
        cb_data: u32,
    ) -> i32;
    fn RegCloseKey(hkey: isize) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn SHGetPropertyStoreForWindow(
        hwnd: HWND,
        riid: *const GUID,
        ppv: *mut *mut std::ffi::c_void,
    ) -> HRESULT;
}
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowLongPtrW, GetWindowTextW, GetWindowThreadProcessId,
    IsWindow, IsWindowVisible, SendMessageTimeoutW, GWL_EXSTYLE, ICON_BIG, ICON_SMALL,
    SMTO_ABORTIFHUNG, WM_SETICON, WS_EX_TOPMOST,
};

pub const APP_USER_MODEL_ID: &str = "LiteBrowserRS.Browser";

// System.AppUserModel.* property keys (FMTID = {9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3})
const FMTID_APPUSERMODEL: GUID = GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3);
const PKEY_APPUSERMODEL_RELAUNCH_COMMAND: PROPERTYKEY = PROPERTYKEY {
    fmtid: FMTID_APPUSERMODEL,
    pid: 2,
};
const PKEY_APPUSERMODEL_RELAUNCH_ICON: PROPERTYKEY = PROPERTYKEY {
    fmtid: FMTID_APPUSERMODEL,
    pid: 3,
};
const PKEY_APPUSERMODEL_RELAUNCH_NAME: PROPERTYKEY = PROPERTYKEY {
    fmtid: FMTID_APPUSERMODEL,
    pid: 4,
};
const PKEY_APPUSERMODEL_ID: PROPERTYKEY = PROPERTYKEY {
    fmtid: FMTID_APPUSERMODEL,
    pid: 5,
};

/// Sets the process-wide AppUserModelID before creating any windows so Windows 11
/// groups LiteBrowser RS and its adopted Picture-in-Picture windows under one taskbar button.
pub fn init_app_user_model_id() {
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(w!("LiteBrowserRS.Browser"));
    }
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn reg_set_sz(subkey: &str, name: &str, value: &str) {
    let sk = to_wide_null(subkey);
    let mut hkey: isize = 0;
    if RegCreateKeyExW(
        HKEY_CURRENT_USER,
        sk.as_ptr(),
        0,
        std::ptr::null(),
        0,
        KEY_WRITE,
        std::ptr::null(),
        &mut hkey,
        std::ptr::null_mut(),
    ) == 0
    {
        let vn = to_wide_null(name);
        let vv = to_wide_null(value);
        let _ = RegSetValueExW(
            hkey,
            vn.as_ptr(),
            0,
            REG_SZ,
            vv.as_ptr() as *const u8,
            (vv.len() * 2) as u32,
        );
        let _ = RegCloseKey(hkey);
    }
}

unsafe fn reg_set_dword(subkey: &str, name: &str, value: u32) {
    let sk = to_wide_null(subkey);
    let mut hkey: isize = 0;
    if RegCreateKeyExW(
        HKEY_CURRENT_USER,
        sk.as_ptr(),
        0,
        std::ptr::null(),
        0,
        KEY_WRITE,
        std::ptr::null(),
        &mut hkey,
        std::ptr::null_mut(),
    ) == 0
    {
        let vn = to_wide_null(name);
        let _ = RegSetValueExW(
            hkey,
            vn.as_ptr(),
            0,
            REG_DWORD,
            &value as *const u32 as *const u8,
            std::mem::size_of::<u32>() as u32,
        );
        let _ = RegCloseKey(hkey);
    }
}

/// Registers LiteBrowser RS's AppUserModelID (`LiteBrowserRS.Browser`), PNG icon, and per-user
/// Start Menu shortcut so Windows 11 SMTC media controls, Quick Settings, notifications, and
/// Taskbar/Shell always display "LiteBrowser RS" and our icon instead of "Unknown app".
/// Runs silently under HKCU / %LOCALAPPDATA% / %APPDATA% (no admin rights, ~1 ms).
pub fn ensure_windows_app_identity() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let exe_str = exe.to_string_lossy().to_string();
    let exe_dir = exe
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();

    // 1. Materialize crisp 512x512 PNG icon in %LOCALAPPDATA%\LiteBrowserRS\app_icon.png
    let icon_png_path = AppConfig::data_dir().join("app_icon.png");
    let need_icon = std::fs::metadata(&icon_png_path)
        .map(|m| m.len() != APP_ICON_PNG.len() as u64)
        .unwrap_or(true);
    if need_icon {
        let _ = std::fs::write(&icon_png_path, APP_ICON_PNG);
    }
    let icon_png_str = icon_png_path.to_string_lossy().to_string();

    // 2. Register HKCU\Software\Classes\AppUserModelId\LiteBrowserRS.Browser + Applications entry
    let aumid_key = format!("Software\\Classes\\AppUserModelId\\{}", APP_USER_MODEL_ID);
    unsafe {
        reg_set_sz(&aumid_key, "DisplayName", "LiteBrowser RS");
        reg_set_sz(&aumid_key, "IconUri", &icon_png_str);
        reg_set_sz(&aumid_key, "IconBackgroundColor", "0");
        reg_set_dword(&aumid_key, "ShowInSettings", 1);

        let app_key = "Software\\Classes\\Applications\\litebrowser-rs.exe";
        reg_set_sz(app_key, "FriendlyAppName", "LiteBrowser RS");
        reg_set_sz(
            &format!("{}\\DefaultIcon", app_key),
            "",
            &format!("{},0", exe_str),
        );
    }

    // 3. Create or update %APPDATA%\Microsoft\Windows\Start Menu\Programs\LiteBrowser RS.lnk
    //    tagged with System.AppUserModel.ID = "LiteBrowserRS.Browser" (required by Windows 11 SMTC!)
    let Ok(appdata) = std::env::var("APPDATA") else {
        return;
    };
    let programs_dir = PathBuf::from(appdata)
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs");
    let _ = std::fs::create_dir_all(&programs_dir);
    let lnk_path = programs_dir.join("LiteBrowser RS.lnk");

    // Track last registered exe path in a tiny marker so we only rewrite the .lnk & notify Shell
    // on first run or if the user moved litebrowser-rs.exe to a new folder.
    let marker_path = AppConfig::data_dir().join("shell_identity_exe.txt");
    let already_current = lnk_path.exists()
        && std::fs::read_to_string(&marker_path)
            .map(|s| s.trim() == exe_str)
            .unwrap_or(false);
    if already_current {
        return;
    }

    unsafe {
        let Ok(link): windows::core::Result<IShellLinkW> =
            CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
        else {
            return;
        };
        let exe_h = HSTRING::from(exe_str.as_str());
        let dir_h = HSTRING::from(exe_dir.as_str());
        let desc_h = HSTRING::from("LiteBrowser RS — Low-RAM Windows 11 Browser");
        let _ = link.SetPath(&exe_h);
        if !exe_dir.is_empty() {
            let _ = link.SetWorkingDirectory(&dir_h);
        }
        let _ = link.SetDescription(&desc_h);
        let _ = link.SetIconLocation(&exe_h, 0);

        if let Ok(store) = link.cast::<IPropertyStore>() {
            let app_id = PROPVARIANT::from(APP_USER_MODEL_ID);
            let _ = store.SetValue(&PKEY_APPUSERMODEL_ID, &app_id);

            let name = PROPVARIANT::from("LiteBrowser RS");
            let _ = store.SetValue(&PKEY_APPUSERMODEL_RELAUNCH_NAME, &name);

            let icon_res = PROPVARIANT::from(format!("{},0", exe_str).as_str());
            let _ = store.SetValue(&PKEY_APPUSERMODEL_RELAUNCH_ICON, &icon_res);

            let cmd = PROPVARIANT::from(format!("\"{}\"", exe_str).as_str());
            let _ = store.SetValue(&PKEY_APPUSERMODEL_RELAUNCH_COMMAND, &cmd);

            let _ = store.Commit();
        }

        if let Ok(persist) = link.cast::<IPersistFile>() {
            let lnk_w = to_wide_null(&lnk_path.to_string_lossy());
            if persist.Save(PCWSTR(lnk_w.as_ptr()), true).is_ok() {
                let _ = std::fs::write(&marker_path, &exe_str);
                SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
            }
        }
    }
}

/// Tags a top-level HWND with LiteBrowser RS's AppUserModelID + icon/relaunch metadata.
pub fn apply_app_identity_to_window(hwnd: HWND) {
    unsafe {
        let mut raw: *mut std::ffi::c_void = std::ptr::null_mut();
        let hr = SHGetPropertyStoreForWindow(hwnd, &IPropertyStore::IID, &mut raw);
        if hr.is_err() || raw.is_null() {
            return;
        }
        let store = IPropertyStore::from_raw(raw);

        let app_id = PROPVARIANT::from(APP_USER_MODEL_ID);
        let _ = store.SetValue(&PKEY_APPUSERMODEL_ID, &app_id);

        let name = PROPVARIANT::from("LiteBrowser RS");
        let _ = store.SetValue(&PKEY_APPUSERMODEL_RELAUNCH_NAME, &name);

        if let Ok(exe) = std::env::current_exe() {
            let exe_s = exe.to_string_lossy();
            let icon_s = format!("{},0", exe_s);
            let icon_res = PROPVARIANT::from(icon_s.as_str());
            let _ = store.SetValue(&PKEY_APPUSERMODEL_RELAUNCH_ICON, &icon_res);

            let cmd_s = format!("\"{}\"", exe_s);
            let cmd = PROPVARIANT::from(cmd_s.as_str());
            let _ = store.SetValue(&PKEY_APPUSERMODEL_RELAUNCH_COMMAND, &cmd);
        }
        let _ = store.Commit();
    }
}

struct EnumPipCtx<'a> {
    webview_pid: u32,
    adopted: &'a mut HashSet<isize>,
    found: Vec<HWND>,
}

unsafe extern "system" fn enum_pip_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam.0 as *mut EnumPipCtx<'_>);
    if !IsWindowVisible(hwnd).as_bool() {
        return BOOL(1);
    }
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid != ctx.webview_pid {
        return BOOL(1);
    }
    let key = hwnd.0 as isize;
    if ctx.adopted.contains(&key) {
        return BOOL(1);
    }

    let mut cls_buf = [0u16; 64];
    let cls_len = GetClassNameW(hwnd, &mut cls_buf);
    if cls_len <= 0 {
        return BOOL(1);
    }
    let cls = String::from_utf16_lossy(&cls_buf[..cls_len as usize]);
    if !cls.starts_with("Chrome_WidgetWin_") {
        return BOOL(1);
    }

    let mut title_buf = [0u16; 128];
    let title_len = GetWindowTextW(hwnd, &mut title_buf);
    let title = if title_len > 0 {
        String::from_utf16_lossy(&title_buf[..title_len as usize]).to_lowercase()
    } else {
        String::new()
    };
    let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
    let is_topmost = (ex_style & WS_EX_TOPMOST.0) != 0;

    if is_topmost || title.contains("picture") {
        ctx.found.push(hwnd);
    }
    BOOL(1)
}

/// Finds any visible WebView2 Picture-in-Picture windows spawned by our WebView2 browser
/// process and merges them into LiteBrowser RS's taskbar group with our browser icon.
/// Returns `true` if at least one new PiP window was adopted.
pub fn adopt_pip_windows(
    webview_pid: u32,
    big_icon: isize,
    sm_icon: isize,
    adopted: &mut HashSet<isize>,
) -> bool {
    if webview_pid == 0 {
        return false;
    }
    unsafe {
        // Prune closed PiP windows so the set stays tiny
        adopted.retain(|&raw| IsWindow(HWND(raw as _)).as_bool());

        let mut ctx = EnumPipCtx {
            webview_pid,
            adopted,
            found: Vec::new(),
        };
        let _ = EnumWindows(Some(enum_pip_proc), LPARAM(&mut ctx as *mut _ as isize));

        let mut any = false;
        for pip_hwnd in ctx.found {
            apply_app_identity_to_window(pip_hwnd);
            if big_icon != 0 {
                let _ = SendMessageTimeoutW(
                    pip_hwnd,
                    WM_SETICON,
                    WPARAM(ICON_BIG as usize),
                    LPARAM(big_icon),
                    SMTO_ABORTIFHUNG,
                    100,
                    None,
                );
            }
            if sm_icon != 0 {
                let _ = SendMessageTimeoutW(
                    pip_hwnd,
                    WM_SETICON,
                    WPARAM(ICON_SMALL as usize),
                    LPARAM(sm_icon),
                    SMTO_ABORTIFHUNG,
                    100,
                    None,
                );
            }
            ctx.adopted.insert(pip_hwnd.0 as isize);
            any = true;
        }
        any
    }
}
