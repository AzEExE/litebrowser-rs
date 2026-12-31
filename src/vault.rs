use crate::config::{extract_domain, AppConfig, SavedPassword};
use std::ffi::c_void;
use std::fs;
use std::path::PathBuf;
use windows::core::{factory, HSTRING};
use windows::Foundation::IAsyncOperation;
use windows::Security::Credentials::UI::{UserConsentVerificationResult, UserConsentVerifier};
use windows::Win32::Foundation::{HANDLE, HLOCAL, HWND, LPARAM, LocalFree, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::WinRT::IUserConsentVerifierInterop;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

pub const VAULT_AUTH_VERIFIED: usize = 1;
pub const VAULT_AUTH_UNAVAILABLE: usize = 2;
pub const VAULT_AUTH_DENIED: usize = 0;

/// Prompts Windows 11's native Windows Security (Windows Hello PIN / Fingerprint / Face /
/// Windows Password) dialog on a short-lived background thread, anchored to `hwnd_raw`.
/// Posts `notify_msg` with `VAULT_AUTH_*` in `WPARAM` when done.
pub fn spawn_windows_hello_verify(hwnd_raw: isize, notify_msg: u32, reason: String) {
    std::thread::spawn(move || {
        let status = unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let res = (|| -> windows::core::Result<UserConsentVerificationResult> {
                let interop: IUserConsentVerifierInterop =
                    factory::<UserConsentVerifier, IUserConsentVerifierInterop>()?;
                let msg = HSTRING::from(reason);
                let op: IAsyncOperation<UserConsentVerificationResult> =
                    interop.RequestVerificationForWindowAsync(HWND(hwnd_raw as _), &msg)?;
                op.get()
            })();
            CoUninitialize();

            match res {
                Ok(UserConsentVerificationResult::Verified) => VAULT_AUTH_VERIFIED,
                Ok(UserConsentVerificationResult::DeviceNotPresent)
                | Ok(UserConsentVerificationResult::NotConfiguredForUser) => {
                    VAULT_AUTH_UNAVAILABLE
                }
                _ => VAULT_AUTH_DENIED,
            }
        };

        unsafe {
            let _ = PostMessageW(
                HWND(hwnd_raw as _),
                notify_msg,
                WPARAM(status),
                LPARAM(0),
            );
        }
    });
}

/// Copies UTF-16 text directly to the Windows clipboard from Rust (never exposing plaintext
/// passwords to the WebView2 JavaScript DOM).
pub fn copy_text_to_clipboard(hwnd: HWND, text: &str) -> bool {
    const CF_UNICODETEXT: u32 = 13;
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let byte_len = wide.len() * std::mem::size_of::<u16>();
    unsafe {
        if OpenClipboard(hwnd).is_err() {
            return false;
        }
        let _ = EmptyClipboard();
        let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, byte_len) else {
            let _ = CloseClipboard();
            return false;
        };
        let ptr = GlobalLock(hmem) as *mut u16;
        if ptr.is_null() {
            let _ = CloseClipboard();
            return false;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        let _ = GlobalUnlock(hmem);
        let ok = SetClipboardData(CF_UNICODETEXT, HANDLE(hmem.0)).is_ok();
        let _ = CloseClipboard();
        ok
    }
}

#[repr(C)]
struct DataBlob {
    cb_data: u32,
    pb_data: *mut u8,
}

#[link(name = "crypt32")]
extern "system" {
    fn CryptProtectData(
        p_data_in: *const DataBlob,
        sz_data_descr: *const u16,
        p_optional_entropy: *const DataBlob,
        pv_reserved: *mut c_void,
        p_prompt_struct: *mut c_void,
        dw_flags: u32,
        p_data_out: *mut DataBlob,
    ) -> i32;

    fn CryptUnprotectData(
        p_data_in: *const DataBlob,
        ppsz_data_descr: *mut *mut u16,
        p_optional_entropy: *const DataBlob,
        pv_reserved: *mut c_void,
        p_prompt_struct: *mut c_void,
        dw_flags: u32,
        p_data_out: *mut DataBlob,
    ) -> i32;
}

const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;
const VAULT_ENTROPY: &[u8] = b"LiteBrowserRS-DPAPI-Vault-v1";

fn dpapi_encrypt(plain: &[u8]) -> Option<Vec<u8>> {
    unsafe {
        let mut in_buf = plain.to_vec();
        let mut entropy_buf = VAULT_ENTROPY.to_vec();
        let in_blob = DataBlob {
            cb_data: in_buf.len() as u32,
            pb_data: in_buf.as_mut_ptr(),
        };
        let entropy_blob = DataBlob {
            cb_data: entropy_buf.len() as u32,
            pb_data: entropy_buf.as_mut_ptr(),
        };
        let mut out_blob = DataBlob {
            cb_data: 0,
            pb_data: std::ptr::null_mut(),
        };
        let ok = CryptProtectData(
            &in_blob,
            std::ptr::null(),
            &entropy_blob,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        );
        if ok != 0 && !out_blob.pb_data.is_null() {
            let encrypted =
                std::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize).to_vec();
            let _ = LocalFree(HLOCAL(out_blob.pb_data as _));
            Some(encrypted)
        } else {
            None
        }
    }
}

