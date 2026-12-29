use std::collections::HashSet;
use windows::core::{w, GUID, HRESULT, Interface, PROPVARIANT};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, WPARAM};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, PROPERTYKEY};
use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;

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
