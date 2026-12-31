use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/AzEExE/litebrowser-rs/releases/latest";

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub version: String,
    pub download_url: String,
    pub notes: String,
}

#[derive(Debug, Clone, Default)]
pub enum UpdateState {
    #[default]
    Idle,
    Available(UpdateInfo),
    Downloading {
        version: String,
        percent: u8,
    },
    ReadyToRestart,
    UpToDate,
    Error(String),
}

/// Removes leftover `.old` / `.new` update files from a previous self-update.
pub fn cleanup_old_update_binary() {
    if let Ok(cur) = std::env::current_exe() {
        let old = append_ext(&cur, "old");
        let new = append_ext(&cur, "new");
        let _ = fs::remove_file(&old);
        let _ = fs::remove_file(&new);
    }
}

fn append_ext(path: &PathBuf, suffix: &str) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".");
    os.push(suffix);
    PathBuf::from(os)
}

fn parse_version_parts(raw: &str) -> Vec<u32> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next().unwrap_or(trimmed);
    core.split('.')
        .map(|p| p.parse::<u32>().unwrap_or(0))
        .collect()
}

pub fn is_newer_version(remote_tag: &str, current: &str) -> bool {
    let r = parse_version_parts(remote_tag);
    let c = parse_version_parts(current);
    let max_len = r.len().max(c.len());
    for i in 0..max_len {
        let rv = *r.get(i).unwrap_or(&0);
        let cv = *c.get(i).unwrap_or(&0);
        if rv > cv {
            return true;
        }
        if rv < cv {
            return false;
        }
    }
    false
}

/// Checks GitHub Releases in a short-lived background thread (0 MB extra RAM).
pub fn spawn_update_check(
    hwnd_raw: isize,
    notify_msg: u32,
    shared: Arc<Mutex<UpdateState>>,
    delay_ms: u64,
    manual: bool,
) {
    std::thread::spawn(move || {
        if delay_ms > 0 {
            std::thread::sleep(Duration::from_millis(delay_ms));
        }

        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(7))
            .build();
        let ua = format!("LiteBrowserRS/{}", CURRENT_VERSION);
        let resp = agent
            .get(LATEST_RELEASE_API)
            .set("User-Agent", &ua)
            .set("Accept", "application/vnd.github+json")
            .call();

        let body = match resp {
            Ok(r) => match r.into_string() {
                Ok(s) => s,
                Err(_) => {
                    if manual {
                        set_and_notify(
                            hwnd_raw,
                            notify_msg,
                            &shared,
                            UpdateState::Error("Could not read release info".into()),
                        );
                    }
                    return;
                }
            },
            Err(_) => {
                if manual {
                    set_and_notify(
                        hwnd_raw,
                        notify_msg,
                        &shared,
                        UpdateState::Error("Update check failed (offline?)".into()),
                    );
                }
                return;
            }
        };

        let Ok(val) = serde_json::from_str::<serde_json::Value>(&body) else {
            return;
        };
        let tag = val
            .get("tag_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if tag.is_empty() {
            return;
        }

        if !is_newer_version(&tag, CURRENT_VERSION) {
            if manual {
                set_and_notify(hwnd_raw, notify_msg, &shared, UpdateState::UpToDate);
            }
            return;
        }

        // Find the direct Windows executable asset uploaded by GitHub Actions
        let exe_url = val
            .get("assets")
            .and_then(|v| v.as_array())
            .and_then(|assets| {
                assets.iter().find_map(|a| {
                    let name = a.get("name")?.as_str()?;
                    if name.eq_ignore_ascii_case("litebrowser-rs.exe")
                        || name.to_lowercase().ends_with(".exe")
                    {
                        a.get("browser_download_url")
                            .and_then(|u| u.as_str())
                            .map(|s| s.to_string())
                    } else {
                        None
                    }
                })
            });

        let Some(download_url) = exe_url else {
            if manual {
                set_and_notify(
                    hwnd_raw,
                    notify_msg,
                    &shared,
                    UpdateState::Error("Release asset still building on GitHub".into()),
                );
            }
            return;
        };

        let notes = val
            .get("body")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();

        set_and_notify(
            hwnd_raw,
            notify_msg,
            &shared,
            UpdateState::Available(UpdateInfo {
                version: tag,
                download_url,
                notes,
            }),
        );
    });
}