fn dpapi_decrypt(cipher: &[u8]) -> Option<Vec<u8>> {
    unsafe {
        let mut in_buf = cipher.to_vec();
        let mut entropy_buf = VAULT_ENTROPY.to_vec();
        let in_blob = DataBlob {
            cb_data: in_buf.len() as u32,
            pb_data: in_buf.as_mut_ptr(),
        };
        let entropy_blob = DataBlob {
            cb_data: entropy_buf.len() as u32,
            pb_data: entropy_buf.as_mut_ptr(),
        };
        let mut out_blob = DataBlob {
            cb_data: 0,
            pb_data: std::ptr::null_mut(),
        };
        let ok = CryptUnprotectData(
            &in_blob,
            std::ptr::null_mut(),
            &entropy_blob,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        );
        if ok != 0 && !out_blob.pb_data.is_null() {
            let decrypted =
                std::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize).to_vec();
            let _ = LocalFree(HLOCAL(out_blob.pb_data as _));
            Some(decrypted)
        } else {
            None
        }
    }
}

pub struct PasswordVault {
    pub entries: Vec<SavedPassword>,
}

impl PasswordVault {
    pub fn vault_path() -> PathBuf {
        AppConfig::data_dir().join("vault.bin")
    }

    pub fn load() -> Self {
        let path = Self::vault_path();
        if let Ok(cipher) = fs::read(&path) {
            if let Some(plain) = dpapi_decrypt(&cipher) {
                if let Ok(entries) = serde_json::from_slice::<Vec<SavedPassword>>(&plain) {
                    return Self { entries };
                }
            }
        }
        Self {
            entries: Vec::new(),
        }
    }

    pub fn save(&self) {
        if let Ok(plain) = serde_json::to_vec(&self.entries) {
            if let Some(cipher) = dpapi_encrypt(&plain) {
                let _ = fs::write(Self::vault_path(), cipher);
            }
        }
    }

    pub fn add_or_update(&mut self, name: String, url: String, username: String, password: String) {
        if url.is_empty() || password.is_empty() {
            return;
        }
        let target_dom = extract_domain(&url);
        if let Some(existing) = self.entries.iter_mut().find(|e| {
            extract_domain(&e.url) == target_dom && e.username == username
        }) {
            existing.password = password;
            if !name.is_empty() {
                existing.name = name;
            }
        } else {
            self.entries.push(SavedPassword {
                name: if name.is_empty() {
                    target_dom
                } else {
                    name
                },
                url,
                username,
                password,
            });
        }
        self.save();
    }

    pub fn merge(&mut self, incoming: Vec<SavedPassword>) -> usize {
        let mut added = 0;
        for p in incoming {
            let dom = extract_domain(&p.url);
            if !self
                .entries
                .iter()
                .any(|x| extract_domain(&x.url) == dom && x.username == p.username)
            {
                self.entries.push(p);
                added += 1;
            }
        }
        if added > 0 {
            self.save();
        }
        added
    }

    pub fn delete(&mut self, idx: usize) {
        if idx < self.entries.len() {
            self.entries.remove(idx);
            self.save();
        }
    }

    pub fn find_for_url(&self, raw_url: &str) -> Option<&SavedPassword> {
        let dom = extract_domain(raw_url);
        if dom.is_empty() {
            return None;
        }
        self.entries.iter().find(|e| {
            let ed = extract_domain(&e.url);
            !ed.is_empty() && (ed == dom || dom.ends_with(&format!(".{}", ed)) || ed.ends_with(&format!(".{}", dom)))
        })
    }
}

/// Lightweight script that autofills matching login credentials (handles React/Vue controlled inputs).
pub fn build_autofill_script(username: &str, password: &str) -> String {
    let u_json = serde_json::to_string(username).unwrap_or_else(|_| "\"\"".to_string());
    let p_json = serde_json::to_string(password).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r#"(function() {{
  if (window !== window.top) return;
  const U = {u_json};
  const P = {p_json};
  function setVal(el, val) {{
    if (!el || !val || el.value) return false;
    const proto = Object.getPrototypeOf(el);
    const desc = Object.getOwnPropertyDescriptor(proto, 'value');
    if (desc && desc.set) desc.set.call(el, val);
    else el.value = val;
    el.dispatchEvent(new Event('input', {{ bubbles: true }}));
    el.dispatchEvent(new Event('change', {{ bubbles: true }}));
    return true;
  }}
  function tryFill() {{
    const pwInputs = Array.from(document.querySelectorAll('input[type="password"]'))
      .filter(el => el.offsetParent !== null);
    if (!pwInputs.length) return;
    const pw = pwInputs[0];
    setVal(pw, P);
    const scope = pw.form || document;
    const userCandidates = Array.from(scope.querySelectorAll(
      'input[type="email"], input[type="text"], input[name*="user" i], input[name*="mail" i], input[name*="login" i], input[autocomplete="username"]'
    )).filter(el => el.offsetParent !== null && !el.disabled && !el.readOnly);
    if (userCandidates.length) setVal(userCandidates[0], U);
  }}
  tryFill();
  setTimeout(tryFill, 600);
}})();"#,
    )
}

