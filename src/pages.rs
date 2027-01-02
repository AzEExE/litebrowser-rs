use crate::config::{extract_domain, AppConfig};
use crate::importer::detect_installed_browsers;
use crate::vault::PasswordVault;

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn render_newtab_html(cfg: &AppConfig, total_blocked: u64, animate_logo: bool) -> String {
    let engine_name = escape_html(&cfg.current_search_engine().name);
    let logo_class = if animate_logo { "logo-wrap boot-anim" } else { "logo-wrap" };
    let mut cards = String::new();

    for site in cfg.top_sites.iter().take(12) {
        let domain = extract_domain(&site.url);
        let initial = site
            .title
            .chars()
            .next()
            .or_else(|| domain.chars().next())
            .unwrap_or('W')
            .to_uppercase()
            .to_string();
        let title = escape_html(&site.title);
        let url_attr = escape_html(&site.url);
        let domain_esc = escape_html(&domain);
        let pin_badge = if site.pinned {
            "<span class=\"pin\" title=\"Pinned\">•</span>"
        } else {
            ""
        };
        cards.push_str(&format!(
            r#"<div class="tile" onclick="openUrl('{url_attr}')">
                <button class="rm" title="Remove" onclick="event.stopPropagation(); removeSite('{url_attr}')">&times;</button>
                <div class="badge">{initial}</div>
                <div class="label">{pin_badge}{title}</div>
                <div class="host">{domain_esc}</div>
            </div>"#
        ));
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>New Tab</title>
<style>
  :root {{ color-scheme: dark; }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    background: #101016;
    color: #ececf4;
    font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
    min-height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 32px 24px;
  }}
  .wrap {{ width: 100%; max-width: 720px; }}
  .logo-wrap {{
    display: flex;
    justify-content: center;
    margin-bottom: 24px;
  }}
  .logo-svg {{
    width: 76px;
    height: 76px;
    overflow: visible;
    filter: drop-shadow(0 8px 22px rgba(0,0,0,0.45));
  }}
  .logo-wrap.boot-anim .logo-tile {{
    transform-origin: 50px 50px;
    animation: tileShake 1.15s cubic-bezier(0.22, 1, 0.36, 1) forwards;
  }}
  .logo-wrap.boot-anim .logo-dot {{
    transform-origin: 60px 40px;
    animation: dotOrbitPark 1.15s cubic-bezier(0.25, 0.9, 0.3, 1) forwards;
  }}
  @keyframes dotOrbitPark {{
    0%   {{ transform: translate(-52px, 34px) scale(0.75); opacity: 0; }}
    12%  {{ transform: translate(-54px, 12px) scale(0.95); opacity: 1; }}
    28%  {{ transform: translate(-44px, -36px) scale(1.0); }}
    46%  {{ transform: translate(6px, -46px) scale(1.04); }}
    62%  {{ transform: translate(34px, -16px) scale(1.02); }}
    74%  {{ transform: translate(-2px, 2px) scale(0.94); }}
    82%  {{ transform: translate(1.5px, -1px) scale(1.03); }}
    90%  {{ transform: translate(-0.6px, 0.4px) scale(0.99); }}
    100% {{ transform: translate(0px, 0px) scale(1); opacity: 1; }}
  }}
  @keyframes tileShake {{
    0%, 71% {{ transform: rotate(0deg) scale(1); }}
    75%     {{ transform: rotate(-4.2deg) scale(1.04); }}
    80%     {{ transform: rotate(3.2deg) scale(0.985); }}
    85%     {{ transform: rotate(-1.8deg) scale(1.01); }}
    91%     {{ transform: rotate(0.9deg) scale(1); }}
    100%    {{ transform: rotate(0deg) scale(1); }}
  }}
  .search-form {{
    display: flex;
    background: #181922;
    border: 1px solid #2c2e3e;
    border-radius: 12px;
    padding: 6px 12px;
    margin-bottom: 32px;
    transition: border-color 0.15s;
  }}
  .search-form:focus-within {{ border-color: #684ee0; }}
  .search-form input {{
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: #ececf4;
    font-size: 15px;
    padding: 8px 6px;
  }}
  .search-form button {{
    background: #252736;
    color: #cfd1e0;
    border: none;
    border-radius: 8px;
    padding: 0 14px;
    font-size: 13px;
    cursor: pointer;
  }}
  .search-form button:hover {{ background: #313448; }}
  .grid {{
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(126px, 1fr));
    gap: 12px;
  }}
  .tile {{
    position: relative;
    background: #171821;
    border: 1px solid #262836;
    border-radius: 12px;
    padding: 16px 12px 14px;
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    cursor: pointer;
    transition: background 0.12s, border-color 0.12s, transform 0.12s;
  }}
  .tile:hover {{
    background: #1f212d;
    border-color: #3a3d52;
    transform: translateY(-1px);
  }}
  .tile .rm {{
    position: absolute;
    top: 6px;
    right: 6px;
    width: 20px;
    height: 20px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: #8c8fa6;
    font-size: 14px;
    line-height: 1;
    cursor: pointer;
    opacity: 0;
  }}
  .tile:hover .rm {{ opacity: 1; }}
  .tile .rm:hover {{ background: #2e3042; color: #fff; }}
  .badge {{
    width: 40px;
    height: 40px;
    border-radius: 10px;
    background: #242636;
    color: #dcddef;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 17px;
    font-weight: 600;
    margin-bottom: 10px;
  }}
  .label {{
    font-size: 13px;
    font-weight: 500;
    color: #e6e7f0;
    max-width: 100%;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .pin {{ color: #7c62ff; margin-right: 4px; }}
  .host {{
    font-size: 11px;
    color: #84879e;
    margin-top: 2px;
    max-width: 100%;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .add-tile {{ border-style: dashed; color: #9093ab; }}
  .footer {{
    margin-top: 28px;
    display: flex;
    justify-content: space-between;
    font-size: 12px;
    color: #7d8096;
  }}
  .footer a {{ color: #9c9fb8; text-decoration: none; cursor: pointer; }}
  .footer a:hover {{ color: #fff; }}
  .modal-bg {{
    position: fixed; inset: 0; background: rgba(0,0,0,0.55);
    display: none; align-items: center; justify-content: center;
  }}
  .modal-bg.open {{ display: flex; }}
  .modal {{
    background: #181922; border: 1px solid #323548; border-radius: 12px;
    padding: 20px; width: 340px; display: flex; flex-direction: column; gap: 10px;
  }}
  .modal h3 {{ font-size: 15px; margin-bottom: 4px; }}
  .modal input {{
    background: #101118; border: 1px solid #2e3144; border-radius: 8px;
    color: #ececf4; padding: 8px 10px; font-size: 13px; outline: none;
  }}
  .modal .row {{ display: flex; gap: 8px; justify-content: flex-end; margin-top: 6px; }}
  .modal button {{
    border: none; border-radius: 8px; padding: 7px 14px; font-size: 13px; cursor: pointer;
  }}
  .btn-sec {{ background: #262836; color: #d0d2e2; }}
  .btn-pri {{ background: #684ee0; color: #fff; }}
</style>
</head>
<body>
  <div class="wrap">
    <div class="{logo_class}">
      <svg class="logo-svg" viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg" aria-label="LiteBrowser RS">
        <g class="logo-tile">
          <rect x="4" y="4" width="92" height="92" rx="24" fill="#f4f3ee" stroke="#dcdad0" stroke-width="1.5" />
          <path d="M 31 28 V 68 Q 31 73 36 73 H 71" fill="none" stroke="#111111" stroke-width="12" stroke-linecap="round" stroke-linejoin="round" />
          <circle class="logo-dot" cx="60" cy="40" r="15" fill="#fa4616" />
        </g>
      </svg>
    </div>
    <form class="search-form" onsubmit="event.preventDefault(); doSearch();">
      <input id="q" type="text" placeholder="Search with {engine_name} or enter URL..." autofocus />
      <button type="submit">Go</button>
    </form>
    <div class="grid">
      {cards}
      <div class="tile add-tile" onclick="openPinModal()">
        <div class="badge">+</div>
        <div class="label">Pin Site</div>
        <div class="host">Add shortcut</div>
      </div>
    </div>
    <div class="footer">
      <span>{total_blocked} ads &amp; trackers blocked</span>
      <a onclick="openUrl('lite://settings')">Settings</a>
    </div>
  </div>

  <div id="pinModal" class="modal-bg" onclick="if(event.target===this) closePinModal()">
    <div class="modal">
      <h3>Pin Website</h3>
      <input id="pinTitle" placeholder="Name (e.g. Reddit)" />
      <input id="pinUrl" placeholder="URL (e.g. https://reddit.com)" />
      <div class="row">
        <button class="btn-sec" onclick="closePinModal()">Cancel</button>
        <button class="btn-pri" onclick="savePin()">Pin</button>
      </div>
    </div>
  </div>

<script>
  function post(obj) {{
    if (window.chrome && window.chrome.webview) {{
      window.chrome.webview.postMessage(JSON.stringify(obj));
    }}
  }}
  function openUrl(u) {{ post({{ type: 'navigate', value: u }}); }}
  function doSearch() {{
    const v = document.getElementById('q').value.trim();
    if (v) post({{ type: 'navigate', value: v }});
  }}
  function removeSite(u) {{ post({{ type: 'remove_top_site', url: u }}); }}
  function openPinModal() {{
    document.getElementById('pinModal').classList.add('open');
    document.getElementById('pinTitle').focus();
  }}
  function closePinModal() {{
    document.getElementById('pinModal').classList.remove('open');
  }}
  function savePin() {{
    const title = document.getElementById('pinTitle').value.trim();
    const url = document.getElementById('pinUrl').value.trim();
    if (url) {{
      post({{ type: 'pin_site', title, url }});
      closePinModal();
    }}
  }}
</script>
</body>
</html>"##
    )
}

pub fn render_settings_html(
    cfg: &AppConfig,
    rule_count: u64,
    total_blocked: u64,
    vault: &PasswordVault,
) -> String {
    let mut se_options = String::new();
    for (i, se) in cfg.search_engines.iter().enumerate() {
        let sel = if i == cfg.selected_search_engine {
            "selected"
        } else {
            ""
        };
        se_options.push_str(&format!(
            r#"<option value="{i}" {sel}>{} ({})</option>"#,
            escape_html(&se.name),
            escape_html(&se.short_label)
        ));
    }

    let mut dark_ex_html = String::new();
    if cfg.dark_mode_disabled_domains.is_empty() {
        dark_ex_html.push_str("<div class=\"muted\">No per-site exceptions yet.</div>");
    } else {
        let mut sorted: Vec<&String> = cfg.dark_mode_disabled_domains.iter().collect();
        sorted.sort();
        for d in sorted {
            let de = escape_html(d);
            dark_ex_html.push_str(&format!(
                r#"<div class="chip"><span>{de}</span><button onclick="removeDarkException('{de}')">&times;</button></div>"#
            ));
        }
    }

    let home_val = escape_html(&cfg.home_url);
    let soft_mins = (cfg.soft_sleep_secs / 60).max(1);
    let hard_mins = (cfg.hard_discard_secs / 60).max(1);
    let bm_checked = if cfg.show_bookmarks_bar { "checked" } else { "" };
    let dark_checked = if cfg.dark_mode_default_on { "checked" } else { "" };
    let ad_checked = if cfg.adblock_enabled { "checked" } else { "" };
    let restore_checked = if cfg.restore_session { "checked" } else { "" };
    let low_ram_checked = if cfg.low_ram_mode { "checked" } else { "" };
    let ram_ceiling = cfg.ram_ceiling_mb;
    let https_checked = if cfg.https_only_mode { "checked" } else { "" };
    let mal_checked = if cfg.malware_protection { "checked" } else { "" };
    let strip_checked = if cfg.strip_tracking_params { "checked" } else { "" };
    let upd_checked = if cfg.auto_check_updates { "checked" } else { "" };
    let app_ver = crate::updater::CURRENT_VERSION;
    let perm_count = cfg.site_permissions.len();

    let detected = detect_installed_browsers();
    let mut browser_opts = String::new();
    if detected.is_empty() {
        browser_opts.push_str("<option value=\"\">No installed browsers detected</option>");
    } else {
        for b in &detected {
            browser_opts.push_str(&format!(
                r#"<option value="{}">{}</option>"#,
                escape_html(&b.id),
                escape_html(&b.name)
            ));
        }
    }

    let pw_count = vault.entries.len();

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Settings</title>
<style>
  :root {{ color-scheme: dark; }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    background: #101016;
    color: #ececf4;
    font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
    padding: 36px 24px 64px;
    display: flex;
    justify-content: center;
  }}
  .wrap {{ width: 100%; max-width: 720px; display: flex; flex-direction: column; gap: 20px; }}
  h1 {{ font-size: 22px; font-weight: 600; margin-bottom: 4px; }}
  .sub {{ font-size: 13px; color: #8c8fa6; margin-bottom: 8px; }}
  .card {{
    background: #171821;
    border: 1px solid #262836;
    border-radius: 12px;
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }}
  .card h2 {{ font-size: 15px; font-weight: 600; color: #dfe0ec; }}
  .row {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }}
  .row label {{ font-size: 13px; color: #cfd1e2; }}
  .desc {{ font-size: 12px; color: #82859c; margin-top: 2px; }}
  select, input[type="text"], input[type="number"] {{
    background: #101118;
    border: 1px solid #2e3144;
    border-radius: 8px;
    color: #ececf4;
    padding: 7px 10px;
    font-size: 13px;
    outline: none;
  }}
  input[type="number"] {{ width: 84px; }}
  input[type="checkbox"] {{ width: 16px; height: 16px; accent-color: #684ee0; cursor: pointer; }}
  button {{
    background: #262836;
    color: #ececf4;
    border: 1px solid #35384c;
    border-radius: 8px;
    padding: 7px 14px;
    font-size: 13px;
    cursor: pointer;
  }}
  button:hover {{ background: #313448; }}
  button.primary {{ background: #684ee0; border-color: #684ee0; }}
  button.primary:hover {{ background: #7960ee; }}
  button.danger {{ background: #3b2026; border-color: #612c36; color: #f5b3bc; }}
  .chips {{ display: flex; flex-wrap: wrap; gap: 8px; }}
  .chip {{
    background: #222432; border: 1px solid #323548; border-radius: 8px;
    padding: 4px 8px; font-size: 12px; display: flex; align-items: center; gap: 6px;
  }}
  .chip button {{ border: none; background: transparent; padding: 0 2px; font-size: 14px; color: #9c9fb8; }}
  .muted {{ font-size: 12px; color: #7e8198; }}
  .inline-form {{ display: flex; gap: 8px; flex-wrap: wrap; }}
  .inline-form input {{ flex: 1; min-width: 140px; }}
  textarea {{
    width: 100%;
    min-height: 92px;
    background: #101118;
    border: 1px solid #2e3144;
    border-radius: 8px;
    color: #d8daea;
    padding: 8px 10px;
    font-family: Consolas, "Cascadia Mono", monospace;
    font-size: 12px;
    resize: vertical;
    outline: none;
  }}
  .pw-list {{ display: flex; flex-direction: column; gap: 6px; max-height: 220px; overflow-y: auto; }}
  .pw-row {{
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    background: #12131b; border: 1px solid #252736; border-radius: 8px; padding: 7px 10px;
  }}
  .pw-info {{ display: flex; flex-direction: column; overflow: hidden; }}
  .pw-info strong {{ font-size: 12px; color: #ececf4; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
  .pw-info span {{ font-size: 11px; color: #8c8fa6; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
  .pw-actions {{ display: flex; gap: 5px; flex-shrink: 0; }}
  .pw-actions button {{ padding: 4px 8px; font-size: 11px; }}
</style>
</head>
<body>
  <div class="wrap">
    <div>
      <h1>Settings</h1>
      <div class="sub">LiteBrowser RS — Native Rust + WebView2 + adblock-rust</div>
    </div>

    <div class="card">
      <h2>General &amp; Search</h2>
      <div class="row">
        <div>
          <label>Default Search Engine</label>
          <div class="desc">Used by the address bar and new tab search box</div>
        </div>
        <select id="se" onchange="post({{ type: 'set_search_engine', index: parseInt(this.value, 10) }})">
          {se_options}
        </select>
      </div>
      <div class="inline-form">
        <input id="seName" type="text" placeholder="Custom engine name" />
        <input id="seShort" type="text" placeholder="Short (e.g. Kagi)" style="max-width:110px" />
        <input id="seTpl" type="text" placeholder="https://example.com/?q={{query}}" />
        <button class="primary" onclick="addEngine()">Add</button>
      </div>
      <div class="row">
        <div>
          <label>Start Page URL</label>
          <div class="desc">Use <code>lite://newtab</code> for the built-in pinned sites page</div>
        </div>
        <div style="display:flex;gap:6px">
          <input id="homeUrl" type="text" value="{home_val}" style="width:220px" />
          <button onclick="post({{ type: 'set_home_url', url: document.getElementById('homeUrl').value }})">Save</button>
        </div>
      </div>
      <div class="row">
        <div>
          <label>Show Bookmarks Bar</label>
          <div class="desc">Shortcut: Ctrl+Shift+B &bull; Bangs: <code>!g !yt !gh !w !ddg !b !r</code> &bull; Palette: <code>Ctrl+K</code></div>
        </div>
        <input type="checkbox" {bm_checked} onchange="post({{ type: 'set_bookmarks_bar', enabled: this.checked }})" />
      </div>
      <div class="row">
        <div>
          <label>Lazy Session Restore</label>
          <div class="desc">Reopens previous tabs in discarded (~0 MB) state so only the active tab loads</div>
        </div>
        <input type="checkbox" {restore_checked} onchange="post({{ type: 'set_restore_session', enabled: this.checked }})" />
      </div>
      <div class="row">
        <div>
          <label>Default Browser</label>
          <div class="desc">Registers LiteBrowser RS in Windows Settings &rarr; Default Apps</div>
        </div>
        <button class="primary" onclick="post({{ type: 'register_default_browser' }})">Set as Default Browser</button>
      </div>
      <div class="row">
        <div>
          <label>Automatic Updates (Current: v{app_ver})</label>
          <div class="desc">Checks GitHub Releases silently on startup and prompts before updating</div>
        </div>
        <div style="display:flex;align-items:center;gap:10px">
          <button onclick="post({{ type: 'check_for_updates' }})">Check Now</button>
          <input type="checkbox" {upd_checked} onchange="post({{ type: 'set_auto_updates', enabled: this.checked }})" />
        </div>
      </div>
    </div>

    <div class="card">
      <h2>Dark Mode Overrider</h2>
      <div class="row">
        <div>
          <label>Enable Dark Mode by Default</label>
          <div class="desc">Forces native dark themes and smartly darkens light-only sites</div>
        </div>
        <input type="checkbox" {dark_checked} onchange="post({{ type: 'set_dark_default', enabled: this.checked }})" />
      </div>
      <div>
        <div class="desc" style="margin-bottom:8px">Per-site exceptions:</div>
        <div class="chips">{dark_ex_html}</div>
      </div>
    </div>

    <div class="card">
      <h2>Adblocker (adblock-rust)</h2>
      <div class="row">
        <div>
          <label>Enable Network &amp; Cosmetic Blocking</label>
          <div class="desc">{rule_count} filter rules loaded &bull; {total_blocked} total requests blocked</div>
        </div>
        <input type="checkbox" {ad_checked} onchange="post({{ type: 'set_adblock', enabled: this.checked }})" />
      </div>
      <div class="row">
        <div class="desc">Lists: EasyList, EasyPrivacy, uBlock Filters, uBlock Privacy, Peter Lowe, URLHaus Malware, Phishing Army</div>
        <button class="primary" onclick="post({{ type: 'update_adblock' }})">Update Filter Lists</button>
      </div>
    </div>

    <div class="card">
      <h2>Security &amp; Privacy Hardening (0 MB Extra RAM)</h2>
      <div class="row">
        <div>
          <label>HTTPS-Only Mode</label>
          <div class="desc">Automatically upgrades insecure http:// links to encrypted https://</div>
        </div>
        <input type="checkbox" {https_checked} onchange="post({{ type: 'set_https_only', enabled: this.checked }})" />
      </div>
      <div class="row">
        <div>
          <label>Malware &amp; Phishing Blocker</label>
          <div class="desc">Blocks malicious domains (URLHaus + Phishing Army) locally with zero telemetry</div>
        </div>
        <input type="checkbox" {mal_checked} onchange="post({{ type: 'set_malware_protection', enabled: this.checked }})" />
      </div>
      <div class="row">
        <div>
          <label>Strip URL Tracking Parameters</label>
          <div class="desc">Removes utm_*, fbclid, gclid, yclid, msclkid, and si trackers before navigation</div>
        </div>
        <input type="checkbox" {strip_checked} onchange="post({{ type: 'set_strip_tracking', enabled: this.checked }})" />
      </div>
      <div class="row">
        <div>
          <label>Site Permissions ({perm_count} saved)</label>
          <div class="desc">Camera, Microphone, Location, Notifications, and Clipboard require explicit approval</div>
        </div>
        <button class="danger" onclick="post({{ type: 'clear_permissions' }})">Reset Permissions</button>
      </div>
      <div class="desc">Always-on: WebRTC local IP leak protection, dangerous executable download warnings, strict internal-page message isolation, and DPAPI vault encryption. Private Tab: <code>Ctrl+Shift+N</code>.</div>
    </div>

    <div class="card">
      <h2>Memory &amp; Two-Stage Tab Sleeping</h2>
      <div class="row">
        <div>
          <label>Aggressive Low-RAM Mode</label>
          <div class="desc">Soft-sleeps after 60s, hard-discards after 5m, and auto-sleeps background tabs above ceiling</div>
        </div>
        <input type="checkbox" {low_ram_checked} onchange="post({{ type: 'set_low_ram_mode', enabled: this.checked }})" />
      </div>
      <div class="row">
        <div>
          <label>Low-RAM Ceiling (MB)</label>
          <div class="desc">Auto-sleeps oldest background tab when total RAM exceeds this limit</div>
        </div>
        <input id="ramCeil" type="number" min="150" max="4096" value="{ram_ceiling}" onchange="post({{ type: 'set_ram_ceiling', mb: parseInt(this.value, 10) || 400 }})" />
      </div>
      <div class="row">
        <div>
          <label>Soft Sleep Background Tabs (minutes)</label>
          <div class="desc">Calls WebView2 TrySuspend to cut RAM while keeping scroll/form state</div>
        </div>
        <input id="softMins" type="number" min="1" max="240" value="{soft_mins}" onchange="saveSleep()" />
      </div>
      <div class="row">
        <div>
          <label>Hard Discard Background Tabs (minutes)</label>
          <div class="desc">Destroys inactive WebView2 instances (~0 MB) and reloads when clicked</div>
        </div>
        <input id="hardMins" type="number" min="2" max="480" value="{hard_mins}" onchange="saveSleep()" />
      </div>
      <div class="row">
        <div>
          <label>Browsing History</label>
          <div class="desc">Clear saved navigation history</div>
        </div>
        <button class="danger" onclick="post({{ type: 'clear_history' }})">Clear History</button>
      </div>
    </div>

    <div class="card">
      <h2>Import from Other Browsers</h2>
      <div class="row">
        <div>
          <label>Detected Browser Profile</label>
          <div class="desc">Imports bookmarks &amp; history directly from Chrome, Edge, Brave, Firefox, Opera, or Vivaldi</div>
        </div>
        <select id="impBrowser">{browser_opts}</select>
      </div>
      <div class="row">
        <div style="display:flex;gap:16px;align-items:center">
          <label style="display:flex;gap:6px;align-items:center"><input id="impBm" type="checkbox" checked /> Bookmarks</label>
          <label style="display:flex;gap:6px;align-items:center"><input id="impHist" type="checkbox" checked /> History</label>
        </div>
        <button class="primary" onclick="importBrowser()">Import Browser Data</button>
      </div>
      <div class="row">
        <div class="desc">Or import exported files from any browser (Chrome/Edge/Firefox/Bitwarden):</div>
        <div style="display:flex;gap:8px">
          <button onclick="post({{ type: 'import_bookmarks_html_file' }})">Bookmarks HTML...</button>
          <button onclick="post({{ type: 'import_passwords_csv_file' }})">Passwords CSV...</button>
        </div>
      </div>
      <div>
        <div class="row" style="margin-bottom:10px">
          <div>
            <label>Encrypted Password Vault ({pw_count} saved)</label>
            <div class="desc">Stored in Windows DPAPI <code>vault.bin</code> — auto-fills logins on HTTPS sites</div>
          </div>
          <button class="primary" onclick="post({{ type: 'open_passwords_tab' }})">Open Passwords Tab</button>
        </div>
        <div class="inline-form">
          <input id="pwUrl" type="text" placeholder="Site URL (https://...)" />
          <input id="pwUser" type="text" placeholder="Username / Email" />
          <input id="pwPass" type="password" placeholder="Password" />
          <button class="primary" onclick="addPassword()">Save</button>
        </div>
      </div>
    </div>

    <div class="card">
      <h2>Cookie Importer (Netscape Format)</h2>
      <div class="desc">Paste Netscape <code>cookies.txt</code> lines below or import a <code>.txt</code> file directly into WebView2's native CookieManager (0 MB extension overhead).</div>
      <textarea id="cookieText" placeholder="# Netscape HTTP Cookie File&#10;.example.com&#9;TRUE&#9;/&#9;TRUE&#9;1893456000&#9;session_id&#9;abc123"></textarea>
      <div class="row">
        <button onclick="post({{ type: 'import_cookies_file' }})">Import cookies.txt File...</button>
        <button class="primary" onclick="importPastedCookies()">Import Pasted Cookies</button>
      </div>
    </div>
  </div>

<script>
  function post(obj) {{
    if (window.chrome && window.chrome.webview) {{
      window.chrome.webview.postMessage(JSON.stringify(obj));
    }}
  }}
  function addEngine() {{
    const name = document.getElementById('seName').value.trim();
    const short_label = document.getElementById('seShort').value.trim();
    const url_template = document.getElementById('seTpl').value.trim();
    if (name && url_template.includes('{{query}}')) {{
      post({{ type: 'add_search_engine', name, short_label, url_template }});
    }}
  }}
  function removeDarkException(domain) {{
    post({{ type: 'remove_dark_exception', domain }});
  }}
  function saveSleep() {{
    const soft = parseInt(document.getElementById('softMins').value, 10) || 5;
    const hard = parseInt(document.getElementById('hardMins').value, 10) || 20;
    post({{ type: 'set_sleep_timeouts', soft_mins: soft, hard_mins: hard }});
  }}
  function importBrowser() {{
    const browser_id = document.getElementById('impBrowser').value;
    if (!browser_id) return;
    post({{
      type: 'import_browser',
      browser_id,
      bookmarks: document.getElementById('impBm').checked,
      history: document.getElementById('impHist').checked
    }});
  }}
  function importPastedCookies() {{
    const text = document.getElementById('cookieText').value;
    if (text.trim()) {{
      post({{ type: 'import_cookies_text', text }});
      document.getElementById('cookieText').value = '';
    }}
  }}
  function copyText(t) {{
    if (navigator.clipboard) navigator.clipboard.writeText(t);
  }}
  function addPassword() {{
    const url = document.getElementById('pwUrl').value.trim();
    const username = document.getElementById('pwUser').value.trim();
    const password = document.getElementById('pwPass').value;
    if (url && password) {{
      post({{ type: 'add_password', url, username, password }});
    }}
  }}
</script>
</body>
</html>"##
    )
}

pub fn render_history_html(cfg: &AppConfig) -> String {
    let total = cfg.history.len();
    let mut rows = String::new();
    for h in &cfg.history {
        let title = escape_html(if h.title.is_empty() { &h.url } else { &h.title });
        let url_esc = escape_html(&h.url);
        let domain = escape_html(&extract_domain(&h.url));
        let url_json = serde_json::to_string(&h.url).unwrap_or_else(|_| "\"\"".to_string());
        let search_blob = escape_html(&format!(
            "{} {}",
            h.title.to_lowercase(),
            h.url.to_lowercase()
        ));
        rows.push_str(&format!(
            r#"<div class="item" data-search="{search_blob}" data-ts="{ts}" onclick='openItem({url_json}, event)'>
                <div class="time" data-ts="{ts}"></div>
                <div class="meta">
                    <div class="title">{title}</div>
                    <div class="url">{domain} &mdash; {url_esc}</div>
                </div>
                <button class="del" title="Remove from history" onclick='event.stopPropagation(); deleteItem({url_json})'>&times;</button>
            </div>"#,
            ts = h.timestamp
        ));
    }

    if rows.is_empty() {
        rows.push_str(r#"<div class="empty">No browsing history yet.</div>"#);
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>History</title>
<style>
  :root {{ color-scheme: dark; }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    background: #101016;
    color: #ececf4;
    font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
    padding: 28px 24px 60px;
  }}
  .wrap {{ max-width: 860px; margin: 0 auto; }}
  .head {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-bottom: 18px;
  }}
  h1 {{ font-size: 22px; font-weight: 600; }}
  .count {{ color: #9496a8; font-size: 13px; margin-left: 8px; font-weight: 400; }}
  .toolbar {{
    display: flex;
    gap: 10px;
    margin-bottom: 18px;
  }}
  .search {{
    flex: 1;
    background: #181922;
    border: 1px solid #2e3040;
    border-radius: 10px;
    color: #ececf4;
    font-size: 14px;
    padding: 10px 14px;
    outline: none;
  }}
  .search:focus {{ border-color: #684ee0; }}
  .danger {{
    background: #3a1c24;
    border: 1px solid #6b2532;
    color: #ff8e99;
    border-radius: 10px;
    padding: 0 16px;
    font-size: 13px;
    cursor: pointer;
  }}
  .danger:hover {{ background: #4d222d; }}
  .list {{
    background: #181922;
    border: 1px solid #2a2c3c;
    border-radius: 12px;
    overflow: hidden;
  }}
  .item {{
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 10px 14px;
    border-bottom: 1px solid #232533;
    cursor: pointer;
  }}
  .item:last-child {{ border-bottom: none; }}
  .item:hover {{ background: #222434; }}
  .time {{
    width: 64px;
    flex-shrink: 0;
    color: #84869a;
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }}
  .meta {{ flex: 1; min-width: 0; }}
  .title {{
    font-size: 14px;
    color: #ececf4;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .url {{
    font-size: 12px;
    color: #84869a;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    margin-top: 2px;
  }}
  .del {{
    background: transparent;
    border: none;
    color: #84869a;
    font-size: 18px;
    line-height: 1;
    width: 28px;
    height: 28px;
    border-radius: 6px;
    cursor: pointer;
    flex-shrink: 0;
  }}
  .del:hover {{ background: #3a1c24; color: #ff8e99; }}
  .empty {{
    padding: 40px 20px;
    text-align: center;
    color: #84869a;
    font-size: 14px;
  }}
</style>
</head>
<body>
  <div class="wrap">
    <div class="head">
      <h1>History <span class="count" id="cnt">({total} entries)</span></h1>
    </div>
    <div class="toolbar">
      <input id="q" class="search" type="search" placeholder="Search history by title or URL... (Ctrl+Click to open in new tab)" autofocus oninput="filterList()" />
      <button class="danger" onclick="clearAll()">Clear All</button>
    </div>
    <div class="list" id="list">{rows}</div>
  </div>
  <script>
    function post(msg) {{ window.chrome.webview.postMessage(JSON.stringify(msg)); }}
    function openItem(url, ev) {{
      if (ev && (ev.ctrlKey || ev.metaKey || ev.button === 1)) {{
        post({{ type: 'open_new_tab', url }});
      }} else {{
        post({{ type: 'navigate', value: url }});
      }}
    }}
    function deleteItem(url) {{
      post({{ type: 'delete_history_entry', url }});
    }}
    function clearAll() {{
      if (confirm('Clear all browsing history?')) {{
        post({{ type: 'clear_history' }});
      }}
    }}
    function filterList() {{
      const q = (document.getElementById('q').value || '').trim().toLowerCase();
      let shown = 0;
      document.querySelectorAll('.item').forEach(el => {{
        const hay = el.getAttribute('data-search') || '';
        const ok = !q || hay.includes(q);
        el.style.display = ok ? 'flex' : 'none';
        if (ok) shown++;
      }});
      document.getElementById('cnt').textContent = '(' + shown + ' entries)';
    }}
    (function formatTimes() {{
      const now = new Date();
      const todayKey = now.toDateString();
      document.querySelectorAll('.time').forEach(el => {{
        const ts = parseInt(el.getAttribute('data-ts') || '0', 10);
        if (!ts) {{ el.textContent = ''; return; }}
        const d = new Date(ts * 1000);
        if (d.toDateString() === todayKey) {{
          el.textContent = d.toLocaleTimeString([], {{ hour: '2-digit', minute: '2-digit' }});
        }} else {{
          el.textContent = d.toLocaleDateString([], {{ month: 'short', day: 'numeric' }});
        }}
      }});
    }})();
  </script>
</body>
</html>"##
    )
}

fn format_bytes(b: u64) -> String {
    if b >= 1024 * 1024 * 1024 {
        format!("{:.2} GB", b as f64 / (1024.0 * 1024.0 * 1024.0))
    } else if b >= 1024 * 1024 {
        format!("{:.1} MB", b as f64 / (1024.0 * 1024.0))
    } else if b >= 1024 {
        format!("{:.0} KB", b as f64 / 1024.0)
    } else {
        format!("{} B", b)
    }
}

pub fn render_passwords_html(vault: &PasswordVault) -> String {
    let total = vault.entries.len();
    let mut rows = String::new();

    for (i, p) in vault.entries.iter().enumerate() {
        let title = escape_html(if p.name.is_empty() {
            &p.url
        } else {
            &p.name
        });
        let url_esc = escape_html(&p.url);
        let user_esc = escape_html(if p.username.is_empty() {
            "(no username)"
        } else {
            &p.username
        });
        let user_js = serde_json::to_string(&p.username).unwrap_or_else(|_| "\"\"".to_string());
        let search_blob = escape_html(&format!(
            "{} {} {}",
            p.name.to_lowercase(),
            p.url.to_lowercase(),
            p.username.to_lowercase()
        ));

        // SECURITY: Plaintext passwords are NEVER embedded in the HTML/DOM.
        // Revealing or copying requires native Windows Hello / OS verification in Rust.
        rows.push_str(&format!(
            r#"<div class="item" data-search="{search_blob}">
                <div class="meta">
                    <div class="top-row">
                        <span class="title">{title}</span>
                        <span class="user">{user_esc}</span>
                    </div>
                    <div class="sub">{url_esc}</div>
                    <div class="secret" id="pw-sec-{i}" data-shown="0">&bull;&bull;&bull;&bull;&bull;&bull;&bull;&bull;</div>
                </div>
                <div class="actions">
                    <button class="act" id="pw-rev-{i}" onclick="requestReveal({i})">Show</button>
                    <button class="act" onclick='copyUserBtn({user_js}, this)'>Copy User</button>
                    <button class="act primary-act" id="pw-cp-{i}" onclick="post({{ type: 'copy_password', index: {i} }})">Copy Pass</button>
                    <button class="del" title="Delete password" onclick="post({{ type: 'delete_password', index: {i} }})">&times;</button>
                </div>
            </div>"#
        ));
    }

    if rows.is_empty() {
        rows.push_str(
            r#"<div class="empty">No saved passwords yet. Add one above or import a CSV in Settings.</div>"#,
        );
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Passwords</title>
<style>
  :root {{ color-scheme: dark; }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    background: #101016;
    color: #ececf4;
    font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
    padding: 36px 24px 64px;
    display: flex;
    justify-content: center;
  }}
  .wrap {{ width: 100%; max-width: 820px; display: flex; flex-direction: column; gap: 16px; }}
  .head {{ display: flex; align-items: baseline; justify-content: space-between; gap: 12px; flex-wrap: wrap; }}
  h1 {{ font-size: 22px; font-weight: 600; }}
  .count {{ font-size: 13px; color: #8c8fa6; }}
  .subhead {{ font-size: 12px; color: #7e8199; }}
  .toolbar {{ display: flex; gap: 10px; }}
  .toolbar input {{
    flex: 1;
    background: #171821;
    color: #ececf4;
    border: 1px solid #2b2d3e;
    border-radius: 10px;
    padding: 10px 14px;
    font-size: 14px;
    outline: none;
  }}
  .toolbar input:focus {{ border-color: #684ee0; }}
  .add-card {{
    background: #171821;
    border: 1px solid #262836;
    border-radius: 12px;
    padding: 14px;
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    align-items: center;
  }}
  .add-card input {{
    flex: 1;
    min-width: 150px;
    background: #101016;
    color: #ececf4;
    border: 1px solid #2b2d3e;
    border-radius: 8px;
    padding: 8px 11px;
    font-size: 13px;
    outline: none;
  }}
  .add-card input:focus {{ border-color: #684ee0; }}
  .btn-primary {{
    background: #684ee0;
    color: #fff;
    border: none;
    border-radius: 8px;
    padding: 8px 16px;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
  }}
  .btn-primary:hover {{ background: #7960ee; }}
  .list {{ display: flex; flex-direction: column; gap: 8px; }}
  .item {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    background: #171821;
    border: 1px solid #262836;
    border-radius: 10px;
    padding: 12px 14px;
  }}
  .item:hover {{ border-color: #3a3d54; background: #1c1d28; }}
  .meta {{ min-width: 0; flex: 1; display: flex; flex-direction: column; gap: 3px; }}
  .top-row {{ display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }}
  .title {{ font-size: 14px; font-weight: 600; color: #ececf4; }}
  .user {{ font-size: 13px; color: #a8abcf; }}
  .sub {{ font-size: 12px; color: #7e8199; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .secret {{
    margin-top: 2px;
    font-family: Consolas, "Cascadia Mono", monospace;
    font-size: 12px;
    color: #9ba0be;
    letter-spacing: 0.04em;
    word-break: break-all;
  }}
  .actions {{ display: flex; align-items: center; gap: 6px; flex-shrink: 0; }}
  .act {{
    background: #232534;
    color: #ececf4;
    border: 1px solid #34374c;
    border-radius: 7px;
    padding: 6px 10px;
    font-size: 12px;
    cursor: pointer;
  }}
  .act:hover {{ background: #2d3044; }}
  .primary-act {{ background: #27224a; border-color: #4b3ea0; color: #d9d3ff; }}
  .primary-act:hover {{ background: #362f68; }}
  .del {{
    background: transparent;
    color: #7e8199;
    border: none;
    font-size: 18px;
    line-height: 1;
    padding: 4px 8px;
    border-radius: 6px;
    cursor: pointer;
  }}
  .del:hover {{ background: #3c1e26; color: #ff8e99; }}
  .empty {{
    text-align: center;
    padding: 42px 16px;
    color: #7e8199;
    background: #171821;
    border: 1px solid #262836;
    border-radius: 10px;
    font-size: 14px;
  }}
</style>
</head>
<body>
  <div class="wrap">
    <div>
      <div class="head">
        <h1>Passwords</h1>
        <div style="display:flex;align-items:center;gap:10px">
          <span class="count" id="matchCount">{total} saved in Windows DPAPI vault</span>
          <button class="act" onclick="post({{ type: 'lock_vault' }})">Lock Vault</button>
        </div>
      </div>
      <div class="subhead">Encrypted locally in <code>vault.bin</code> &mdash; Windows Hello / PIN verification required to view or copy passwords.</div>
    </div>

    <div class="toolbar">
      <input id="q" type="text" placeholder="Search saved passwords by website, URL, or username..." oninput="filterList()" autofocus />
    </div>

    <div class="add-card">
      <input id="pwUrl" type="text" placeholder="Site URL (https://...)" />
      <input id="pwUser" type="text" placeholder="Username / Email" />
      <input id="pwPass" type="password" placeholder="Password" onkeydown="if(event.key==='Enter') addPassword()" />
      <button class="btn-primary" onclick="addPassword()">Save Password</button>
    </div>

    <div class="list" id="pwList">{rows}</div>
  </div>

<script>
  function post(obj) {{
    if (window.chrome && window.chrome.webview) {{
      window.chrome.webview.postMessage(JSON.stringify(obj));
    }}
  }}
  function addPassword() {{
    const url = document.getElementById('pwUrl').value.trim();
    const username = document.getElementById('pwUser').value.trim();
    const password = document.getElementById('pwPass').value;
    if (url && password) {{
      post({{ type: 'add_password', url, username, password }});
    }}
  }}
  const revealTimers = {{}};
  function requestReveal(idx) {{
    const el = document.getElementById('pw-sec-' + idx);
    const btn = document.getElementById('pw-rev-' + idx);
    if (!el) return;
    if (el.dataset.shown === '1') {{
      hideOne(idx);
      return;
    }}
    if (btn) btn.textContent = 'Verify...';
    post({{ type: 'reveal_password', index: idx }});
  }}
  function hideOne(idx) {{
    const el = document.getElementById('pw-sec-' + idx);
    const btn = document.getElementById('pw-rev-' + idx);
    if (el) {{
      el.innerHTML = '&bull;&bull;&bull;&bull;&bull;&bull;&bull;&bull;';
      el.dataset.shown = '0';
    }}
    if (btn) btn.textContent = 'Show';
    if (revealTimers[idx]) {{
      clearTimeout(revealTimers[idx]);
      delete revealTimers[idx];
    }}
  }}
  window.__liteRevealPassword = function(idx, pass) {{
    const el = document.getElementById('pw-sec-' + idx);
    const btn = document.getElementById('pw-rev-' + idx);
    if (!el) return;
    el.textContent = pass;
    el.dataset.shown = '1';
    if (btn) btn.textContent = 'Hide';
    if (revealTimers[idx]) clearTimeout(revealTimers[idx]);
    revealTimers[idx] = setTimeout(() => hideOne(idx), 30000);
  }};
  window.__liteResetRevealButtons = function() {{
    document.querySelectorAll('[id^="pw-rev-"]').forEach(btn => {{
      const idx = btn.id.replace('pw-rev-', '');
      const el = document.getElementById('pw-sec-' + idx);
      btn.textContent = (el && el.dataset.shown === '1') ? 'Hide' : 'Show';
    }});
  }};
  window.__liteLockPasswords = function() {{
    document.querySelectorAll('[id^="pw-sec-"]').forEach(el => {{
      const idx = el.id.replace('pw-sec-', '');
      hideOne(idx);
    }});
  }};
  window.__liteCopyDone = function(idx) {{
    const btn = document.getElementById('pw-cp-' + idx);
    if (!btn) return;
    btn.textContent = 'Copied!';
    setTimeout(() => {{ btn.textContent = 'Copy Pass'; }}, 1100);
  }};
  function copyUserBtn(text, btn) {{
    if (navigator.clipboard) {{
      navigator.clipboard.writeText(text);
      const prev = btn.textContent;
      btn.textContent = 'Copied!';
      setTimeout(() => {{ btn.textContent = prev; }}, 1100);
    }}
  }}
  function filterList() {{
    const q = document.getElementById('q').value.trim().toLowerCase();
    const items = document.querySelectorAll('#pwList .item');
    let shown = 0;
    items.forEach(el => {{
      const hit = !q || (el.dataset.search || '').includes(q);
      el.style.display = hit ? 'flex' : 'none';
      if (hit) shown++;
    }});
    const total = items.length;
    document.getElementById('matchCount').textContent = q
      ? ('Showing ' + shown + ' of ' + total + ' saved')
      : (total + ' saved in Windows DPAPI vault');
  }}
</script>
</body>
</html>"##
    )
}

pub fn render_downloads_html(cfg: &AppConfig) -> String {
    let total = cfg.downloads.len();
    let mut rows = String::new();

    for dl in &cfg.downloads {
        let fname = escape_html(&dl.filename);
        let url_esc = escape_html(&dl.url);
        let path_json = serde_json::to_string(&dl.path).unwrap_or_else(|_| "\"\"".to_string());
        let search_blob = escape_html(&format!(
            "{} {}",
            dl.filename.to_lowercase(),
            dl.url.to_lowercase()
        ));

        let (badge_cls, badge_txt, progress_html) = match dl.state.as_str() {
            "downloading" => {
                let pct = if dl.total_bytes > 0 {
                    ((dl.received_bytes as f64 / dl.total_bytes as f64) * 100.0).min(100.0)
                } else {
                    0.0
                };
                let sub = if dl.total_bytes > 0 {
                    format!(
                        "{} / {} ({:.0}%)",
                        format_bytes(dl.received_bytes),
                        format_bytes(dl.total_bytes),
                        pct
                    )
                } else {
                    format!("{} downloaded", format_bytes(dl.received_bytes))
                };
                (
                    "badge-dl",
                    "Downloading",
                    format!(
                        r#"<div class="bar"><div class="fill" style="width:{:.1}%"></div></div><div class="sub">{sub}</div>"#,
                        pct
                    ),
                )
            }
            "interrupted" => (
                "badge-err",
                "Canceled",
                format!(r#"<div class="sub">Download canceled or interrupted</div>"#),
            ),
            _ => {
                let sz = if dl.total_bytes > 0 {
                    format_bytes(dl.total_bytes)
                } else if dl.received_bytes > 0 {
                    format_bytes(dl.received_bytes)
                } else {
                    "Saved".to_string()
                };
                (
                    "badge-ok",
                    "Downloaded",
                    format!(r#"<div class="sub">{sz} &mdash; {url_esc}</div>"#),
                )
            }
        };

        let open_btn = if dl.state == "completed" {
            format!(
                r#"<button class="act" onclick='openFile({path_json})'>Open</button>
                   <button class="act" onclick='showFolder({path_json})'>Folder</button>"#
            )
        } else if dl.state == "downloading" {
            format!(r#"<button class="act cancel-btn" onclick='cancelDl({id})'>Cancel</button>"#, id = dl.id)
        } else {
            String::new()
        };

        rows.push_str(&format!(
            r#"<div class="item" id="dl-{id}" data-id="{id}" data-state="{st}" data-search="{search_blob}">
                <div class="meta">
                    <div class="top-row">
                        <span class="title">{fname}</span>
                        <span class="badge {badge_cls}">{badge_txt}</span>
                    </div>
                    <div class="progress-wrap">{progress_html}</div>
                </div>
                <div class="actions">
                    {open_btn}
                    <button class="del" title="Remove" onclick='deleteDl({id})'>&times;</button>
                </div>
            </div>"#,
            id = dl.id,
            st = escape_html(&dl.state)
        ));
    }

    if rows.is_empty() {
        rows.push_str(r#"<div class="empty">No downloads yet. Press Ctrl+J anytime to open Downloads.</div>"#);
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Downloads</title>
<style>
  :root {{ color-scheme: dark; }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    background: #101016;
    color: #ececf4;
    font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
    padding: 28px 24px 60px;
  }}
  .wrap {{ max-width: 860px; margin: 0 auto; }}
  .head {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 18px;
  }}
  h1 {{ font-size: 22px; font-weight: 600; }}
  .count {{ color: #9496a8; font-size: 13px; margin-left: 8px; font-weight: 400; }}
  .toolbar {{ display: flex; gap: 10px; margin-bottom: 18px; }}
  .search {{
    flex: 1;
    background: #181922;
    border: 1px solid #2e3040;
    border-radius: 10px;
    color: #ececf4;
    font-size: 14px;
    padding: 10px 14px;
    outline: none;
  }}
  .search:focus {{ border-color: #684ee0; }}
  .danger {{
    background: #3a1c24;
    border: 1px solid #6b2532;
    color: #ff8e99;
    border-radius: 10px;
    padding: 0 16px;
    font-size: 13px;
    cursor: pointer;
  }}
  .danger:hover {{ background: #4d222d; }}
  .list {{
    background: #181922;
    border: 1px solid #2a2c3c;
    border-radius: 12px;
    overflow: hidden;
  }}
  .item {{
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 14px 16px;
    border-bottom: 1px solid #232533;
  }}
  .item:last-child {{ border-bottom: none; }}
  .meta {{ flex: 1; min-width: 0; }}
  .top-row {{ display: flex; align-items: center; gap: 10px; }}
  .title {{
    font-size: 14px;
    font-weight: 500;
    color: #ececf4;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .badge {{
    font-size: 11px;
    padding: 2px 8px;
    border-radius: 99px;
    flex-shrink: 0;
  }}
  .badge-ok {{ background: rgba(30,140,94,0.22); color: #5ce0a8; }}
  .badge-dl {{ background: rgba(104,78,224,0.25); color: #a898ff; }}
  .badge-err {{ background: rgba(216,36,48,0.22); color: #ff8e99; }}
  .sub {{
    font-size: 12px;
    color: #84869a;
    margin-top: 4px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .bar {{
    height: 5px;
    background: #252736;
    border-radius: 99px;
    margin-top: 8px;
    overflow: hidden;
  }}
  .fill {{
    height: 100%;
    background: linear-gradient(90deg, #684ee0, #36c98e);
    border-radius: 99px;
  }}
  .actions {{ display: flex; align-items: center; gap: 6px; flex-shrink: 0; }}
  .act {{
    background: #242636;
    border: 1px solid #34374c;
    color: #ececf4;
    border-radius: 8px;
    padding: 6px 12px;
    font-size: 12px;
    cursor: pointer;
  }}
  .act:hover {{ background: #2f3246; }}
  .cancel-btn {{
    background: #3a1c24;
    border-color: #6b2532;
    color: #ff8e99;
  }}
  .cancel-btn:hover {{ background: #4d222d; }}
  .del {{
    background: transparent;
    border: none;
    color: #84869a;
    font-size: 18px;
    width: 28px;
    height: 28px;
    border-radius: 6px;
    cursor: pointer;
  }}
  .del:hover {{ background: #3a1c24; color: #ff8e99; }}
  .empty {{
    padding: 44px 20px;
    text-align: center;
    color: #84869a;
    font-size: 14px;
  }}
</style>
</head>
<body>
  <div class="wrap">
    <div class="head">
      <h1>Downloads <span class="count" id="cnt">({total} items)</span></h1>
    </div>
    <div class="toolbar">
      <input id="q" class="search" type="search" placeholder="Search downloads by file name or URL..." autofocus oninput="filterList()" />
      <button class="danger" onclick="clearAll()">Clear List</button>
    </div>
    <div class="list" id="dl-list">{rows}</div>
  </div>
  <script>
    function post(msg) {{ window.chrome.webview.postMessage(JSON.stringify(msg)); }}
    function openFile(path) {{ post({{ type: 'open_download_file', path }}); }}
    function showFolder(path) {{ post({{ type: 'show_download_folder', path }}); }}
    function cancelDl(id) {{ post({{ type: 'cancel_download', id }}); }}
    function deleteDl(id) {{ post({{ type: 'delete_download_entry', id }}); }}
    function clearAll() {{ post({{ type: 'clear_downloads' }}); }}
    function fmtBytes(b) {{
      if (b >= 1073741824) return (b / 1073741824).toFixed(2) + ' GB';
      if (b >= 1048576) return (b / 1048576).toFixed(1) + ' MB';
      if (b >= 1024) return (b / 1024).toFixed(1) + ' KB';
      return b + ' B';
    }}
    function esc(s) {{
      return String(s || '')
        .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;').replace(/'/g, '&#39;');
    }}
    function buildInner(dl) {{
      let badgeCls = 'badge-ok', badgeTxt = 'Downloaded', progHtml = '', actHtml = '';
      if (dl.state === 'downloading') {{
        const pct = dl.total_bytes > 0 ? Math.min(100, (dl.received_bytes / dl.total_bytes) * 100) : 0;
        const sub = dl.total_bytes > 0
          ? fmtBytes(dl.received_bytes) + ' / ' + fmtBytes(dl.total_bytes) + ' (' + Math.round(pct) + '%)'
          : fmtBytes(dl.received_bytes) + ' downloaded';
        badgeCls = 'badge-dl';
        badgeTxt = 'Downloading';
        progHtml = '<div class="bar"><div class="fill" style="width:' + pct.toFixed(1) + '%"></div></div><div class="sub">' + esc(sub) + '</div>';
        actHtml = '<button class="act cancel-btn" onclick="cancelDl(' + dl.id + ')">Cancel</button>';
      }} else if (dl.state === 'interrupted') {{
        badgeCls = 'badge-err';
        badgeTxt = 'Canceled';
        progHtml = '<div class="sub">Download canceled or interrupted</div>';
      }} else {{
        const sz = dl.total_bytes > 0 ? fmtBytes(dl.total_bytes) : (dl.received_bytes > 0 ? fmtBytes(dl.received_bytes) : 'Saved');
        progHtml = '<div class="sub">' + esc(sz) + ' &mdash; ' + esc(dl.url) + '</div>';
        actHtml = '<button class="act" data-act="open">Open</button><button class="act" data-act="folder">Folder</button>';
      }}
      return {{ badgeCls, badgeTxt, progHtml, actHtml }};
    }}
    function wireActions(el, path) {{
      const ob = el.querySelector('[data-act="open"]');
      if (ob) ob.onclick = () => openFile(path);
      const fb = el.querySelector('[data-act="folder"]');
      if (fb) fb.onclick = () => showFolder(path);
    }}
    window.__updateDownload = function(dl) {{
      const list = document.getElementById('dl-list');
      if (!list) return;
      const empty = list.querySelector('.empty');
      if (empty) empty.remove();
      const idStr = 'dl-' + dl.id;
      let el = document.getElementById(idStr);
      const parts = buildInner(dl);
      if (!el) {{
        el = document.createElement('div');
        el.className = 'item';
        el.id = idStr;
        el.setAttribute('data-id', String(dl.id));
        el.setAttribute('data-state', dl.state);
        el.setAttribute('data-search', ((dl.filename || '') + ' ' + (dl.url || '')).toLowerCase());
        el.innerHTML =
          '<div class="meta">' +
            '<div class="top-row"><span class="title">' + esc(dl.filename) + '</span>' +
            '<span class="badge ' + parts.badgeCls + '">' + parts.badgeTxt + '</span></div>' +
            '<div class="progress-wrap">' + parts.progHtml + '</div>' +
          '</div>' +
          '<div class="actions">' + parts.actHtml +
            '<button class="del" title="Remove" onclick="deleteDl(' + dl.id + ')">&times;</button>' +
          '</div>';
        wireActions(el, dl.path || '');
        list.prepend(el);
        filterList();
        return;
      }}
      const prevState = el.getAttribute('data-state');
      if (prevState === 'downloading' && dl.state === 'downloading') {{
        const pct = dl.total_bytes > 0 ? Math.min(100, (dl.received_bytes / dl.total_bytes) * 100) : 0;
        const fill = el.querySelector('.fill');
        if (fill) fill.style.width = pct.toFixed(1) + '%';
        const sub = el.querySelector('.sub');
        if (sub) {{
          sub.textContent = dl.total_bytes > 0
            ? fmtBytes(dl.received_bytes) + ' / ' + fmtBytes(dl.total_bytes) + ' (' + Math.round(pct) + '%)'
            : fmtBytes(dl.received_bytes) + ' downloaded';
        }}
        return;
      }}
      el.setAttribute('data-state', dl.state);
      const badge = el.querySelector('.badge');
      if (badge) {{ badge.className = 'badge ' + parts.badgeCls; badge.textContent = parts.badgeTxt; }}
      const pw = el.querySelector('.progress-wrap');
      if (pw) pw.innerHTML = parts.progHtml;
      const acts = el.querySelector('.actions');
      if (acts) {{
        acts.innerHTML = parts.actHtml + '<button class="del" title="Remove" onclick="deleteDl(' + dl.id + ')">&times;</button>';
        wireActions(el, dl.path || '');
      }}
    }};
    window.__removeDownload = function(id) {{
      const el = document.getElementById('dl-' + id);
      if (el) el.remove();
      const list = document.getElementById('dl-list');
      if (list && !list.querySelector('.item')) {{
        list.innerHTML = '<div class="empty">No downloads yet. Press Ctrl+J anytime to open Downloads.</div>';
      }}
      filterList();
    }};
    window.__clearDownloads = function() {{
      const list = document.getElementById('dl-list');
      if (!list) return;
      list.querySelectorAll('.item').forEach(el => {{
        if (el.getAttribute('data-state') !== 'downloading') el.remove();
      }});
      if (!list.querySelector('.item')) {{
        list.innerHTML = '<div class="empty">No downloads yet. Press Ctrl+J anytime to open Downloads.</div>';
      }}
      filterList();
    }};
    function filterList() {{
      const q = (document.getElementById('q').value || '').trim().toLowerCase();
      let shown = 0;
      document.querySelectorAll('.item').forEach(el => {{
        const hay = el.getAttribute('data-search') || '';
        const ok = !q || hay.includes(q);
        el.style.display = ok ? 'flex' : 'none';
        if (ok) shown++;
      }});
      document.getElementById('cnt').textContent = '(' + shown + ' items)';
    }}
  </script>
</body>
</html>"##
    )
}
