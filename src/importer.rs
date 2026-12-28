use crate::config::{Bookmark, HistoryEntry, SavedPassword};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::fs;
use std::path::{Path, PathBuf};
use windows::core::w;
use windows::Win32::Foundation::{FreeLibrary, HWND};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

#[derive(Debug, Clone)]
pub struct DetectedBrowser {
    pub id: String,
    pub name: String,
    pub kind: BrowserKind,
    pub profile_dir: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserKind {
    Chromium,
    Firefox,
}

#[derive(Debug, Clone)]
pub struct NetscapeCookie {
    pub domain: String,
    pub path: String,
    pub secure: bool,
    pub http_only: bool,
    pub expires: f64,
    pub name: String,
    pub value: String,
}

pub fn detect_installed_browsers() -> Vec<DetectedBrowser> {
    let mut out = Vec::new();
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();
    let roaming = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();

    let chromium_candidates = [
        ("chrome", "Google Chrome", local.join(r"Google\Chrome\User Data\Default")),
        ("edge", "Microsoft Edge", local.join(r"Microsoft\Edge\User Data\Default")),
        ("brave", "Brave", local.join(r"BraveSoftware\Brave-Browser\User Data\Default")),
        ("vivaldi", "Vivaldi", local.join(r"Vivaldi\User Data\Default")),
        ("opera", "Opera", roaming.join(r"Opera Software\Opera Stable")),
    ];

    for (id, name, dir) in chromium_candidates {
        if dir.join("Bookmarks").exists() || dir.join("History").exists() {
            out.push(DetectedBrowser {
                id: id.to_string(),
                name: name.to_string(),
                kind: BrowserKind::Chromium,
                profile_dir: dir,
            });
        }
    }

    // Firefox profiles
    let ff_profiles = roaming.join(r"Mozilla\Firefox\Profiles");
    if let Ok(entries) = fs::read_dir(&ff_profiles) {
        let mut best: Option<PathBuf> = None;
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() && p.join("places.sqlite").exists() {
                let is_default_release = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.contains("default-release"))
                    .unwrap_or(false);
                if is_default_release || best.is_none() {
                    best = Some(p);
                }
            }
        }
        if let Some(dir) = best {
            out.push(DetectedBrowser {
                id: "firefox".to_string(),
                name: "Mozilla Firefox".to_string(),
                kind: BrowserKind::Firefox,
                profile_dir: dir,
            });
        }
    }

    out
}

pub fn import_browser_bookmarks(browser: &DetectedBrowser) -> Vec<Bookmark> {
    match browser.kind {
        BrowserKind::Chromium => import_chromium_bookmarks(&browser.profile_dir),
        BrowserKind::Firefox => import_firefox_bookmarks(&browser.profile_dir),
    }
}

pub fn import_browser_history(browser: &DetectedBrowser, limit: usize) -> Vec<HistoryEntry> {
    match browser.kind {
        BrowserKind::Chromium => import_chromium_history(&browser.profile_dir, limit),
        BrowserKind::Firefox => import_firefox_history(&browser.profile_dir, limit),
    }
}

pub fn import_chromium_bookmarks(profile_dir: &Path) -> Vec<Bookmark> {
    let path = profile_dir.join("Bookmarks");
    let Ok(raw) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let Ok(root) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Some(roots) = root.get("roots").and_then(|r| r.as_object()) {
        for (_k, node) in roots {
            collect_chromium_bookmarks(node, &mut out);
        }
    }
    out
}

fn collect_chromium_bookmarks(node: &serde_json::Value, out: &mut Vec<Bookmark>) {
    if let Some(obj) = node.as_object() {
        let kind = obj.get("type").and_then(|v| v.as_str()).unwrap_or("");
        if kind == "url" {
            if let Some(url) = obj.get("url").and_then(|v| v.as_str()) {
                let title = obj
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or(url)
                    .to_string();
                if url.starts_with("http://") || url.starts_with("https://") {
                    out.push(Bookmark {
                        title,
                        url: url.to_string(),
                    });
                }
            }
        }
        if let Some(children) = obj.get("children").and_then(|v| v.as_array()) {
            for c in children {
                collect_chromium_bookmarks(c, out);
            }
        }
    }
}

