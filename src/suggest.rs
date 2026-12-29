use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

#[derive(Debug, Clone, Default)]
pub struct RemoteSuggestResult {
    pub seq: u64,
    pub engine_name: String,
    pub suggestions: Vec<String>,
}

/// Fetches real-time autocomplete suggestions from the user's selected search engine
/// in a short-lived background thread (with atomic sequence gating so stale keystrokes
/// are discarded and zero UI-thread lag is ever introduced).
pub fn spawn_search_suggest(
    hwnd_raw: isize,
    notify_msg: u32,
    seq: u64,
    latest_seq: Arc<AtomicU64>,
    shared_out: Arc<Mutex<RemoteSuggestResult>>,
    query: String,
    engine_name: String,
) {
    std::thread::spawn(move || {
        // Brief debounce so fast typing doesn't fire a request on every single character
        std::thread::sleep(Duration::from_millis(130));
        if latest_seq.load(Ordering::Relaxed) != seq {
            return;
        }

        let suggestions = fetch_suggestions(&query, &engine_name);
        if latest_seq.load(Ordering::Relaxed) != seq || suggestions.is_empty() {
            return;
        }

        if let Ok(mut guard) = shared_out.lock() {
            *guard = RemoteSuggestResult {
                seq,
                engine_name,
                suggestions,
            };
        }
        unsafe {
            let _ = PostMessageW(
                HWND(hwnd_raw as _),
                notify_msg,
                WPARAM(seq as usize),
                LPARAM(0),
            );
        }
    });
}

fn fetch_suggestions(query: &str, engine_name: &str) -> Vec<String> {
    let encoded = percent_encode(query);
    let eng_low = engine_name.to_lowercase();

    let url = if eng_low.contains("youtube") {
        format!(
            "https://suggestqueries.google.com/complete/search?client=firefox&ds=yt&q={}",
            encoded
        )
    } else if eng_low.contains("google") {
        format!(
            "https://suggestqueries.google.com/complete/search?client=firefox&q={}",
            encoded
        )
    } else if eng_low.contains("brave") {
        format!("https://search.brave.com/api/suggest?q={}", encoded)
    } else if eng_low.contains("wiki") {
        format!(
            "https://en.wikipedia.org/w/api.php?action=opensearch&limit=6&search={}",
            encoded
        )
    } else {
        // DuckDuckGo, Startpage, or custom engines -> privacy-friendly DDG OpenSearch list
        format!("https://duckduckgo.com/ac/?q={}&type=list", encoded)
    };

    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(3))
        .build();
    let Ok(resp) = agent
        .get(&url)
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .call()
    else {
        return Vec::new();
    };
    let Ok(body) = resp.into_string() else {
        return Vec::new();
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&body) else {
        return Vec::new();
    };

    // Standard OpenSearch suggest format: ["query", ["sugg1", "sugg2", ...]]
    let mut out = Vec::new();
    if let Some(arr) = val.as_array().and_then(|a| a.get(1)).and_then(|v| v.as_array()) {
        for item in arr.iter().take(6) {
            if let Some(s) = item.as_str() {
                let t = s.trim();
                if !t.is_empty() && !t.eq_ignore_ascii_case(query.trim()) {
                    out.push(t.to_string());
                }
            }
        }
    }
    out
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}
