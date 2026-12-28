/// Lightweight, zero-overhead smart dark mode overrider injected into top-level documents only.
///
/// Strategy:
/// 1. Never runs inside `<iframe>`s (`window !== window.top`), keeping benchmarks & SPAs fast.
/// 2. Checks `body` and `html` computed backgrounds FIRST. Only checks a wrapper (`main`, `#__next`,
///    `#root`, `#app`, `body > div`) if both `body` and `html` are transparent AND the wrapper
///    actually covers the viewport (never fooled by a dark top navbar!).
/// 3. Only checks text luminance if no background color was found at all.
/// 4. Toggling OFF immediately removes the override (and the host switches `PreferredColorScheme`
///    to Light so even native-dark sites switch cleanly to Light mode!).
pub const DARK_MODE_INIT_SCRIPT: &str = r#"
(function() {
  if (window !== window.top) return;
  if (window.__liteDarkModeInit) return;
  window.__liteDarkModeInit = true;

  const STYLE_ID = '__lite_smart_dark_css';
  const DARK_CSS = `
    html.__lite-force-dark {
      filter: invert(0.92) hue-rotate(180deg) !important;
      background-color: #ffffff !important;
      color-scheme: light !important;
    }
    html.__lite-force-dark img,
    html.__lite-force-dark video,
    html.__lite-force-dark canvas,
    html.__lite-force-dark iframe,
    html.__lite-force-dark svg image {
      filter: invert(1) hue-rotate(180deg) !important;
    }
  `;

  function ensureStyle() {
    let el = document.getElementById(STYLE_ID);
    if (!el) {
      el = document.createElement('style');
      el.id = STYLE_ID;
      el.textContent = DARK_CSS;
      (document.head || document.documentElement).appendChild(el);
    }
  }

  function parseRgb(str) {
    if (!str) return null;
    const m = str.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([\d.]+))?\)/);
    if (!m) return null;
    const a = m[4] !== undefined ? parseFloat(m[4]) : 1;
    if (a < 0.25) return null;
    return [parseInt(m[1], 10), parseInt(m[2], 10), parseInt(m[3], 10)];
  }

  function luminance(rgb) {
    return (0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]) / 255;
  }

  function findPageBackground() {
    const root = document.documentElement;
    const body = document.body;

    // 1. Check body and html first (most reliable for both light and dark sites)
    if (body) {
      const b = parseRgb(getComputedStyle(body).backgroundColor);
      if (b) return b;
    }
    const h = parseRgb(getComputedStyle(root).backgroundColor);
    if (h) return h;

    // 2. If both html & body are transparent, check only full-viewport app shells
    if (body) {
      const shells = body.querySelectorAll('#__next, #root, #app, main, body > div');
      const minW = window.innerWidth * 0.7;
      const minH = window.innerHeight * 0.5;
      for (const el of shells) {
        const rect = el.getBoundingClientRect();
        if (rect.width >= minW && rect.height >= minH) {
          const bg = parseRgb(getComputedStyle(el).backgroundColor);
          if (bg) return bg;
        }
      }
    }
    return null;
  }

  function pageLooksAlreadyDark() {
    try {
      const root = document.documentElement;
      const body = document.body;
      const wasForced = root.classList.contains('__lite-force-dark');
      if (wasForced) root.classList.remove('__lite-force-dark');

      let dark = false;
      const bg = findPageBackground();

      if (bg) {
        dark = luminance(bg) < 0.42;
      } else {
        // No explicit background found anywhere: check explicit dark markers / color-scheme / text color
        const rootCls = (root.className || '').toString().toLowerCase();
        const bodyCls = body ? (body.className || '').toString().toLowerCase() : '';
        const dataTheme = (
          (root.getAttribute('data-theme') || '') + ' ' +
          (body ? (body.getAttribute('data-theme') || '') : '')
        ).toLowerCase();
        const csHtml = getComputedStyle(root);
        const csBody = body ? getComputedStyle(body) : null;
        const scheme = (csHtml.colorScheme || '') + ' ' + (csBody ? csBody.colorScheme || '' : '');

        if (
          /\bdark\b/.test(rootCls) ||
          /\bdark\b/.test(bodyCls) ||
          dataTheme.includes('dark') ||
          (scheme.includes('dark') && !scheme.includes('light'))
        ) {
          dark = true;
        } else if (body) {
          const fg = parseRgb(getComputedStyle(body).color);
          if (fg && luminance(fg) > 0.55) {
            dark = true;
          }
        }
      }

      if (wasForced) root.classList.add('__lite-force-dark');
      return dark;
    } catch (_) {
      return false;
    }
  }

  window.__liteDarkEnabled = true;

  window.__liteApplyDarkMode = function() {
    const root = document.documentElement;
    if (!root) return;
    if (!window.__liteDarkEnabled) {
      root.classList.remove('__lite-force-dark');
      return;
    }
    if (!pageLooksAlreadyDark()) {
      ensureStyle();
      root.classList.add('__lite-force-dark');
    } else {
      root.classList.remove('__lite-force-dark');
    }
  };

  window.__liteSetDarkMode = function(enabled) {
    window.__liteDarkEnabled = !!enabled;
    window.__liteApplyDarkMode();
  };

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', () => {
      window.__liteApplyDarkMode();
    }, { once: true });
    window.addEventListener('load', () => {
      window.__liteApplyDarkMode();
    }, { once: true });
  } else {
    window.__liteApplyDarkMode();
  }
})();
"#;

pub fn set_dark_mode_script(enabled: bool) -> String {
    format!(
        "if (window.__liteSetDarkMode) {{ window.__liteSetDarkMode({}); }}",
        if enabled { "true" } else { "false" }
    )
}