/// Captures submitted login forms on top-level pages and saves them into the DPAPI-encrypted vault.
pub const PASSWORD_CAPTURE_SCRIPT: &str = r#"
(function() {
  if (window !== window.top) return;
  if (window.__litePwCaptureInit) return;
  window.__litePwCaptureInit = true;

  function captureFromScope(scope) {
    try {
      const pw = scope.querySelector('input[type="password"]');
      if (!pw || !pw.value || pw.value.length < 2) return;
      const userEl = scope.querySelector(
        'input[type="email"], input[autocomplete="username"], input[name*="user" i], input[name*="mail" i], input[name*="login" i], input[type="text"]'
      );
      const username = userEl ? (userEl.value || '').trim() : '';
      if (window.chrome && window.chrome.webview) {
        window.chrome.webview.postMessage(JSON.stringify({
          type: 'save_captured_password',
          url: location.href,
          title: document.title || location.hostname,
          username,
          password: pw.value
        }));
      }
    } catch (_) {}
  }

  document.addEventListener('submit', (e) => {
    if (e.target && e.target.querySelector) captureFromScope(e.target);
  }, true);
})();
"#;

/// Built-in zero-bloat dark Reader Mode toggle script.
pub const READER_MODE_TOGGLE_SCRIPT: &str = r#"
(function() {
  if (window !== window.top) return;
  const OVERLAY_ID = '__lite_reader_overlay';
  const existing = document.getElementById(OVERLAY_ID);
  if (existing) {
    existing.remove();
    document.documentElement.style.overflow = '';
    return;
  }

  const candidates = Array.from(document.querySelectorAll('article, main, [role="main"], .post-content, .article-content, .entry-content'));
  let best = null;
  let bestScore = 0;
  for (const el of candidates) {
    const len = (el.innerText || '').trim().length;
    if (len > bestScore) { bestScore = len; best = el; }
  }
  if (!best || bestScore < 200) {
    const ps = Array.from(document.querySelectorAll('p')).filter(p => (p.innerText || '').trim().length > 40);
    best = document.createElement('div');
    for (const p of ps) best.appendChild(p.cloneNode(true));
  }

  const clone = best.cloneNode(true);
  clone.querySelectorAll('script, style, iframe, nav, aside, form, button, svg, [class*="ad"], [id*="ad"]').forEach(n => n.remove());

  const overlay = document.createElement('div');
  overlay.id = OVERLAY_ID;
  overlay.style.cssText = 'position:fixed;inset:0;z-index:2147483647;background:#111218;color:#e6e7ef;overflow-y:auto;padding:48px 24px 96px;font-family:"Segoe UI Variable Text",Georgia,serif;line-height:1.75;font-size:18px;';

  const inner = document.createElement('div');
  inner.style.cssText = 'max-width:68ch;margin:0 auto;';

  const bar = document.createElement('div');
  bar.style.cssText = 'display:flex;justify-content:space-between;align-items:center;margin-bottom:24px;padding-bottom:14px;border-bottom:1px solid #282a38;';
  const title = document.createElement('h1');
  title.textContent = document.title || location.hostname;
  title.style.cssText = 'font-size:26px;line-height:1.3;margin:0;color:#fff;';
  const closeBtn = document.createElement('button');
  closeBtn.textContent = 'Exit Reader';
  closeBtn.style.cssText = 'background:#252736;color:#ececf4;border:1px solid #383b50;border-radius:8px;padding:6px 12px;font-size:13px;cursor:pointer;flex-shrink:0;margin-left:16px;';
  closeBtn.onclick = () => { overlay.remove(); document.documentElement.style.overflow = ''; };

  bar.appendChild(title);
  bar.appendChild(closeBtn);
  inner.appendChild(bar);

  const style = document.createElement('style');
  style.textContent = `
    #${OVERLAY_ID} a { color: #8c9eff; }
    #${OVERLAY_ID} img { max-width: 100%; height: auto; border-radius: 8px; margin: 16px 0; filter: none !important; }
    #${OVERLAY_ID} pre, #${OVERLAY_ID} code { background: #1a1c26; border-radius: 6px; padding: 2px 6px; font-family: Consolas, monospace; font-size: 14px; }
    #${OVERLAY_ID} pre { padding: 14px; overflow-x: auto; }
    #${OVERLAY_ID} h1, #${OVERLAY_ID} h2, #${OVERLAY_ID} h3 { color: #fff; margin: 24px 0 10px; line-height: 1.35; }
    #${OVERLAY_ID} p { margin: 0 0 16px; color: #d8d9e6; }
  `;
  overlay.appendChild(style);
  inner.appendChild(clone);
  overlay.appendChild(inner);
  document.documentElement.style.overflow = 'hidden';
  document.documentElement.appendChild(overlay);
})();
"#;