/// Downloads the new executable, verifies its PE header, atomically swaps the running binary
/// via Windows rename (`cur -> .old`, `.new -> cur`), and notifies the UI thread to relaunch.
pub fn spawn_update_download_and_apply(
    hwnd_raw: isize,
    notify_msg: u32,
    shared: Arc<Mutex<UpdateState>>,
    info: UpdateInfo,
) {
    std::thread::spawn(move || {
        set_and_notify(
            hwnd_raw,
            notify_msg,
            &shared,
            UpdateState::Downloading {
                version: info.version.clone(),
                percent: 0,
            },
        );

        let Ok(cur_exe) = std::env::current_exe() else {
            set_and_notify(
                hwnd_raw,
                notify_msg,
                &shared,
                UpdateState::Error("Cannot locate current executable".into()),
            );
            return;
        };
        let new_exe = append_ext(&cur_exe, "new");
        let old_exe = append_ext(&cur_exe, "old");

        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(60))
            .build();
        let ua = format!("LiteBrowserRS/{}", CURRENT_VERSION);
        let resp = match agent.get(&info.download_url).set("User-Agent", &ua).call() {
            Ok(r) => r,
            Err(_) => {
                set_and_notify(
                    hwnd_raw,
                    notify_msg,
                    &shared,
                    UpdateState::Error("Failed to download update".into()),
                );
                return;
            }
        };

        let total_bytes: u64 = resp
            .header("Content-Length")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);

        let mut file = match File::create(&new_exe) {
            Ok(f) => f,
            Err(_) => {
                set_and_notify(
                    hwnd_raw,
                    notify_msg,
                    &shared,
                    UpdateState::Error("Folder is read-only — cannot write update".into()),
                );
                return;
            }
        };

        let mut reader = resp.into_reader();
        let mut buf = [0u8; 65536];
        let mut received: u64 = 0;
        let mut last_pct: u8 = 0;
        let mut magic = [0u8; 2];
        let mut magic_len = 0usize;

        loop {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if magic_len < 2 {
                        let take = (2 - magic_len).min(n);
                        magic[magic_len..magic_len + take].copy_from_slice(&buf[..take]);
                        magic_len += take;
                    }
                    if file.write_all(&buf[..n]).is_err() {
                        drop(file);
                        let _ = fs::remove_file(&new_exe);
                        set_and_notify(
                            hwnd_raw,
                            notify_msg,
                            &shared,
                            UpdateState::Error("Disk write failed during update".into()),
                        );
                        return;
                    }
                    received += n as u64;
                    if total_bytes > 0 {
                        let pct = ((received * 100) / total_bytes).min(99) as u8;
                        if pct >= last_pct.saturating_add(5) {
                            last_pct = pct;
                            set_and_notify(
                                hwnd_raw,
                                notify_msg,
                                &shared,
                                UpdateState::Downloading {
                                    version: info.version.clone(),
                                    percent: pct,
                                },
                            );
                        }
                    }
                }
                Err(_) => {
                    drop(file);
                    let _ = fs::remove_file(&new_exe);
                    set_and_notify(
                        hwnd_raw,
                        notify_msg,
                        &shared,
                        UpdateState::Error("Download interrupted".into()),
                    );
                    return;
                }
            }
        }
        let _ = file.flush();
        drop(file);

        // Sanity check: must be a valid Windows PE binary (`MZ`) and > 1 MB
        if magic != *b"MZ" || received < 1_000_000 {
            let _ = fs::remove_file(&new_exe);
            set_and_notify(
                hwnd_raw,
                notify_msg,
                &shared,
                UpdateState::Error("Downloaded file failed validation".into()),
            );
            return;
        }

        // Atomic Windows swap: Windows lets us rename a running .exe to .old
        let _ = fs::remove_file(&old_exe);
        if fs::rename(&cur_exe, &old_exe).is_err() {
            let _ = fs::remove_file(&new_exe);
            set_and_notify(
                hwnd_raw,
                notify_msg,
                &shared,
                UpdateState::Error("Could not swap executable (permission denied)".into()),
            );
            return;
        }
        if fs::rename(&new_exe, &cur_exe).is_err() {
            // Roll back immediately so the user is never left without an exe
            let _ = fs::rename(&old_exe, &cur_exe);
            let _ = fs::remove_file(&new_exe);
            set_and_notify(
                hwnd_raw,
                notify_msg,
                &shared,
                UpdateState::Error("Could not place updated executable".into()),
            );
            return;
        }

        set_and_notify(hwnd_raw, notify_msg, &shared, UpdateState::ReadyToRestart);
    });
}

fn set_and_notify(
    hwnd_raw: isize,
    notify_msg: u32,
    shared: &Arc<Mutex<UpdateState>>,
    state: UpdateState,
) {
    if let Ok(mut g) = shared.lock() {
        *g = state;
    }
    unsafe {
        let _ = PostMessageW(HWND(hwnd_raw as _), notify_msg, WPARAM(0), LPARAM(0));
    }
}