/// Parses standard Netscape HTML bookmark exports (`bookmarks.html`).
pub fn import_html_bookmarks(html: &str) -> Vec<Bookmark> {
    let mut out = Vec::new();
    let lower = html.to_lowercase();
    let mut pos = 0;
    while let Some(idx) = lower[pos..].find("<a ") {
        let start = pos + idx;
        let Some(tag_end_rel) = lower[start..].find('>') else {
            break;
        };
        let tag_end = start + tag_end_rel;
        let tag = &html[start..tag_end];
        let tag_low = &lower[start..tag_end];

        if let Some(href_idx) = tag_low.find("href=\"") {
            let url_start = href_idx + 6;
            if let Some(url_end_rel) = tag[url_start..].find('"') {
                let url = &tag[url_start..url_start + url_end_rel];
                if let Some(close_rel) = lower[tag_end + 1..].find("</a>") {
                    let title = html[tag_end + 1..tag_end + 1 + close_rel].trim();
                    if url.starts_with("http://") || url.starts_with("https://") {
                        out.push(Bookmark {
                            title: if title.is_empty() {
                                url.to_string()
                            } else {
                                title.to_string()
                            },
                            url: url.to_string(),
                        });
                    }
                    pos = tag_end + 1 + close_rel + 4;
                    continue;
                }
            }
        }
        pos = tag_end + 1;
    }
    out
}

/// Parses standard browser password CSV exports (`name,url,username,password`).
pub fn import_passwords_csv(csv: &str) -> Vec<SavedPassword> {
    let rows = parse_csv_rows(csv);
    if rows.len() < 2 {
        return Vec::new();
    }
    let header: Vec<String> = rows[0]
        .iter()
        .map(|h| h.trim().trim_start_matches('\u{feff}').to_lowercase())
        .collect();

    let url_col = header
        .iter()
        .position(|h| h == "url" || h == "origin" || h == "login_uri" || h == "website");
    let user_col = header
        .iter()
        .position(|h| h == "username" || h == "login_username" || h == "user" || h == "email");
    let pass_col = header
        .iter()
        .position(|h| h == "password" || h == "login_password");
    let name_col = header.iter().position(|h| h == "name" || h == "title");

    let (Some(ui), Some(pi)) = (url_col, pass_col) else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for row in rows.iter().skip(1) {
        let url = row.get(ui).map(|s| s.trim()).unwrap_or("");
        let password = row.get(pi).map(|s| s.as_str()).unwrap_or("");
        let username = user_col
            .and_then(|i| row.get(i))
            .map(|s| s.trim())
            .unwrap_or("");
        let name = name_col
            .and_then(|i| row.get(i))
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or(url);
        if !url.is_empty() && !password.is_empty() {
            out.push(SavedPassword {
                name: name.to_string(),
                url: url.to_string(),
                username: username.to_string(),
                password: password.to_string(),
            });
        }
    }
    out
}

