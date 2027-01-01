use crate::config::{extract_domain, AppConfig};
use crate::http;
use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;
use std::cell::RefCell;
use std::fs;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Fast 64-bit FNV-1a hash for compact sorted malware domain storage (~1.2 MB vs ~15 MB HashSet<String>).
#[inline]
fn hash_domain(domain: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in domain.bytes() {
        h ^= b.to_ascii_lowercase() as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub const FILTER_LIST_SOURCES: &[(&str, &str)] = &[
    ("easylist.txt", "https://easylist.to/easylist/easylist.txt"),
    (
        "easyprivacy.txt",
        "https://easylist.to/easylist/easyprivacy.txt",
    ),
    (
        "ublock-filters.txt",
        "https://raw.githubusercontent.com/uBlockOrigin/uAssets/master/filters/filters.txt",
    ),
    (
        "ublock-privacy.txt",
        "https://raw.githubusercontent.com/uBlockOrigin/uAssets/master/filters/privacy.txt",
    ),
    (
        "peter-lowe.txt",
        "https://pgl.yoyo.org/adservers/serverlist.php?hostformat=adblockplus&showintro=0&mimetype=plaintext",
    ),
    (
        "adguard-tracking.txt",
        "https://filters.adtidy.org/extension/ublock/filters/3.txt",
    ),
    (
        "hagezi-light.txt",
        "https://cdn.jsdelivr.net/gh/hagezi/dns-blocklists@latest/adblock/light.txt",
    ),
    (
        "urlhaus-malware.txt",
        "https://malware-filter.gitlab.io/malware-filter/urlhaus-filter-online.txt",
    ),
    (
        "phishing-army.txt",
        "https://phishing.army/download/phishing_army_blocklist_extended.txt",
    ),
];

/// Built-in starter ruleset so ad/tracker blocking works immediately on first launch
/// even while EasyList / EasyPrivacy / uBlock lists download in the background.
const BUILTIN_STARTER_RULES: &str = r#"
||doubleclick.net^
||googlesyndication.com^
||googleadservices.com^
||google-analytics.com^
||googletagmanager.com^
||googletagservices.com^
||adservice.google.com^
||pagead2.googlesyndication.com^
||pagead2.googleadservices.com^
||ads.google.com^
||ads.youtube.com^
||amazon-adsystem.com^
||adnxs.com^
||adsrvr.org^
||advertising.com^
||criteo.com^
||criteo.net^
||outbrain.com^
||taboola.com^
||pubmatic.com^
||rubiconproject.com^
||openx.net^
||casalemedia.com^
||moatads.com^
||scorecardresearch.com^
||quantserve.com^
||hotjar.com^
||hotjar.io^
||fullstory.com^
||mouseflow.com^
||luckyorange.com^
||freshmarketer.com^
||bugsnag.com^
||mixpanel.com^
||segment.io^
||segment.com^
||amplitude.com^
||clarity.ms^
||bat.bing.com^
||connect.facebook.net^
||pixel.facebook.com^
||an.facebook.com^
||analytics.tiktok.com^
||ads.tiktok.com^
||ads-api.tiktok.com^
||ads-twitter.com^
||static.ads-twitter.com^
||analytics.twitter.com^
||ads.pinterest.com^
||log.pinterest.com^
||analytics.pinterest.com^
||events.reddit.com^
||events.redditmedia.com^
||ads.reddit.com^
||ads.linkedin.com^
||analytics.pointdrive.linkedin.com^
||px.ads.linkedin.com^
||ads.yahoo.com^
||analytics.yahoo.com^
||udc.yahoo.com^
||geo.yahoo.com^
||mc.yandex.ru^
||an.yandex.ru^
||adfox.yandex.ru^
||app-measurement.com^
||firebase-settings.crashlytics.com^
||unityads.unity3d.com^
||ad.doubleclick.net^
||stats.g.doubleclick.net^
||pixel.advertising.com^
||tracking.epicgames.com^
||telemetry.mozilla.org^
||sentry.io^
||browser.sentry-cdn.com^
||sentry-cdn.com^
||popads.net^
||popcash.net^
||propellerads.com^
||zedo.com^
||yieldmo.com^
||sharethrough.com^
||33across.com^
||indexww.com^
||media.net^
||revcontent.com^
||mgid.com^
||adcolony.com^
||applovin.com^
||chartboost.com^
||vungle.com^
||inmobi.com^
||mopub.com^
||smartadserver.com^
||bidswitch.net^
||mathtag.com^
||demdex.net^
||omtrdc.net^
||2o7.net^
||krxd.net^
||bluekai.com^
||exelator.com^
||rlcdn.com^
||tapad.com^
||branch.io^
||adjust.com^
||appsflyer.com^
||kochava.com^
||singular.net^
##.adsbygoogle
##ins.adsbygoogle
##[id^="google_ads_iframe"]
##[id^="div-gpt-ad"]
##.ad-container
##.ad-banner
##.ad-slot
##.sponsored-content
##.taboola-widget
##.outbrain-widget
"#;

pub struct AdblockService {
    engine: Engine,
    malware_hashes: Vec<u64>,
    enabled: bool,
    malware_enabled: bool,
    total_blocked: u64,
    updating: Arc<AtomicBool>,
    loaded_rule_count: u64,
}

impl AdblockService {
    pub fn new(
        enabled: bool,
        malware_enabled: bool,
        initial_total_blocked: u64,
    ) -> Rc<RefCell<Self>> {
        let (engine, malware_hashes, rule_count) = Self::build_engine_from_disk();
        Rc::new(RefCell::new(Self {
            engine,
            malware_hashes,
            enabled,
            malware_enabled,
            total_blocked: initial_total_blocked,
            updating: Arc::new(AtomicBool::new(false)),
            loaded_rule_count: rule_count as u64,
        }))
    }

    pub fn set_malware_enabled(&mut self, enabled: bool) {
        self.malware_enabled = enabled;
    }

    pub fn is_malware_or_phishing(&self, url: &str) -> bool {
        if !self.malware_enabled || self.malware_hashes.is_empty() {
            return false;
        }
        let dom = extract_domain(url);
        if dom.is_empty() {
            return false;
        }
        if self.malware_hashes.binary_search(&hash_domain(&dom)).is_ok() {
            return true;
        }
        // Check parent domain suffixes (e.g. sub.evil.com -> evil.com)
        let mut rest = dom.as_str();
        while let Some(dot) = rest.find('.') {
            rest = &rest[dot + 1..];
            if rest.contains('.')
                && self
                    .malware_hashes
                    .binary_search(&hash_domain(rest))
                    .is_ok()
            {
                return true;
            }
        }
        false
    }

    pub fn has_downloaded_lists() -> bool {
        let dir = AppConfig::filters_dir();
        FILTER_LIST_SOURCES.iter().all(|(filename, _)| {
            dir.join(filename)
                .metadata()
                .map(|m| m.len() > 1_000)
                .unwrap_or(false)
        })
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn total_blocked(&self) -> u64 {
        self.total_blocked
    }

    pub fn loaded_rule_count(&self) -> u64 {
        self.loaded_rule_count
    }

    pub fn is_updating(&self) -> bool {
        self.updating.load(Ordering::Relaxed)
    }

    /// Checks whether a network request should be blocked before it leaves WebView2.
    pub fn should_block(&mut self, url: &str, source_url: &str, request_type: &str) -> bool {
        if !self.enabled {
            return false;
        }
        if request_type == "document" {
            return false;
        }
        let Ok(req) = Request::new(url, source_url, request_type, "GET") else {
            return false;
        };
        let res = self.engine.check_network_request(&req);
        let matched = res.filter.is_some() && res.exception.is_none();
        if matched {
            self.total_blocked += 1;
        }
        matched
    }

    /// Generates lightweight JS to inject cosmetic hiding CSS for the given page URL.
    pub fn cosmetic_injection_script(&self, page_url: &str) -> Option<String> {
        if !self.enabled || page_url.is_empty() {
            return None;
        }
        let res = self.engine.url_cosmetic_resources(page_url);
        let selectors: Vec<String> = res.hide_selectors.into_iter().take(400).collect();

        if selectors.is_empty() {
            return None;
        }

        let css = format!(
            "{} {{ display: none !important; visibility: hidden !important; }}",
            selectors.join(", ")
        );
        let json_css = serde_json::to_string(&css).ok()?;

        Some(format!(
            r#"(function() {{
  const id = '__lite_adblock_cosmetic';
  let el = document.getElementById(id);
  if (!el) {{
    el = document.createElement('style');
    el.id = id;
    (document.head || document.documentElement).appendChild(el);
  }}
  el.textContent = {json_css};
}})();"#,
        ))
    }

    /// Reloads the adblock-rust Engine and compact hashed malware list from disk.
    pub fn reload_from_disk(&mut self) {
        let (new_engine, new_malware, count) = Self::build_engine_from_disk();
        self.engine = new_engine;
        self.malware_hashes = new_malware;
        self.loaded_rule_count = count as u64;
    }

    /// Downloads EasyList, EasyPrivacy, uBlock filters, and Peter Lowe's list in the background.
    pub fn spawn_update_lists(&self, on_done: impl FnOnce(Result<usize, String>) + Send + 'static) {
        if self.updating.swap(true, Ordering::SeqCst) {
            return;
        }
        let flag = Arc::clone(&self.updating);
        std::thread::spawn(move || {
            let outcome = Self::download_all_lists();
            flag.store(false, Ordering::SeqCst);
            on_done(outcome);
        });
    }

    fn download_all_lists() -> Result<usize, String> {
        let dir = AppConfig::filters_dir();
        let mut ok_count = 0usize;

        for (filename, url) in FILTER_LIST_SOURCES {
            if let Ok(body) = http::get_text(url, "LiteBrowserRS", None, 25_000) {
                if body.len() > 1000 {
                    let path = dir.join(filename);
                    if fs::write(&path, body).is_ok() {
                        ok_count += 1;
                    }
                }
            }
        }

        if ok_count == 0 {
            Err("Could not download filter lists (check internet connection).".to_string())
        } else {
            Ok(ok_count)
        }
    }

    fn build_engine_from_disk() -> (Engine, Vec<u64>, usize) {
        let mut filter_set = FilterSet::new(false);
        let mut malware_hashes: Vec<u64> = Vec::new();
        let opts = ParseOptions::default();
        let mut rule_count = 0usize;

        rule_count += BUILTIN_STARTER_RULES.lines().count();
        filter_set.add_filter_list(BUILTIN_STARTER_RULES.to_string(), opts);

        let dir = AppConfig::filters_dir();
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("txt") {
                    let fname = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_lowercase();
                    if let Ok(content) = fs::read_to_string(&path) {
                        if fname.contains("malware") || fname.contains("phishing") {
                            let mut url_path_rules = String::new();
                            for line in content.lines() {
                                let t = line.trim();
                                if t.is_empty()
                                    || t.starts_with('!')
                                    || t.starts_with('#')
                                    || t.starts_with("@@")
                                {
                                    continue;
                                }
                                // Strip Adblock rule wrappers (`||...^$options`)
                                let without_opts = t.split('$').next().unwrap_or(t).trim();
                                let bare = without_opts
                                    .trim_start_matches("||")
                                    .trim_end_matches('^');

                                // CRITICAL: Never strip paths (`/foo/bar.exe`) down to the bare
                                // domain! URLHaus lists specific malicious file URLs hosted on
                                // shared platforms like github.com or drive.google.com — stripping
                                // the path would falsely block the entire platform.
                                // Route path/query rules to adblock-rust (exact URL matching),
                                // and only add pure whole-domain entries to `malware_hashes`.
                                if bare.contains('/') || bare.contains('?') || bare.contains(':') {
                                    url_path_rules.push_str(t);
                                    url_path_rules.push('\n');
                                    rule_count += 1;
                                    continue;
                                }
                                let is_valid_host = bare.contains('.')
                                    && bare.len() < 120
                                    && bare.bytes().all(|b| {
                                        b.is_ascii_alphanumeric() || b == b'.' || b == b'-'
                                    });
                                if is_valid_host {
                                    malware_hashes.push(hash_domain(bare));
                                }
                            }
                            if !url_path_rules.is_empty() {
                                filter_set.add_filter_list(url_path_rules, opts);
                            }
                        } else {
                            rule_count += content.lines().count();
                            filter_set.add_filter_list(content, opts);
                        }
                    }
                }
            }
        }

        malware_hashes.sort_unstable();
        malware_hashes.dedup();
        malware_hashes.shrink_to_fit();
        rule_count += malware_hashes.len();

        let engine = Engine::new_with_filter_set(filter_set);
        (engine, malware_hashes, rule_count)
    }
}
