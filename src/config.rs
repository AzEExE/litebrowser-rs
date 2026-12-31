use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchEngine {
    pub name: String,
    pub short_label: String,
    pub url_template: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopSite {
    pub title: String,
    pub url: String,
    pub visits: u64,
    pub pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedPassword {
    pub name: String,
    pub url: String,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionTab {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadRecord {
    pub id: u64,
    pub filename: String,
    pub path: String,
    pub url: String,
    pub total_bytes: u64,
    pub received_bytes: u64,
    pub state: String, // "downloading" | "completed" | "interrupted"
    pub timestamp: u64,
}

fn default_home_url() -> String {
    "lite://newtab".to_string()
}

fn default_top_sites() -> Vec<TopSite> {
    vec![
        TopSite {
            title: "Google".into(),
            url: "https://www.google.com".into(),
            visits: 1,
            pinned: true,
        },
        TopSite {
            title: "YouTube".into(),
            url: "https://www.youtube.com".into(),
            visits: 1,
            pinned: true,
        },
        TopSite {
            title: "GitHub".into(),
            url: "https://github.com".into(),
            visits: 1,
            pinned: true,
        },
        TopSite {
            title: "DuckDuckGo".into(),
            url: "https://duckduckgo.com".into(),
            visits: 1,
            pinned: true,
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default = "default_home_url")]
    pub home_url: String,
    #[serde(default)]
    pub selected_search_engine: usize,
    #[serde(default)]
    pub search_engines: Vec<SearchEngine>,
    #[serde(default = "default_true")]
    pub dark_mode_default_on: bool,
    #[serde(default)]
    pub dark_mode_disabled_domains: HashSet<String>,
    #[serde(default = "default_true")]
    pub adblock_enabled: bool,
    #[serde(default)]
    pub adblock_disabled_domains: HashSet<String>,
    #[serde(default)]
    pub adblock_total_blocked: u64,
    #[serde(default = "default_soft_sleep")]
    pub soft_sleep_secs: u64,
    #[serde(default = "default_hard_discard")]
    pub hard_discard_secs: u64,
    #[serde(default)]
    pub show_bookmarks_bar: bool,
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
    #[serde(default)]
    pub downloads: Vec<DownloadRecord>,
    #[serde(default = "default_top_sites")]
    pub top_sites: Vec<TopSite>,
    /// Legacy field only used to migrate plaintext passwords into DPAPI `vault.bin` on first load.
    #[serde(default, skip_serializing)]
    pub saved_passwords: Vec<SavedPassword>,
    #[serde(default = "default_true")]
    pub restore_session: bool,
    #[serde(default)]
    pub session_tabs: Vec<SessionTab>,
    #[serde(default)]
    pub session_active_tab: usize,
    #[serde(default)]
    pub low_ram_mode: bool,
    #[serde(default = "default_ram_ceiling")]
    pub ram_ceiling_mb: u64,
    #[serde(default = "default_true")]
    pub https_only_mode: bool,
    #[serde(default = "default_true")]
    pub malware_protection: bool,
    #[serde(default = "default_true")]
    pub strip_tracking_params: bool,
    #[serde(default = "default_true")]
    pub auto_pip_on_tab_switch: bool,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub vertical_tabs: bool,
    #[serde(default = "default_sidebar_w")]
    pub vertical_sidebar_width: i32,
    #[serde(default)]
    pub suppress_vertical_tabs_suggestion: bool,
    #[serde(default)]
    pub last_anim_boot_time: u64,
    #[serde(default)]
    pub window_maximized: bool,
    #[serde(default = "default_win_pos")]
    pub window_x: i32,
    #[serde(default = "default_win_pos")]
    pub window_y: i32,
    #[serde(default = "default_win_w")]
    pub window_w: i32,
    #[serde(default = "default_win_h")]
    pub window_h: i32,
    #[serde(default)]
    pub site_permissions: HashMap<String, bool>,
}

fn default_win_pos() -> i32 {
    i32::MIN
}

fn default_win_w() -> i32 {
    1280
}

fn default_win_h() -> i32 {
    820
}

fn default_sidebar_w() -> i32 {
    236
}

fn default_ram_ceiling() -> u64 {
    400
}

fn default_true() -> bool {
    true
}

fn default_soft_sleep() -> u64 {
    300
}

fn default_hard_discard() -> u64 {
    1200
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            home_url: default_home_url(),
            selected_search_engine: 0,
            search_engines: vec![
                SearchEngine {
                    name: "DuckDuckGo".into(),
                    short_label: "DDG".into(),
                    url_template: "https://duckduckgo.com/?q={query}".into(),
                },
                SearchEngine {
                    name: "Google".into(),
                    short_label: "G".into(),
                    url_template: "https://www.google.com/search?q={query}".into(),
                },
                SearchEngine {
                    name: "Brave Search".into(),
                    short_label: "Brave".into(),
                    url_template: "https://search.brave.com/search?q={query}".into(),
                },
                SearchEngine {
                    name: "Startpage".into(),
                    short_label: "SP".into(),
                    url_template: "https://www.startpage.com/do/search?q={query}".into(),
                },
                SearchEngine {
                    name: "Wikipedia".into(),
                    short_label: "Wiki".into(),
                    url_template: "https://en.wikipedia.org/w/index.php?search={query}".into(),
                },
                SearchEngine {
                    name: "YouTube".into(),
                    short_label: "YT".into(),
                    url_template: "https://www.youtube.com/results?search_query={query}".into(),
                },
            ],
            dark_mode_default_on: true,
            dark_mode_disabled_domains: HashSet::new(),
            adblock_enabled: true,
            adblock_disabled_domains: HashSet::new(),
            adblock_total_blocked: 0,
            soft_sleep_secs: 300,
            hard_discard_secs: 1200,
            show_bookmarks_bar: false,
            bookmarks: vec![
                Bookmark {
                    title: "DuckDuckGo".into(),
                    url: "https://duckduckgo.com".into(),
                },
                Bookmark {
                    title: "GitHub".into(),
                    url: "https://github.com".into(),
                },
                Bookmark {
                    title: "YouTube".into(),
                    url: "https://www.youtube.com".into(),
                },
            ],
            history: Vec::new(),
            downloads: Vec::new(),
            top_sites: default_top_sites(),
            saved_passwords: Vec::new(),
            restore_session: true,
            session_tabs: Vec::new(),
            session_active_tab: 0,
            low_ram_mode: false,
            ram_ceiling_mb: 400,
            https_only_mode: true,
            malware_protection: true,
            strip_tracking_params: true,
            auto_pip_on_tab_switch: true,
            auto_check_updates: true,
            vertical_tabs: false,
            vertical_sidebar_width: default_sidebar_w(),
            suppress_vertical_tabs_suggestion: false,
            last_anim_boot_time: 0,
            window_maximized: false,
            window_x: default_win_pos(),
            window_y: default_win_pos(),
            window_w: default_win_w(),
            window_h: default_win_h(),
            site_permissions: HashMap::new(),
        }
    }
}

impl AppConfig {
    pub fn data_dir() -> PathBuf {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let dir = base.join("LiteBrowserRS");
        let _ = fs::create_dir_all(&dir);
        dir
    }

    pub fn config_path() -> PathBuf {
        Self::data_dir().join("config.json")
    }

    pub fn filters_dir() -> PathBuf {
        let dir = Self::data_dir().join("filters");
        let _ = fs::create_dir_all(&dir);
        dir
    }

    pub fn webview_user_data_dir() -> PathBuf {
        let dir = Self::data_dir().join("webview2_profile");
        let _ = fs::create_dir_all(&dir);
        dir
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
                if cfg.search_engines.is_empty() {
                    cfg.search_engines = Self::default().search_engines;
                }
                if cfg.selected_search_engine >= cfg.search_engines.len() {
                    cfg.selected_search_engine = 0;
                }
                if cfg.home_url == "https://duckduckgo.com" || cfg.home_url.is_empty() {
                    cfg.home_url = default_home_url();
                }
                // Deduplicate any stacked history entries from earlier builds
                let mut seen = HashSet::new();
                cfg.history.retain(|h| seen.insert(normalize_url_key(&h.url)));
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn current_search_engine(&self) -> &SearchEngine {
        self.search_engines
            .get(self.selected_search_engine)
            .unwrap_or(&self.search_engines[0])
    }

    pub fn is_dark_mode_enabled_for_domain(&self, domain: &str) -> bool {
        if domain.is_empty() {
            return self.dark_mode_default_on;
        }
        let disabled = self.dark_mode_disabled_domains.contains(domain);
        if self.dark_mode_default_on {
            !disabled
        } else {
            disabled
        }
    }

    pub fn toggle_dark_mode_for_domain(&mut self, domain: &str) -> bool {
        if domain.is_empty() {
            return self.dark_mode_default_on;
        }
        if self.dark_mode_disabled_domains.contains(domain) {
            self.dark_mode_disabled_domains.remove(domain);
        } else {
            self.dark_mode_disabled_domains.insert(domain.to_string());
        }
        self.save();
        self.is_dark_mode_enabled_for_domain(domain)
    }

    pub fn is_adblock_enabled_for_domain(&self, domain: &str) -> bool {
        if !self.adblock_enabled {
            return false;
        }
        if domain.is_empty() {
            return true;
        }
        !self.adblock_disabled_domains.contains(domain)
    }

    pub fn toggle_adblock_for_domain(&mut self, domain: &str) -> bool {
        if domain.is_empty() {
            self.adblock_enabled = !self.adblock_enabled;
            self.save();
            return self.adblock_enabled;
        }
        if !self.adblock_enabled {
            self.adblock_enabled = true;
            self.adblock_disabled_domains.remove(domain);
        } else if self.adblock_disabled_domains.contains(domain) {
            self.adblock_disabled_domains.remove(domain);
        } else {
            self.adblock_disabled_domains.insert(domain.to_string());
        }
        self.save();
        self.is_adblock_enabled_for_domain(domain)
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.bookmarks.iter().any(|b| b.url == url)
    }

    pub fn toggle_bookmark(&mut self, title: &str, url: &str) -> bool {
        if url.starts_with("lite://") {
            return false;
        }
        if let Some(pos) = self.bookmarks.iter().position(|b| b.url == url) {
            self.bookmarks.remove(pos);
            self.save();
            false
        } else {
            self.bookmarks.push(Bookmark {
                title: if title.is_empty() {
                    url.to_string()
                } else {
                    title.to_string()
                },
                url: url.to_string(),
            });
            self.save();
            true
        }
    }

    pub fn record_history(&mut self, title: &str, url: &str) {
        if url.is_empty()
            || url.starts_with("about:")
            || url.starts_with("data:")
            || url.starts_with("lite://")
        {
            return;
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        // Update most-visited sites by origin
        if let Ok(parsed) = url::Url::parse(url) {
            if let Some(host) = parsed.host_str() {
                let origin = format!("{}://{}", parsed.scheme(), host);
                let clean_title = if title.is_empty() {
                    host.trim_start_matches("www.").to_string()
                } else {
                    title.to_string()
                };
                if let Some(site) = self.top_sites.iter_mut().find(|s| {
                    extract_domain(&s.url) == host.to_lowercase()
                }) {
                    site.visits += 1;
                    if !site.pinned && !title.is_empty() {
                        site.title = clean_title;
                    }
                } else {
                    self.top_sites.push(TopSite {
                        title: clean_title,
                        url: origin,
                        visits: 1,
                        pinned: false,
                    });
                }
                self.sort_top_sites();
            }
        }

        // Deduplicate against the entire history list (ignoring trailing slash)
        // so pasting/visiting the same URL repeatedly moves it to the top instead of stacking.
        let key = normalize_url_key(url);
        let prev_title = self
            .history
            .iter()
            .find(|h| normalize_url_key(&h.url) == key)
            .map(|h| h.title.clone());
        self.history.retain(|h| normalize_url_key(&h.url) != key);

        let final_title = if !title.is_empty() {
            title.to_string()
        } else {
            prev_title.unwrap_or_else(|| url.to_string())
        };
        self.history.insert(
            0,
            HistoryEntry {
                title: final_title,
                url: url.to_string(),
                timestamp: now,
            },
        );
        if self.history.len() > 250 {
            self.history.truncate(250);
        }
        self.save();
    }

    pub fn sort_top_sites(&mut self) {
        self.top_sites
            .sort_by(|a, b| b.pinned.cmp(&a.pinned).then_with(|| b.visits.cmp(&a.visits)));
        if self.top_sites.len() > 24 {
            self.top_sites.truncate(24);
        }
    }

    pub fn pin_site(&mut self, title: &str, raw_url: &str) {
        let url = if raw_url.starts_with("http://") || raw_url.starts_with("https://") {
            raw_url.to_string()
        } else {
            format!("https://{}", raw_url.trim())
        };
        let label = if title.trim().is_empty() {
            extract_domain(&url)
        } else {
            title.trim().to_string()
        };
        if let Some(existing) = self.top_sites.iter_mut().find(|s| s.url == url) {
            existing.pinned = true;
            existing.title = label;
        } else {
            self.top_sites.insert(
                0,
                TopSite {
                    title: label,
                    url,
                    visits: 1,
                    pinned: true,
                },
            );
        }
        self.sort_top_sites();
        self.save();
    }

    pub fn remove_top_site(&mut self, url: &str) {
        self.top_sites.retain(|s| s.url != url);
        self.save();
    }

    pub fn merge_bookmarks(&mut self, incoming: Vec<Bookmark>) -> usize {
        let mut added = 0;
        for b in incoming {
            if !self.bookmarks.iter().any(|x| x.url == b.url) {
                self.bookmarks.push(b);
                added += 1;
            }
        }
        if added > 0 {
            self.save();
        }
        added
    }

    pub fn merge_history(&mut self, incoming: Vec<HistoryEntry>) -> usize {
        let mut added = 0;
        for h in incoming {
            if !self.history.iter().any(|x| x.url == h.url) {
                self.history.push(h);
                added += 1;
            }
        }
        if added > 0 {
            self.history.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
            if self.history.len() > 400 {
                self.history.truncate(400);
            }
            self.save();
        }
        added
    }

    pub fn add_search_engine(&mut self, name: &str, short_label: &str, template: &str) {
        let name = name.trim();
        let template = template.trim();
        if name.is_empty() || !template.contains("{query}") {
            return;
        }
        let short = if short_label.trim().is_empty() {
            name.chars().take(4).collect::<String>()
        } else {
            short_label.trim().to_string()
        };
        self.search_engines.push(SearchEngine {
            name: name.to_string(),
            short_label: short,
            url_template: template.to_string(),
        });
        self.selected_search_engine = self.search_engines.len() - 1;
        self.save();
    }

    pub fn resolve_omnibox_input(&self, input: &str) -> String {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return self.home_url.clone();
        }
        if trimmed.starts_with("http://")
            || trimmed.starts_with("https://")
            || trimmed.starts_with("file://")
            || trimmed.starts_with("about:")
            || trimmed.starts_with("edge://")
            || trimmed.starts_with("lite://")
        {
            return trimmed.to_string();
        }
        // Built-in !bang shortcuts (zero overhead)
        if trimmed.starts_with('!') {
            if let Some((bang, rest)) = trimmed.split_once(' ') {
                let q = urlencoding_simple(rest.trim());
                let tpl = match bang.to_lowercase().as_str() {
                    "!g" => Some("https://www.google.com/search?q={query}"),
                    "!yt" => Some("https://www.youtube.com/results?search_query={query}"),
                    "!gh" => Some("https://github.com/search?q={query}"),
                    "!w" => Some("https://en.wikipedia.org/w/index.php?search={query}"),
                    "!ddg" => Some("https://duckduckgo.com/?q={query}"),
                    "!b" => Some("https://search.brave.com/search?q={query}"),
                    "!sp" => Some("https://www.startpage.com/do/search?q={query}"),
                    "!r" => Some("https://www.reddit.com/search/?q={query}"),
                    _ => None,
                };
                if let Some(t) = tpl {
                    return t.replace("{query}", &q);
                }
            }
        }
        let looks_like_url = !trimmed.contains(' ')
            && (trimmed.starts_with("localhost")
                || trimmed.contains('.')
                || trimmed.starts_with("127.0.0.1"));
        if looks_like_url {
            return format!("https://{}", trimmed);
        }

        let encoded = urlencoding_simple(trimmed);
        self.current_search_engine()
            .url_template
            .replace("{query}", &encoded)
    }
}

pub fn normalize_url_key(raw_url: &str) -> String {
    raw_url.trim().trim_end_matches('/').to_lowercase()
}

pub fn extract_domain(raw_url: &str) -> String {
    url::Url::parse(raw_url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_lowercase()))
        .unwrap_or_default()
}

const TRACKING_PARAMS: &[&str] = &[
    "utm_source",
    "utm_medium",
    "utm_campaign",
    "utm_term",
    "utm_content",
    "utm_id",
    "fbclid",
    "gclid",
    "dclid",
    "yclid",
    "msclkid",
    "mc_cid",
    "mc_eid",
    "igshid",
    "si",
    "ref_src",
    "ref_url",
];

/// Strips common cross-site tracking query parameters cleanly without breaking URLs.
pub fn strip_tracking_parameters(raw_url: &str) -> Option<String> {
    let mut parsed = url::Url::parse(raw_url).ok()?;
    if parsed.query().is_none() {
        return None;
    }
    let orig_pairs: Vec<(String, String)> = parsed
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    let kept: Vec<(String, String)> = orig_pairs
        .iter()
        .filter(|(k, _)| {
            let kl = k.to_lowercase();
            !TRACKING_PARAMS.iter().any(|&tp| tp == kl)
        })
        .cloned()
        .collect();
    if kept.len() == orig_pairs.len() {
        return None;
    }
    if kept.is_empty() {
        parsed.set_query(None);
    } else {
        let mut ser = parsed.query_pairs_mut();
        ser.clear();
        for (k, v) in kept {
            ser.append_pair(&k, &v);
        }
    }
    Some(parsed.to_string())
}

fn urlencoding_simple(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => {
                out.push_str(&format!("%{:02X}", b));
            }
        }
    }
    out
}