fn parse_csv_rows(input: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else {
            match c {
                '"' => in_quotes = true,
                ',' => {
                    row.push(std::mem::take(&mut field));
                }
                '\r' => {}
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    if row.iter().any(|s| !s.is_empty()) {
                        rows.push(std::mem::take(&mut row));
                    } else {
                        row.clear();
                    }
                }
                _ => field.push(c),
            }
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

/// Parses Netscape `cookies.txt` format (7 tab-separated fields, supporting `#HttpOnly_`).
pub fn parse_netscape_cookies(content: &str) -> Vec<NetscapeCookie> {
    let mut out = Vec::new();
    for raw_line in content.lines() {
        let mut line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let mut http_only = false;
        if let Some(rest) = line.strip_prefix("#HttpOnly_") {
            http_only = true;
            line = rest;
        } else if line.starts_with('#') {
            continue;
        }

        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 7 {
            continue;
        }
        let domain = parts[0].trim();
        let path = parts[2].trim();
        let secure = parts[3].trim().eq_ignore_ascii_case("TRUE");
        let expires = parts[4].trim().parse::<f64>().unwrap_or(0.0);
        let name = parts[5].trim();
        let value = parts[6..].join("\t");

        if domain.is_empty() || name.is_empty() {
            continue;
        }

        out.push(NetscapeCookie {
            domain: domain.to_string(),
            path: if path.is_empty() {
                "/".to_string()
            } else {
                path.to_string()
            },
            secure,
            http_only,
            expires,
            name: name.to_string(),
            value,
        });
    }
    out
}

// --- Built-in Windows `winsqlite3.dll` dynamic SQLite reader (0 KB binary bloat!) ---

type SqliteOpenV2 =
    unsafe extern "C" fn(*const c_char, *mut *mut c_void, c_int, *const c_char) -> c_int;
type SqlitePrepareV2 = unsafe extern "C" fn(
    *mut c_void,
    *const c_char,
    c_int,
    *mut *mut c_void,
    *mut *const c_char,
) -> c_int;
type SqliteStep = unsafe extern "C" fn(*mut c_void) -> c_int;
type SqliteColumnText = unsafe extern "C" fn(*mut c_void, c_int) -> *const c_char;
type SqliteColumnInt64 = unsafe extern "C" fn(*mut c_void, c_int) -> i64;
type SqliteFinalize = unsafe extern "C" fn(*mut c_void) -> c_int;
type SqliteClose = unsafe extern "C" fn(*mut c_void) -> c_int;

const SQLITE_OK: c_int = 0;
const SQLITE_ROW: c_int = 100;
const SQLITE_OPEN_READONLY: c_int = 1;

fn query_sqlite_rows(db_path: &Path, sql: &str) -> Vec<(String, String, i64)> {
    if !db_path.exists() {
        return Vec::new();
    }
    // Copy DB to temp so we can read even while the other browser is running
    let tmp_path = std::env::temp_dir().join(format!(
        "litebrowser_import_{}.sqlite",
        std::process::id()
    ));
    if fs::copy(db_path, &tmp_path).is_err() {
        return Vec::new();
    }

    let mut rows = Vec::new();
    unsafe {
        if let Ok(lib) = LoadLibraryW(w!("winsqlite3.dll")) {
            let open_fn: Option<SqliteOpenV2> =
                GetProcAddress(lib, windows::core::s!("sqlite3_open_v2"))
                    .map(|f| std::mem::transmute(f));
            let prep_fn: Option<SqlitePrepareV2> =
                GetProcAddress(lib, windows::core::s!("sqlite3_prepare_v2"))
                    .map(|f| std::mem::transmute(f));
            let step_fn: Option<SqliteStep> =
                GetProcAddress(lib, windows::core::s!("sqlite3_step"))
                    .map(|f| std::mem::transmute(f));
            let col_txt: Option<SqliteColumnText> =
                GetProcAddress(lib, windows::core::s!("sqlite3_column_text"))
                    .map(|f| std::mem::transmute(f));
            let col_i64: Option<SqliteColumnInt64> =
                GetProcAddress(lib, windows::core::s!("sqlite3_column_int64"))
                    .map(|f| std::mem::transmute(f));
            let fin_fn: Option<SqliteFinalize> =
                GetProcAddress(lib, windows::core::s!("sqlite3_finalize"))
                    .map(|f| std::mem::transmute(f));
            let close_fn: Option<SqliteClose> =
                GetProcAddress(lib, windows::core::s!("sqlite3_close"))
                    .map(|f| std::mem::transmute(f));

            if let (
                Some(open),
                Some(prep),
                Some(step),
                Some(txt),
                Some(i64f),
                Some(fin),
                Some(close),
            ) = (open_fn, prep_fn, step_fn, col_txt, col_i64, fin_fn, close_fn)
            {
                if let (Ok(c_path), Ok(c_sql)) = (
                    CString::new(tmp_path.to_string_lossy().as_bytes()),
                    CString::new(sql),
                ) {
                    let mut db: *mut c_void = std::ptr::null_mut();
                    if open(c_path.as_ptr(), &mut db, SQLITE_OPEN_READONLY, std::ptr::null())
                        == SQLITE_OK
                        && !db.is_null()
                    {
                        let mut stmt: *mut c_void = std::ptr::null_mut();
                        if prep(db, c_sql.as_ptr(), -1, &mut stmt, std::ptr::null_mut())
                            == SQLITE_OK
                            && !stmt.is_null()
                        {
                            while step(stmt) == SQLITE_ROW {
                                let c0 = txt(stmt, 0);
                                let c1 = txt(stmt, 1);
                                let s0 = if c0.is_null() {
                                    String::new()
                                } else {
                                    CStr::from_ptr(c0).to_string_lossy().into_owned()
                                };
                                let s1 = if c1.is_null() {
                                    String::new()
                                } else {
                                    CStr::from_ptr(c1).to_string_lossy().into_owned()
                                };
                                let ts = i64f(stmt, 2);
                                rows.push((s0, s1, ts));
                            }
                            fin(stmt);
                        }
                        close(db);
                    }
                }
            }
            let _ = FreeLibrary(lib);
        }
    }

    let _ = fs::remove_file(&tmp_path);
    rows
}

fn import_chromium_history(profile_dir: &Path, limit: usize) -> Vec<HistoryEntry> {
    let sql = format!(
        "SELECT url, title, last_visit_time FROM urls ORDER BY last_visit_time DESC LIMIT {}",
        limit
    );
    query_sqlite_rows(&profile_dir.join("History"), &sql)
        .into_iter()
        .filter(|(url, _, _)| url.starts_with("http://") || url.starts_with("https://"))
        .map(|(url, title, win_us)| {
            // Convert Chromium WebKit timestamp (microseconds since 1601-01-01) to Unix seconds
            let unix_secs = ((win_us / 1_000_000) - 11_644_473_600).max(0) as u64;
            HistoryEntry {
                title: if title.is_empty() { url.clone() } else { title },
                url,
                timestamp: unix_secs,
            }
        })
        .collect()
}

fn import_firefox_history(profile_dir: &Path, limit: usize) -> Vec<HistoryEntry> {
    let sql = format!(
        "SELECT url, COALESCE(title, ''), COALESCE(last_visit_date, 0) FROM moz_places WHERE last_visit_date IS NOT NULL ORDER BY last_visit_date DESC LIMIT {}",
        limit
    );
    query_sqlite_rows(&profile_dir.join("places.sqlite"), &sql)
        .into_iter()
        .filter(|(url, _, _)| url.starts_with("http://") || url.starts_with("https://"))
        .map(|(url, title, us)| HistoryEntry {
            title: if title.is_empty() { url.clone() } else { title },
            url,
            timestamp: (us / 1_000_000).max(0) as u64,
        })
        .collect()
}

fn import_firefox_bookmarks(profile_dir: &Path) -> Vec<Bookmark> {
    let sql = "SELECT p.url, COALESCE(b.title, p.title, ''), 0 FROM moz_bookmarks b JOIN moz_places p ON b.fk = p.id WHERE b.type = 1";
    query_sqlite_rows(&profile_dir.join("places.sqlite"), sql)
        .into_iter()
        .filter(|(url, _, _)| url.starts_with("http://") || url.starts_with("https://"))
        .map(|(url, title, _)| Bookmark {
            title: if title.is_empty() { url.clone() } else { title },
            url,
        })
        .collect()
}

// --- Native Win32 Open File Dialog (comdlg32.dll) ---

#[repr(C)]
struct OpenFileNameW {
    l_struct_size: u32,
    hwnd_owner: HWND,
    h_instance: *mut c_void,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: *const c_void,
    lp_template_name: *const u16,
    pv_reserved: *mut c_void,
    dw_reserved: u32,
    flags_ex: u32,
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
}

const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
const OFN_NOCHANGEDIR: u32 = 0x0000_0008;

pub fn pick_open_file(hwnd: HWND, title: &str, filter_pairs: &[(&str, &str)]) -> Option<PathBuf> {
    let mut filter_w: Vec<u16> = Vec::new();
    for (desc, pat) in filter_pairs {
        filter_w.extend(desc.encode_utf16());
        filter_w.push(0);
        filter_w.extend(pat.encode_utf16());
        filter_w.push(0);
    }
    filter_w.push(0);

    let mut title_w: Vec<u16> = title.encode_utf16().collect();
    title_w.push(0);

    let mut file_buf = vec![0u16; 4096];

    let mut ofn = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: hwnd,
        h_instance: std::ptr::null_mut(),
        lpstr_filter: filter_w.as_ptr(),
        lpstr_custom_filter: std::ptr::null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: file_buf.len() as u32,
        lpstr_file_title: std::ptr::null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: std::ptr::null(),
        lpstr_title: title_w.as_ptr(),
        flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: std::ptr::null(),
        l_cust_data: 0,
        lpfn_hook: std::ptr::null(),
        lp_template_name: std::ptr::null(),
        pv_reserved: std::ptr::null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };

    let ok = unsafe { GetOpenFileNameW(&mut ofn) };
    if ok != 0 {
        let len = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
        let s = String::from_utf16_lossy(&file_buf[..len]);
        if !s.is_empty() {
            return Some(PathBuf::from(s));
        }
    }
    None
}
