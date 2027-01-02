#define UNICODE
#define _UNICODE
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <dwmapi.h>
#include <ole2.h>
#include <psapi.h>
#include <tlhelp32.h>
#include <shlobj.h>
#include <propsys.h>
#include <propvarutil.h>
#include <wincrypt.h>
#include <wincred.h>
#include <commctrl.h>
#include <commdlg.h>
#include <winhttp.h>
#include <shellapi.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "remixicon_data.h"
#include "dark_menu.h"

// ============================================================================
// Blood @export callbacks
// ============================================================================
extern uint32_t lb_resolve_omnibox(uint64_t h, const uint8_t *in_p, size_t in_n, uint8_t *out_p, size_t out_n);
extern int32_t  lb_should_block(uint64_t h, const uint8_t *req_p, size_t req_n, const uint8_t *page_p, size_t page_n);
extern uint32_t lb_prepare_navigation(uint64_t h, const uint8_t *u_p, size_t u_n, uint8_t *out_p, size_t out_n);
extern int32_t  lb_is_dark_for_url(uint64_t h, const uint8_t *u_p, size_t u_n);
extern int32_t  lb_toggle_dark_for_url(uint64_t h, const uint8_t *u_p, size_t u_n);
extern int32_t  lb_is_adblock_for_url(uint64_t h, const uint8_t *u_p, size_t u_n);
extern int32_t  lb_toggle_adblock_for_url(uint64_t h, const uint8_t *u_p, size_t u_n);
extern int32_t  lb_record_history(uint64_t h, const uint8_t *t_p, size_t t_n, const uint8_t *u_p, size_t u_n, uint64_t visited_at);
extern uint64_t lb_clear_history(uint64_t h, uint64_t cutoff_secs);
extern int32_t  lb_delete_history_index(uint64_t h, uint64_t idx);
extern uint32_t lb_dark_init_script(uint8_t *out_p, size_t out_n);
extern uint32_t lb_reader_mode_script(uint8_t *out_p, size_t out_n);
extern uint32_t lb_password_capture_script(uint8_t *out_p, size_t out_n);
extern uint32_t lb_youtube_adblock_script(uint8_t *out_p, size_t out_n);
extern uint32_t lb_get_search_engine_short(uint64_t h, uint8_t *out_p, size_t out_n);
extern uint32_t lb_get_search_engine_name(uint64_t h, uint8_t *out_p, size_t out_n);
extern uint32_t lb_get_suggest_url(uint64_t h, const uint8_t *q_p, size_t q_n, uint8_t *out_p, size_t out_n);
extern uint32_t lb_local_suggestions(uint64_t h, const uint8_t *q_p, size_t q_n, uint8_t *out_p, size_t out_n);
extern int32_t  lb_cycle_search_engine(uint64_t h);
extern uint64_t lb_get_total_blocked(uint64_t h);
extern uint32_t lb_render_internal_page(uint64_t h, const uint8_t *u_p, size_t u_n, const uint8_t *ex_p, size_t ex_n, uint64_t pw_cnt, uint8_t *out_p, size_t out_n);
extern int32_t  lb_set_search_engine(uint64_t h, uint64_t idx);
extern int32_t  lb_set_flag(uint64_t h, const uint8_t *k_p, size_t k_n, int32_t enabled);
extern int32_t  lb_get_flag(uint64_t h, const uint8_t *k_p, size_t k_n);
extern int32_t  lb_is_dangerous_download(const uint8_t *n_p, size_t n_n);
extern uint64_t lb_load_filter_buffer(uint64_t h, const uint8_t *c_p, size_t c_n, int32_t is_mal);
extern int32_t  lb_get_sidebar_width(uint64_t h);
extern int32_t  lb_set_sidebar_width(uint64_t h, int32_t w);
extern int32_t  lb_toggle_bookmark(uint64_t h, const uint8_t *t_p, size_t t_n, const uint8_t *u_p, size_t u_n);
extern int32_t  lb_is_bookmarked(uint64_t h, const uint8_t *u_p, size_t u_n);
extern uint32_t lb_get_bookmarks_tsv(uint64_t h, uint8_t *out_p, size_t out_n);
extern uint32_t lb_parse_netscape_cookies(const uint8_t *r_p, size_t r_n, uint8_t *out_p, size_t out_n);
extern int32_t  lb_get_permission(uint64_t h, const uint8_t *k_p, size_t k_n);
extern int32_t  lb_set_permission(uint64_t h, const uint8_t *k_p, size_t k_n, int32_t allow);
extern int32_t  lb_clear_permissions(uint64_t h);
extern int32_t  lb_is_malware_url(uint64_t h, const uint8_t *u_p, size_t u_n);
extern int64_t  lb_fuzzy_score(const uint8_t *q_p, size_t q_n, const uint8_t *t_p, size_t t_n);
extern uint64_t lb_get_ram_ceiling(uint64_t h);

// Remix Icon 4.6.0 UTF-16 codepoints
#define RI_ADD          L"\xEA13"
#define RI_ARROW_DOWN   L"\xEA4E"
#define RI_ARROW_LEFT   L"\xEA60"
#define RI_ARROW_RIGHT  L"\xEA6C"
#define RI_ARROW_UP     L"\xEA78"
#define RI_BOOK_OPEN    L"\xEADB"
#define RI_MAXIMIZE     L"\xEB7F"
#define RI_CLOSE        L"\xEB99"
#define RI_RESTORE      L"\xECD5"
#define RI_LOCK         L"\xEECE"
#define RI_MENU         L"\xEF3E"
#define RI_MOON         L"\xEF72"
#define RI_REFRESH      L"\xF064"
#define RI_SEARCH       L"\xF0D1"
#define RI_SHIELD_CHECK L"\xF0FF"
#define RI_SHIELD_OFF   L"\xF108"
#define RI_PRIVATE      L"\xF17F"
#define RI_STAR_FILL    L"\xF186"
#define RI_STAR_LINE    L"\xF18B"
#define RI_MINIMIZE     L"\xF1AF"
#define RI_SUN          L"\xF1BF"
#define RI_VOLUME_UP    L"\xF2A2"

// WebView2 COM IIDs
static const GUID IID_WV2_2 = { 0x9E8F0CF8, 0xE670, 0x4B5E, { 0xB2, 0xBC, 0x73, 0xE0, 0x61, 0xE3, 0x18, 0x4C } };
static const GUID IID_WV2_3 = { 0xA0D6DF20, 0x3B92, 0x416D, { 0xAA, 0x0C, 0x43, 0x7A, 0x9C, 0x72, 0x78, 0x57 } };
static const GUID IID_WV2_4 = { 0x20D02D59, 0x6DF2, 0x42DC, { 0xBD, 0x06, 0xF9, 0x8A, 0x69, 0x4B, 0x13, 0x02 } };

// ============================================================================
// COM Helpers
// ============================================================================
typedef struct EventRegistrationToken { int64_t value; } EventRegistrationToken;
typedef HRESULT (STDMETHODCALLTYPE *PFN_CreateEnv)(LPCWSTR, LPCWSTR, void *, void *);

static inline HRESULT com_qi(void *p, const GUID *iid, void **out) {
    if (!p) return E_POINTER;
    void **vt = *(void ***)p;
    return ((HRESULT (STDMETHODCALLTYPE *)(void *, REFIID, void **))vt[0])(p, iid, out);
}
static inline ULONG com_addref(void *p) {
    if (!p) return 0;
    void **vt = *(void ***)p;
    return ((ULONG (STDMETHODCALLTYPE *)(void *))vt[1])(p);
}
static inline ULONG com_release(void *p) {
    if (!p) return 0;
    void **vt = *(void ***)p;
    return ((ULONG (STDMETHODCALLTYPE *)(void *))vt[2])(p);
}

typedef HRESULT (*InvokeFn)(void *ctx, void *a1, void *a2);
typedef struct { void **lpVtbl; LONG ref; InvokeFn fn; void *ctx; } GenericHandler;
static HRESULT STDMETHODCALLTYPE gh_qi(void *s, REFIID r, void **p) { (void)r; *p = s; InterlockedIncrement(&((GenericHandler *)s)->ref); return S_OK; }
static ULONG STDMETHODCALLTYPE gh_addref(void *s) { return (ULONG)InterlockedIncrement(&((GenericHandler *)s)->ref); }
static ULONG STDMETHODCALLTYPE gh_release(void *s) { GenericHandler *h = (GenericHandler *)s; LONG r = InterlockedDecrement(&h->ref); if (r == 0) free(h); return (ULONG)r; }
static HRESULT STDMETHODCALLTYPE gh_invoke(void *s, void *a1, void *a2) { GenericHandler *h = (GenericHandler *)s; return h->fn ? h->fn(h->ctx, a1, a2) : S_OK; }
static void *g_handler_vtbl[4] = { (void *)gh_qi, (void *)gh_addref, (void *)gh_release, (void *)gh_invoke };
static GenericHandler *make_handler(InvokeFn fn, void *ctx) {
    GenericHandler *h = (GenericHandler *)calloc(1, sizeof(GenericHandler));
    h->lpVtbl = g_handler_vtbl; h->ref = 1; h->fn = fn; h->ctx = ctx; return h;
}

// ============================================================================
// UTF-8 <-> UTF-16 & EcoQoS Opt-Out
// ============================================================================
static char *wstr_to_utf8(LPCWSTR ws) {
    if (!ws) return _strdup("");
    int n = WideCharToMultiByte(CP_UTF8, 0, ws, -1, NULL, 0, NULL, NULL);
    if (n <= 0) return _strdup("");
    char *buf = (char *)malloc((size_t)n);
    WideCharToMultiByte(CP_UTF8, 0, ws, -1, buf, n, NULL, NULL);
    return buf;
}
static wchar_t *utf8_to_wstr(const char *s, int len) {
    if (!s || len == 0) return _wcsdup(L"");
    int n = MultiByteToWideChar(CP_UTF8, 0, s, len, NULL, 0);
    if (n <= 0) return _wcsdup(L"");
    wchar_t *buf = (wchar_t *)calloc((size_t)n + 1, sizeof(wchar_t));
    MultiByteToWideChar(CP_UTF8, 0, s, len, buf, n);
    return buf;
}

static void disable_eco_qos(void) {
    PROCESS_POWER_THROTTLING_STATE st = {0};
    st.Version = PROCESS_POWER_THROTTLING_CURRENT_VERSION;
    st.ControlMask = PROCESS_POWER_THROTTLING_EXECUTION_SPEED;
    st.StateMask = 0;
    SetProcessInformation(GetCurrentProcess(), ProcessPowerThrottling, &st, sizeof(st));
}

// ============================================================================
// DPAPI-encrypted password vault (%APPDATA%\LiteBrowserBlood\vault.bin)
// ============================================================================
static void get_appdata_subpath(const wchar_t *rel, wchar_t *out, size_t cap) {
    wchar_t appdata[MAX_PATH] = {0};
    GetEnvironmentVariableW(L"APPDATA", appdata, MAX_PATH);
    _snwprintf(out, cap, L"%ls\\LiteBrowserBlood\\%ls", appdata[0] ? appdata : L".", rel);
}

static char *load_vault_json(uint64_t *out_count) {
    *out_count = 0;
    wchar_t path[MAX_PATH]; get_appdata_subpath(L"vault.bin", path, MAX_PATH);
    HANDLE f = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    if (f == INVALID_HANDLE_VALUE) return _strdup("[]");
    DWORD sz = GetFileSize(f, NULL);
    if (sz == 0 || sz > 4 * 1024 * 1024) { CloseHandle(f); return _strdup("[]"); }
    BYTE *enc = (BYTE *)malloc(sz); DWORD rd = 0;
    ReadFile(f, enc, sz, &rd, NULL); CloseHandle(f);
    DATA_BLOB in_b = { rd, enc }, out_b = { 0, NULL };
    char *res = NULL;
    if (CryptUnprotectData(&in_b, NULL, NULL, NULL, NULL, 0, &out_b)) {
        res = (char *)malloc(out_b.cbData + 1);
        memcpy(res, out_b.pbData, out_b.cbData); res[out_b.cbData] = 0;
        LocalFree(out_b.pbData);
        const char *p = res;
        while ((p = strstr(p, "\"url\":")) != NULL) { (*out_count)++; p += 6; }
    } else res = _strdup("[]");
    free(enc);
    return res;
}

static void save_vault_json(const char *json) {
    wchar_t path[MAX_PATH]; get_appdata_subpath(L"vault.bin", path, MAX_PATH);
    DATA_BLOB in_b = { (DWORD)strlen(json), (BYTE *)json }, out_b = { 0, NULL };
    if (!CryptProtectData(&in_b, L"LiteBrowserBloodVault", NULL, NULL, NULL, 0, &out_b)) return;
    HANDLE f = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
    if (f != INVALID_HANDLE_VALUE) { DWORD wr = 0; WriteFile(f, out_b.pbData, out_b.cbData, &wr, NULL); CloseHandle(f); }
    LocalFree(out_b.pbData);
}

static void json_append_escaped(char **buf, size_t *len, size_t *cap, const char *s) {
    size_t need = strlen(s) * 6 + 16;
    if (*len + need >= *cap) { *cap = (*cap + need) * 2; *buf = (char *)realloc(*buf, *cap); }
    for (const char *p = s; *p; p++) {
        unsigned char c = (unsigned char)*p;
        if (c == '"' || c == '\\') { (*buf)[(*len)++] = '\\'; (*buf)[(*len)++] = (char)c; }
        else if (c == '\n') { (*buf)[(*len)++] = '\\'; (*buf)[(*len)++] = 'n'; }
        else if (c == '\r') { (*buf)[(*len)++] = '\\'; (*buf)[(*len)++] = 'r'; }
        else if (c == '\t') { (*buf)[(*len)++] = '\\'; (*buf)[(*len)++] = 't'; }
        else if (c == '<')  { memcpy(*buf + *len, "\\u003c", 6); *len += 6; }
        else if (c >= 0x20) { (*buf)[(*len)++] = (char)c; }
    }
    (*buf)[*len] = 0;
}

static void vault_add_entry(const char *title, const char *url, const char *user, const char *pass) {
    uint64_t cnt = 0; char *cur = load_vault_json(&cnt);
    size_t cap = strlen(cur) + 2048; char *next = (char *)malloc(cap);
    size_t len = strlen(cur);
    while (len > 0 && (cur[len - 1] == ']' || cur[len - 1] == ' ' || cur[len - 1] == '\n')) len--;
    memcpy(next, cur, len); next[len] = 0;
    if (len <= 1) { next[0] = '['; len = 1; next[1] = 0; } else { next[len++] = ','; next[len] = 0; }
    const char *p1 = "{\"name\":\""; memcpy(next + len, p1, strlen(p1)); len += strlen(p1); json_append_escaped(&next, &len, &cap, title[0] ? title : url);
    const char *p2 = "\",\"url\":\""; memcpy(next + len, p2, strlen(p2)); len += strlen(p2); json_append_escaped(&next, &len, &cap, url);
    const char *p3 = "\",\"username\":\""; memcpy(next + len, p3, strlen(p3)); len += strlen(p3); json_append_escaped(&next, &len, &cap, user);
    const char *p4 = "\",\"password\":\""; memcpy(next + len, p4, strlen(p4)); len += strlen(p4); json_append_escaped(&next, &len, &cap, pass);
    const char *p5 = "\"}]"; memcpy(next + len, p5, strlen(p5)); len += strlen(p5); next[len] = 0;
    save_vault_json(next);
    SecureZeroMemory(next, cap); free(next);
    SecureZeroMemory(cur, strlen(cur)); free(cur);
}

static char *load_vault_redacted_json(uint64_t *out_count) {
    char *raw = load_vault_json(out_count);
    size_t cap = strlen(raw) + 64, len = 0;
    char *out = (char *)malloc(cap);
    const char *p = raw;
    while (*p) {
        if (strncmp(p, "\"password\":\"", 12) == 0) {
            if (len + 16 >= cap) { cap *= 2; out = (char *)realloc(out, cap); }
            memcpy(out + len, "\"password\":\"\"", 13); len += 13;
            p += 12;
            while (*p && *p != '"') { if (*p == '\\' && p[1]) p += 2; else p++; }
            if (*p == '"') p++;
        } else {
            if (len + 4 >= cap) { cap *= 2; out = (char *)realloc(out, cap); }
            out[len++] = *p++;
        }
    }
    out[len] = 0;
    SecureZeroMemory(raw, strlen(raw)); free(raw);
    return out;
}

static BOOL vault_get_password_by_index(int target_idx, char *out, size_t cap) {
    uint64_t cnt = 0; char *raw = load_vault_json(&cnt);
    const char *p = raw; int cur = 0; BOOL ok = FALSE;
    while ((p = strstr(p, "\"password\":\"")) != NULL) {
        p += 12;
        if (cur == target_idx) {
            size_t i = 0;
            while (*p && *p != '"' && i + 1 < cap) {
                if (*p == '\\' && p[1]) { p++; out[i++] = *p++; }
                else out[i++] = *p++;
            }
            out[i] = 0; ok = TRUE; break;
        }
        cur++;
    }
    SecureZeroMemory(raw, strlen(raw)); free(raw);
    return ok;
}

static void vault_delete_entry(int target_idx) {
    uint64_t cnt = 0; char *raw = load_vault_json(&cnt);
    size_t cap = strlen(raw) + 64, len = 0;
    char *out = (char *)malloc(cap); out[len++] = '[';
    const char *p = raw; int cur = 0, kept = 0;
    while (*p) {
        while (*p && *p != '{') p++;
        if (*p != '{') break;
        const char *start = p; int depth = 0; BOOL in_str = FALSE;
        while (*p) {
            if (*p == '"' && (p == start || p[-1] != '\\')) in_str = !in_str;
            else if (!in_str) { if (*p == '{') depth++; else if (*p == '}' && --depth == 0) { p++; break; } }
            p++;
        }
        if (cur != target_idx) {
            size_t obj_len = (size_t)(p - start);
            if (len + obj_len + 8 >= cap) { cap = (cap + obj_len + 8) * 2; out = (char *)realloc(out, cap); }
            if (kept > 0) out[len++] = ',';
            memcpy(out + len, start, obj_len); len += obj_len; kept++;
        }
        cur++;
    }
    out[len++] = ']'; out[len] = 0;
    save_vault_json(out);
    SecureZeroMemory(out, cap); free(out);
    SecureZeroMemory(raw, strlen(raw)); free(raw);
}

static BOOL copy_text_to_clipboard(HWND hwnd, const char *utf8) {
    wchar_t *w = utf8_to_wstr(utf8, -1);
    size_t bytes = (wcslen(w) + 1) * sizeof(wchar_t);
    BOOL ok = FALSE;
    if (OpenClipboard(hwnd)) {
        EmptyClipboard();
        HGLOBAL hg = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if (hg) {
            void *dst = GlobalLock(hg);
            if (dst) { memcpy(dst, w, bytes); GlobalUnlock(hg); ok = (SetClipboardData(CF_UNICODETEXT, hg) != NULL); }
        }
        CloseClipboard();
    }
    SecureZeroMemory(w, bytes); free(w);
    return ok;
}

// ============================================================================
// Taskbar AppUserModelID + PiP Adoption
// ============================================================================
static const PROPERTYKEY PKEY_AUMID = { { 0x9F4C2855, 0x9F79, 0x4B39, { 0xA8, 0xD0, 0xE1, 0xD4, 0x2D, 0xE1, 0xD5, 0xF3 } }, 5 };
static const PROPERTYKEY PKEY_NAME  = { { 0x9F4C2855, 0x9F79, 0x4B39, { 0xA8, 0xD0, 0xE1, 0xD4, 0x2D, 0xE1, 0xD5, 0xF3 } }, 4 };
static const PROPERTYKEY PKEY_ICON  = { { 0x9F4C2855, 0x9F79, 0x4B39, { 0xA8, 0xD0, 0xE1, 0xD4, 0x2D, 0xE1, 0xD5, 0xF3 } }, 3 };

static void apply_app_identity(HWND hwnd) {
    IPropertyStore *ps = NULL;
    if (FAILED(SHGetPropertyStoreForWindow(hwnd, &IID_IPropertyStore, (void **)&ps)) || !ps) return;
    PROPVARIANT pv; PropVariantInit(&pv); pv.vt = VT_LPWSTR;
    pv.pwszVal = L"LiteBrowserBlood.Browser"; ps->lpVtbl->SetValue(ps, &PKEY_AUMID, &pv);
    pv.pwszVal = L"LiteBrowser Blood";        ps->lpVtbl->SetValue(ps, &PKEY_NAME, &pv);
    wchar_t exe[MAX_PATH] = {0}, ico[MAX_PATH + 8] = {0};
    if (GetModuleFileNameW(NULL, exe, MAX_PATH) > 0) {
        _snwprintf(ico, MAX_PATH + 8, L"%ls,0", exe);
        pv.pwszVal = ico; ps->lpVtbl->SetValue(ps, &PKEY_ICON, &pv);
    }
    ps->lpVtbl->Commit(ps); ps->lpVtbl->Release(ps);
}

// ============================================================================
// Constants & State
// ============================================================================
#define MAX_TABS 48
#define MAX_CLOSED 16
#define MAX_SUGGEST 8
#define MAX_DOWNLOADS 48
#define MAX_BM_BAR 16
#define ID_OMNIBOX 101
#define ID_FIND_EDIT 102
#define ID_PALETTE_EDIT 103
#define ID_PALETTE_LIST 104

#define TIMER_RAM 1
#define TIMER_PIP_ADOPT 2
#define TIMER_DL_SHAKE 3
#define TIMER_TAB_SLEEP 4

#define WM_APP_OMNI_ENTER   (WM_APP + 50)
#define WM_APP_FOCUS_OMNI   (WM_APP + 51)
#define WM_APP_NEW_TAB      (WM_APP + 52)
#define WM_APP_CLOSE_TAB    (WM_APP + 53)
#define WM_APP_SUGGEST_NAV  (WM_APP + 54)
#define WM_APP_SUGGEST_TAB  (WM_APP + 55)
#define WM_APP_SUGGEST_ESC  (WM_APP + 56)
#define WM_APP_SUGGEST_DATA (WM_APP + 57)
#define WM_APP_FILTERS_DONE (WM_APP + 58)
#define WM_APP_FIND_ENTER   (WM_APP + 59)
#define WM_APP_FIND_ESC     (WM_APP + 60)
#define WM_APP_SHORTCUT     (WM_APP + 61)
#define WM_APP_PALETTE_EXEC (WM_APP + 62)
#define WM_APP_PALETTE_ESC  (WM_APP + 63)
#define WM_APP_RAM_UPDATED  (WM_APP + 64)
#define WM_APP_IMPORT_COOKIES_FILE (WM_APP + 65)
#define WM_APP_VAULT_AUTH   (WM_APP + 66)
#define WM_APP_UPDATE_STATE (WM_APP + 67)

#define BLOOD_VERSION "0.1.4.1"
#define LBTB_MAGIC    0x4C425442UL

enum {
    SC_NEW_TAB = 1, SC_NEW_PRIVATE, SC_CLOSE_TAB, SC_REOPEN_TAB, SC_FOCUS_OMNI,
    SC_NEXT_TAB, SC_PREV_TAB, SC_RELOAD, SC_FIND, SC_HISTORY, SC_DOWNLOADS,
    SC_PASSWORDS, SC_SETTINGS, SC_BOOKMARKS_BAR, SC_COMMAND_PALETTE, SC_READER,
    SC_ZOOM_IN, SC_ZOOM_OUT, SC_ZOOM_RESET, SC_BACK, SC_FWD,
    SC_SLEEP_BG, SC_DISCARD_BG, SC_TOGGLE_VERT, SC_TOGGLE_PIP, SC_TOGGLE_LOWRAM,
    SC_UPDATE_ADBLOCK, SC_TAB_SLEEP, SC_TAB_DISCARD, SC_TAB_DUP, SC_TAB_CLOSE_OTHERS,
    SC_TOGGLE_SPLIT,
    SC_SE_BASE = 200, SC_DL_OPEN_BASE = 300
};

// Blood Crimson Dark Palette
#define COL_TITLE_BG  RGB(16, 14, 18)
#define COL_NAV_BG    RGB(26, 23, 30)
#define COL_TAB_ACT   RGB(38, 32, 42)
#define COL_TAB_INACT RGB(22, 19, 25)
#define COL_TAB_HOV   RGB(48, 40, 52)
#define COL_INPUT_BG  RGB(17, 15, 20)
#define COL_BORDER    RGB(62, 44, 54)
#define COL_TEXT      RGB(240, 236, 240)
#define COL_MUTED     RGB(154, 142, 152)
#define COL_CRIMSON   RGB(200, 27, 50)
#define COL_GREEN     RGB(30, 146, 98)
#define COL_RED       RGB(216, 36, 48)
#define COL_PILL_BG   RGB(38, 33, 44)

typedef enum {
    HIT_NONE = 0, HIT_TAB, HIT_TAB_CLOSE, HIT_NEW_TAB,
    HIT_WIN_MIN, HIT_WIN_MAX, HIT_WIN_CLOSE,
    HIT_BACK, HIT_FWD, HIT_RELOAD, HIT_ENGINE,
    HIT_READER, HIT_DARK, HIT_ADBLOCK, HIT_STAR, HIT_DOWNLOADS, HIT_MENU,
    HIT_BM_ITEM, HIT_FIND_PREV, HIT_FIND_NEXT, HIT_FIND_CLOSE,
    HIT_BANNER_OK, HIT_BANNER_NO, HIT_BANNER_NEVER
} HitKind;

typedef struct { HitKind kind; int index; RECT rc; } HitBox;

typedef struct {
    int id;
    char url[2048];
    char title[256];
    void *controller;
    void *webview;
    BOOL is_private;
    BOOL sleeping;
    BOOL discarded;
    BOOL ab_filter_attached;
    DWORD last_active;
    double zoom;
    int blocked_count;
} Tab;

typedef struct { char label[256]; char sublabel[96]; char url[1024]; int kind; int tab_idx; } SuggestItem;
typedef struct { char filename[256]; char path[MAX_PATH]; char url[1024]; uint64_t received; uint64_t total; char state[24]; } DlItem;
typedef struct { char title[128]; char url[1024]; } BmItem;

typedef enum { BANNER_NONE = 0, BANNER_DOWNLOAD, BANNER_PERMISSION, BANNER_PASSWORD, BANNER_VERTICAL, BANNER_UPDATE } BannerKind;

typedef struct {
    uint64_t brain;
    HWND hwnd;
    HWND omnibox;
    HWND find_edit;
    HWND suggest_popup;
    HWND palette_popup;
    HWND palette_edit;
    HWND palette_list;
    HFONT font_ui, font_sm, font_bold, font_icon, font_icon_sm;
    HANDLE font_mem_h;
    HBRUSH br_input, br_popup;
    HICON icon_big, icon_sm;
    int dpi;

    void *env;
    UINT32 wv_pid;
    Tab tabs[MAX_TABS];
    int tab_count, active_tab, next_tab_id;
    int split_tab;
    double split_ratio;
    BOOL dragging_split;
    char closed_urls[MAX_CLOSED][2048];
    int closed_count;

    SuggestItem suggests[MAX_SUGGEST];
    int suggest_count, suggest_sel;
    volatile LONG suggest_seq;
    CRITICAL_SECTION suggest_cs;
    char remote_sug[6][256];
    int remote_sug_count;
    LONG remote_sug_seq;

    DlItem downloads[MAX_DOWNLOADS];
    int dl_count;
    BOOL dl_unread_dot;
    DWORD dl_shake_start;

    BmItem bm_bar[MAX_BM_BAR];
    int bm_bar_count;

    // Silent in-browser banner state (downloads / permissions / passwords / vertical tabs)
    BannerKind banner_kind;
    char banner_site[256];
    char banner_detail[256];
    char banner_perm_key[320];
    void *banner_args;
    void *banner_deferral;
    char banner_dl_path[MAX_PATH];
    char banner_pw_title[256], banner_pw_url[1024], banner_pw_user[256], banner_pw_pass[256];
    BOOL banner_is_private;

    BOOL find_visible;
    int palette_cmd_ids[32];
    int palette_tab_idxs[32];
    int palette_count;

    double shell_mb, wv_mb;
    volatile LONG ram_stop;
    BOOL suppress_omni;
    BOOL dragging_sidebar;
    int vtab_scroll;
    char toast[128];
    DWORD toast_until;
    int pip_adopt_ticks;
    HitKind last_menu_hit;
    DWORD last_menu_dismiss_ms;
    int ctx_tab_idx;

    HitBox hits[200];
    int hit_count;
    HitKind hover_kind;
    int hover_idx;

    // Windows Hello vault verification state
    DWORD vault_unlock_until;
    int pending_pw_action; // 1=reveal, 2=copy
    int pending_pw_tab_id;
    int pending_pw_idx;

    // Auto-updater state
    char upd_version[48];
    char upd_url[1024];
    char upd_notes[2048];
    BOOL upd_downloading;

    // Draggable tab state
    int drag_tab_idx;
    BOOL drag_active;
    BOOL drag_outside;
    POINT drag_start;
    POINT drag_cur;

    // Startup args (for torn-off tabs & default browser URL launch)
    char startup_url[2048];
    BOOL startup_private;
    BOOL has_startup_pos;
    int startup_x, startup_y;
} App;

static App g_app;

static int sc(int px) { return (px * g_app.dpi + 48) / 96; }
static int tab_bar_h(void) { return sc(38); }
static int nav_bar_h(void) { return sc(42); }
static int bm_bar_h(void) { return lb_get_flag(g_app.brain, (const uint8_t *)"show_bookmarks_bar", 18) ? sc(28) : 0; }
static int banner_h(void) { return (g_app.banner_kind != BANNER_NONE) ? sc(34) : 0; }
static int find_bar_h(void) { return g_app.find_visible ? sc(34) : 0; }
static int sidebar_w(void) {
    if (!lb_get_flag(g_app.brain, (const uint8_t *)"vertical_tabs", 13)) return 0;
    int w = lb_get_sidebar_width(g_app.brain);
    if (w < 196) w = 196; if (w > 440) w = 440;
    return sc(w);
}

static RECT content_rect(void) {
    RECT rc; GetClientRect(g_app.hwnd, &rc);
    int sb = sidebar_w();
    if (sb > 0) { rc.left = sb; rc.top = tab_bar_h() + bm_bar_h() + banner_h() + find_bar_h(); }
    else { rc.top = tab_bar_h() + nav_bar_h() + bm_bar_h() + banner_h() + find_bar_h(); }
    return rc;
}

static void repaint(void) { InvalidateRect(g_app.hwnd, NULL, FALSE); }
static void set_toast(const char *msg) {
    strncpy(g_app.toast, msg, sizeof(g_app.toast) - 1);
    g_app.toast_until = GetTickCount() + 2600;
    repaint();
}

static void navigate_tab(int idx, const char *url);
static void create_tab_webview(int idx);
static void open_new_tab_ex(const char *url, BOOL is_private);
static void switch_to_tab(int idx);
static void close_tab(int idx);
static void layout_ui(void);
static void hide_popups(void);
static void update_suggestions(void);
static void handle_shortcut(int sc_id);
static void refresh_bookmarks_bar(void);

static DWORD WINAPI update_download_thread(LPVOID param);
static void spawn_update_check(BOOL manual, DWORD delay_ms);
static void move_tab_index(int from, int to);
static void tear_off_or_merge_tab(int idx, POINT screen_pt);

static char *detect_browsers_json(void);
static void import_browser_profile(void *wv, const char *id, BOOL do_bm, BOOL do_hist, BOOL do_pw);
static int  import_bookmarks_html_text(const char *html);
static int  import_passwords_csv_text(const char *csv);

static void sync_omnibox(void) {
    if (g_app.active_tab < 0 || g_app.active_tab >= g_app.tab_count) return;
    const char *u = g_app.tabs[g_app.active_tab].url;
    const char *disp = (strcmp(u, "lite://newtab") == 0) ? "" : u;
    wchar_t *wu = utf8_to_wstr(disp, -1);
    g_app.suppress_omni = TRUE;
    SetWindowTextW(g_app.omnibox, wu);
    g_app.suppress_omni = FALSE;
    free(wu);
}

static void clear_active_banner(BOOL accept) {
    if (g_app.banner_kind == BANNER_DOWNLOAD && g_app.banner_args && g_app.banner_deferral) {
        void **avt = *(void ***)g_app.banner_args;
        ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))avt[5])(g_app.banner_args, accept ? FALSE : TRUE);
        void **dvt = *(void ***)g_app.banner_deferral;
        ((HRESULT (STDMETHODCALLTYPE *)(void *))dvt[3])(g_app.banner_deferral);
        com_release(g_app.banner_args); com_release(g_app.banner_deferral);
    } else if (g_app.banner_kind == BANNER_PERMISSION && g_app.banner_args && g_app.banner_deferral) {
        if (!g_app.banner_is_private && g_app.banner_perm_key[0]) {
            lb_set_permission(g_app.brain, (const uint8_t *)g_app.banner_perm_key, strlen(g_app.banner_perm_key), accept ? 1 : 0);
        }
        void **avt = *(void ***)g_app.banner_args;
        ((HRESULT (STDMETHODCALLTYPE *)(void *, int))avt[7])(g_app.banner_args, accept ? 1 : 2);
        void **dvt = *(void ***)g_app.banner_deferral;
        ((HRESULT (STDMETHODCALLTYPE *)(void *))dvt[3])(g_app.banner_deferral);
        com_release(g_app.banner_args); com_release(g_app.banner_deferral);
    } else if (g_app.banner_kind == BANNER_PASSWORD && accept) {
        vault_add_entry(g_app.banner_pw_title, g_app.banner_pw_url, g_app.banner_pw_user, g_app.banner_pw_pass);
        set_toast("Saved login to vault");
    } else if (g_app.banner_kind == BANNER_UPDATE && accept && !g_app.upd_downloading && g_app.upd_url[0]) {
        g_app.upd_downloading = TRUE;
        set_toast("Downloading Blood update...");
        HANDLE uth = CreateThread(NULL, 0, update_download_thread, NULL, 0, NULL);
        if (uth) CloseHandle(uth);
    }
    SecureZeroMemory(g_app.banner_pw_pass, sizeof(g_app.banner_pw_pass));
    g_app.banner_args = NULL; g_app.banner_deferral = NULL;
    g_app.banner_kind = BANNER_NONE;
    layout_ui(); repaint();
}

// ============================================================================
// Auto-PiP + Taskbar Adoption
// ============================================================================
typedef struct { void *ctrl; int tab_id; } PipHideCtx;
static HRESULT on_pip_enter_done(void *ctx, void *hr_p, void *res_p) {
    (void)hr_p; (void)res_p;
    PipHideCtx *pc = (PipHideCtx *)ctx;
    int active_id = (g_app.active_tab >= 0 && g_app.active_tab < g_app.tab_count) ? g_app.tabs[g_app.active_tab].id : -1;
    if (pc->tab_id != active_id && pc->ctrl) {
        void **cvt = *(void ***)pc->ctrl;
        ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))cvt[4])(pc->ctrl, FALSE);
    }
    com_release(pc->ctrl); free(pc); return S_OK;
}
static void try_enter_pip_then_hide(void *wv, void *ctrl, int tab_id) {
    if (!wv || !ctrl) return;
    static const wchar_t *CDP_ENTER =
        L"{\"expression\":\"(async()=>{try{if(document.pictureInPictureElement)return;for(const v of document.querySelectorAll('video')){if(!v.paused&&!v.ended&&v.readyState>=2){v.removeAttribute('disablePictureInPicture');await v.requestPictureInPicture();return;}}}catch(_){}})()\",\"userGesture\":true,\"awaitPromise\":true}";
    PipHideCtx *pc = (PipHideCtx *)malloc(sizeof(PipHideCtx));
    com_addref(ctrl); pc->ctrl = ctrl; pc->tab_id = tab_id;
    void **wvt = *(void ***)wv;
    ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, LPCWSTR, void *))wvt[36])(wv, L"Runtime.evaluate", CDP_ENTER, make_handler(on_pip_enter_done, pc));
    g_app.pip_adopt_ticks = 12; SetTimer(g_app.hwnd, TIMER_PIP_ADOPT, 250, NULL);
}
static void try_exit_pip_on_focus(void *wv) {
    if (!wv) return;
    void **wvt = *(void ***)wv;
    ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, void *))wvt[29])(wv, L"(function(){try{if(document.pictureInPictureElement)document.exitPictureInPicture().catch(()=>{});}catch(_){}})();", NULL);
}
static BOOL CALLBACK enum_pip_windows(HWND hwnd, LPARAM lp) {
    int *found = (int *)lp;
    if (!IsWindowVisible(hwnd)) return TRUE;
    DWORD pid = 0; GetWindowThreadProcessId(hwnd, &pid);
    if (pid != g_app.wv_pid || pid == 0) return TRUE;
    wchar_t cls[64] = {0}; GetClassNameW(hwnd, cls, 64);
    if (wcsncmp(cls, L"Chrome_WidgetWin_", 17) != 0) return TRUE;
    if (GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & WS_EX_TOPMOST) {
        apply_app_identity(hwnd);
        if (g_app.icon_big) SendMessageTimeoutW(hwnd, WM_SETICON, ICON_BIG, (LPARAM)g_app.icon_big, SMTO_ABORTIFHUNG, 100, NULL);
        if (g_app.icon_sm)  SendMessageTimeoutW(hwnd, WM_SETICON, ICON_SMALL, (LPARAM)g_app.icon_sm, SMTO_ABORTIFHUNG, 100, NULL);
        *found = 1;
    }
    return TRUE;
}

// ============================================================================
// WinHTTP + Filter Updater
// ============================================================================
static char *winhttp_get_ex(const char *url_utf8, size_t max_bytes, size_t *out_len) {
    if (out_len) *out_len = 0;
    wchar_t *wurl = utf8_to_wstr(url_utf8, -1);
    URL_COMPONENTS uc = {0}; wchar_t host[256] = {0}, path[1024] = {0};
    uc.dwStructSize = sizeof(uc); uc.lpszHostName = host; uc.dwHostNameLength = 256; uc.lpszUrlPath = path; uc.dwUrlPathLength = 1024;
    if (!WinHttpCrackUrl(wurl, 0, 0, &uc)) { free(wurl); return NULL; }
    free(wurl);
    HINTERNET ses = WinHttpOpen(L"LiteBrowserBlood/0.1.4.1", WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, NULL, NULL, 0);
    if (!ses) return NULL;
    int rto = (max_bytes > 1024 * 1024) ? 20000 : 5000;
    WinHttpSetTimeouts(ses, 4000, 4000, 4000, rto);
    HINTERNET con = WinHttpConnect(ses, host, uc.nPort, 0);
    if (!con) { WinHttpCloseHandle(ses); return NULL; }
    HINTERNET req = WinHttpOpenRequest(con, L"GET", path, NULL, WINHTTP_NO_REFERER, WINHTTP_DEFAULT_ACCEPT_TYPES, (uc.nScheme == INTERNET_SCHEME_HTTPS) ? WINHTTP_FLAG_SECURE : 0);
    if (!req) { WinHttpCloseHandle(con); WinHttpCloseHandle(ses); return NULL; }
    char *out = NULL;
    if (WinHttpSendRequest(req, NULL, 0, NULL, 0, 0, 0) && WinHttpReceiveResponse(req, NULL)) {
        size_t cap = 4096, len = 0; out = (char *)malloc(cap); DWORD avail = 0;
        while (WinHttpQueryDataAvailable(req, &avail) && avail > 0) {
            if (len + avail + 1 > max_bytes) break;
            if (len + avail + 1 > cap) { cap = (len + avail + 1) * 2; out = (char *)realloc(out, cap); }
            DWORD rd = 0; if (!WinHttpReadData(req, out + len, avail, &rd) || rd == 0) break;
            len += rd;
        }
        out[len] = 0;
        if (out_len) *out_len = len;
    }
    WinHttpCloseHandle(req); WinHttpCloseHandle(con); WinHttpCloseHandle(ses);
    return out;
}

static char *winhttp_get(const char *url_utf8, size_t max_bytes) {
    return winhttp_get_ex(url_utf8, max_bytes, NULL);
}

static DWORD WINAPI filter_update_thread(LPVOID lp) {
    (void)lp;
    static const struct { const char *url; const wchar_t *fname; } LISTS[] = {
        { "https://easylist.to/easylist/easylist.txt", L"easylist.txt" },
        { "https://easylist.to/easylist/easyprivacy.txt", L"easyprivacy.txt" },
        { "https://filters.adtidy.org/extension/ublock/filters/3.txt", L"adguard_tracking.txt" },
        { "https://cdn.jsdelivr.net/gh/hagezi/dns-blocklists@latest/adblock/light.txt", L"hagezi_light.txt" },
        { "https://urlhaus.abuse.ch/downloads/hostfile/", L"urlhaus.txt" },
    };
    wchar_t fdir[MAX_PATH]; get_appdata_subpath(L"filters", fdir, MAX_PATH); CreateDirectoryW(fdir, NULL);
    int ok_cnt = 0;
    for (int i = 0; i < 5; i++) {
        char *body = winhttp_get(LISTS[i].url, 8 * 1024 * 1024);
        if (body && body[0]) {
            wchar_t fp[MAX_PATH]; _snwprintf(fp, MAX_PATH, L"%ls\\%ls", fdir, LISTS[i].fname);
            HANDLE f = CreateFileW(fp, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
            if (f != INVALID_HANDLE_VALUE) { DWORD wr = 0; WriteFile(f, body, (DWORD)strlen(body), &wr, NULL); CloseHandle(f); }
            ok_cnt++;
        }
        free(body);
    }
    PostMessageW(g_app.hwnd, WM_APP_FILTERS_DONE, (WPARAM)ok_cnt, 0);
    return 0;
}

static void load_cached_filters_from_disk(void) {
    wchar_t fdir[MAX_PATH], pat[MAX_PATH];
    get_appdata_subpath(L"filters", fdir, MAX_PATH); _snwprintf(pat, MAX_PATH, L"%ls\\*.txt", fdir);
    WIN32_FIND_DATAW fd; HANDLE h = FindFirstFileW(pat, &fd);
    if (h == INVALID_HANDLE_VALUE) return;
    do {
        wchar_t fp[MAX_PATH]; _snwprintf(fp, MAX_PATH, L"%ls\\%ls", fdir, fd.cFileName);
        HANDLE f = CreateFileW(fp, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
        if (f != INVALID_HANDLE_VALUE) {
            DWORD sz = GetFileSize(f, NULL);
            if (sz > 0 && sz < 8 * 1024 * 1024) {
                uint8_t *buf = (uint8_t *)malloc(sz); DWORD rd = 0; ReadFile(f, buf, sz, &rd, NULL);
                lb_load_filter_buffer(g_app.brain, buf, rd, wcsstr(fd.cFileName, L"urlhaus") != NULL ? 1 : 0);
                free(buf);
            }
            CloseHandle(f);
        }
    } while (FindNextFileW(h, &fd));
    FindClose(h);
    // Trim temporary filter-parsing pages out of our shell working set immediately
    EmptyWorkingSet(GetCurrentProcess());
}

// ============================================================================
// Live Search Suggestions + Local Bookmarks & History Dropdown
// ============================================================================
typedef struct { LONG seq; char url[1024]; } SugTask;
static DWORD WINAPI suggest_fetch_thread(LPVOID lp) {
    SugTask *st = (SugTask *)lp; Sleep(130);
    if (InterlockedCompareExchange(&g_app.suggest_seq, 0, 0) != st->seq) { free(st); return 0; }
    char *body = winhttp_get(st->url, 64 * 1024);
    if (!body || InterlockedCompareExchange(&g_app.suggest_seq, 0, 0) != st->seq) { free(body); free(st); return 0; }
    const char *p = strchr(body, '['); if (p) p = strchr(p + 1, '[');
    char items[6][256]; int cnt = 0;
    if (p) {
        p++;
        while (*p && *p != ']' && cnt < 6) {
            while (*p && *p != '"' && *p != ']') p++;
            if (*p != '"') break; p++; int k = 0;
            while (*p && *p != '"' && k < 250) { if (*p == '\\' && p[1]) p++; items[cnt][k++] = *p++; }
            items[cnt][k] = 0; if (*p == '"') p++; if (k > 0) cnt++;
        }
    }
    free(body);
    if (cnt > 0 && InterlockedCompareExchange(&g_app.suggest_seq, 0, 0) == st->seq) {
        EnterCriticalSection(&g_app.suggest_cs);
        g_app.remote_sug_seq = st->seq; g_app.remote_sug_count = cnt;
        for (int i = 0; i < cnt; i++) strcpy(g_app.remote_sug[i], items[i]);
        LeaveCriticalSection(&g_app.suggest_cs);
        PostMessageW(g_app.hwnd, WM_APP_SUGGEST_DATA, (WPARAM)st->seq, 0);
    }
    free(st); return 0;
}

static void hide_popups(void) {
    ShowWindow(g_app.suggest_popup, SW_HIDE);
    ShowWindow(g_app.palette_popup, SW_HIDE);
    g_app.suggest_sel = -1;
}

static void layout_suggest_popup(void) {
    if (g_app.suggest_count <= 0) { ShowWindow(g_app.suggest_popup, SW_HIDE); g_app.suggest_sel = -1; return; }
    RECT or; GetWindowRect(g_app.omnibox, &or);
    int ph = g_app.suggest_count * sc(34) + sc(12);
    int pw = (or.right - or.left) + sc(24); if (pw < sc(340)) pw = sc(340);
    int px = or.left - sc(12), py = or.bottom + sc(8);
    HMONITOR mon = MonitorFromPoint((POINT){px, py}, MONITOR_DEFAULTTONEAREST);
    MONITORINFO mi = { sizeof(mi) };
    if (GetMonitorInfoW(mon, &mi)) {
        if (px + pw > mi.rcWork.right - 8) px = mi.rcWork.right - pw - 8;
        if (px < mi.rcWork.left + 8) px = mi.rcWork.left + 8;
    }
    MoveWindow(g_app.suggest_popup, px, py, pw, ph, TRUE);
    ShowWindow(g_app.suggest_popup, SW_SHOWNOACTIVATE);
    InvalidateRect(g_app.suggest_popup, NULL, FALSE);
}

static void update_suggestions(void) {
    if (g_app.suppress_omni) return;
    LONG seq = InterlockedIncrement(&g_app.suggest_seq);
    if (GetFocus() != g_app.omnibox) { ShowWindow(g_app.suggest_popup, SW_HIDE); return; }
    wchar_t wbuf[512] = {0}; GetWindowTextW(g_app.omnibox, wbuf, 512);
    char *raw = wstr_to_utf8(wbuf);
    if (!raw[0]) { free(raw); g_app.suggest_count = 0; ShowWindow(g_app.suggest_popup, SW_HIDE); return; }

    g_app.suggest_count = 0; g_app.suggest_sel = -1;
    // 1. Open tabs
    for (int i = 0; i < g_app.tab_count && g_app.suggest_count < 2; i++) {
        if (i == g_app.active_tab) continue;
        if (strstr(g_app.tabs[i].title, raw) || strstr(g_app.tabs[i].url, raw)) {
            SuggestItem *it = &g_app.suggests[g_app.suggest_count++];
            strncpy(it->label, g_app.tabs[i].title, sizeof(it->label) - 1);
            strcpy(it->sublabel, "Switch to tab");
            strncpy(it->url, g_app.tabs[i].url, sizeof(it->url) - 1);
            it->kind = 0; it->tab_idx = i;
        }
    }
    // 2. Local Bookmarks & History from Blood
    uint8_t tsv[4096];
    uint32_t tn = lb_local_suggestions(g_app.brain, (const uint8_t *)raw, strlen(raw), tsv, sizeof(tsv) - 1);
    tsv[tn] = 0;
    char *line = (char *)tsv;
    while (*line && g_app.suggest_count < 5) {
        char *nl = strchr(line, '\n'); if (nl) *nl = 0;
        char *c1 = strchr(line, '\t');
        char *c2 = c1 ? strchr(c1 + 1, '\t') : NULL;
        char *c3 = c2 ? strchr(c2 + 1, '\t') : NULL;
        if (c1 && c2 && c3) {
            *c1 = 0; *c2 = 0; *c3 = 0;
            SuggestItem *it = &g_app.suggests[g_app.suggest_count++];
            strncpy(it->label, c1 + 1, sizeof(it->label) - 1);
            strncpy(it->sublabel, c2 + 1, sizeof(it->sublabel) - 1);
            strncpy(it->url, c3 + 1, sizeof(it->url) - 1);
            it->kind = (line[0] == 'B') ? 2 : 3;
            it->tab_idx = -1;
        }
        if (!nl) break;
        line = nl + 1;
    }

    BOOL is_priv = (g_app.active_tab >= 0 && g_app.tabs[g_app.active_tab].is_private);
    BOOL looks_url = (strstr(raw, "://") != NULL) || (strncmp(raw, "lite:", 5) == 0) || (strchr(raw, '.') != NULL && strchr(raw, ' ') == NULL);
    if (!is_priv && !looks_url && strlen(raw) >= 2) {
        SugTask *st = (SugTask *)calloc(1, sizeof(SugTask)); st->seq = seq;
        uint32_t un = lb_get_suggest_url(g_app.brain, (const uint8_t *)raw, strlen(raw), (uint8_t *)st->url, sizeof(st->url) - 1);
        st->url[un] = 0;
        if (un > 0) { HANDLE th = CreateThread(NULL, 0, suggest_fetch_thread, st, 0, NULL); if (th) CloseHandle(th); else free(st); }
        else free(st);
    }
    free(raw);
    layout_suggest_popup();
}

static void merge_remote_suggestions(LONG seq) {
    if (InterlockedCompareExchange(&g_app.suggest_seq, 0, 0) != seq || GetFocus() != g_app.omnibox) return;
    char items[6][256]; int cnt = 0;
    EnterCriticalSection(&g_app.suggest_cs);
    if (g_app.remote_sug_seq == seq) { cnt = g_app.remote_sug_count; for (int i = 0; i < cnt; i++) strcpy(items[i], g_app.remote_sug[i]); }
    LeaveCriticalSection(&g_app.suggest_cs);
    if (cnt == 0) return;

    uint8_t eng_name[64]; uint32_t en = lb_get_search_engine_name(g_app.brain, eng_name, sizeof(eng_name) - 1); eng_name[en] = 0;
    int base = 0; while (base < g_app.suggest_count && g_app.suggests[base].kind != 1 && base < 4) base++;
    g_app.suggest_count = base;
    for (int i = 0; i < cnt && g_app.suggest_count < MAX_SUGGEST; i++) {
        SuggestItem *it = &g_app.suggests[g_app.suggest_count++];
        strncpy(it->label, items[i], sizeof(it->label) - 1);
        strncpy(it->sublabel, (const char *)eng_name, sizeof(it->sublabel) - 1);
        uint32_t rn = lb_resolve_omnibox(g_app.brain, (const uint8_t *)items[i], strlen(items[i]), (uint8_t *)it->url, sizeof(it->url) - 1);
        it->url[rn] = 0; it->kind = 1; it->tab_idx = -1;
    }
    layout_suggest_popup();
}

static void execute_suggest(int idx) {
    if (idx < 0 || idx >= g_app.suggest_count) return;
    SuggestItem it = g_app.suggests[idx]; hide_popups();
    if (it.kind == 0) switch_to_tab(it.tab_idx);
    else navigate_tab(g_app.active_tab, it.url);
}

static void tab_complete_suggest(void) {
    if (g_app.suggest_count <= 0) return;
    int idx = (g_app.suggest_sel >= 0 && g_app.suggest_sel < g_app.suggest_count) ? g_app.suggest_sel : 0;
    const char *txt = (g_app.suggests[idx].kind == 1) ? g_app.suggests[idx].label : g_app.suggests[idx].url;
    wchar_t *wt = utf8_to_wstr(txt, -1); int len = (int)wcslen(wt);
    g_app.suppress_omni = TRUE; SetWindowTextW(g_app.omnibox, wt); SendMessageW(g_app.omnibox, EM_SETSEL, len, len); g_app.suppress_omni = FALSE;
    free(wt); update_suggestions();
}

// ============================================================================
// GDI Helpers + Suggestion & Palette Popups
// ============================================================================
static void fill_rect_col(HDC dc, RECT r, COLORREF c) { HBRUSH b = CreateSolidBrush(c); FillRect(dc, &r, b); DeleteObject(b); }
static void round_pill(HDC dc, RECT r, COLORREF fill, COLORREF border, int rad) {
    HBRUSH b = CreateSolidBrush(fill); HPEN p = CreatePen(PS_SOLID, 1, border);
    HGDIOBJ ob = SelectObject(dc, b), op = SelectObject(dc, p);
    RoundRect(dc, r.left, r.top, r.right, r.bottom, rad, rad);
    SelectObject(dc, ob); SelectObject(dc, op); DeleteObject(b); DeleteObject(p);
}
static void draw_txt(HDC dc, const char *utf8, RECT r, HFONT f, COLORREF c, UINT fmt) {
    wchar_t *ws = utf8_to_wstr(utf8, -1); HGDIOBJ of = SelectObject(dc, f); SetTextColor(dc, c);
    DrawTextW(dc, ws, -1, &r, fmt); SelectObject(dc, of); free(ws);
}
static void draw_wtxt(HDC dc, LPCWSTR ws, RECT r, HFONT f, COLORREF c, UINT fmt) {
    HGDIOBJ of = SelectObject(dc, f); SetTextColor(dc, c); DrawTextW(dc, ws, -1, &r, fmt); SelectObject(dc, of);
}

static LRESULT CALLBACK suggest_wnd_proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_ERASEBKGND) return 1;
    if (msg == WM_PAINT) {
        PAINTSTRUCT ps; HDC hdc = BeginPaint(hwnd, &ps); RECT rc; GetClientRect(hwnd, &rc);
        int w = rc.right, h = rc.bottom; HDC mdc = CreateCompatibleDC(hdc); HBITMAP mbmp = CreateCompatibleBitmap(hdc, w, h); HGDIOBJ obmp = SelectObject(mdc, mbmp);
        SetBkMode(mdc, TRANSPARENT); fill_rect_col(mdc, rc, RGB(22, 19, 26));
        HPEN bp = CreatePen(PS_SOLID, 1, COL_BORDER); HGDIOBJ op = SelectObject(mdc, bp);
        MoveToEx(mdc, 0, 0, NULL); LineTo(mdc, w - 1, 0); LineTo(mdc, w - 1, h - 1); LineTo(mdc, 0, h - 1); LineTo(mdc, 0, 0);
        SelectObject(mdc, op); DeleteObject(bp);
        for (int i = 0; i < g_app.suggest_count; i++) {
            int y = sc(6) + i * sc(34);
            RECT rr = { sc(6), y + 1, w - sc(6), y + sc(34) - 1 };
            if (i == g_app.suggest_sel) {
                round_pill(mdc, rr, RGB(46, 36, 48), RGB(84, 54, 66), sc(8));
                round_pill(mdc, (RECT){rr.left + sc(3), rr.top + sc(7), rr.left + sc(6), rr.bottom - sc(7)}, COL_CRIMSON, COL_CRIMSON, sc(2));
            }
            LPCWSTR ico = RI_SEARCH; COLORREF ic = RGB(120, 184, 255);
            if (g_app.suggests[i].kind == 0) { ico = RI_ARROW_RIGHT; ic = RGB(240, 120, 136); }
            else if (g_app.suggests[i].kind == 2) { ico = RI_STAR_FILL; ic = RGB(245, 196, 68); }
            else if (g_app.suggests[i].kind == 3) { ico = RI_REFRESH; ic = COL_MUTED; }
            RECT ir = { rr.left + sc(8), rr.top, rr.left + sc(34), rr.bottom };
            draw_wtxt(mdc, ico, ir, g_app.font_icon_sm, ic, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
            RECT lr = { ir.right + sc(4), rr.top, rr.right - sc(110), rr.bottom };
            draw_txt(mdc, g_app.suggests[i].label, lr, g_app.font_ui, COL_TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX);
            RECT sr = { lr.right + sc(6), rr.top, rr.right - sc(10), rr.bottom };
            draw_txt(mdc, g_app.suggests[i].sublabel, sr, g_app.font_sm, COL_MUTED, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX);
        }
        // 5. Split View center divider bar
    if (g_app.split_tab >= 0 && g_app.split_tab < g_app.tab_count && g_app.split_tab != g_app.active_tab) {
        RECT cr = content_rect();
        int div_x = cr.left + (int)((cr.right - cr.left) * g_app.split_ratio);
        fill_rect_col(mdc, (RECT){div_x - sc(2), cr.top, div_x + sc(3), cr.bottom}, g_app.dragging_split ? COL_CRIMSON : COL_BORDER);
    }

    BitBlt(hdc, 0, 0, w, h, mdc, 0, 0, SRCCOPY); SelectObject(mdc, obmp); DeleteObject(mbmp); DeleteDC(mdc); EndPaint(hwnd, &ps);
        return 0;
    }
    if (msg == WM_MOUSEMOVE) {
        int y = (short)HIWORD(lp), idx = (y >= sc(6)) ? (y - sc(6)) / sc(34) : -1;
        if (idx >= g_app.suggest_count) idx = -1;
        if (idx != g_app.suggest_sel) { g_app.suggest_sel = idx; InvalidateRect(hwnd, NULL, FALSE); }
        return 0;
    }
    if (msg == WM_LBUTTONDOWN) {
        int y = (short)HIWORD(lp), idx = (y >= sc(6)) ? (y - sc(6)) / sc(34) : -1;
        if (idx >= 0 && idx < g_app.suggest_count) execute_suggest(idx);
        return 0;
    }
    return DefWindowProcW(hwnd, msg, wp, lp);
}

static void refresh_palette(const char *q) {
    SendMessageW(g_app.palette_list, LB_RESETCONTENT, 0, 0);
    g_app.palette_count = 0;
    for (int i = 0; i < g_app.tab_count && g_app.palette_count < 16; i++) {
        char hay[512]; _snprintf(hay, sizeof(hay), "%s %s", g_app.tabs[i].title, g_app.tabs[i].url);
        if (!q[0] || lb_fuzzy_score((const uint8_t *)q, strlen(q), (const uint8_t *)hay, strlen(hay)) > 0) {
            char row[300]; _snprintf(row, sizeof(row), "[Tab] %s", g_app.tabs[i].title);
            wchar_t *wr = utf8_to_wstr(row, -1); SendMessageW(g_app.palette_list, LB_ADDSTRING, 0, (LPARAM)wr); free(wr);
            g_app.palette_cmd_ids[g_app.palette_count] = 0; g_app.palette_tab_idxs[g_app.palette_count] = i; g_app.palette_count++;
        }
    }
    static const struct { const char *lbl; int cmd; } ACTS[] = {
        { "Action: Toggle Split View (Ctrl+Shift+S)", SC_TOGGLE_SPLIT },
        { "Action: New Private Tab (Ctrl+Shift+N)", SC_NEW_PRIVATE },
        { "Action: Open Passwords Vault", SC_PASSWORDS },
        { "Action: Open History (Ctrl+H)", SC_HISTORY },
        { "Action: Open Downloads (Ctrl+J)", SC_DOWNLOADS },
        { "Action: Open Settings", SC_SETTINGS },
        { "Action: Toggle Vertical Tabs", SC_TOGGLE_VERT },
        { "Action: Toggle Reader Mode (Ctrl+Alt+R)", SC_READER },
        { "Action: Soft-Sleep Background Tabs", SC_SLEEP_BG },
        { "Action: Hard-Discard Background Tabs (~0 MB)", SC_DISCARD_BG },
        { "Action: Update Adblock Filter Lists", SC_UPDATE_ADBLOCK },
    };
    for (int i = 0; i < 14 && g_app.palette_count < 32; i++) {
        if (!q[0] || lb_fuzzy_score((const uint8_t *)q, strlen(q), (const uint8_t *)ACTS[i].lbl, strlen(ACTS[i].lbl)) > 0) {
            wchar_t *wr = utf8_to_wstr(ACTS[i].lbl, -1); SendMessageW(g_app.palette_list, LB_ADDSTRING, 0, (LPARAM)wr); free(wr);
            g_app.palette_cmd_ids[g_app.palette_count] = ACTS[i].cmd; g_app.palette_tab_idxs[g_app.palette_count] = -1; g_app.palette_count++;
        }
    }
    if (g_app.palette_count > 0) SendMessageW(g_app.palette_list, LB_SETCURSEL, 0, 0);
}

static LRESULT CALLBACK palette_wnd_proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_ERASEBKGND) { RECT r; GetClientRect(hwnd, &r); fill_rect_col((HDC)wp, r, COL_TAB_ACT); return 1; }
    if (msg == WM_CTLCOLOREDIT) { SetTextColor((HDC)wp, COL_TEXT); SetBkColor((HDC)wp, COL_INPUT_BG); return (LRESULT)g_app.br_input; }
    if (msg == WM_CTLCOLORLISTBOX) { SetTextColor((HDC)wp, COL_TEXT); SetBkColor((HDC)wp, COL_TAB_ACT); return (LRESULT)g_app.br_popup; }
    if (msg == WM_COMMAND) {
        if (LOWORD(wp) == ID_PALETTE_EDIT && HIWORD(wp) == EN_CHANGE) {
            wchar_t wb[128] = {0}; GetWindowTextW(g_app.palette_edit, wb, 128);
            char *q = wstr_to_utf8(wb); refresh_palette(q); free(q);
        } else if (LOWORD(wp) == ID_PALETTE_LIST && HIWORD(wp) == LBN_DBLCLK) {
            PostMessageW(g_app.hwnd, WM_APP_PALETTE_EXEC, 0, 0);
        }
        return 0;
    }
    return DefWindowProcW(hwnd, msg, wp, lp);
}

// ============================================================================
// WebView2 Navigation, Downloads, Permissions, Cookies, Sleep & Shortcuts
// ============================================================================
static void apply_dark_to_tab(int idx) {
    if (idx < 0 || idx >= g_app.tab_count) return;
    Tab *t = &g_app.tabs[idx];
    if (!t->webview || strncmp(t->url, "lite://", 7) == 0) return;
    int on = lb_is_dark_for_url(g_app.brain, (const uint8_t *)t->url, strlen(t->url));
    void **vt = *(void ***)t->webview;
    ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, void *))vt[29])(t->webview, on ? L"if(window.__lbSetDark)window.__lbSetDark(true);" : L"if(window.__lbSetDark)window.__lbSetDark(false);", NULL);
}

static void buf_append_raw(char **buf, size_t *len, size_t *cap, const char *s) {
    size_t sl = strlen(s);
    if (*len + sl + 16 >= *cap) { *cap = (*cap + sl + 64) * 2; *buf = (char *)realloc(*buf, *cap); }
    memcpy(*buf + *len, s, sl); *len += sl; (*buf)[*len] = 0;
}

static char *serialize_downloads_json(void) {
    size_t cap = 4096, len = 0;
    char *buf = (char *)malloc(cap); buf[0] = 0;
    buf_append_raw(&buf, &len, &cap, "[");
    for (int i = g_app.dl_count - 1; i >= 0; i--) {
        if (i < g_app.dl_count - 1) buf_append_raw(&buf, &len, &cap, ",");
        char num[160];
        buf_append_raw(&buf, &len, &cap, "{\"idx\":");
        _snprintf(num, sizeof(num), "%d", i);
        buf_append_raw(&buf, &len, &cap, num);
        buf_append_raw(&buf, &len, &cap, ",\"filename\":\"");
        json_append_escaped(&buf, &len, &cap, g_app.downloads[i].filename);
        buf_append_raw(&buf, &len, &cap, "\",\"url\":\"");
        json_append_escaped(&buf, &len, &cap, g_app.downloads[i].url);
        _snprintf(num, sizeof(num), "\",\"received\":%llu,\"total\":%llu,\"state\":\"",
            (unsigned long long)g_app.downloads[i].received,
            (unsigned long long)g_app.downloads[i].total);
        buf_append_raw(&buf, &len, &cap, num);
        json_append_escaped(&buf, &len, &cap, g_app.downloads[i].state);
        buf_append_raw(&buf, &len, &cap, "\"}");
    }
    buf_append_raw(&buf, &len, &cap, "]");
    return buf;
}

static void render_internal(int idx, const char *url) {
    Tab *t = &g_app.tabs[idx]; if (!t->webview) return;
    uint64_t pw_count = 0;
    char *extra = NULL;
    if (strcmp(url, "lite://downloads") == 0) extra = serialize_downloads_json();
    else if (strcmp(url, "lite://passwords") == 0) extra = load_vault_redacted_json(&pw_count);
    else if (strcmp(url, "lite://settings") == 0) {
        char *tmp = load_vault_redacted_json(&pw_count); free(tmp);
        extra = detect_browsers_json();
    } else extra = _strdup("[]");
    size_t cap = 2 * 1024 * 1024; uint8_t *buf = (uint8_t *)malloc(cap);
    uint32_t n = lb_render_internal_page(g_app.brain, (const uint8_t *)url, strlen(url), (const uint8_t *)extra, strlen(extra), pw_count, buf, cap - 1);
    buf[n] = 0; wchar_t *whtml = utf8_to_wstr((const char *)buf, (int)n);
    void **vt = *(void ***)t->webview;
    ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR))vt[6])(t->webview, whtml);
    free(whtml); free(buf); free(extra);
}

static void navigate_tab(int idx, const char *url) {
    if (idx < 0 || idx >= g_app.tab_count) return;
    Tab *t = &g_app.tabs[idx]; strncpy(t->url, url, sizeof(t->url) - 1);
    if (strcmp(url, "lite://newtab") == 0) strcpy(t->title, t->is_private ? "Private Tab" : "New Tab");
    else if (strcmp(url, "lite://settings") == 0) strcpy(t->title, "Settings");
    else if (strcmp(url, "lite://history") == 0) strcpy(t->title, "History");
    else if (strcmp(url, "lite://passwords") == 0) strcpy(t->title, "Passwords");
    else if (strcmp(url, "lite://downloads") == 0) strcpy(t->title, "Downloads");
    if (idx == g_app.active_tab) sync_omnibox();
    if (!t->webview) { t->discarded = FALSE; create_tab_webview(idx); repaint(); return; }
    if (strncmp(url, "lite://", 7) == 0) render_internal(idx, url);
    else {
        wchar_t *wu = utf8_to_wstr(url, -1); void **vt = *(void ***)t->webview;
        ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR))vt[5])(t->webview, wu); free(wu);
    }
    repaint();
}

typedef struct { int tab_id; } TabCtx;
static int find_tab_by_id(int id) { for (int i = 0; i < g_app.tab_count; i++) if (g_app.tabs[i].id == id) return i; return -1; }

static HRESULT on_accelerator_key(void *ctx, void *sender, void *args) {
    (void)ctx; (void)sender; if (!args) return S_OK;
    void **avt = *(void ***)args;
    int kind = 0; ((HRESULT (STDMETHODCALLTYPE *)(void *, int *))avt[3])(args, &kind);
    if (kind != 0 && kind != 2) return S_OK;
    UINT vk = 0; ((HRESULT (STDMETHODCALLTYPE *)(void *, UINT *))avt[4])(args, &vk);
    BOOL ctrl = (GetKeyState(VK_CONTROL) & 0x8000) != 0;
    BOOL shift = (GetKeyState(VK_SHIFT) & 0x8000) != 0;
    BOOL alt = (GetKeyState(VK_MENU) & 0x8000) != 0;
    int sc_id = 0;
    if (ctrl && !shift && !alt && vk == 'T') sc_id = SC_NEW_TAB;
    else if (ctrl && shift && !alt && vk == 'N') sc_id = SC_NEW_PRIVATE;
    else if (ctrl && !shift && !alt && vk == 'W') sc_id = SC_CLOSE_TAB;
    else if (ctrl && shift && !alt && vk == 'T') sc_id = SC_REOPEN_TAB;
    else if (ctrl && !shift && !alt && (vk == 'L' || vk == 'E')) sc_id = SC_FOCUS_OMNI;
    else if (ctrl && !shift && !alt && vk == VK_TAB) sc_id = SC_NEXT_TAB;
    else if (ctrl && shift && !alt && vk == VK_TAB) sc_id = SC_PREV_TAB;
    else if ((ctrl && !shift && !alt && vk == 'R') || (!ctrl && !shift && !alt && vk == VK_F5)) sc_id = SC_RELOAD;
    else if (ctrl && !shift && !alt && vk == 'F') sc_id = SC_FIND;
    else if (ctrl && !shift && !alt && vk == 'H') sc_id = SC_HISTORY;
    else if (ctrl && !shift && !alt && vk == 'J') sc_id = SC_DOWNLOADS;
    else if (ctrl && shift && !alt && vk == 'B') sc_id = SC_BOOKMARKS_BAR;
    else if (ctrl && shift && !alt && vk == 'S') sc_id = SC_TOGGLE_SPLIT;
    else if ((ctrl && !shift && !alt && vk == 'K') || (ctrl && shift && !alt && vk == 'P')) sc_id = SC_COMMAND_PALETTE;
    else if (ctrl && !shift && alt && vk == 'R') sc_id = SC_READER;
    else if (ctrl && !shift && !alt && vk == VK_OEM_PLUS) sc_id = SC_ZOOM_IN;
    else if (ctrl && !shift && !alt && vk == VK_OEM_MINUS) sc_id = SC_ZOOM_OUT;
    else if (ctrl && !shift && !alt && vk == '0') sc_id = SC_ZOOM_RESET;
    else if (!ctrl && !shift && alt && vk == VK_LEFT) sc_id = SC_BACK;
    else if (!ctrl && !shift && alt && vk == VK_RIGHT) sc_id = SC_FWD;
    if (sc_id != 0) {
        ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))avt[8])(args, TRUE);
        PostMessageW(g_app.hwnd, WM_APP_SHORTCUT, (WPARAM)sc_id, 0);
    }
    return S_OK;
}

static BOOL same_origin_wstr(LPCWSTR wuri, const char *page_url) {
    if (!wuri || !page_url || !page_url[0]) return FALSE;
    const char *s = strstr(page_url, "://"); if (!s) return FALSE;
    s += 3;
    const wchar_t *ws = wcsstr(wuri, L"://"); if (!ws) return FALSE;
    ws += 3;
    while (*s && *s != '/' && *s != '?' && *s != '#') {
        wchar_t wc = *ws;
        if (!wc || wc == L'/' || wc == L'?' || wc == L'#') return FALSE;
        char c1 = (*s >= 'A' && *s <= 'Z') ? (char)(*s + 32) : *s;
        char c2 = (wc >= L'A' && wc <= L'Z') ? (char)(wc + 32) : (char)wc;
        if (c1 != c2) return FALSE;
        s++; ws++;
    }
    return (*ws == 0 || *ws == L'/' || *ws == L'?' || *ws == L'#');
}

static HRESULT on_web_resource_requested(void *ctx, void *sender, void *args) {
    (void)sender; int idx = find_tab_by_id(((TabCtx *)ctx)->tab_id); if (idx < 0 || !args) return S_OK;
    void **avt = *(void ***)args; int rctx = 0; ((HRESULT (STDMETHODCALLTYPE *)(void *, int *))avt[7])(args, &rctx);
    if (rctx == 1) return S_OK; // DOCUMENT
    void *req = NULL; if (FAILED(((HRESULT (STDMETHODCALLTYPE *)(void *, void **))avt[3])(args, &req)) || !req) return S_OK;
    void **rvt = *(void ***)req; LPWSTR wuri = NULL;
    if (SUCCEEDED(((HRESULT (STDMETHODCALLTYPE *)(void *, LPWSTR *))rvt[3])(req, &wuri)) && wuri) {
        const char *pu = g_app.tabs[idx].url;
        // Zero-allocation fast-path: skip data:/blob: and same-origin CSS/fonts/images/scripts (huge Speedometer & SPA boost!)
        if (wcsncmp(wuri, L"data:", 5) == 0 || wcsncmp(wuri, L"blob:", 5) == 0 ||
            ((rctx == 2 || rctx == 3 || rctx == 4 || rctx == 5) && same_origin_wstr(wuri, pu) && strstr(pu, "youtube.com") == NULL)) {
            CoTaskMemFree(wuri);
            com_release(req);
            return S_OK;
        }
        char *uri = wstr_to_utf8(wuri); CoTaskMemFree(wuri);
        if (lb_should_block(g_app.brain, (const uint8_t *)uri, strlen(uri), (const uint8_t *)pu, strlen(pu))) {
            ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR))rvt[4])(req, L"http://0.0.0.0:1/");
            g_app.tabs[idx].blocked_count++;
        }
        free(uri);
    }
    com_release(req); return S_OK;
}

static void sync_adblock_filter(int idx) {
    if (idx < 0 || idx >= g_app.tab_count) return;
    Tab *t = &g_app.tabs[idx];
    if (!t->webview) return;
    BOOL want = (strncmp(t->url, "lite://", 7) != 0) &&
                (lb_is_adblock_for_url(g_app.brain, (const uint8_t *)t->url, strlen(t->url)) != 0);
    if (want == t->ab_filter_attached) return;
    void **wvt = *(void ***)t->webview;
    if (want) ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, int))wvt[57])(t->webview, L"*", 0);
    else      ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, int))wvt[58])(t->webview, L"*", 0);
    t->ab_filter_attached = want;
}

static HRESULT on_navigation_starting(void *ctx, void *sender, void *args) {
    int idx = find_tab_by_id(((TabCtx *)ctx)->tab_id); if (idx < 0 || !args) return S_OK;
    void **avt = *(void ***)args; LPWSTR wuri = NULL;
    if (SUCCEEDED(((HRESULT (STDMETHODCALLTYPE *)(void *, LPWSTR *))avt[3])(args, &wuri)) && wuri) {
        char *uri = wstr_to_utf8(wuri); CoTaskMemFree(wuri);
        if (lb_is_malware_url(g_app.brain, (const uint8_t *)uri, strlen(uri))) {
            ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))avt[8])(args, TRUE);
            void **wvt = *(void ***)sender;
            ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR))wvt[6])(sender, L"<!DOCTYPE html><html><body style='background:#140c10;color:#f5e4e8;font-family:Segoe UI,sans-serif;display:flex;align-items:center;justify-content:center;height:100vh'><div style='max-width:480px;background:#201218;border:1px solid #8a1828;border-radius:12px;padding:24px'><h2 style='color:#ff4d64'>Malicious Site Blocked</h2><p>LiteBrowser Blood blocked this domain via URLHaus / Phishing protection before connecting.</p></div></body></html>");
            free(uri); return S_OK;
        }
        if (strncmp(uri, "http://", 7) == 0 || strncmp(uri, "https://", 8) == 0) {
            uint8_t rew[2048]; uint32_t rn = lb_prepare_navigation(g_app.brain, (const uint8_t *)uri, strlen(uri), rew, sizeof(rew) - 1);
            if (rn > 0) {
                rew[rn] = 0; ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))avt[8])(args, TRUE);
                wchar_t *wnew = utf8_to_wstr((const char *)rew, (int)rn);
                void **wvt = *(void ***)sender; ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR))wvt[5])(sender, wnew); free(wnew);
            } else {
                strncpy(g_app.tabs[idx].url, uri, sizeof(g_app.tabs[idx].url) - 1);
                sync_adblock_filter(idx);
                if (idx == g_app.active_tab) sync_omnibox();
            }
        }
        free(uri);
    }
    return S_OK;
}

static uint64_t now_unix_secs(void) {
    FILETIME ft; GetSystemTimeAsFileTime(&ft);
    ULARGE_INTEGER ui; ui.LowPart = ft.dwLowDateTime; ui.HighPart = ft.dwHighDateTime;
    return (ui.QuadPart >= 116444736000000000ULL) ? ((ui.QuadPart - 116444736000000000ULL) / 10000000ULL) : 0;
}

static BOOL json_get_str(const char *json, const char *key, char *out, size_t cap);

static void extract_host_lower(const char *url, char *out, size_t cap) {
    out[0] = 0; if (!url) return;
    const char *p = strstr(url, "://"); p = p ? p + 3 : url;
    size_t i = 0;
    while (*p && *p != '/' && *p != ':' && *p != '?' && *p != '#' && i + 1 < cap) {
        char c = *p++;
        if (c >= 'A' && c <= 'Z') c = (char)(c + 32);
        out[i++] = c;
    }
    out[i] = 0;
}

static BOOL host_matches_vault(const char *page_host, const char *entry_host) {
    if (!page_host[0] || !entry_host[0]) return FALSE;
    if (strcmp(page_host, entry_host) == 0) return TRUE;
    // Strip leading www.
    const char *ph = (strncmp(page_host, "www.", 4) == 0) ? page_host + 4 : page_host;
    const char *eh = (strncmp(entry_host, "www.", 4) == 0) ? entry_host + 4 : entry_host;
    if (strcmp(ph, eh) == 0) return TRUE;
    // Allow subdomain match (e.g. accounts.google.com matches google.com)
    size_t pl = strlen(ph), el = strlen(eh);
    if (pl > el && ph[pl - el - 1] == '.' && strcmp(ph + pl - el, eh) == 0) return TRUE;
    return FALSE;
}

static void js_escape_str(const char *in, char *out, size_t cap) {
    size_t j = 0;
    for (size_t i = 0; in[i] && j + 4 < cap; i++) {
        char c = in[i];
        if (c == '\\' || c == '"' || c == '\'') out[j++] = '\\';
        if (c == '\n') { out[j++] = '\\'; out[j++] = 'n'; }
        else if (c == '\r') { out[j++] = '\\'; out[j++] = 'r'; }
        else out[j++] = c;
    }
    out[j] = 0;
}

static void autofill_passwords_for_tab(int idx, const char *url) {
    if (idx < 0 || idx >= g_app.tab_count || g_app.tabs[idx].is_private || !g_app.tabs[idx].webview) return;
    if (strncmp(url, "https://", 8) != 0) return;
    char page_host[256]; extract_host_lower(url, page_host, sizeof(page_host));
    if (!page_host[0]) return;
    uint64_t cnt = 0; char *raw = load_vault_json(&cnt);
    if (!raw) return;
    char best_user[256] = {0}, best_pass[256] = {0};
    BOOL found = FALSE;
    const char *p = raw;
    while ((p = strchr(p, '{')) != NULL) {
        const char *end = strchr(p, '}'); if (!end) break;
        size_t len = (size_t)(end - p + 1);
        if (len < 2048) {
            char chunk[2048]; memcpy(chunk, p, len); chunk[len] = 0;
            char eu[1024] = {0};
            if (json_get_str(chunk, "url", eu, sizeof(eu))) {
                char eh[256]; extract_host_lower(eu, eh, sizeof(eh));
                if (host_matches_vault(page_host, eh)) {
                    json_get_str(chunk, "username", best_user, sizeof(best_user));
                    json_get_str(chunk, "password", best_pass, sizeof(best_pass));
                    if (best_pass[0]) { found = TRUE; break; }
                }
            }
        }
        p = end + 1;
    }
    SecureZeroMemory(raw, strlen(raw)); free(raw);
    if (!found) return;
    char eu_js[600], ep_js[600];
    js_escape_str(best_user, eu_js, sizeof(eu_js));
    js_escape_str(best_pass, ep_js, sizeof(ep_js));
    SecureZeroMemory(best_pass, sizeof(best_pass));
    char js[2048];
    _snprintf(js, sizeof(js),
        "(function(){const u=\"%s\",p=\"%s\";const setV=(el,v)=>{if(!el||el.value)return;const d=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value');if(d&&d.set)d.set.call(el,v);else el.value=v;el.dispatchEvent(new Event('input',{bubbles:true}));el.dispatchEvent(new Event('change',{bubbles:true}));};"
        "const fill=()=>{const pws=document.querySelectorAll('input[type=\"password\"]:not([disabled])');if(!pws.length)return false;for(const pw of pws){setV(pw,p);const form=pw.closest('form')||document;const us=form.querySelector('input[type=\"email\"],input[name*=\"user\" i],input[name*=\"email\" i],input[name*=\"login\" i],input[type=\"text\"]');if(us&&u)setV(us,u);}return true;};"
        "if(!fill())setTimeout(fill,800);})();",
        eu_js, ep_js);
    wchar_t *wjs = utf8_to_wstr(js, -1);
    void **wvt = *(void ***)g_app.tabs[idx].webview;
    ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, void *))wvt[29])(g_app.tabs[idx].webview, wjs, NULL);
    SecureZeroMemory(wjs, (wcslen(wjs) + 1) * sizeof(wchar_t)); free(wjs);
    SecureZeroMemory(js, sizeof(js)); SecureZeroMemory(ep_js, sizeof(ep_js));
}

static HRESULT on_navigation_completed(void *ctx, void *sender, void *args) {
    (void)args; int idx = find_tab_by_id(((TabCtx *)ctx)->tab_id); if (idx < 0) return S_OK;
    void **wvt = *(void ***)sender; LPWSTR wsrc = NULL;
    if (SUCCEEDED(((HRESULT (STDMETHODCALLTYPE *)(void *, LPWSTR *))wvt[4])(sender, &wsrc)) && wsrc) {
        char *src = wstr_to_utf8(wsrc); CoTaskMemFree(wsrc);
        if (strcmp(src, "about:blank") != 0 && strncmp(src, "data:", 5) != 0) {
            strncpy(g_app.tabs[idx].url, src, sizeof(g_app.tabs[idx].url) - 1);
            if (!g_app.tabs[idx].is_private) {
                lb_record_history(g_app.brain, (const uint8_t *)g_app.tabs[idx].title, strlen(g_app.tabs[idx].title), (const uint8_t *)src, strlen(src), now_unix_secs());
            }
            if (idx == g_app.active_tab) sync_omnibox();
            autofill_passwords_for_tab(idx, src);
        }
        free(src);
    }
    apply_dark_to_tab(idx); repaint(); return S_OK;
}

static HRESULT on_title_changed(void *ctx, void *sender, void *args) {
    (void)args; int idx = find_tab_by_id(((TabCtx *)ctx)->tab_id); if (idx < 0) return S_OK;
    void **wvt = *(void ***)sender; LPWSTR wt = NULL;
    if (SUCCEEDED(((HRESULT (STDMETHODCALLTYPE *)(void *, LPWSTR *))wvt[48])(sender, &wt)) && wt) {
        char *t = wstr_to_utf8(wt); CoTaskMemFree(wt);
        if (t[0]) {
            strncpy(g_app.tabs[idx].title, t, sizeof(g_app.tabs[idx].title) - 1);
            if (idx == g_app.active_tab) {
                wchar_t wcap[300], *wt2 = utf8_to_wstr(t, -1); _snwprintf(wcap, 300, L"%ls - LiteBrowser Blood", wt2);
                SetWindowTextW(g_app.hwnd, wcap); free(wt2);
            }
            repaint();
        }
        free(t);
    }
    return S_OK;
}

static HRESULT on_new_window(void *ctx, void *sender, void *args) {
    (void)ctx; (void)sender; if (!args) return S_OK;
    void **avt = *(void ***)args; LPWSTR wuri = NULL;
    if (SUCCEEDED(((HRESULT (STDMETHODCALLTYPE *)(void *, LPWSTR *))avt[3])(args, &wuri)) && wuri) {
        char *uri = wstr_to_utf8(wuri); CoTaskMemFree(wuri);
        ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))avt[6])(args, TRUE);
        open_new_tab_ex(uri, FALSE); free(uri);
    }
    return S_OK;
}

static const char *perm_label(int k) {
    switch (k) { case 1: return "Microphone"; case 2: return "Camera"; case 3: return "Location"; case 4: return "Notifications"; case 6: return "Clipboard"; default: return "Device Access"; }
}

static HRESULT on_permission_requested(void *ctx, void *sender, void *args) {
    (void)sender; int idx = find_tab_by_id(((TabCtx *)ctx)->tab_id); if (idx < 0 || !args) return S_OK;
    void **avt = *(void ***)args;
    LPWSTR wuri = NULL; char *uri = NULL;
    if (SUCCEEDED(((HRESULT (STDMETHODCALLTYPE *)(void *, LPWSTR *))avt[3])(args, &wuri)) && wuri) { uri = wstr_to_utf8(wuri); CoTaskMemFree(wuri); }
    else uri = _strdup("This site");
    int pkind = 0; ((HRESULT (STDMETHODCALLTYPE *)(void *, int *))avt[4])(args, &pkind);
    const char *plbl = perm_label(pkind);
    char key[320]; _snprintf(key, sizeof(key), "%s|%s", uri, plbl);
    int saved = lb_get_permission(g_app.brain, (const uint8_t *)key, strlen(key));
    if (saved >= 0) {
        ((HRESULT (STDMETHODCALLTYPE *)(void *, int))avt[7])(args, saved ? 1 : 2);
        free(uri); return S_OK;
    }
    void *def = NULL;
    if (SUCCEEDED(((HRESULT (STDMETHODCALLTYPE *)(void *, void **))avt[8])(args, &def)) && def) {
        clear_active_banner(FALSE);
        com_addref(args);
        g_app.banner_kind = BANNER_PERMISSION;
        strncpy(g_app.banner_site, uri, sizeof(g_app.banner_site) - 1);
        strncpy(g_app.banner_detail, plbl, sizeof(g_app.banner_detail) - 1);
        strncpy(g_app.banner_perm_key, key, sizeof(g_app.banner_perm_key) - 1);
        g_app.banner_is_private = g_app.tabs[idx].is_private;
        g_app.banner_args = args; g_app.banner_deferral = def;
        layout_ui(); repaint();
    } else {
        ((HRESULT (STDMETHODCALLTYPE *)(void *, int))avt[7])(args, 2);
    }
    free(uri); return S_OK;
}

typedef struct { int dl_idx; } DlCtx;
static DWORD g_last_dl_render_ms = 0;
static HRESULT on_dl_progress(void *ctx, void *op, void *a2) {
    (void)a2; int di = ((DlCtx *)ctx)->dl_idx;
    if (di < 0 || di >= g_app.dl_count || !op) return S_OK;
    void **ovt = *(void ***)op;
    INT64 rec = 0, tot = 0; int st = 0;
    ((HRESULT (STDMETHODCALLTYPE *)(void *, INT64 *))ovt[13])(op, &rec);
    ((HRESULT (STDMETHODCALLTYPE *)(void *, INT64 *))ovt[12])(op, &tot);
    ((HRESULT (STDMETHODCALLTYPE *)(void *, int *))ovt[16])(op, &st);
    g_app.downloads[di].received = rec > 0 ? (uint64_t)rec : 0;
    g_app.downloads[di].total = tot > 0 ? (uint64_t)tot : 0;
    BOOL was_done = (strcmp(g_app.downloads[di].state, "completed") == 0);
    BOOL state_changed = FALSE;
    if (st == 2 || (tot > 0 && rec >= tot)) {
        strcpy(g_app.downloads[di].state, "completed");
        if (!was_done) {
            state_changed = TRUE;
            g_app.dl_unread_dot = TRUE;
            g_app.dl_shake_start = GetTickCount();
            SetTimer(g_app.hwnd, TIMER_DL_SHAKE, 16, NULL);
            set_toast("Download completed");
        }
    } else if (st == 1 && !was_done) {
        strcpy(g_app.downloads[di].state, "interrupted");
        state_changed = TRUE;
    }
    DWORD now = GetTickCount();
    if (g_app.active_tab >= 0 && strcmp(g_app.tabs[g_app.active_tab].url, "lite://downloads") == 0) {
        if (state_changed || (now - g_last_dl_render_ms >= 250)) {
            g_last_dl_render_ms = now;
            render_internal(g_app.active_tab, "lite://downloads");
        }
    }
    repaint(); return S_OK;
}

static HRESULT on_download_starting(void *ctx, void *sender, void *args) {
    (void)ctx; (void)sender; if (!args) return S_OK;
    void **avt = *(void ***)args;
    ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))avt[9])(args, TRUE); // Hide default Edge download shelf
    void *op = NULL; if (FAILED(((HRESULT (STDMETHODCALLTYPE *)(void *, void **))avt[3])(args, &op)) || !op) return S_OK;
    void **ovt = *(void ***)op;
    LPWSTR wpath = NULL, wuri = NULL;
    ((HRESULT (STDMETHODCALLTYPE *)(void *, LPWSTR *))avt[6])(args, &wpath);
    ((HRESULT (STDMETHODCALLTYPE *)(void *, LPWSTR *))ovt[9])(op, &wuri);
    char *path = wpath ? wstr_to_utf8(wpath) : _strdup("");
    char *uri = wuri ? wstr_to_utf8(wuri) : _strdup("");
    if (wpath) CoTaskMemFree(wpath); if (wuri) CoTaskMemFree(wuri);
    const char *fname = strrchr(path, '\\'); fname = fname ? fname + 1 : path;

    if (g_app.dl_count < MAX_DOWNLOADS) {
        int di = g_app.dl_count++;
        ZeroMemory(&g_app.downloads[di], sizeof(DlItem));
        strncpy(g_app.downloads[di].filename, fname, 255);
        strncpy(g_app.downloads[di].path, path, MAX_PATH - 1);
        strncpy(g_app.downloads[di].url, uri, 1023);
        strcpy(g_app.downloads[di].state, "downloading");
        EventRegistrationToken tok;
        DlCtx *dc1 = (DlCtx *)malloc(sizeof(DlCtx)); dc1->dl_idx = di;
        DlCtx *dc2 = (DlCtx *)malloc(sizeof(DlCtx)); dc2->dl_idx = di;
        ((HRESULT (STDMETHODCALLTYPE *)(void *, void *, EventRegistrationToken *))ovt[3])(op, make_handler(on_dl_progress, dc1), &tok);
        ((HRESULT (STDMETHODCALLTYPE *)(void *, void *, EventRegistrationToken *))ovt[7])(op, make_handler(on_dl_progress, dc2), &tok);
    }

    if (lb_is_dangerous_download((const uint8_t *)fname, strlen(fname))) {
        void *def = NULL;
        if (SUCCEEDED(((HRESULT (STDMETHODCALLTYPE *)(void *, void **))avt[10])(args, &def)) && def) {
            clear_active_banner(FALSE);
            com_addref(args);
            g_app.banner_kind = BANNER_DOWNLOAD;
            strncpy(g_app.banner_site, uri, sizeof(g_app.banner_site) - 1);
            strncpy(g_app.banner_detail, fname, sizeof(g_app.banner_detail) - 1);
            g_app.banner_args = args; g_app.banner_deferral = def;
            layout_ui(); repaint();
        }
    } else {
        set_toast("Downloading...");
    }
    com_release(op); free(path); free(uri); return S_OK;
}

static int hex_val(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    if (c >= 'A' && c <= 'F') return c - 'A' + 10;
    return -1;
}

static BOOL json_get_str(const char *json, const char *key, char *out, size_t cap) {
    char pat[64]; _snprintf(pat, sizeof(pat), "\"%s\":\"", key);
    const char *p = strstr(json, pat); if (!p) return FALSE;
    p += strlen(pat); size_t i = 0;
    while (*p && *p != '"' && i + 1 < cap) {
        if (*p == '\\' && p[1]) {
            p++;
            switch (*p) {
                case 'n': out[i++] = '\n'; break;
                case 'r': out[i++] = '\r'; break;
                case 't': out[i++] = '\t'; break;
                case 'b': out[i++] = '\b'; break;
                case 'f': out[i++] = '\f'; break;
                case '"': out[i++] = '"'; break;
                case '\\': out[i++] = '\\'; break;
                case '/': out[i++] = '/'; break;
                case 'u':
                    if (p[1] && p[2] && p[3] && p[4]) {
                        int h0 = hex_val(p[1]), h1 = hex_val(p[2]), h2 = hex_val(p[3]), h3 = hex_val(p[4]);
                        if (h0 >= 0 && h1 >= 0 && h2 >= 0 && h3 >= 0) {
                            unsigned int cp = (unsigned int)((h0 << 12) | (h1 << 8) | (h2 << 4) | h3);
                            if (cp < 0x80) out[i++] = (char)cp;
                            else if (cp < 0x800 && i + 2 < cap) { out[i++] = (char)(0xC0 | (cp >> 6)); out[i++] = (char)(0x80 | (cp & 0x3F)); }
                            else if (i + 3 < cap) { out[i++] = (char)(0xE0 | (cp >> 12)); out[i++] = (char)(0x80 | ((cp >> 6) & 0x3F)); out[i++] = (char)(0x80 | (cp & 0x3F)); }
                            p += 4;
                        }
                    }
                    break;
                default: out[i++] = *p; break;
            }
            p++;
        } else {
            out[i++] = *p++;
        }
    }
    out[i] = 0; return TRUE;
}

static void notify_settings_popup(void *wv, const char *msg, BOOL ok, int pw_count) {
    if (!wv || !msg) return;
    char esc[512]; js_escape_str(msg, esc, sizeof(esc));
    char js[640];
    _snprintf(js, sizeof(js), "window.__liteNotify && window.__liteNotify(\"%s\", %s, %d);", esc, ok ? "true" : "false", pw_count);
    wchar_t *wjs = utf8_to_wstr(js, -1);
    void **wvt = *(void ***)wv;
    ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, void *))wvt[29])(wv, wjs, NULL);
    free(wjs);
}

static void import_netscape_cookies_into_webview(void *wv, const char *raw) {
    if (!wv || !raw || !raw[0]) { set_toast("No cookies provided"); return; }
    void *wv2 = NULL;
    if (FAILED(com_qi(wv, &IID_WV2_2, &wv2)) || !wv2) { set_toast("CookieManager unavailable"); return; }
    void **v2 = *(void ***)wv2;
    void *cm = NULL;
    if (SUCCEEDED(((HRESULT (STDMETHODCALLTYPE *)(void *, void **))v2[66])(wv2, &cm)) && cm) {
        void **cmv = *(void ***)cm;
        size_t raw_len = strlen(raw);
        size_t tsv_cap = raw_len + 4096;
        if (tsv_cap < 65536) tsv_cap = 65536;
        if (tsv_cap > 4 * 1024 * 1024) tsv_cap = 4 * 1024 * 1024;
        uint8_t *tsv = (uint8_t *)malloc(tsv_cap);
        if (tsv) {
            uint32_t tn = lb_parse_netscape_cookies((const uint8_t *)raw, raw_len, tsv, tsv_cap - 1);
            tsv[tn] = 0;
            int imported = 0, failed = 0;
            char *line = (char *)tsv;
            while (*line) {
                char *nl = strchr(line, '\n'); if (nl) *nl = 0;
                char *c1 = strchr(line, '\t');
                char *c2 = c1 ? strchr(c1 + 1, '\t') : NULL;
                char *c3 = c2 ? strchr(c2 + 1, '\t') : NULL;
                char *c4 = c3 ? strchr(c3 + 1, '\t') : NULL;
                char *c5 = c4 ? strchr(c4 + 1, '\t') : NULL;
                char *c6 = c5 ? strchr(c5 + 1, '\t') : NULL;
                if (c1 && c2 && c3 && c4 && c5 && c6) {
                    *c1 = 0; *c2 = 0; *c3 = 0; *c4 = 0; *c5 = 0; *c6 = 0;
                    const char *dom = line;
                    const char *path = c1 + 1;
                    const char *name = c2 + 1;
                    const char *val = c3 + 1;
                    BOOL is_secure = (c4[1] == '1') || strncmp(name, "__Secure-", 9) == 0 || strncmp(name, "__Host-", 7) == 0;
                    BOOL is_http_only = (c5[1] == '1');
                    double expires = atof(c6 + 1);
                    wchar_t *wd = utf8_to_wstr(dom, -1), *wp = utf8_to_wstr(path[0] ? path : "/", -1);
                    wchar_t *wn = utf8_to_wstr(name, -1), *wv_s = utf8_to_wstr(val, -1);
                    void *ck = NULL;
                    if (SUCCEEDED(((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, LPCWSTR, LPCWSTR, LPCWSTR, void **))cmv[3])(cm, wn, wv_s, wd, wp, &ck)) && ck) {
                        void **ckv = *(void ***)ck;
                        // ICoreWebView2Cookie: 9=put_Expires, 11=put_IsHttpOnly, 15=put_IsSecure
                        if (expires > 0.0) ((HRESULT (STDMETHODCALLTYPE *)(void *, double))ckv[9])(ck, expires);
                        ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))ckv[11])(ck, is_http_only);
                        ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))ckv[15])(ck, is_secure);
                        if (SUCCEEDED(((HRESULT (STDMETHODCALLTYPE *)(void *, void *))cmv[6])(cm, ck))) imported++;
                        else failed++;
                        com_release(ck);
                    } else {
                        failed++;
                    }
                    free(wd); free(wp); free(wn); free(wv_s);
                }
                if (!nl) break; line = nl + 1;
            }
            free(tsv);
            char msg[96];
            if (imported > 0 && failed == 0) _snprintf(msg, sizeof(msg), "Imported %d cookies successfully!", imported);
            else if (imported > 0) _snprintf(msg, sizeof(msg), "Imported %d cookies (%d skipped)", imported, failed);
            else _snprintf(msg, sizeof(msg), "No valid Netscape cookies found");
            set_toast(msg);
            notify_settings_popup(wv, msg, imported > 0, -1);
        }
        com_release(cm);
    }
    com_release(wv2);
}

static void import_netscape_cookies_from_file(void *wv) {
    wchar_t file[MAX_PATH] = {0};
    OPENFILENAMEW ofn; ZeroMemory(&ofn, sizeof(ofn));
    ofn.lStructSize = sizeof(ofn);
    ofn.hwndOwner = g_app.hwnd;
    ofn.lpstrFilter = L"Netscape Cookies (*.txt)\0*.txt\0All Files (*.*)\0*.*\0";
    ofn.lpstrFile = file;
    ofn.nMaxFile = MAX_PATH;
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER;
    if (!GetOpenFileNameW(&ofn)) return;
    HANDLE h = CreateFileW(file, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
    if (h == INVALID_HANDLE_VALUE) { set_toast("Could not open cookies file"); return; }
    DWORD sz = GetFileSize(h, NULL);
    if (sz == INVALID_FILE_SIZE || sz == 0 || sz > 4 * 1024 * 1024) {
        CloseHandle(h); set_toast("Cookies file is empty or too large"); return;
    }
    char *buf = (char *)malloc((size_t)sz + 1);
    if (buf) {
        DWORD rd = 0;
        if (ReadFile(h, buf, sz, &rd, NULL)) {
            buf[rd] = 0;
            import_netscape_cookies_into_webview(wv, buf);
        }
        SecureZeroMemory(buf, (size_t)sz + 1);
        free(buf);
    }
    CloseHandle(h);
}

static void register_default_browser_blood(void) {
    wchar_t exe[MAX_PATH] = {0}; GetModuleFileNameW(NULL, exe, MAX_PATH);
    wchar_t cmd[2048];
    _snwprintf(cmd, 2048,
        L"-NoProfile -WindowStyle Hidden -Command \"$e='%ls';$id='LiteBrowserBlood';$p='LiteBrowserBloodHTML';"
        L"$c='HKCU:\\Software\\Clients\\StartMenuInternet\\'+$id;$cap=$c+'\\Capabilities';$pr='HKCU:\\Software\\Classes\\'+$p;"
        L"New-Item -Path $c+'\\DefaultIcon',$c+'\\shell\\open\\command',$cap+'\\URLAssociations',$cap+'\\FileAssociations',$cap+'\\Startmenu',$pr+'\\DefaultIcon',$pr+'\\shell\\open\\command','HKCU:\\Software\\RegisteredApplications' -Force|Out-Null;"
        L"Set-ItemProperty $c '(Default)' 'LiteBrowser Blood';Set-ItemProperty ($c+'\\DefaultIcon') '(Default)' ($e+',0');"
        L"Set-ItemProperty ($c+'\\shell\\open\\command') '(Default)' ('\\\"'+$e+'\\\" \\\"%%1\\\"');"
        L"Set-ItemProperty $cap 'ApplicationName' 'LiteBrowser Blood';Set-ItemProperty $cap 'ApplicationDescription' 'Experimental Low-RAM Blood + WebView2 browser';"
        L"Set-ItemProperty ($cap+'\\URLAssociations') 'http' $p;Set-ItemProperty ($cap+'\\URLAssociations') 'https' $p;"
        L"Set-ItemProperty 'HKCU:\\Software\\RegisteredApplications' $id ('Software\\Clients\\StartMenuInternet\\'+$id+'\\Capabilities');Start-Process 'ms-settings:defaultapps'\"",
        exe);
    ShellExecuteW(NULL, L"open", L"powershell.exe", cmd, NULL, SW_HIDE);
}

// ============================================================================
// Windows Hello / OS Verification Gate (Passwords), Auto-Updater, Draggable Tabs
// ============================================================================
static DWORD WINAPI vault_auth_thread(LPVOID param) {
    (void)param;
    CREDUI_INFOW ui; ZeroMemory(&ui, sizeof(ui));
    ui.cbSize = sizeof(ui);
    ui.hwndParent = g_app.hwnd;
    ui.pszCaptionText = L"LiteBrowser Blood — Password Vault";
    ui.pszMessageText = L"Verify your Windows identity to reveal or copy this saved password.";
    ULONG auth_pkg = 0; void *out_buf = NULL; ULONG out_sz = 0; BOOL save = FALSE;
    DWORD err = CredUIPromptForWindowsCredentialsW(
        &ui, 0, &auth_pkg, NULL, 0, &out_buf, &out_sz, &save,
        CREDUIWIN_ENUMERATE_CURRENT_USER);
    if (out_buf) { SecureZeroMemory(out_buf, out_sz); CoTaskMemFree(out_buf); }
    PostMessageW(g_app.hwnd, WM_APP_VAULT_AUTH, (WPARAM)(err == ERROR_SUCCESS ? 1 : 0), 0);
    return 0;
}

static void execute_pending_pw_action(void) {
    int tidx = find_tab_by_id(g_app.pending_pw_tab_id);
    int pidx = g_app.pending_pw_idx;
    int act  = g_app.pending_pw_action;
    g_app.pending_pw_action = 0;
    if (tidx < 0 || !g_app.tabs[tidx].webview || pidx < 0) return;
    char pw[512] = {0};
    if (!vault_get_password_by_index(pidx, pw, sizeof(pw))) { set_toast("Password entry not found"); return; }
    void *wv = g_app.tabs[tidx].webview; void **wvt = *(void ***)wv;
    if (act == 1) {
        char esc[1200] = {0}; size_t j = 0;
        for (size_t i = 0; pw[i] && j + 4 < sizeof(esc); i++) {
            if (pw[i] == '\\' || pw[i] == '"' || pw[i] == '\'') esc[j++] = '\\';
            if (pw[i] == '\n') { esc[j++] = '\\'; esc[j++] = 'n'; }
            else if (pw[i] == '\r') { esc[j++] = '\\'; esc[j++] = 'r'; }
            else esc[j++] = pw[i];
        }
        char js[1400]; _snprintf(js, sizeof(js), "window.__liteRevealPassword && window.__liteRevealPassword(%d, \"%s\");", pidx, esc);
        wchar_t *wjs = utf8_to_wstr(js, -1);
        ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, void *))wvt[29])(wv, wjs, NULL);
        SecureZeroMemory(wjs, (wcslen(wjs) + 1) * sizeof(wchar_t)); free(wjs);
        SecureZeroMemory(js, sizeof(js)); SecureZeroMemory(esc, sizeof(esc));
    } else if (act == 2) {
        if (copy_text_to_clipboard(g_app.hwnd, pw)) {
            wchar_t wjs[128]; _snwprintf(wjs, 128, L"window.__liteCopyDone && window.__liteCopyDone(%d);", pidx);
            ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, void *))wvt[29])(wv, wjs, NULL);
            set_toast("Password copied to clipboard");
        }
    }
    SecureZeroMemory(pw, sizeof(pw));
}

static void request_pw_action(int tab_idx, int pw_idx, int action) {
    if (tab_idx < 0 || tab_idx >= g_app.tab_count) return;
    g_app.pending_pw_action = action;
    g_app.pending_pw_tab_id = g_app.tabs[tab_idx].id;
    g_app.pending_pw_idx    = pw_idx;
    if (g_app.vault_unlock_until > GetTickCount()) {
        execute_pending_pw_action();
        return;
    }
    HANDLE th = CreateThread(NULL, 0, vault_auth_thread, NULL, 0, NULL);
    if (th) CloseHandle(th);
}

static void cleanup_old_update_binary(void) {
    wchar_t cur[MAX_PATH] = {0}; GetModuleFileNameW(NULL, cur, MAX_PATH);
    wchar_t old_p[MAX_PATH + 8], new_p[MAX_PATH + 8];
    _snwprintf(old_p, MAX_PATH + 8, L"%ls.old", cur);
    _snwprintf(new_p, MAX_PATH + 8, L"%ls.new", cur);
    DeleteFileW(old_p); DeleteFileW(new_p);
}

static BOOL is_newer_blood_version(const char *remote_tag, const char *current) {
    const char *r = remote_tag;
    if (strncmp(r, "blood-", 6) == 0) r += 6;
    if (*r == 'v' || *r == 'V') r++;
    int rv[4] = {0}, cv[4] = {0};
    sscanf(r, "%d.%d.%d.%d", &rv[0], &rv[1], &rv[2], &rv[3]);
    sscanf(current, "%d.%d.%d.%d", &cv[0], &cv[1], &cv[2], &cv[3]);
    for (int i = 0; i < 4; i++) { if (rv[i] > cv[i]) return TRUE; if (rv[i] < cv[i]) return FALSE; }
    return FALSE;
}

typedef struct { BOOL manual; DWORD delay_ms; } UpdCheckCtx;
static DWORD WINAPI update_check_thread(LPVOID param) {
    UpdCheckCtx *ctx = (UpdCheckCtx *)param;
    BOOL manual = ctx->manual; DWORD delay = ctx->delay_ms; free(ctx);
    if (delay > 0) Sleep(delay);
    char *body = winhttp_get_ex("https://api.github.com/repos/AzEExE/litebrowser-rs/releases?per_page=10", 512 * 1024, NULL);
    if (!body) {
        if (manual) PostMessageW(g_app.hwnd, WM_APP_UPDATE_STATE, 5, 0);
        return 0;
    }
    const char *p = body;
    BOOL found_newer = FALSE;
    while ((p = strstr(p, "\"tag_name\":\"blood-v")) != NULL) {
        p += 12;
        char tag[48] = {0}; size_t ti = 0;
        while (*p && *p != '"' && ti + 1 < sizeof(tag)) tag[ti++] = *p++;
        if (is_newer_blood_version(tag, BLOOD_VERSION)) {
            const char *next_rel = strstr(p, "\"tag_name\":\"");
            const char *exe = strstr(p, "litebrowser-blood.exe");
            const char *dl = exe ? strstr(exe, "\"browser_download_url\":\"") : NULL;
            if (dl && (!next_rel || dl < next_rel)) {
                dl += 24; char url[1024] = {0}; size_t ui = 0;
                while (*dl && *dl != '"' && ui + 1 < sizeof(url)) url[ui++] = *dl++;
                strncpy(g_app.upd_version, tag, sizeof(g_app.upd_version) - 1);
                strncpy(g_app.upd_url, url, sizeof(g_app.upd_url) - 1);
                g_app.upd_notes[0] = 0;
                const char *bpos = strstr(p, "\"body\":\"");
                if (bpos && (!next_rel || bpos < next_rel)) json_get_str(bpos - 1, "body", g_app.upd_notes, sizeof(g_app.upd_notes));
                found_newer = TRUE; break;
            }
        }
    }
    free(body);
    if (found_newer) PostMessageW(g_app.hwnd, WM_APP_UPDATE_STATE, 1, 0);
    else if (manual) PostMessageW(g_app.hwnd, WM_APP_UPDATE_STATE, 4, 0);
    return 0;
}

static void spawn_update_check(BOOL manual, DWORD delay_ms) {
    UpdCheckCtx *ctx = (UpdCheckCtx *)malloc(sizeof(UpdCheckCtx));
    ctx->manual = manual; ctx->delay_ms = delay_ms;
    HANDLE th = CreateThread(NULL, 0, update_check_thread, ctx, 0, NULL);
    if (th) CloseHandle(th);
}

static DWORD WINAPI update_download_thread(LPVOID param) {
    (void)param;
    size_t sz = 0;
    char *bin = winhttp_get_ex(g_app.upd_url, 16 * 1024 * 1024, &sz);
    if (!bin || sz < 65536 || bin[0] != 'M' || bin[1] != 'Z') {
        free(bin); g_app.upd_downloading = FALSE;
        PostMessageW(g_app.hwnd, WM_APP_UPDATE_STATE, 5, 0);
        return 0;
    }
    wchar_t cur[MAX_PATH] = {0}; GetModuleFileNameW(NULL, cur, MAX_PATH);
    wchar_t old_p[MAX_PATH + 8], new_p[MAX_PATH + 8];
    _snwprintf(old_p, MAX_PATH + 8, L"%ls.old", cur);
    _snwprintf(new_p, MAX_PATH + 8, L"%ls.new", cur);
    HANDLE f = CreateFileW(new_p, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
    BOOL ok = FALSE;
    if (f != INVALID_HANDLE_VALUE) {
        DWORD wr = 0; ok = WriteFile(f, bin, (DWORD)sz, &wr, NULL) && wr == (DWORD)sz;
        CloseHandle(f);
    }
    free(bin);
    if (ok) {
        DeleteFileW(old_p);
        if (MoveFileExW(cur, old_p, MOVEFILE_REPLACE_EXISTING) && MoveFileExW(new_p, cur, MOVEFILE_REPLACE_EXISTING)) {
            if (g_app.upd_notes[0]) {
                wchar_t wn_path[MAX_PATH]; get_appdata_subpath(L"whats_new.txt", wn_path, MAX_PATH);
                HANDLE wf = CreateFileW(wn_path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
                if (wf != INVALID_HANDLE_VALUE) { DWORD wr = 0; WriteFile(wf, g_app.upd_notes, (DWORD)strlen(g_app.upd_notes), &wr, NULL); CloseHandle(wf); }
            }
            PostMessageW(g_app.hwnd, WM_APP_UPDATE_STATE, 3, 0);
            return 0;
        }
    }
    g_app.upd_downloading = FALSE;
    PostMessageW(g_app.hwnd, WM_APP_UPDATE_STATE, 5, 0);
    return 0;
}

typedef struct { POINT pt; HWND found; } FindWndCtx;
static BOOL CALLBACK enum_blood_windows_at(HWND hwnd, LPARAM lp) {
    FindWndCtx *c = (FindWndCtx *)lp;
    if (hwnd == g_app.hwnd || !IsWindowVisible(hwnd) || IsIconic(hwnd)) return TRUE;
    wchar_t cls[64] = {0}; GetClassNameW(hwnd, cls, 64);
    if (wcscmp(cls, L"LiteBrowserBloodWindow") != 0) return TRUE;
    RECT wr; GetWindowRect(hwnd, &wr);
    if (PtInRect(&wr, c->pt)) { c->found = hwnd; return FALSE; }
    return TRUE;
}

static void move_tab_index(int from, int to) {
    if (from < 0 || from >= g_app.tab_count || to < 0 || to >= g_app.tab_count || from == to) return;
    Tab tmp = g_app.tabs[from];
    if (from < to) {
        for (int i = from; i < to; i++) g_app.tabs[i] = g_app.tabs[i + 1];
    } else {
        for (int i = from; i > to; i--) g_app.tabs[i] = g_app.tabs[i - 1];
    }
    g_app.tabs[to] = tmp;
    if (g_app.active_tab == from) g_app.active_tab = to;
    else if (from < to && g_app.active_tab > from && g_app.active_tab <= to) g_app.active_tab--;
    else if (from > to && g_app.active_tab >= to && g_app.active_tab < from) g_app.active_tab++;
    if (g_app.split_tab == from) g_app.split_tab = to;
    else if (from < to && g_app.split_tab > from && g_app.split_tab <= to) g_app.split_tab--;
    else if (from > to && g_app.split_tab >= to && g_app.split_tab < from) g_app.split_tab++;
    repaint();
}

static void tear_off_or_merge_tab(int idx, POINT screen_pt) {
    if (idx < 0 || idx >= g_app.tab_count) return;
    Tab *t = &g_app.tabs[idx];
    FindWndCtx fc = { screen_pt, NULL };
    EnumWindows(enum_blood_windows_at, (LPARAM)&fc);
    if (fc.found) {
        char payload[2100];
        _snprintf(payload, sizeof(payload), "%d|%s", t->is_private ? 1 : 0, t->url);
        COPYDATASTRUCT cds; cds.dwData = LBTB_MAGIC; cds.cbData = (DWORD)(strlen(payload) + 1); cds.lpData = payload;
        SendMessageW(fc.found, WM_COPYDATA, (WPARAM)g_app.hwnd, (LPARAM)&cds);
        SetForegroundWindow(fc.found);
        if (g_app.tab_count <= 1) PostMessageW(g_app.hwnd, WM_CLOSE, 0, 0);
        else close_tab(idx);
        return;
    }
    if (g_app.tab_count <= 1) {
        SetWindowPos(g_app.hwnd, NULL, screen_pt.x - sc(160), screen_pt.y - sc(18), 0, 0, SWP_NOSIZE | SWP_NOZORDER);
        return;
    }
    wchar_t exe[MAX_PATH] = {0}; GetModuleFileNameW(NULL, exe, MAX_PATH);
    wchar_t *wurl = utf8_to_wstr(t->url, -1);
    wchar_t cmd[3072];
    _snwprintf(cmd, 3072, L"\"%ls\" --pos %d,%d %ls--open-url \"%ls\"",
        exe, (int)(screen_pt.x - sc(160)), (int)(screen_pt.y - sc(18)),
        t->is_private ? L"--private " : L"", wurl);
    free(wurl);
    STARTUPINFOW si; ZeroMemory(&si, sizeof(si)); si.cb = sizeof(si);
    PROCESS_INFORMATION pi; ZeroMemory(&pi, sizeof(pi));
    if (CreateProcessW(NULL, cmd, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) {
        CloseHandle(pi.hProcess); CloseHandle(pi.hThread);
        close_tab(idx);
    }
}

// ============================================================================
// Auto Profile Importer (Chrome, Edge, Brave, Opera/GX, Vivaldi, Firefox, LiteBrowser RS)
// + HTML Bookmarks & CSV Passwords Importers (using built-in winsqlite3.dll)
// ============================================================================
static BOOL path_exists_w(const wchar_t *p) { return GetFileAttributesW(p) != INVALID_FILE_ATTRIBUTES; }

static BOOL find_firefox_profile_dir(wchar_t *out, size_t cap) {
    wchar_t roaming[MAX_PATH] = {0}; GetEnvironmentVariableW(L"APPDATA", roaming, MAX_PATH);
    if (!roaming[0]) return FALSE;
    wchar_t pat[MAX_PATH]; _snwprintf(pat, MAX_PATH, L"%ls\\Mozilla\\Firefox\\Profiles\\*", roaming);
    WIN32_FIND_DATAW fd; HANDLE h = FindFirstFileW(pat, &fd);
    if (h == INVALID_HANDLE_VALUE) return FALSE;
    BOOL found = FALSE;
    do {
        if ((fd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) && fd.cFileName[0] != L'.') {
            wchar_t cand[MAX_PATH], places[MAX_PATH];
            _snwprintf(cand, MAX_PATH, L"%ls\\Mozilla\\Firefox\\Profiles\\%ls", roaming, fd.cFileName);
            _snwprintf(places, MAX_PATH, L"%ls\\places.sqlite", cand);
            if (path_exists_w(places)) {
                if (!found || wcsstr(fd.cFileName, L"default-release") != NULL) {
                    wcsncpy(out, cand, cap - 1); out[cap - 1] = 0; found = TRUE;
                }
            }
        }
    } while (FindNextFileW(h, &fd));
    FindClose(h);
    return found;
}

static BOOL get_browser_profile_dir(const char *id, wchar_t *out, size_t cap, int *kind_out) {
    wchar_t local[MAX_PATH] = {0}, roaming[MAX_PATH] = {0};
    GetEnvironmentVariableW(L"LOCALAPPDATA", local, MAX_PATH);
    GetEnvironmentVariableW(L"APPDATA", roaming, MAX_PATH);
    if (strcmp(id, "chrome") == 0)       { _snwprintf(out, cap, L"%ls\\Google\\Chrome\\User Data\\Default", local); *kind_out = 1; return TRUE; }
    if (strcmp(id, "edge") == 0)         { _snwprintf(out, cap, L"%ls\\Microsoft\\Edge\\User Data\\Default", local); *kind_out = 1; return TRUE; }
    if (strcmp(id, "brave") == 0)        { _snwprintf(out, cap, L"%ls\\BraveSoftware\\Brave-Browser\\User Data\\Default", local); *kind_out = 1; return TRUE; }
    if (strcmp(id, "vivaldi") == 0)      { _snwprintf(out, cap, L"%ls\\Vivaldi\\User Data\\Default", local); *kind_out = 1; return TRUE; }
    if (strcmp(id, "opera") == 0)        { _snwprintf(out, cap, L"%ls\\Opera Software\\Opera Stable", roaming); *kind_out = 1; return TRUE; }
    if (strcmp(id, "operagx") == 0)      { _snwprintf(out, cap, L"%ls\\Opera Software\\Opera GX Stable", roaming); *kind_out = 1; return TRUE; }
    if (strcmp(id, "firefox") == 0)      { *kind_out = 2; return find_firefox_profile_dir(out, cap); }
    if (strcmp(id, "litebrowser_rs") == 0) { _snwprintf(out, cap, L"%ls\\LiteBrowserRS", roaming); *kind_out = 3; return TRUE; }
    return FALSE;
}

static char *detect_browsers_json(void) {
    static const struct { const char *id; const char *name; } CANDS[] = {
        { "chrome", "Google Chrome" }, { "edge", "Microsoft Edge" }, { "brave", "Brave" },
        { "opera", "Opera" }, { "operagx", "Opera GX" }, { "vivaldi", "Vivaldi" },
        { "firefox", "Mozilla Firefox" }, { "litebrowser_rs", "LiteBrowser RS" }
    };
    size_t cap = 2048, len = 0; char *out = (char *)malloc(cap); out[len++] = '[';
    int added = 0;
    for (int i = 0; i < 8; i++) {
        wchar_t dir[MAX_PATH] = {0}; int kind = 0;
        if (!get_browser_profile_dir(CANDS[i].id, dir, MAX_PATH, &kind)) continue;
        BOOL ok = FALSE, has_pw = FALSE;
        wchar_t p1[MAX_PATH], p2[MAX_PATH];
        if (kind == 1) {
            _snwprintf(p1, MAX_PATH, L"%ls\\Bookmarks", dir);
            _snwprintf(p2, MAX_PATH, L"%ls\\History", dir);
            ok = path_exists_w(p1) || path_exists_w(p2);
        } else if (kind == 2) {
            _snwprintf(p1, MAX_PATH, L"%ls\\places.sqlite", dir);
            ok = path_exists_w(p1);
        } else if (kind == 3) {
            _snwprintf(p1, MAX_PATH, L"%ls\\config.json", dir);
            _snwprintf(p2, MAX_PATH, L"%ls\\vault.bin", dir);
            has_pw = path_exists_w(p2);
            ok = path_exists_w(p1) || has_pw;
        }
        if (ok) {
            char entry[256];
            _snprintf(entry, sizeof(entry), "%s{\"id\":\"%s\",\"name\":\"%s\",\"has_pw\":%s}",
                added > 0 ? "," : "", CANDS[i].id, CANDS[i].name, has_pw ? "true" : "false");
            size_t el = strlen(entry);
            if (len + el + 4 >= cap) { cap *= 2; out = (char *)realloc(out, cap); }
            memcpy(out + len, entry, el); len += el; added++;
        }
    }
    out[len++] = ']'; out[len] = 0;
    return out;
}

static void add_bookmark_if_missing(const char *title, const char *url) {
    if (!url || (strncmp(url, "http://", 7) != 0 && strncmp(url, "https://", 8) != 0)) return;
    if (!lb_is_bookmarked(g_app.brain, (const uint8_t *)url, strlen(url))) {
        const char *t = (title && title[0]) ? title : url;
        lb_toggle_bookmark(g_app.brain, (const uint8_t *)t, strlen(t), (const uint8_t *)url, strlen(url));
    }
}

static char *read_file_utf8_w(const wchar_t *path, size_t max_sz) {
    HANDLE f = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL, OPEN_EXISTING, 0, NULL);
    if (f == INVALID_HANDLE_VALUE) return NULL;
    DWORD sz = GetFileSize(f, NULL);
    if (sz == INVALID_FILE_SIZE || sz == 0 || sz > max_sz) { CloseHandle(f); return NULL; }
    char *buf = (char *)malloc((size_t)sz + 1);
    if (!buf) { CloseHandle(f); return NULL; }
    DWORD rd = 0; ReadFile(f, buf, sz, &rd, NULL); buf[rd] = 0;
    CloseHandle(f); return buf;
}

static int import_chromium_bookmarks_file(const wchar_t *path) {
    char *json = read_file_utf8_w(path, 8 * 1024 * 1024);
    if (!json) return 0;
    int count = 0;
    const char *p = json;
    while ((p = strstr(p, "\"type\"")) != NULL) {
        const char *colon = strchr(p + 6, ':');
        if (!colon) break;
        const char *q = colon + 1; while (*q == ' ' || *q == '\t') q++;
        if (strncmp(q, "\"url\"", 5) == 0) {
            const char *obj_start = p;
            while (obj_start > json && *obj_start != '{') obj_start--;
            const char *obj_end = strchr(q, '}');
            if (obj_end) {
                size_t olen = (size_t)(obj_end - obj_start + 1);
                if (olen < 4096) {
                    char chunk[4096]; memcpy(chunk, obj_start, olen); chunk[olen] = 0;
                    char title[256] = {0}, url[2048] = {0};
                    // Extract "name" and "url" allowing optional spaces after ':'
                    const char *np = strstr(chunk, "\"name\"");
                    if (np) { const char *c = strchr(np + 6, '"'); if (c) { c++; size_t i = 0; while (*c && *c != '"' && i + 1 < sizeof(title)) { if (*c == '\\' && c[1]) c++; title[i++] = *c++; } title[i] = 0; } }
                    const char *up = strstr(chunk, "\"url\"");
                    if (up) { const char *c = strchr(up + 5, '"'); if (c) { c++; size_t i = 0; while (*c && *c != '"' && i + 1 < sizeof(url)) { if (*c == '\\' && c[1]) c++; url[i++] = *c++; } url[i] = 0; } }
                    if (strncmp(url, "http://", 7) == 0 || strncmp(url, "https://", 8) == 0) {
                        add_bookmark_if_missing(title, url);
                        count++;
                    }
                }
            }
        }
        p = q + 1;
    }
    free(json);
    return count;
}

typedef int (__cdecl *PFN_sqlite3_open_v2)(const char *, void **, int, const char *);
typedef int (__cdecl *PFN_sqlite3_prepare_v2)(void *, const char *, int, void **, const char **);
typedef int (__cdecl *PFN_sqlite3_step)(void *);
typedef const unsigned char *(__cdecl *PFN_sqlite3_column_text)(void *, int);
typedef int64_t (__cdecl *PFN_sqlite3_column_int64)(void *, int);
typedef int (__cdecl *PFN_sqlite3_finalize)(void *);
typedef int (__cdecl *PFN_sqlite3_close)(void *);

static int import_sqlite_rows(const wchar_t *src_db, const char *sql, BOOL is_bookmark, int ts_mode) {
    if (!path_exists_w(src_db)) return 0;
    wchar_t tmp_dir[MAX_PATH] = {0}, tmp_db[MAX_PATH] = {0};
    GetTempPathW(MAX_PATH, tmp_dir);
    _snwprintf(tmp_db, MAX_PATH, L"%lslbb_imp_%lu.sqlite", tmp_dir, (unsigned long)GetTickCount());
    if (!CopyFileW(src_db, tmp_db, FALSE)) return 0;
    HMODULE mod = LoadLibraryW(L"winsqlite3.dll");
    if (!mod) { DeleteFileW(tmp_db); return 0; }
    PFN_sqlite3_open_v2      fn_open  = (PFN_sqlite3_open_v2)GetProcAddress(mod, "sqlite3_open_v2");
    PFN_sqlite3_prepare_v2   fn_prep  = (PFN_sqlite3_prepare_v2)GetProcAddress(mod, "sqlite3_prepare_v2");
    PFN_sqlite3_step         fn_step  = (PFN_sqlite3_step)GetProcAddress(mod, "sqlite3_step");
    PFN_sqlite3_column_text  fn_text  = (PFN_sqlite3_column_text)GetProcAddress(mod, "sqlite3_column_text");
    PFN_sqlite3_column_int64 fn_i64   = (PFN_sqlite3_column_int64)GetProcAddress(mod, "sqlite3_column_int64");
    PFN_sqlite3_finalize     fn_fin   = (PFN_sqlite3_finalize)GetProcAddress(mod, "sqlite3_finalize");
    PFN_sqlite3_close        fn_close = (PFN_sqlite3_close)GetProcAddress(mod, "sqlite3_close");
    int count = 0;
    if (fn_open && fn_prep && fn_step && fn_text && fn_fin && fn_close) {
        char *db_utf8 = wstr_to_utf8(tmp_db);
        void *db = NULL;
        if (fn_open(db_utf8, &db, 1 /* SQLITE_OPEN_READONLY */, NULL) == 0 && db) {
            void *stmt = NULL;
            if (fn_prep(db, sql, -1, &stmt, NULL) == 0 && stmt) {
                while (fn_step(stmt) == 100 /* SQLITE_ROW */) {
                    const char *t = (const char *)fn_text(stmt, 0);
                    const char *u = (const char *)fn_text(stmt, 1);
                    if (u && (strncmp(u, "http://", 7) == 0 || strncmp(u, "https://", 8) == 0)) {
                        const char *title = (t && t[0]) ? t : u;
                        if (is_bookmark) add_bookmark_if_missing(title, u);
                        else {
                            uint64_t ts = now_unix_secs();
                            if (fn_i64 && ts_mode == 1) {
                                int64_t raw = fn_i64(stmt, 2);
                                if (raw > 11644473600000000LL) ts = (uint64_t)((raw / 1000000LL) - 11644473600LL);
                            } else if (fn_i64 && ts_mode == 2) {
                                int64_t raw = fn_i64(stmt, 2);
                                if (raw > 1000000LL) ts = (uint64_t)(raw / 1000000LL);
                            }
                            lb_record_history(g_app.brain, (const uint8_t *)title, strlen(title), (const uint8_t *)u, strlen(u), ts);
                        }
                        count++;
                    }
                }
                fn_fin(stmt);
            }
            fn_close(db);
        }
        free(db_utf8);
    }
    FreeLibrary(mod);
    DeleteFileW(tmp_db);
    return count;
}

static int import_litebrowser_rs_vault(const wchar_t *vault_path) {
    HANDLE f = CreateFileW(vault_path, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    if (f == INVALID_HANDLE_VALUE) return 0;
    DWORD sz = GetFileSize(f, NULL);
    if (sz == INVALID_FILE_SIZE || sz == 0 || sz > 4 * 1024 * 1024) { CloseHandle(f); return 0; }
    BYTE *enc = (BYTE *)malloc(sz); DWORD rd = 0;
    ReadFile(f, enc, sz, &rd, NULL); CloseHandle(f);
    DATA_BLOB in_b = { rd, enc }, out_b = { 0, NULL };
    int count = 0;
    if (CryptUnprotectData(&in_b, NULL, NULL, NULL, NULL, 0, &out_b)) {
        char *json = (char *)malloc(out_b.cbData + 1);
        memcpy(json, out_b.pbData, out_b.cbData); json[out_b.cbData] = 0;
        SecureZeroMemory(out_b.pbData, out_b.cbData); LocalFree(out_b.pbData);
        const char *p = json;
        while ((p = strchr(p, '{')) != NULL) {
            const char *end = strchr(p, '}'); if (!end) break;
            size_t len = (size_t)(end - p + 1);
            if (len < 2048) {
                char chunk[2048]; memcpy(chunk, p, len); chunk[len] = 0;
                char name[256] = {0}, url[1024] = {0}, user[256] = {0}, pass[256] = {0};
                json_get_str(chunk, "name", name, sizeof(name));
                json_get_str(chunk, "url", url, sizeof(url));
                json_get_str(chunk, "username", user, sizeof(user));
                json_get_str(chunk, "password", pass, sizeof(pass));
                if (url[0] && pass[0]) {
                    vault_add_entry(name[0] ? name : url, url, user, pass);
                    count++;
                }
                SecureZeroMemory(pass, sizeof(pass));
            }
            p = end + 1;
        }
        SecureZeroMemory(json, out_b.cbData); free(json);
    }
    free(enc);
    return count;
}

static void import_browser_profile(void *wv, const char *id, BOOL do_bm, BOOL do_hist, BOOL do_pw) {
    wchar_t dir[MAX_PATH] = {0}; int kind = 0;
    if (!get_browser_profile_dir(id, dir, MAX_PATH, &kind)) {
        set_toast("Browser profile not found");
        notify_settings_popup(wv, "Browser profile not found", FALSE, -1);
        return;
    }
    int bm_n = 0, hi_n = 0, pw_n = 0;
    wchar_t p[MAX_PATH];
    if (kind == 1) {
        if (do_bm) { _snwprintf(p, MAX_PATH, L"%ls\\Bookmarks", dir); bm_n = import_chromium_bookmarks_file(p); }
        if (do_hist) { _snwprintf(p, MAX_PATH, L"%ls\\History", dir); hi_n = import_sqlite_rows(p, "SELECT title, url, last_visit_time FROM urls ORDER BY last_visit_time DESC LIMIT 300", FALSE, 1); }
    } else if (kind == 2) {
        _snwprintf(p, MAX_PATH, L"%ls\\places.sqlite", dir);
        if (do_bm) bm_n = import_sqlite_rows(p, "SELECT b.title, p.url FROM moz_bookmarks b JOIN moz_places p ON b.fk = p.id WHERE b.type = 1", TRUE, 0);
        if (do_hist) hi_n = import_sqlite_rows(p, "SELECT title, url, last_visit_date FROM moz_places WHERE visit_count > 0 ORDER BY last_visit_date DESC LIMIT 300", FALSE, 2);
    } else if (kind == 3) {
        if (do_bm || do_hist) {
            _snwprintf(p, MAX_PATH, L"%ls\\config.json", dir);
            char *cfg = read_file_utf8_w(p, 8 * 1024 * 1024);
            if (cfg) {
                if (do_bm) {
                    const char *bp = strstr(cfg, "\"bookmarks\"");
                    const char *bend = bp ? strchr(bp, ']') : NULL;
                    if (bp && bend) {
                        const char *q = bp;
                        while ((q = strchr(q, '{')) != NULL && q < bend) {
                            const char *e = strchr(q, '}'); if (!e || e > bend) break;
                            size_t l = (size_t)(e - q + 1);
                            if (l < 2048) { char ch[2048]; memcpy(ch, q, l); ch[l] = 0; char t[256] = {0}, u[1024] = {0}; json_get_str(ch, "title", t, sizeof(t)); json_get_str(ch, "url", u, sizeof(u)); if (u[0]) { add_bookmark_if_missing(t, u); bm_n++; } }
                            q = e + 1;
                        }
                    }
                }
                if (do_hist) {
                    const char *hp = strstr(cfg, "\"history\"");
                    const char *hend = hp ? strchr(hp, ']') : NULL;
                    if (hp && hend) {
                        const char *q = hp;
                        while ((q = strchr(q, '{')) != NULL && q < hend) {
                            const char *e = strchr(q, '}'); if (!e || e > hend) break;
                            size_t l = (size_t)(e - q + 1);
                            if (l < 2048) { char ch[2048]; memcpy(ch, q, l); ch[l] = 0; char t[256] = {0}, u[1024] = {0}; json_get_str(ch, "title", t, sizeof(t)); json_get_str(ch, "url", u, sizeof(u)); if (u[0]) { lb_record_history(g_app.brain, (const uint8_t *)(t[0] ? t : u), strlen(t[0] ? t : u), (const uint8_t *)u, strlen(u), now_unix_secs()); hi_n++; } }
                            q = e + 1;
                        }
                    }
                }
                free(cfg);
            }
        }
        if (do_pw) { _snwprintf(p, MAX_PATH, L"%ls\\vault.bin", dir); pw_n = import_litebrowser_rs_vault(p); }
    }
    refresh_bookmarks_bar(); layout_ui(); repaint();
    uint64_t pw_total = 0; char *tmp_v = load_vault_redacted_json(&pw_total); free(tmp_v);
    char msg[128];
    if (bm_n + hi_n + pw_n > 0)
        _snprintf(msg, sizeof(msg), "Imported %d bookmarks, %d history, %d passwords!", bm_n, hi_n, pw_n);
    else
        _snprintf(msg, sizeof(msg), "No new data found to import from that profile");
    set_toast(msg);
    notify_settings_popup(wv, msg, (bm_n + hi_n + pw_n) > 0, (int)pw_total);
}

static int import_bookmarks_html_text(const char *html) {
    int count = 0;
    const char *p = html;
    while (*p) {
        if ((p[0] == '<') && (p[1] == 'a' || p[1] == 'A') && (p[2] == ' ' || p[2] == '\t')) {
            const char *gt = strchr(p, '>'); if (!gt) break;
            const char *href = p;
            while (href < gt) {
                if (_strnicmp(href, "href=\"", 6) == 0) {
                    href += 6;
                    const char *q2 = strchr(href, '"');
                    if (q2 && q2 < gt) {
                        char url[1024] = {0}, title[256] = {0};
                        size_t ul = (size_t)(q2 - href); if (ul >= sizeof(url)) ul = sizeof(url) - 1;
                        memcpy(url, href, ul); url[ul] = 0;
                        const char *cl = gt + 1;
                        size_t ti = 0;
                        while (*cl && *cl != '<' && ti + 1 < sizeof(title)) title[ti++] = *cl++;
                        title[ti] = 0;
                        if (strncmp(url, "http://", 7) == 0 || strncmp(url, "https://", 8) == 0) {
                            add_bookmark_if_missing(title, url); count++;
                        }
                    }
                    break;
                }
                href++;
            }
            p = gt + 1;
        } else p++;
    }
    refresh_bookmarks_bar(); layout_ui(); repaint();
    return count;
}

static const char *csv_next_field(const char *p, char *out, size_t cap, BOOL *eol) {
    *eol = FALSE; size_t i = 0;
    if (*p == '"') {
        p++;
        while (*p) {
            if (*p == '"' && p[1] == '"') { if (i + 1 < cap) out[i++] = '"'; p += 2; }
            else if (*p == '"') { p++; break; }
            else { if (i + 1 < cap) out[i++] = *p; p++; }
        }
        while (*p && *p != ',' && *p != '\n' && *p != '\r') p++;
    } else {
        while (*p && *p != ',' && *p != '\n' && *p != '\r') { if (i + 1 < cap) out[i++] = *p; p++; }
    }
    out[i] = 0;
    if (*p == ',') p++;
    else { *eol = TRUE; while (*p == '\r' || *p == '\n') p++; }
    return p;
}

static int import_passwords_csv_text(const char *csv) {
    const char *p = csv;
    if ((unsigned char)p[0] == 0xEF && (unsigned char)p[1] == 0xBB && (unsigned char)p[2] == 0xBF) p += 3;
    int col_name = -1, col_url = -1, col_user = -1, col_pass = -1;
    // Parse header row
    for (int col = 0; *p && col < 16; col++) {
        char f[64] = {0}; BOOL eol = FALSE;
        p = csv_next_field(p, f, sizeof(f), &eol);
        if (_stricmp(f, "name") == 0 || _stricmp(f, "title") == 0) col_name = col;
        else if (_stricmp(f, "url") == 0 || _stricmp(f, "origin") == 0 || _stricmp(f, "login_uri") == 0 || _stricmp(f, "website") == 0) col_url = col;
        else if (_stricmp(f, "username") == 0 || _stricmp(f, "login_username") == 0 || _stricmp(f, "user") == 0 || _stricmp(f, "email") == 0) col_user = col;
        else if (_stricmp(f, "password") == 0 || _stricmp(f, "login_password") == 0) col_pass = col;
        if (eol) break;
    }
    if (col_url < 0 || col_pass < 0) return 0;
    int count = 0;
    while (*p) {
        char name[256] = {0}, url[1024] = {0}, user[256] = {0}, pass[256] = {0}, f[1024] = {0};
        for (int col = 0; *p && col < 16; col++) {
            BOOL eol = FALSE;
            p = csv_next_field(p, f, sizeof(f), &eol);
            if (col == col_name) strncpy(name, f, sizeof(name) - 1);
            else if (col == col_url) strncpy(url, f, sizeof(url) - 1);
            else if (col == col_user) strncpy(user, f, sizeof(user) - 1);
            else if (col == col_pass) strncpy(pass, f, sizeof(pass) - 1);
            if (eol) break;
        }
        if (url[0] && pass[0]) {
            vault_add_entry(name[0] ? name : url, url, user, pass);
            count++;
        }
        SecureZeroMemory(pass, sizeof(pass));
    }
    return count;
}

static HRESULT on_web_message(void *ctx, void *sender, void *args) {
    int idx = find_tab_by_id(((TabCtx *)ctx)->tab_id); if (idx < 0 || !args) return S_OK;
    void **avt = *(void ***)args; LPWSTR wmsg = NULL;
    // ICoreWebView2WebMessageReceivedEventArgs: 4 = WebMessageAsJson, 5 = TryGetWebMessageAsString
    if (FAILED(((HRESULT (STDMETHODCALLTYPE *)(void *, LPWSTR *))avt[5])(args, &wmsg)) || !wmsg) {
        if (FAILED(((HRESULT (STDMETHODCALLTYPE *)(void *, LPWSTR *))avt[4])(args, &wmsg)) || !wmsg) return S_OK;
    }
    char *msg = wstr_to_utf8(wmsg); CoTaskMemFree(wmsg);

    char type[64] = {0};
    if (!json_get_str(msg, "type", type, sizeof(type))) { free(msg); return S_OK; }

    // Allow HTTPS password capture from non-private tabs via silent banner
    if (strcmp(type, "save_captured_password") == 0) {
        if (!g_app.tabs[idx].is_private && strncmp(g_app.tabs[idx].url, "https://", 8) == 0) {
            char url[1024] = {0}, title[256] = {0}, user[256] = {0}, pass[256] = {0};
            if (json_get_str(msg, "url", url, sizeof(url)) && json_get_str(msg, "password", pass, sizeof(pass)) && pass[0]) {
                json_get_str(msg, "title", title, sizeof(title)); json_get_str(msg, "username", user, sizeof(user));
                clear_active_banner(FALSE);
                g_app.banner_kind = BANNER_PASSWORD;
                strncpy(g_app.banner_pw_title, title, 255); strncpy(g_app.banner_pw_url, url, 1023);
                strncpy(g_app.banner_pw_user, user, 255); strncpy(g_app.banner_pw_pass, pass, 255);
                layout_ui(); repaint();
            }
        }
        free(msg); return S_OK;
    }

    // Strict origin lockdown for all privileged messages
    if (strncmp(g_app.tabs[idx].url, "lite://", 7) != 0) { free(msg); return S_OK; }

    if (strcmp(type, "navigate") == 0) {
        char val[1024] = {0};
        if (json_get_str(msg, "value", val, sizeof(val))) {
            uint8_t res[2048]; uint32_t rn = lb_resolve_omnibox(g_app.brain, (const uint8_t *)val, strlen(val), res, sizeof(res) - 1);
            res[rn] = 0; navigate_tab(idx, (const char *)res);
        }
    } else if (strcmp(type, "open_passwords") == 0) { open_new_tab_ex("lite://passwords", FALSE); }
    else if (strcmp(type, "update_filters") == 0) {
        set_toast("Updating adblock lists...");
        HANDLE th = CreateThread(NULL, 0, filter_update_thread, NULL, 0, NULL); if (th) CloseHandle(th);
    } else if (strcmp(type, "clear_permissions") == 0) {
        lb_clear_permissions(g_app.brain); set_toast("Permissions reset"); render_internal(idx, "lite://settings");
    } else if (strcmp(type, "register_default") == 0) {
        register_default_browser_blood(); set_toast("Opening Default Apps...");
    } else if (strcmp(type, "import_cookies") == 0) {
        size_t cap = strlen(msg) + 1;
        char *raw = (char *)malloc(cap);
        if (raw) {
            if (json_get_str(msg, "text", raw, cap)) import_netscape_cookies_into_webview(sender, raw);
            SecureZeroMemory(raw, cap); free(raw);
        }
    } else if (strcmp(type, "import_cookies_file") == 0) {
        PostMessageW(g_app.hwnd, WM_APP_IMPORT_COOKIES_FILE, (WPARAM)g_app.tabs[idx].id, 0);
    } else if (strcmp(type, "import_browser_profile") == 0) {
        char bid[64] = {0};
        if (json_get_str(msg, "id", bid, sizeof(bid))) {
            BOOL do_bm = strstr(msg, "\"bookmarks\":true") != NULL;
            BOOL do_hi = strstr(msg, "\"history\":true") != NULL;
            BOOL do_pw = strstr(msg, "\"passwords\":true") != NULL;
            import_browser_profile(sender, bid, do_bm, do_hi, do_pw);
        }
    } else if (strcmp(type, "import_bookmarks_html") == 0) {
        size_t cap = strlen(msg) + 1; char *raw = (char *)malloc(cap);
        if (raw) {
            if (json_get_str(msg, "text", raw, cap)) {
                int n = import_bookmarks_html_text(raw);
                char tb[96];
                if (n > 0) _snprintf(tb, sizeof(tb), "Imported %d bookmarks successfully!", n);
                else _snprintf(tb, sizeof(tb), "No valid bookmarks found in HTML file");
                set_toast(tb);
                notify_settings_popup(sender, tb, n > 0, -1);
            }
            free(raw);
        }
    } else if (strcmp(type, "import_passwords_csv") == 0) {
        size_t cap = strlen(msg) + 1; char *raw = (char *)malloc(cap);
        if (raw) {
            if (json_get_str(msg, "text", raw, cap)) {
                int n = import_passwords_csv_text(raw);
                uint64_t pw_total = 0; char *tmp_v = load_vault_redacted_json(&pw_total); free(tmp_v);
                char tb[96];
                if (n > 0) _snprintf(tb, sizeof(tb), "Imported %d passwords into encrypted vault!", n);
                else _snprintf(tb, sizeof(tb), "No valid passwords found in CSV file");
                set_toast(tb);
                notify_settings_popup(sender, tb, n > 0, (int)pw_total);
            }
            SecureZeroMemory(raw, cap); free(raw);
        }
    } else if (strcmp(type, "clear_downloads") == 0) {
        g_app.dl_count = 0; render_internal(idx, "lite://downloads");
    } else if (strcmp(type, "clear_history") == 0) {
        const char *p = strstr(msg, "\"range_secs\":");
        uint64_t range = p ? (uint64_t)_atoi64(p + 13) : 0;
        uint64_t now = now_unix_secs();
        uint64_t cutoff = (range == 0 || range >= now) ? 0 : (now - range);
        uint64_t removed = lb_clear_history(g_app.brain, cutoff);
        char tb[64]; _snprintf(tb, sizeof(tb), "Deleted %llu history items", (unsigned long long)removed);
        set_toast(tb);
        render_internal(idx, "lite://history");
    } else if (strcmp(type, "delete_history_item") == 0) {
        const char *p = strstr(msg, "\"index\":");
        if (p) {
            uint64_t hi = (uint64_t)_atoi64(p + 8);
            lb_delete_history_index(g_app.brain, hi);
            render_internal(idx, "lite://history");
        }
    } else if (strcmp(type, "open_download") == 0 || strcmp(type, "show_download") == 0) {
        const char *p = strstr(msg, "\"index\":");
        if (p) {
            int di = atoi(p + 8);
            if (di >= 0 && di < g_app.dl_count) {
                wchar_t *wp = utf8_to_wstr(g_app.downloads[di].path, -1);
                if (strcmp(type, "open_download") == 0) ShellExecuteW(NULL, L"open", wp, NULL, NULL, SW_SHOWNORMAL);
                else { wchar_t arg[MAX_PATH + 16]; _snwprintf(arg, MAX_PATH + 16, L"/select,\"%ls\"", wp); ShellExecuteW(NULL, L"open", L"explorer.exe", arg, NULL, SW_SHOWNORMAL); }
                free(wp);
            }
        }
    } else if (strcmp(type, "set_search_engine") == 0) {
        const char *p = strstr(msg, "\"index\":"); if (p) { lb_set_search_engine(g_app.brain, (uint64_t)_atoi64(p + 8)); repaint(); }
    } else if (strcmp(type, "set_flag") == 0) {
        char key[64] = {0};
        if (json_get_str(msg, "key", key, sizeof(key))) {
            lb_set_flag(g_app.brain, (const uint8_t *)key, strlen(key), strstr(msg, "\"val\":true") != NULL ? 1 : 0);
            layout_ui(); repaint();
        }
    } else if (strcmp(type, "add_password") == 0) {
        char url[512] = {0}, user[256] = {0}, pass[256] = {0};
        if (json_get_str(msg, "url", url, sizeof(url)) && json_get_str(msg, "password", pass, sizeof(pass))) {
            json_get_str(msg, "username", user, sizeof(user));
            vault_add_entry(url, url, user, pass); SecureZeroMemory(pass, sizeof(pass));
            set_toast("Saved login to vault"); render_internal(idx, g_app.tabs[idx].url);
        }
    } else if (strcmp(type, "reveal_password") == 0 || strcmp(type, "copy_password") == 0) {
        const char *p = strstr(msg, "\"index\":");
        if (p) request_pw_action(idx, atoi(p + 8), strcmp(type, "reveal_password") == 0 ? 1 : 2);
    } else if (strcmp(type, "delete_password") == 0) {
        const char *p = strstr(msg, "\"index\":");
        if (p) { vault_delete_entry(atoi(p + 8)); set_toast("Password deleted"); render_internal(idx, "lite://passwords"); }
    } else if (strcmp(type, "lock_vault") == 0) {
        g_app.vault_unlock_until = 0;
        void **wvt = *(void ***)sender;
        ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, void *))wvt[29])(sender, L"window.__liteLockPasswords && window.__liteLockPasswords();", NULL);
        set_toast("Vault locked");
    } else if (strcmp(type, "check_updates") == 0) {
        set_toast("Checking GitHub for Blood updates...");
        spawn_update_check(TRUE, 0);
    }
    free(msg); return S_OK;
}

static HRESULT on_controller_created(void *ctx, void *hr_p, void *controller) {
    int tab_id = ((TabCtx *)ctx)->tab_id; free(ctx);
    int idx = find_tab_by_id(tab_id);
    if ((HRESULT)(intptr_t)hr_p < 0 || !controller || idx < 0) return S_OK;

    com_addref(controller); g_app.tabs[idx].controller = controller;
    void **cvt = *(void ***)controller; void *wv = NULL;
    if (FAILED(((HRESULT (STDMETHODCALLTYPE *)(void *, void **))cvt[25])(controller, &wv)) || !wv) return S_OK;
    g_app.tabs[idx].webview = wv; void **wvt = *(void ***)wv;

    if (g_app.wv_pid == 0) {
        UINT32 pid = 0; if (SUCCEEDED(((HRESULT (STDMETHODCALLTYPE *)(void *, UINT32 *))wvt[37])(wv, &pid))) g_app.wv_pid = pid;
    }
    ((HRESULT (STDMETHODCALLTYPE *)(void *, RECT))cvt[6])(controller, content_rect());
    ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))cvt[4])(controller, idx == g_app.active_tab ? TRUE : FALSE);

    EventRegistrationToken tok;
    ((HRESULT (STDMETHODCALLTYPE *)(void *, void *, EventRegistrationToken *))cvt[19])(controller, make_handler(on_accelerator_key, NULL), &tok);

    // Inject Smart Dark Mode + HTTPS Password Capture init scripts
    uint8_t dm_buf[4096]; uint32_t dm_n = lb_dark_init_script(dm_buf, sizeof(dm_buf) - 1); dm_buf[dm_n] = 0;
    wchar_t *wdm = utf8_to_wstr((const char *)dm_buf, (int)dm_n);
    ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, void *))wvt[27])(wv, wdm, NULL); free(wdm);

    uint8_t pw_buf[2048]; uint32_t pw_n = lb_password_capture_script(pw_buf, sizeof(pw_buf) - 1); pw_buf[pw_n] = 0;
    wchar_t *wpw = utf8_to_wstr((const char *)pw_buf, (int)pw_n);
    ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, void *))wvt[27])(wv, wpw, NULL); free(wpw);

    if (lb_get_flag(g_app.brain, (const uint8_t *)"adblock_enabled", 15)) {
        uint8_t yt_buf[8192]; uint32_t yt_n = lb_youtube_adblock_script(yt_buf, sizeof(yt_buf) - 1); yt_buf[yt_n] = 0;
        wchar_t *wyt = utf8_to_wstr((const char *)yt_buf, (int)yt_n);
        ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, void *))wvt[27])(wv, wyt, NULL); free(wyt);
    }

    g_app.tabs[idx].ab_filter_attached = FALSE;
    sync_adblock_filter(idx);
    TabCtx *t1 = (TabCtx *)malloc(sizeof(TabCtx)); t1->tab_id = tab_id; ((HRESULT (STDMETHODCALLTYPE *)(void *, void *, EventRegistrationToken *))wvt[55])(wv, make_handler(on_web_resource_requested, t1), &tok);
    TabCtx *t2 = (TabCtx *)malloc(sizeof(TabCtx)); t2->tab_id = tab_id; ((HRESULT (STDMETHODCALLTYPE *)(void *, void *, EventRegistrationToken *))wvt[7])(wv, make_handler(on_navigation_starting, t2), &tok);
    TabCtx *t3 = (TabCtx *)malloc(sizeof(TabCtx)); t3->tab_id = tab_id; ((HRESULT (STDMETHODCALLTYPE *)(void *, void *, EventRegistrationToken *))wvt[15])(wv, make_handler(on_navigation_completed, t3), &tok);
    TabCtx *t4 = (TabCtx *)malloc(sizeof(TabCtx)); t4->tab_id = tab_id; ((HRESULT (STDMETHODCALLTYPE *)(void *, void *, EventRegistrationToken *))wvt[46])(wv, make_handler(on_title_changed, t4), &tok);
    TabCtx *t5 = (TabCtx *)malloc(sizeof(TabCtx)); t5->tab_id = tab_id; ((HRESULT (STDMETHODCALLTYPE *)(void *, void *, EventRegistrationToken *))wvt[44])(wv, make_handler(on_new_window, t5), &tok);
    TabCtx *t6 = (TabCtx *)malloc(sizeof(TabCtx)); t6->tab_id = tab_id; ((HRESULT (STDMETHODCALLTYPE *)(void *, void *, EventRegistrationToken *))wvt[34])(wv, make_handler(on_web_message, t6), &tok);
    TabCtx *t7 = (TabCtx *)malloc(sizeof(TabCtx)); t7->tab_id = tab_id; ((HRESULT (STDMETHODCALLTYPE *)(void *, void *, EventRegistrationToken *))wvt[23])(wv, make_handler(on_permission_requested, t7), &tok);

    void *wv4 = NULL;
    if (SUCCEEDED(com_qi(wv, &IID_WV2_4, &wv4)) && wv4) {
        void **v4 = *(void ***)wv4;
        ((HRESULT (STDMETHODCALLTYPE *)(void *, void *, EventRegistrationToken *))v4[75])(wv4, make_handler(on_download_starting, NULL), &tok);
        com_release(wv4);
    }

    navigate_tab(idx, g_app.tabs[idx].url);
    return S_OK;
}

static void create_tab_webview(int idx) {
    if (!g_app.env || idx < 0 || idx >= g_app.tab_count) return;
    TabCtx *ctx = (TabCtx *)malloc(sizeof(TabCtx)); ctx->tab_id = g_app.tabs[idx].id;
    void **evt = *(void ***)g_app.env;
    ((HRESULT (STDMETHODCALLTYPE *)(void *, HWND, void *))evt[3])(g_app.env, g_app.hwnd, make_handler(on_controller_created, ctx));
}

static HRESULT on_env_created(void *ctx, void *hr_p, void *env) {
    (void)ctx; if ((HRESULT)(intptr_t)hr_p < 0 || !env) return S_OK;
    com_addref(env); g_app.env = env;
    if (g_app.tab_count == 0) open_new_tab_ex(g_app.startup_url[0] ? g_app.startup_url : "lite://newtab", g_app.startup_private);
    else create_tab_webview(g_app.active_tab);
    return S_OK;
}

// ============================================================================
// Tab Operations + Two-Stage Sleeping (TrySuspend + Hard Discard)
// ============================================================================
static void soft_sleep_tab(int idx) {
    if (idx < 0 || idx >= g_app.tab_count || idx == g_app.active_tab) return;
    Tab *t = &g_app.tabs[idx];
    if (!t->webview || t->sleeping || t->discarded) return;
    void *wv3 = NULL;
    if (SUCCEEDED(com_qi(t->webview, &IID_WV2_3, &wv3)) && wv3) {
        void **v3 = *(void ***)wv3;
        ((HRESULT (STDMETHODCALLTYPE *)(void *, void *))v3[68])(wv3, NULL);
        com_release(wv3);
        t->sleeping = TRUE;
    }
}

static void hard_discard_tab(int idx) {
    if (idx < 0 || idx >= g_app.tab_count || idx == g_app.active_tab) return;
    Tab *t = &g_app.tabs[idx];
    if (t->controller) {
        void **cvt = *(void ***)t->controller;
        ((HRESULT (STDMETHODCALLTYPE *)(void *))cvt[24])(t->controller);
        com_release(t->controller); t->controller = NULL;
    }
    if (t->webview) { com_release(t->webview); t->webview = NULL; }
    t->sleeping = FALSE; t->discarded = TRUE;
}

static void open_new_tab_ex(const char *url, BOOL is_private) {
    if (g_app.tab_count >= MAX_TABS) return;
    int prev = g_app.active_tab;
    int auto_pip = lb_get_flag(g_app.brain, (const uint8_t *)"auto_pip", 8);
    int idx = g_app.tab_count++;
    Tab *t = &g_app.tabs[idx]; memset(t, 0, sizeof(Tab));
    t->id = ++g_app.next_tab_id; t->is_private = is_private; t->zoom = 1.0; t->last_active = GetTickCount();
    strncpy(t->url, url && url[0] ? url : "lite://newtab", sizeof(t->url) - 1);
    strcpy(t->title, is_private ? "Private Tab" : "New Tab");
    g_app.active_tab = idx;

    if (prev >= 0 && prev < idx && g_app.tabs[prev].controller) {
        g_app.tabs[prev].last_active = GetTickCount();
        if (auto_pip && g_app.tabs[prev].webview && strncmp(g_app.tabs[prev].url, "lite://", 7) != 0)
            try_enter_pip_then_hide(g_app.tabs[prev].webview, g_app.tabs[prev].controller, g_app.tabs[prev].id);
        else { void **cvt = *(void ***)g_app.tabs[prev].controller; ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))cvt[4])(g_app.tabs[prev].controller, FALSE); }
    }
    if (g_app.tab_count >= 16 && (g_app.tab_count - 16) % 3 == 0 && g_app.banner_kind == BANNER_NONE &&
        !lb_get_flag(g_app.brain, (const uint8_t *)"vertical_tabs", 13) &&
        !lb_get_flag(g_app.brain, (const uint8_t *)"suppress_vertical_tabs_suggestion", 33)) {
        g_app.banner_kind = BANNER_VERTICAL; layout_ui();
    }
    sync_omnibox(); create_tab_webview(idx); repaint();
}

static void switch_to_tab(int idx) {
    if (idx < 0 || idx >= g_app.tab_count) return;
    int prev = g_app.active_tab; g_app.active_tab = idx;
    int auto_pip = lb_get_flag(g_app.brain, (const uint8_t *)"auto_pip", 8);
    if (prev != idx && prev >= 0 && prev < g_app.tab_count && g_app.tabs[prev].controller) {
        g_app.tabs[prev].last_active = GetTickCount();
        if (auto_pip && g_app.tabs[prev].webview && strncmp(g_app.tabs[prev].url, "lite://", 7) != 0)
            try_enter_pip_then_hide(g_app.tabs[prev].webview, g_app.tabs[prev].controller, g_app.tabs[prev].id);
        else { void **cvt = *(void ***)g_app.tabs[prev].controller; ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))cvt[4])(g_app.tabs[prev].controller, FALSE); }
    }
    Tab *t = &g_app.tabs[idx]; t->last_active = GetTickCount();
    if (t->controller) {
        if (t->sleeping && t->webview) {
            void *wv3 = NULL;
            if (SUCCEEDED(com_qi(t->webview, &IID_WV2_3, &wv3)) && wv3) {
                void **v3 = *(void ***)wv3; ((HRESULT (STDMETHODCALLTYPE *)(void *))v3[69])(wv3); com_release(wv3);
            }
            t->sleeping = FALSE;
        }
        void **cvt = *(void ***)t->controller;
        ((HRESULT (STDMETHODCALLTYPE *)(void *, RECT))cvt[6])(t->controller, content_rect());
        ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))cvt[4])(t->controller, TRUE);
        if (auto_pip && t->webview) try_exit_pip_on_focus(t->webview);
    } else if (g_app.env) {
        t->discarded = FALSE; create_tab_webview(idx);
    }
    sync_omnibox(); repaint();
}

static void toggle_split_view(void) {
    if (g_app.split_tab >= 0) {
        int st = g_app.split_tab;
        g_app.split_tab = -1;
        if (st >= 0 && st < g_app.tab_count && st != g_app.active_tab && g_app.tabs[st].controller) {
            void **cvt = *(void ***)g_app.tabs[st].controller;
            ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))cvt[4])(g_app.tabs[st].controller, FALSE);
        }
        layout_ui(); repaint(); set_toast("Split View OFF");
        return;
    }
    int other = -1;
    for (int i = 0; i < g_app.tab_count; i++) {
        if (i != g_app.active_tab) { other = i; break; }
    }
    if (other < 0) {
        int cur = g_app.active_tab;
        open_new_tab_ex("lite://newtab", FALSE);
        other = g_app.active_tab;
        g_app.active_tab = cur;
    }
    g_app.split_tab = other;
    if (g_app.split_ratio < 0.25 || g_app.split_ratio > 0.75) g_app.split_ratio = 0.5;
    if (!g_app.tabs[other].controller && g_app.env) { g_app.tabs[other].discarded = FALSE; create_tab_webview(other); }
    layout_ui(); repaint(); set_toast("Split View ON (drag divider)");
}

static void close_tab(int idx) {
    if (idx < 0 || idx >= g_app.tab_count) return;
    if (g_app.split_tab == idx) g_app.split_tab = -1;
    else if (g_app.split_tab > idx) g_app.split_tab--;
    if (!g_app.tabs[idx].is_private && g_app.tabs[idx].url[0] && g_app.closed_count < MAX_CLOSED) {
        strncpy(g_app.closed_urls[g_app.closed_count++], g_app.tabs[idx].url, 2047);
    }
    if (g_app.tabs[idx].controller) {
        void **cvt = *(void ***)g_app.tabs[idx].controller;
        ((HRESULT (STDMETHODCALLTYPE *)(void *))cvt[24])(g_app.tabs[idx].controller); com_release(g_app.tabs[idx].controller);
    }
    if (g_app.tabs[idx].webview) com_release(g_app.tabs[idx].webview);
    for (int i = idx; i + 1 < g_app.tab_count; i++) g_app.tabs[i] = g_app.tabs[i + 1];
    g_app.tab_count--;
    if (g_app.tab_count == 0) { PostMessageW(g_app.hwnd, WM_CLOSE, 0, 0); return; }
    if (g_app.active_tab >= g_app.tab_count) g_app.active_tab = g_app.tab_count - 1;
    switch_to_tab(g_app.active_tab);
}

static void refresh_bookmarks_bar(void) {
    g_app.bm_bar_count = 0;
    uint8_t tsv[8192]; uint32_t tn = lb_get_bookmarks_tsv(g_app.brain, tsv, sizeof(tsv) - 1); tsv[tn] = 0;
    char *line = (char *)tsv;
    while (*line && g_app.bm_bar_count < MAX_BM_BAR) {
        char *nl = strchr(line, '\n'); if (nl) *nl = 0;
        char *tab = strchr(line, '\t');
        if (tab) {
            *tab = 0;
            strncpy(g_app.bm_bar[g_app.bm_bar_count].title, line, 127);
            strncpy(g_app.bm_bar[g_app.bm_bar_count].url, tab + 1, 1023);
            g_app.bm_bar_count++;
        }
        if (!nl) break; line = nl + 1;
    }
}

// ============================================================================
// Task Manager Private Working Set RAM Monitor
// ============================================================================
typedef struct {
    SIZE_T PeakVirtualSize, VirtualSize; ULONG PageFaultCount, _pad;
    SIZE_T PeakWorkingSetSize, WorkingSetSize, QuotaPeakPagedPoolUsage, QuotaPagedPoolUsage;
    SIZE_T QuotaPeakNonPagedPoolUsage, QuotaNonPagedPoolUsage, PagefileUsage, PeakPagefileUsage;
    SIZE_T PrivateUsage, PrivateWorkingSetSize; ULONGLONG SharedCommitUsage;
} VM_COUNTERS_EX2_LB;
typedef LONG (NTAPI *PFN_NtQIP)(HANDLE, ULONG, PVOID, ULONG, PULONG);

static double proc_private_ws_mb(DWORD pid) {
    static PFN_NtQIP pNtQIP = NULL;
    if (!pNtQIP) { HMODULE nt = GetModuleHandleW(L"ntdll.dll"); if (nt) pNtQIP = (PFN_NtQIP)GetProcAddress(nt, "NtQueryInformationProcess"); }
    HANDLE h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid); if (!h) return 0.0;
    if (pNtQIP) {
        VM_COUNTERS_EX2_LB vm2; memset(&vm2, 0, sizeof(vm2)); ULONG rl = 0;
        if (pNtQIP(h, 3, &vm2, (ULONG)sizeof(vm2), &rl) == 0 && vm2.PrivateWorkingSetSize > 0) {
            CloseHandle(h); return (double)vm2.PrivateWorkingSetSize / (1024.0 * 1024.0);
        }
    }
    PROCESS_MEMORY_COUNTERS_EX pmc; pmc.cb = sizeof(pmc); double mb = 0.0;
    if (GetProcessMemoryInfo(h, (PROCESS_MEMORY_COUNTERS *)&pmc, sizeof(pmc))) mb = (double)pmc.WorkingSetSize / (1024.0 * 1024.0);
    CloseHandle(h); return mb;
}

static void sample_ram(void) {
    DWORD my_pid = GetCurrentProcessId(); g_app.shell_mb = proc_private_ws_mb(my_pid);
    typedef struct { DWORD pid, ppid; } PP; PP procs[2048]; int pc = 0;
    HANDLE snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
    if (snap != INVALID_HANDLE_VALUE) {
        PROCESSENTRY32W pe; pe.dwSize = sizeof(pe);
        if (Process32FirstW(snap, &pe)) do { if (pc < 2048) { procs[pc].pid = pe.th32ProcessID; procs[pc].ppid = pe.th32ParentProcessID; pc++; } } while (Process32NextW(snap, &pe));
        CloseHandle(snap);
    }
    DWORD q[256], vis[256]; int qh = 0, qt = 0, vc = 0; vis[vc++] = my_pid;
    for (int i = 0; i < pc; i++) if (procs[i].ppid == my_pid && qt < 256) q[qt++] = procs[i].pid;
    if (g_app.wv_pid && g_app.wv_pid != my_pid && qt < 256) q[qt++] = g_app.wv_pid;
    double wv = 0.0;
    while (qh < qt) {
        DWORD pid = q[qh++]; BOOL seen = FALSE;
        for (int v = 0; v < vc; v++) if (vis[v] == pid) { seen = TRUE; break; }
        if (seen) continue; if (vc < 256) vis[vc++] = pid;
        wv += proc_private_ws_mb(pid);
        for (int i = 0; i < pc; i++) if (procs[i].ppid == pid && qt < 256) q[qt++] = procs[i].pid;
    }
    g_app.wv_mb = wv;
}

static DWORD WINAPI ram_monitor_thread(LPVOID lp) {
    (void)lp;
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    int last_s = -1, last_w = -1;
    while (!InterlockedCompareExchange(&g_app.ram_stop, 0, 0)) {
        sample_ram();
        int cur_s = (int)round(g_app.shell_mb), cur_w = (int)round(g_app.wv_mb);
        if (cur_s != last_s || cur_w != last_w) {
            last_s = cur_s; last_w = cur_w;
            if (g_app.hwnd) PostMessageW(g_app.hwnd, WM_APP_RAM_UPDATED, 0, 0);
        }
        for (int k = 0; k < 25 && !InterlockedCompareExchange(&g_app.ram_stop, 0, 0); k++) Sleep(100);
    }
    return 0;
}

// ============================================================================
// Chrome Layout, Painting & Dark Menus
// ============================================================================
static void add_hit(HitKind k, int idx, RECT r) { if (g_app.hit_count < 200) g_app.hits[g_app.hit_count++] = (HitBox){k, idx, r}; }
static void draw_ibtn(HDC dc, RECT r, LPCWSTR glyph, HitKind k, COLORREF base_bg, BOOL has_bg, COLORREF fg) {
    BOOL hov = (g_app.hover_kind == k);
    if (hov || has_bg) {
        COLORREF bg = hov ? (has_bg ? RGB(min(255, GetRValue(base_bg) + 18), min(255, GetGValue(base_bg) + 18), min(255, GetBValue(base_bg) + 18)) : COL_TAB_HOV) : base_bg;
        round_pill(dc, r, bg, bg, sc(7));
    }
    draw_wtxt(dc, glyph, r, g_app.font_icon, fg, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
    add_hit(k, 0, r);
}
static void draw_dl_btn(HDC dc, RECT r) {
    if (g_app.hover_kind == HIT_DOWNLOADS) round_pill(dc, r, COL_TAB_HOV, COL_TAB_HOV, sc(7));
    int dx = 0;
    if (g_app.dl_shake_start) {
        DWORD el = GetTickCount() - g_app.dl_shake_start;
        if (el < 480) { double s = el / 1000.0; dx = (int)round(sin(s * 40.0) * (1.0 - s / 0.48) * sc(3)); }
    }
    draw_wtxt(dc, RI_ARROW_DOWN, (RECT){r.left + dx, r.top, r.right + dx, r.bottom}, g_app.font_icon, COL_TEXT, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
    if (g_app.dl_unread_dot) {
        int d = sc(7); round_pill(dc, (RECT){r.right - d - sc(2), r.top + sc(2), r.right - sc(2), r.top + sc(2) + d}, RGB(46, 213, 128), COL_NAV_BG, d);
    }
    add_hit(HIT_DOWNLOADS, 0, r);
}

static void layout_ui(void) {
    RECT rc; GetClientRect(g_app.hwnd, &rc);
    int w = rc.right, tbh = tab_bar_h(), nbh = nav_bar_h(), sb = sidebar_w();
    int pad = sc(8), sq = sc(28), gap = sc(4);
    if (sb > 0) {
        int oy = tbh + sc(38), oh = sc(18);
        MoveWindow(g_app.omnibox, pad + sc(40), oy + sc(4), sb - pad * 2 - sc(44), oh, TRUE);
    } else {
        int left_end = pad + sq * 3 + gap * 3 + sc(42) + gap;
        int right_w = sq * 6 + gap * 5 + pad;
        int omni_w = w - left_end - right_w - gap; if (omni_w < sc(100)) omni_w = sc(100);
        int oh = sc(18);
        MoveWindow(g_app.omnibox, left_end + sc(10), tbh + (nbh - oh) / 2, omni_w - sc(20), oh, TRUE);
    }
    if (g_app.find_visible) {
        int fy = (sb > 0 ? tbh : tbh + nbh) + bm_bar_h() + banner_h();
        MoveWindow(g_app.find_edit, sb + sc(52), fy + sc(8), sc(220), sc(18), TRUE);
        ShowWindow(g_app.find_edit, SW_SHOW);
    } else {
        ShowWindow(g_app.find_edit, SW_HIDE);
    }
    if (g_app.active_tab >= 0 && g_app.active_tab < g_app.tab_count && g_app.tabs[g_app.active_tab].controller) {
        RECT cr = content_rect();
        BOOL split_ok = (g_app.split_tab >= 0 && g_app.split_tab < g_app.tab_count && g_app.split_tab != g_app.active_tab);
        if (split_ok) {
            int cw = cr.right - cr.left;
            int div_x = cr.left + (int)(cw * g_app.split_ratio);
            RECT lr = { cr.left, cr.top, div_x - sc(2), cr.bottom };
            RECT rr = { div_x + sc(3), cr.top, cr.right, cr.bottom };
            void *lc = g_app.tabs[g_app.active_tab].controller; void **lvt = *(void ***)lc;
            ((HRESULT (STDMETHODCALLTYPE *)(void *, RECT))lvt[6])(lc, lr);
            ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))lvt[4])(lc, TRUE);
            ((HRESULT (STDMETHODCALLTYPE *)(void *))lvt[23])(lc);
            void *rc_ctrl = g_app.tabs[g_app.split_tab].controller;
            if (rc_ctrl) {
                void **rvt = *(void ***)rc_ctrl;
                ((HRESULT (STDMETHODCALLTYPE *)(void *, RECT))rvt[6])(rc_ctrl, rr);
                ((HRESULT (STDMETHODCALLTYPE *)(void *, BOOL))rvt[4])(rc_ctrl, TRUE);
                ((HRESULT (STDMETHODCALLTYPE *)(void *))rvt[23])(rc_ctrl);
            }
        } else {
            void *ctrl = g_app.tabs[g_app.active_tab].controller; void **cvt = *(void ***)ctrl;
            ((HRESULT (STDMETHODCALLTYPE *)(void *, RECT))cvt[6])(ctrl, cr);
            ((HRESULT (STDMETHODCALLTYPE *)(void *))cvt[23])(ctrl);
        }
    }
}

static void paint_chrome(void) {
    PAINTSTRUCT ps; HDC hdc = BeginPaint(g_app.hwnd, &ps); RECT rc; GetClientRect(g_app.hwnd, &rc);
    int w = rc.right, h = rc.bottom; HDC mdc = CreateCompatibleDC(hdc); HBITMAP mbmp = CreateCompatibleBitmap(hdc, w, h); HGDIOBJ obmp = SelectObject(mdc, mbmp);
    SetBkMode(mdc, TRANSPARENT); g_app.hit_count = 0;

    int tbh = tab_bar_h(), nbh = nav_bar_h(), sb = sidebar_w();
    int pad = sc(8), sq = sc(28), gap = sc(4);

    // 1. Title / Tab bar
    fill_rect_col(mdc, (RECT){0, 0, w, tbh}, COL_TITLE_BG);
    int wbw = sc(44);
    RECT r_close = { w - wbw, 0, w, tbh }, r_max = { w - wbw * 2, 0, w - wbw, tbh }, r_min = { w - wbw * 3, 0, w - wbw * 2, tbh };
    if (g_app.hover_kind == HIT_WIN_CLOSE) fill_rect_col(mdc, r_close, COL_RED);
    if (g_app.hover_kind == HIT_WIN_MAX)   fill_rect_col(mdc, r_max, COL_TAB_HOV);
    if (g_app.hover_kind == HIT_WIN_MIN)   fill_rect_col(mdc, r_min, COL_TAB_HOV);
    draw_wtxt(mdc, RI_CLOSE, r_close, g_app.font_icon_sm, COL_TEXT, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    draw_wtxt(mdc, IsZoomed(g_app.hwnd) ? RI_RESTORE : RI_MAXIMIZE, r_max, g_app.font_icon_sm, COL_TEXT, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    draw_wtxt(mdc, RI_MINIMIZE, r_min, g_app.font_icon_sm, COL_TEXT, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    add_hit(HIT_WIN_CLOSE, 0, r_close); add_hit(HIT_WIN_MAX, 0, r_max); add_hit(HIT_WIN_MIN, 0, r_min);

    char pill_txt[96];
    if (g_app.toast[0] && GetTickCount() < g_app.toast_until) strcpy(pill_txt, g_app.toast);
    else _snprintf(pill_txt, sizeof(pill_txt), "%.0f MB (%.0f+%.0f)", g_app.shell_mb + g_app.wv_mb, g_app.shell_mb, g_app.wv_mb);
    RECT ram_r = { r_min.left - sc(136), sc(7), r_min.left - sc(10), tbh - sc(7) };
    round_pill(mdc, ram_r, COL_PILL_BG, COL_BORDER, sc(10));
    draw_txt(mdc, pill_txt, ram_r, g_app.font_sm, COL_MUTED, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    if (sb == 0) {
        int tx = sc(8), avail = ram_r.left - sc(46) - tx;
        int tw = g_app.tab_count > 0 ? avail / g_app.tab_count : sc(180);
        if (tw > sc(200)) tw = sc(200); if (tw < sc(80)) tw = sc(80);
        for (int i = 0; i < g_app.tab_count; i++) {
            RECT tabr = { tx, sc(5), tx + tw - sc(4), tbh - sc(3) };
            BOOL act = (i == g_app.active_tab || i == g_app.split_tab);
            BOOL hov = (g_app.hover_kind == HIT_TAB && g_app.hover_idx == i) || (g_app.hover_kind == HIT_TAB_CLOSE && g_app.hover_idx == i);
            round_pill(mdc, tabr, act ? COL_TAB_ACT : (hov ? COL_TAB_HOV : COL_TAB_INACT), act ? COL_CRIMSON : (hov ? COL_TAB_HOV : COL_TAB_INACT), sc(8));
            LPCWSTR tico = g_app.tabs[i].is_private ? RI_PRIVATE : (g_app.tabs[i].sleeping || g_app.tabs[i].discarded ? RI_MOON : (strcmp(g_app.tabs[i].url, "lite://passwords") == 0 ? RI_LOCK : (strcmp(g_app.tabs[i].url, "lite://downloads") == 0 ? RI_ARROW_DOWN : RI_STAR_LINE)));
            draw_wtxt(mdc, tico, (RECT){tabr.left + sc(6), tabr.top, tabr.left + sc(22), tabr.bottom}, g_app.font_icon_sm, g_app.tabs[i].is_private ? RGB(230, 120, 255) : COL_MUTED, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            draw_txt(mdc, g_app.tabs[i].title, (RECT){tabr.left + sc(24), tabr.top, tabr.right - sc(24), tabr.bottom}, act ? g_app.font_bold : g_app.font_ui, act ? COL_TEXT : COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX);
            if (hov) {
                RECT cr = { tabr.right - sc(22), tabr.top + sc(5), tabr.right - sc(4), tabr.bottom - sc(5) };
                if (g_app.hover_kind == HIT_TAB_CLOSE && g_app.hover_idx == i) round_pill(mdc, cr, COL_RED, COL_RED, sc(5));
                draw_wtxt(mdc, RI_CLOSE, cr, g_app.font_icon_sm, COL_TEXT, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                add_hit(HIT_TAB_CLOSE, i, cr);
            }
            add_hit(HIT_TAB, i, tabr); tx += tw;
        }
        draw_ibtn(mdc, (RECT){tx + sc(2), sc(6), tx + sc(28), tbh - sc(6)}, RI_ADD, HIT_NEW_TAB, 0, FALSE, COL_TEXT);
    } else {
        draw_txt(mdc, "LiteBrowser Blood", (RECT){sc(12), 0, sc(200), tbh}, g_app.font_bold, COL_TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    }

    const char *cur_url = (g_app.active_tab >= 0 && g_app.active_tab < g_app.tab_count) ? g_app.tabs[g_app.active_tab].url : "";
    int dark_on = lb_is_dark_for_url(g_app.brain, (const uint8_t *)cur_url, strlen(cur_url));
    int ad_on   = lb_is_adblock_for_url(g_app.brain, (const uint8_t *)cur_url, strlen(cur_url));
    int bm_on   = lb_is_bookmarked(g_app.brain, (const uint8_t *)cur_url, strlen(cur_url));
    uint8_t se_buf[16]; uint32_t se_n = lb_get_search_engine_short(g_app.brain, se_buf, sizeof(se_buf) - 1); se_buf[se_n] = 0;

    if (sb == 0) {
        fill_rect_col(mdc, (RECT){0, tbh, w, tbh + nbh}, COL_NAV_BG);
        int by = tbh + (nbh - sq) / 2, x = pad;
        draw_ibtn(mdc, (RECT){x, by, x + sq, by + sq}, RI_ARROW_LEFT, HIT_BACK, 0, FALSE, COL_TEXT); x += sq + gap;
        draw_ibtn(mdc, (RECT){x, by, x + sq, by + sq}, RI_ARROW_RIGHT, HIT_FWD, 0, FALSE, COL_TEXT); x += sq + gap;
        draw_ibtn(mdc, (RECT){x, by, x + sq, by + sq}, RI_REFRESH, HIT_RELOAD, 0, FALSE, COL_TEXT); x += sq + gap;
        RECT ser = { x, by, x + sc(42), by + sq };
        round_pill(mdc, ser, g_app.hover_kind == HIT_ENGINE ? COL_TAB_HOV : COL_PILL_BG, COL_BORDER, sc(7));
        draw_txt(mdc, (const char *)se_buf, ser, g_app.font_sm, COL_TEXT, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        add_hit(HIT_ENGINE, 0, ser); x += sc(42) + gap;

        int rx = w - pad - sq;
        draw_ibtn(mdc, (RECT){rx, by, rx + sq, by + sq}, RI_MENU, HIT_MENU, 0, FALSE, COL_TEXT); rx -= sq + gap;
        draw_dl_btn(mdc, (RECT){rx, by, rx + sq, by + sq}); rx -= sq + gap;
        draw_ibtn(mdc, (RECT){rx, by, rx + sq, by + sq}, bm_on ? RI_STAR_FILL : RI_STAR_LINE, HIT_STAR, 0, FALSE, bm_on ? RGB(245, 200, 76) : COL_TEXT); rx -= sq + gap;
        draw_ibtn(mdc, (RECT){rx, by, rx + sq, by + sq}, ad_on ? RI_SHIELD_CHECK : RI_SHIELD_OFF, HIT_ADBLOCK, ad_on ? COL_GREEN : RGB(54, 48, 58), TRUE, COL_TEXT); rx -= sq + gap;
        draw_ibtn(mdc, (RECT){rx, by, rx + sq, by + sq}, dark_on ? RI_MOON : RI_SUN, HIT_DARK, dark_on ? COL_CRIMSON : RGB(54, 48, 58), TRUE, COL_TEXT); rx -= sq + gap;
        draw_ibtn(mdc, (RECT){rx, by, rx + sq, by + sq}, RI_BOOK_OPEN, HIT_READER, 0, FALSE, COL_TEXT);

        round_pill(mdc, (RECT){x, by, rx - gap, by + sq}, COL_INPUT_BG, COL_BORDER, sc(12));
    } else {
        fill_rect_col(mdc, (RECT){0, tbh, sb, h}, COL_NAV_BG);
        int x = pad, y = tbh + sc(6), bsz = sc(24);
        draw_ibtn(mdc, (RECT){x, y, x + bsz, y + bsz}, RI_ARROW_LEFT, HIT_BACK, 0, FALSE, COL_TEXT); x += bsz + sc(2);
        draw_ibtn(mdc, (RECT){x, y, x + bsz, y + bsz}, RI_ARROW_RIGHT, HIT_FWD, 0, FALSE, COL_TEXT); x += bsz + sc(2);
        draw_ibtn(mdc, (RECT){x, y, x + bsz, y + bsz}, RI_REFRESH, HIT_RELOAD, 0, FALSE, COL_TEXT); x += bsz + sc(2);
        draw_ibtn(mdc, (RECT){x, y, x + bsz, y + bsz}, dark_on ? RI_MOON : RI_SUN, HIT_DARK, dark_on ? COL_CRIMSON : RGB(54, 48, 58), TRUE, COL_TEXT); x += bsz + sc(2);
        draw_ibtn(mdc, (RECT){x, y, x + bsz, y + bsz}, ad_on ? RI_SHIELD_CHECK : RI_SHIELD_OFF, HIT_ADBLOCK, ad_on ? COL_GREEN : RGB(54, 48, 58), TRUE, COL_TEXT); x += bsz + sc(2);
        draw_ibtn(mdc, (RECT){x, y, x + bsz, y + bsz}, bm_on ? RI_STAR_FILL : RI_STAR_LINE, HIT_STAR, 0, FALSE, bm_on ? RGB(245, 200, 76) : COL_TEXT); x += bsz + sc(2);
        draw_dl_btn(mdc, (RECT){x, y, x + bsz, y + bsz}); x += bsz + sc(2);
        draw_ibtn(mdc, (RECT){x, y, x + bsz, y + bsz}, RI_MENU, HIT_MENU, 0, FALSE, COL_TEXT);

        int oy = tbh + sc(36);
        RECT ser = { pad, oy, pad + sc(34), oy + sc(26) };
        round_pill(mdc, ser, COL_PILL_BG, COL_BORDER, sc(7));
        draw_txt(mdc, (const char *)se_buf, ser, g_app.font_sm, COL_TEXT, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        add_hit(HIT_ENGINE, 0, ser);
        round_pill(mdc, (RECT){pad + sc(38), oy, sb - pad, oy + sc(26)}, COL_INPUT_BG, COL_BORDER, sc(8));

        int ty = oy + sc(36) - g_app.vtab_scroll;
        for (int i = 0; i < g_app.tab_count; i++) {
            RECT tabr = { pad, ty, sb - pad, ty + sc(30) };
            if (tabr.bottom > oy + sc(30) && tabr.top < h) {
                BOOL act = (i == g_app.active_tab || i == g_app.split_tab);
                BOOL hov = (g_app.hover_kind == HIT_TAB && g_app.hover_idx == i) || (g_app.hover_kind == HIT_TAB_CLOSE && g_app.hover_idx == i);
                round_pill(mdc, tabr, act ? COL_TAB_ACT : (hov ? COL_TAB_HOV : COL_NAV_BG), act ? COL_CRIMSON : COL_NAV_BG, sc(7));
                draw_txt(mdc, g_app.tabs[i].title, (RECT){tabr.left + sc(8), tabr.top, tabr.right - sc(24), tabr.bottom}, act ? g_app.font_bold : g_app.font_ui, act ? COL_TEXT : COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX);
                if (hov) {
                    RECT cr = { tabr.right - sc(22), tabr.top + sc(5), tabr.right - sc(4), tabr.bottom - sc(5) };
                    if (g_app.hover_kind == HIT_TAB_CLOSE && g_app.hover_idx == i) round_pill(mdc, cr, COL_RED, COL_RED, sc(5));
                    draw_wtxt(mdc, RI_CLOSE, cr, g_app.font_icon_sm, COL_TEXT, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                    add_hit(HIT_TAB_CLOSE, i, cr);
                }
                add_hit(HIT_TAB, i, tabr);
            }
            ty += sc(34);
        }
        RECT nt_r = { pad, ty + sc(4), sb - pad, ty + sc(32) };
        round_pill(mdc, nt_r, g_app.hover_kind == HIT_NEW_TAB ? COL_TAB_HOV : COL_PILL_BG, COL_BORDER, sc(7));
        draw_txt(mdc, "+ New Tab", nt_r, g_app.font_sm, COL_TEXT, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        add_hit(HIT_NEW_TAB, 0, nt_r);
    }

    int cur_y = (sb > 0) ? tbh : (tbh + nbh);

    // 2. Bookmarks Bar
    int bmh = bm_bar_h();
    if (bmh > 0) {
        fill_rect_col(mdc, (RECT){sb, cur_y, w, cur_y + bmh}, RGB(20, 17, 24));
        int bx = sb + sc(8);
        for (int i = 0; i < g_app.bm_bar_count && bx < w - sc(90); i++) {
            RECT br = { bx, cur_y + sc(3), bx + sc(108), cur_y + bmh - sc(3) };
            if (g_app.hover_kind == HIT_BM_ITEM && g_app.hover_idx == i) round_pill(mdc, br, COL_TAB_HOV, COL_BORDER, sc(6));
            draw_txt(mdc, g_app.bm_bar[i].title, (RECT){br.left + sc(6), br.top, br.right - sc(6), br.bottom}, g_app.font_sm, COL_TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
            add_hit(HIT_BM_ITEM, i, br);
            bx += sc(112);
        }
        cur_y += bmh;
    }

    // 3. Silent In-Browser Dark Banner (Download / Permission / Password / Vertical Tabs)
    int bh = banner_h();
    if (bh > 0) {
        fill_rect_col(mdc, (RECT){sb, cur_y, w, cur_y + bh}, RGB(34, 22, 30));
        char bmsg[384] = {0};
        const char *ok_lbl = "Allow", *no_lbl = "Block";
        if (g_app.banner_kind == BANNER_DOWNLOAD) {
            _snprintf(bmsg, sizeof(bmsg), "%s is trying to download \"%s\", allow it?", g_app.banner_site, g_app.banner_detail);
        } else if (g_app.banner_kind == BANNER_PERMISSION) {
            _snprintf(bmsg, sizeof(bmsg), "%s wants to access your %s — allow this site?", g_app.banner_site, g_app.banner_detail);
        } else if (g_app.banner_kind == BANNER_PASSWORD) {
            _snprintf(bmsg, sizeof(bmsg), "Save login for %s (%s) to your encrypted vault?", g_app.banner_pw_title, g_app.banner_pw_user[0] ? g_app.banner_pw_user : "no username");
            ok_lbl = "Save"; no_lbl = "Not now";
        } else if (g_app.banner_kind == BANNER_VERTICAL) {
            _snprintf(bmsg, sizeof(bmsg), "You have %d tabs open — try Vertical Tabs sidebar?", g_app.tab_count);
            ok_lbl = "Use Vertical Tabs"; no_lbl = "Later";
        } else if (g_app.banner_kind == BANNER_UPDATE) {
            _snprintf(bmsg, sizeof(bmsg), "Update available: blood-v%s -> %s", BLOOD_VERSION, g_app.upd_version);
            ok_lbl = "Update Now"; no_lbl = "Later";
        }
        int right = w - pad;
        if (g_app.banner_kind == BANNER_VERTICAL) {
            RECT r_nev = { right - sc(126), cur_y + sc(5), right, cur_y + bh - sc(5) };
            round_pill(mdc, r_nev, COL_PILL_BG, COL_BORDER, sc(6));
            draw_txt(mdc, "Don't ask again", r_nev, g_app.font_sm, COL_MUTED, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            add_hit(HIT_BANNER_NEVER, 0, r_nev); right = r_nev.left - sc(6);
        }
        RECT r_no = { right - sc(74), cur_y + sc(5), right, cur_y + bh - sc(5) };
        int ok_w = (g_app.banner_kind == BANNER_VERTICAL) ? sc(130) : (g_app.banner_kind == BANNER_UPDATE ? sc(102) : sc(80));
        RECT r_ok = { r_no.left - sc(6) - ok_w, cur_y + sc(5), r_no.left - sc(6), cur_y + bh - sc(5) };
        draw_txt(mdc, bmsg, (RECT){sb + sc(12), cur_y, r_ok.left - sc(10), cur_y + bh}, g_app.font_sm, COL_TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        round_pill(mdc, r_ok, (g_app.banner_kind == BANNER_DOWNLOAD || g_app.banner_kind == BANNER_PERMISSION) ? COL_GREEN : COL_CRIMSON, COL_BORDER, sc(6));
        draw_txt(mdc, ok_lbl, r_ok, g_app.font_sm, COL_TEXT, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        round_pill(mdc, r_no, COL_PILL_BG, COL_BORDER, sc(6));
        draw_txt(mdc, no_lbl, r_no, g_app.font_sm, COL_TEXT, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        add_hit(HIT_BANNER_OK, 0, r_ok); add_hit(HIT_BANNER_NO, 0, r_no);
        cur_y += bh;
    }

    // 4. Find-in-Page Bar
    int fh = find_bar_h();
    if (fh > 0) {
        fill_rect_col(mdc, (RECT){sb, cur_y, w, cur_y + fh}, RGB(24, 20, 28));
        draw_txt(mdc, "Find:", (RECT){sb + sc(10), cur_y, sb + sc(48), cur_y + fh}, g_app.font_sm, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        round_pill(mdc, (RECT){sb + sc(48), cur_y + sc(5), sb + sc(276), cur_y + fh - sc(5)}, COL_INPUT_BG, COL_BORDER, sc(7));
        draw_ibtn(mdc, (RECT){sb + sc(282), cur_y + sc(4), sb + sc(308), cur_y + fh - sc(4)}, RI_ARROW_UP, HIT_FIND_PREV, 0, FALSE, COL_TEXT);
        draw_ibtn(mdc, (RECT){sb + sc(312), cur_y + sc(4), sb + sc(338), cur_y + fh - sc(4)}, RI_ARROW_DOWN, HIT_FIND_NEXT, 0, FALSE, COL_TEXT);
        draw_ibtn(mdc, (RECT){sb + sc(342), cur_y + sc(4), sb + sc(368), cur_y + fh - sc(4)}, RI_CLOSE, HIT_FIND_CLOSE, 0, FALSE, COL_TEXT);
    }

    // 5. Split View center divider bar
    if (g_app.split_tab >= 0 && g_app.split_tab < g_app.tab_count && g_app.split_tab != g_app.active_tab) {
        RECT cr = content_rect();
        int div_x = cr.left + (int)((cr.right - cr.left) * g_app.split_ratio);
        fill_rect_col(mdc, (RECT){div_x - sc(2), cr.top, div_x + sc(3), cr.bottom}, g_app.dragging_split ? COL_CRIMSON : COL_BORDER);
    }

    BitBlt(hdc, 0, 0, w, h, mdc, 0, 0, SRCCOPY);
    SelectObject(mdc, obmp); DeleteObject(mbmp); DeleteDC(mdc); EndPaint(g_app.hwnd, &ps);
}

static void show_hamburger_menu(RECT anchor) {
    if (g_app.last_menu_hit == HIT_MENU && GetTickCount() - g_app.last_menu_dismiss_ms < 250) { g_app.last_menu_hit = HIT_NONE; return; }
    BOOL bm = lb_get_flag(g_app.brain, (const uint8_t *)"show_bookmarks_bar", 18) != 0;
    BOOL vt = lb_get_flag(g_app.brain, (const uint8_t *)"vertical_tabs", 13) != 0;
    BOOL pip = lb_get_flag(g_app.brain, (const uint8_t *)"auto_pip", 8) != 0;
    BOOL lr = lb_get_flag(g_app.brain, (const uint8_t *)"low_ram_mode", 12) != 0;
    DarkMenuItem items[] = {
        { SC_NEW_TAB,         RI_ADD,         "New Tab",                      "Ctrl+T",       FALSE, FALSE },
        { SC_NEW_PRIVATE,     RI_PRIVATE,     "New Private Tab",              "Ctrl+Shift+N", FALSE, FALSE },
        { SC_REOPEN_TAB,      RI_REFRESH,     "Reopen Closed Tab",            "Ctrl+Shift+T", FALSE, FALSE },
        { SC_COMMAND_PALETTE, RI_MENU,        "Command Palette",              "Ctrl+K",       FALSE, FALSE },
        { SC_TOGGLE_SPLIT,    RI_MENU,        "Split View (2 Tabs)",          "Ctrl+Shift+S", g_app.split_tab >= 0, FALSE },
        { SC_READER,          RI_BOOK_OPEN,   "Reader Mode",                  "Ctrl+Alt+R",   FALSE, FALSE },
        { SC_FIND,            RI_SEARCH,      "Find in Page",                 "Ctrl+F",       FALSE, FALSE },
        { 0, NULL, "", "", FALSE, TRUE },
        { SC_BOOKMARKS_BAR,   RI_STAR_LINE,   "Show Bookmarks Bar",           "Ctrl+Shift+B", bm,    FALSE },
        { SC_TOGGLE_VERT,     RI_MENU,        "Vertical Tabs Sidebar",        "",             vt,    FALSE },
        { SC_HISTORY,         RI_REFRESH,     "History",                      "Ctrl+H",       FALSE, FALSE },
        { SC_DOWNLOADS,       RI_ARROW_DOWN,  "Downloads",                    "Ctrl+J",       FALSE, FALSE },
        { SC_PASSWORDS,       RI_LOCK,        "Passwords Vault",              "",             FALSE, FALSE },
        { 0, NULL, "", "", FALSE, TRUE },
        { SC_TOGGLE_PIP,      RI_VOLUME_UP,   "Auto Picture-in-Picture",      "",             pip,   FALSE },
        { SC_TOGGLE_LOWRAM,   RI_MOON,        "Aggressive Low-RAM Mode",      "",             lr,    FALSE },
        { SC_SLEEP_BG,        RI_MOON,        "Soft-Sleep Background Tabs",   "",             FALSE, FALSE },
        { SC_DISCARD_BG,      RI_CLOSE,       "Hard-Discard Background Tabs", "",             FALSE, FALSE },
        { SC_UPDATE_ADBLOCK,  RI_SHIELD_CHECK,"Update Adblock Filter Lists",  "",             FALSE, FALSE },
        { 0, NULL, "", "", FALSE, TRUE },
        { SC_ZOOM_IN,         RI_ADD,         "Zoom In",                      "Ctrl++",       FALSE, FALSE },
        { SC_ZOOM_OUT,        RI_MINIMIZE,    "Zoom Out",                     "Ctrl+-",       FALSE, FALSE },
        { SC_ZOOM_RESET,      NULL,           "Reset Zoom",                   "Ctrl+0",       FALSE, FALSE },
        { 0, NULL, "", "", FALSE, TRUE },
        { SC_SETTINGS,        RI_LOCK,        "Settings & Importers",         "",             FALSE, FALSE },
    };
    POINT pt = { anchor.right, anchor.bottom + sc(4) }; ClientToScreen(g_app.hwnd, &pt);
    uint32_t cmd = show_dark_popup_menu(g_app.hwnd, pt.x, pt.y, TRUE, 280, g_app.dpi, g_app.font_ui, g_app.font_sm, g_app.font_icon_sm, items, (int)(sizeof(items) / sizeof(items[0])));
    if (cmd == 0) { g_app.last_menu_hit = HIT_MENU; g_app.last_menu_dismiss_ms = GetTickCount(); }
    else handle_shortcut((int)cmd);
}

static void show_downloads_popup(RECT anchor) {
    if (g_app.last_menu_hit == HIT_DOWNLOADS && GetTickCount() - g_app.last_menu_dismiss_ms < 250) { g_app.last_menu_hit = HIT_NONE; return; }
    g_app.dl_unread_dot = FALSE; repaint();
    DarkMenuItem items[14]; int cnt = 0;
    for (int i = g_app.dl_count - 1; i >= 0 && cnt < 8; i--) {
        items[cnt] = (DarkMenuItem){ (uint32_t)(SC_DL_OPEN_BASE + i), RI_ARROW_DOWN, "", "", strcmp(g_app.downloads[i].state, "completed") == 0, FALSE };
        strncpy(items[cnt].label, g_app.downloads[i].filename, 120);
        strcpy(items[cnt].shortcut, strcmp(g_app.downloads[i].state, "completed") == 0 ? "Open" : g_app.downloads[i].state);
        cnt++;
    }
    if (cnt > 0) items[cnt++] = (DarkMenuItem){ 0, NULL, "", "", FALSE, TRUE };
    items[cnt++] = (DarkMenuItem){ SC_DOWNLOADS, RI_ARROW_DOWN, "All Downloads", "Ctrl+J", FALSE, FALSE };
    POINT pt = { anchor.right, anchor.bottom + sc(4) }; ClientToScreen(g_app.hwnd, &pt);
    uint32_t cmd = show_dark_popup_menu(g_app.hwnd, pt.x, pt.y, TRUE, 290, g_app.dpi, g_app.font_ui, g_app.font_sm, g_app.font_icon_sm, items, cnt);
    if (cmd == 0) { g_app.last_menu_hit = HIT_DOWNLOADS; g_app.last_menu_dismiss_ms = GetTickCount(); }
    else if (cmd >= SC_DL_OPEN_BASE) {
        int di = (int)(cmd - SC_DL_OPEN_BASE);
        if (di >= 0 && di < g_app.dl_count) { wchar_t *wp = utf8_to_wstr(g_app.downloads[di].path, -1); ShellExecuteW(NULL, L"open", wp, NULL, NULL, SW_SHOWNORMAL); free(wp); }
    } else handle_shortcut((int)cmd);
}

static void show_engine_popup(RECT anchor) {
    if (g_app.last_menu_hit == HIT_ENGINE && GetTickCount() - g_app.last_menu_dismiss_ms < 250) { g_app.last_menu_hit = HIT_NONE; return; }
    DarkMenuItem items[] = {
        { SC_SE_BASE + 0, RI_SEARCH, "Google",       "G",   FALSE, FALSE },
        { SC_SE_BASE + 1, RI_SEARCH, "DuckDuckGo",   "DDG", FALSE, FALSE },
        { SC_SE_BASE + 2, RI_SEARCH, "Brave Search", "B",   FALSE, FALSE },
        { SC_SE_BASE + 3, RI_SEARCH, "YouTube",      "YT",  FALSE, FALSE },
        { SC_SE_BASE + 4, RI_SEARCH, "Wikipedia",    "W",   FALSE, FALSE },
    };
    POINT pt = { anchor.left, anchor.bottom + sc(4) }; ClientToScreen(g_app.hwnd, &pt);
    uint32_t cmd = show_dark_popup_menu(g_app.hwnd, pt.x, pt.y, FALSE, 210, g_app.dpi, g_app.font_ui, g_app.font_sm, g_app.font_icon_sm, items, 5);
    if (cmd == 0) { g_app.last_menu_hit = HIT_ENGINE; g_app.last_menu_dismiss_ms = GetTickCount(); }
    else if (cmd >= SC_SE_BASE && cmd < SC_SE_BASE + 5) { lb_set_search_engine(g_app.brain, cmd - SC_SE_BASE); repaint(); }
}

static void trigger_find(BOOL backward) {
    if (g_app.active_tab < 0 || !g_app.tabs[g_app.active_tab].webview) return;
    wchar_t wq[256] = {0}; GetWindowTextW(g_app.find_edit, wq, 256); if (!wq[0]) return;
    wchar_t js[640]; _snwprintf(js, 640, L"window.find(\"%ls\", false, %ls, true);", wq, backward ? L"true" : L"false");
    void **vt = *(void ***)g_app.tabs[g_app.active_tab].webview;
    ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, void *))vt[29])(g_app.tabs[g_app.active_tab].webview, js, NULL);
}

static void handle_shortcut(int sc_id) {
    switch (sc_id) {
        case SC_NEW_TAB: open_new_tab_ex("lite://newtab", FALSE); break;
        case SC_NEW_PRIVATE: open_new_tab_ex("lite://newtab", TRUE); break;
        case SC_CLOSE_TAB: close_tab(g_app.active_tab); break;
        case SC_REOPEN_TAB: if (g_app.closed_count > 0) open_new_tab_ex(g_app.closed_urls[--g_app.closed_count], FALSE); break;
        case SC_FOCUS_OMNI: SetFocus(g_app.omnibox); SendMessageW(g_app.omnibox, EM_SETSEL, 0, -1); break;
        case SC_NEXT_TAB: if (g_app.tab_count > 1) switch_to_tab((g_app.active_tab + 1) % g_app.tab_count); break;
        case SC_PREV_TAB: if (g_app.tab_count > 1) switch_to_tab((g_app.active_tab + g_app.tab_count - 1) % g_app.tab_count); break;
        case SC_RELOAD: if (g_app.active_tab >= 0 && g_app.tabs[g_app.active_tab].webview) { void **vt = *(void ***)g_app.tabs[g_app.active_tab].webview; ((HRESULT (STDMETHODCALLTYPE *)(void *))vt[31])(g_app.tabs[g_app.active_tab].webview); } break;
        case SC_BACK:   if (g_app.active_tab >= 0 && g_app.tabs[g_app.active_tab].webview) { void **vt = *(void ***)g_app.tabs[g_app.active_tab].webview; ((HRESULT (STDMETHODCALLTYPE *)(void *))vt[40])(g_app.tabs[g_app.active_tab].webview); } break;
        case SC_FWD:    if (g_app.active_tab >= 0 && g_app.tabs[g_app.active_tab].webview) { void **vt = *(void ***)g_app.tabs[g_app.active_tab].webview; ((HRESULT (STDMETHODCALLTYPE *)(void *))vt[41])(g_app.tabs[g_app.active_tab].webview); } break;
        case SC_FIND: g_app.find_visible = !g_app.find_visible; layout_ui(); repaint(); if (g_app.find_visible) { SetFocus(g_app.find_edit); SendMessageW(g_app.find_edit, EM_SETSEL, 0, -1); } break;
        case SC_HISTORY: open_new_tab_ex("lite://history", FALSE); break;
        case SC_DOWNLOADS: g_app.dl_unread_dot = FALSE; open_new_tab_ex("lite://downloads", FALSE); break;
        case SC_PASSWORDS: open_new_tab_ex("lite://passwords", FALSE); break;
        case SC_SETTINGS: open_new_tab_ex("lite://settings", FALSE); break;
        case SC_BOOKMARKS_BAR: {
            int cur = lb_get_flag(g_app.brain, (const uint8_t *)"show_bookmarks_bar", 18);
            lb_set_flag(g_app.brain, (const uint8_t *)"show_bookmarks_bar", 18, cur ? 0 : 1);
            refresh_bookmarks_bar(); layout_ui(); repaint(); break;
        }
        case SC_TOGGLE_VERT: {
            int cur = lb_get_flag(g_app.brain, (const uint8_t *)"vertical_tabs", 13);
            lb_set_flag(g_app.brain, (const uint8_t *)"vertical_tabs", 13, cur ? 0 : 1);
            layout_ui(); repaint(); break;
        }
        case SC_TOGGLE_PIP: {
            int cur = lb_get_flag(g_app.brain, (const uint8_t *)"auto_pip", 8);
            lb_set_flag(g_app.brain, (const uint8_t *)"auto_pip", 8, cur ? 0 : 1);
            set_toast(cur ? "Auto-PiP OFF" : "Auto-PiP ON"); break;
        }
        case SC_TOGGLE_LOWRAM: {
            int cur = lb_get_flag(g_app.brain, (const uint8_t *)"low_ram_mode", 12);
            lb_set_flag(g_app.brain, (const uint8_t *)"low_ram_mode", 12, cur ? 0 : 1);
            set_toast(cur ? "Low-RAM OFF" : "Low-RAM ON"); break;
        }
        case SC_SLEEP_BG: for (int i = 0; i < g_app.tab_count; i++) soft_sleep_tab(i); set_toast("Background tabs slept"); repaint(); break;
        case SC_DISCARD_BG: for (int i = 0; i < g_app.tab_count; i++) hard_discard_tab(i); set_toast("Background tabs discarded"); repaint(); break;
        case SC_UPDATE_ADBLOCK: set_toast("Updating adblock lists..."); { HANDLE th = CreateThread(NULL, 0, filter_update_thread, NULL, 0, NULL); if (th) CloseHandle(th); } break;
        case SC_READER:
            if (g_app.active_tab >= 0 && g_app.tabs[g_app.active_tab].webview) {
                uint8_t rb[4096]; uint32_t rn = lb_reader_mode_script(rb, sizeof(rb) - 1); rb[rn] = 0;
                wchar_t *wr = utf8_to_wstr((const char *)rb, (int)rn);
                void **vt = *(void ***)g_app.tabs[g_app.active_tab].webview;
                ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, void *))vt[29])(g_app.tabs[g_app.active_tab].webview, wr, NULL); free(wr);
            } break;
        case SC_COMMAND_PALETTE: {
            hide_popups(); RECT wr; GetWindowRect(g_app.hwnd, &wr);
            int pw = sc(480), ph = sc(300), px = wr.left + (wr.right - wr.left - pw) / 2, py = wr.top + sc(90);
            MoveWindow(g_app.palette_popup, px, py, pw, ph, TRUE);
            MoveWindow(g_app.palette_edit, sc(10), sc(10), pw - sc(20), sc(24), TRUE);
            MoveWindow(g_app.palette_list, sc(8), sc(42), pw - sc(16), ph - sc(50), TRUE);
            SetWindowTextW(g_app.palette_edit, L""); refresh_palette("");
            ShowWindow(g_app.palette_popup, SW_SHOW); SetFocus(g_app.palette_edit); break;
        }
        case SC_ZOOM_IN: case SC_ZOOM_OUT: case SC_ZOOM_RESET:
            if (g_app.active_tab >= 0 && g_app.tabs[g_app.active_tab].controller) {
                Tab *t = &g_app.tabs[g_app.active_tab];
                t->zoom = (sc_id == SC_ZOOM_RESET) ? 1.0 : (t->zoom + (sc_id == SC_ZOOM_IN ? 0.1 : -0.1));
                if (t->zoom < 0.5) t->zoom = 0.5; if (t->zoom > 3.0) t->zoom = 3.0;
                void **cvt = *(void ***)t->controller;
                ((HRESULT (STDMETHODCALLTYPE *)(void *, double))cvt[8])(t->controller, t->zoom);
                char zt[32]; _snprintf(zt, sizeof(zt), "Zoom %.0f%%", t->zoom * 100.0); set_toast(zt);
            } break;
        case SC_TOGGLE_SPLIT: toggle_split_view(); break;
        case SC_TAB_SLEEP: soft_sleep_tab(g_app.ctx_tab_idx); repaint(); break;
        case SC_TAB_DISCARD: hard_discard_tab(g_app.ctx_tab_idx); repaint(); break;
        case SC_TAB_DUP: if (g_app.ctx_tab_idx >= 0 && g_app.ctx_tab_idx < g_app.tab_count) open_new_tab_ex(g_app.tabs[g_app.ctx_tab_idx].url, g_app.tabs[g_app.ctx_tab_idx].is_private); break;
        case SC_TAB_CLOSE_OTHERS:
            for (int i = g_app.tab_count - 1; i >= 0; i--) if (i != g_app.ctx_tab_idx) close_tab(i);
            break;
    }
}

static BOOL is_suppressed_edit_char(WPARAM wp) {
    // Allow standard editing control chars: Ctrl+C (0x03), Backspace (0x08), Ctrl+V (0x16), Ctrl+X (0x18), Ctrl+Z (0x1A)
    if (wp == 0x7F) return TRUE;
    if (wp < 0x20 && wp != 0x03 && wp != 0x08 && wp != 0x16 && wp != 0x18 && wp != 0x1A) return TRUE;
    return FALSE;
}

static LRESULT CALLBACK omni_subclass(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp, UINT_PTR uid, DWORD_PTR ref) {
    (void)uid; HWND parent = (HWND)ref;
    if (msg == WM_KEYDOWN) {
        BOOL ctrl = (GetKeyState(VK_CONTROL) & 0x8000) != 0;
        if (wp == VK_RETURN) { PostMessageW(parent, WM_APP_OMNI_ENTER, 0, 0); return 0; }
        if (wp == VK_ESCAPE) { PostMessageW(parent, WM_APP_SUGGEST_ESC, 0, 0); return 0; }
        if (wp == VK_DOWN)   { PostMessageW(parent, WM_APP_SUGGEST_NAV, 1, 0); return 0; }
        if (wp == VK_UP)     { PostMessageW(parent, WM_APP_SUGGEST_NAV, (WPARAM)-1, 0); return 0; }
        if (!ctrl && wp == VK_TAB) { PostMessageW(parent, WM_APP_SUGGEST_TAB, 0, 0); return 0; }
        if (ctrl && wp == 'A') { SendMessageW(hwnd, EM_SETSEL, 0, -1); return 0; }
        if (ctrl && wp == 'T') { PostMessageW(parent, WM_APP_SHORTCUT, SC_NEW_TAB, 0); return 0; }
        if (ctrl && wp == 'W') { PostMessageW(parent, WM_APP_SHORTCUT, SC_CLOSE_TAB, 0); return 0; }
        if (ctrl && (wp == 'L' || wp == 'E')) { SendMessageW(hwnd, EM_SETSEL, 0, -1); return 0; }
    } else if (msg == WM_CHAR && is_suppressed_edit_char(wp)) return 0;
    return DefSubclassProc(hwnd, msg, wp, lp);
}

static LRESULT CALLBACK find_subclass(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp, UINT_PTR uid, DWORD_PTR ref) {
    (void)uid; HWND parent = (HWND)ref;
    if (msg == WM_KEYDOWN) {
        BOOL ctrl = (GetKeyState(VK_CONTROL) & 0x8000) != 0;
        if (wp == VK_RETURN) { PostMessageW(parent, WM_APP_FIND_ENTER, (GetKeyState(VK_SHIFT) & 0x8000) ? 1 : 0, 0); return 0; }
        if (wp == VK_ESCAPE) { PostMessageW(parent, WM_APP_FIND_ESC, 0, 0); return 0; }
        if (ctrl && wp == 'A') { SendMessageW(hwnd, EM_SETSEL, 0, -1); return 0; }
    } else if (msg == WM_CHAR && is_suppressed_edit_char(wp)) return 0;
    return DefSubclassProc(hwnd, msg, wp, lp);
}

static LRESULT CALLBACK palette_edit_subclass(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp, UINT_PTR uid, DWORD_PTR ref) {
    (void)uid; HWND parent = (HWND)ref;
    if (msg == WM_KEYDOWN) {
        BOOL ctrl = (GetKeyState(VK_CONTROL) & 0x8000) != 0;
        if (wp == VK_RETURN) { PostMessageW(parent, WM_APP_PALETTE_EXEC, 0, 0); return 0; }
        if (wp == VK_ESCAPE) { PostMessageW(parent, WM_APP_PALETTE_ESC, 0, 0); return 0; }
        if (ctrl && wp == 'A') { SendMessageW(hwnd, EM_SETSEL, 0, -1); return 0; }
        if (wp == VK_DOWN || wp == VK_UP) {
            int cur = (int)SendMessageW(g_app.palette_list, LB_GETCURSEL, 0, 0);
            int next = (cur + (wp == VK_DOWN ? 1 : -1) + g_app.palette_count) % (g_app.palette_count > 0 ? g_app.palette_count : 1);
            SendMessageW(g_app.palette_list, LB_SETCURSEL, (WPARAM)next, 0);
            return 0;
        }
    } else if (msg == WM_CHAR && is_suppressed_edit_char(wp)) return 0;
    return DefSubclassProc(hwnd, msg, wp, lp);
}

static void on_click(int x, int y) {
    POINT pt = { x, y };
    for (int i = 0; i < g_app.hit_count; i++) {
        if (!PtInRect(&g_app.hits[i].rc, pt)) continue;
        HitBox hb = g_app.hits[i];
        switch (hb.kind) {
            case HIT_TAB_CLOSE: close_tab(hb.index); return;
            case HIT_TAB: switch_to_tab(hb.index); return;
            case HIT_NEW_TAB: open_new_tab_ex("lite://newtab", FALSE); return;
            case HIT_WIN_MIN: ShowWindow(g_app.hwnd, SW_MINIMIZE); return;
            case HIT_WIN_MAX: ShowWindow(g_app.hwnd, IsZoomed(g_app.hwnd) ? SW_RESTORE : SW_MAXIMIZE); return;
            case HIT_WIN_CLOSE: PostMessageW(g_app.hwnd, WM_CLOSE, 0, 0); return;
            case HIT_BACK: handle_shortcut(SC_BACK); return;
            case HIT_FWD: handle_shortcut(SC_FWD); return;
            case HIT_RELOAD: handle_shortcut(SC_RELOAD); return;
            case HIT_ENGINE: show_engine_popup(hb.rc); return;
            case HIT_READER: handle_shortcut(SC_READER); return;
            case HIT_DARK: if (g_app.active_tab >= 0) { const char *u = g_app.tabs[g_app.active_tab].url; lb_toggle_dark_for_url(g_app.brain, (const uint8_t *)u, strlen(u)); apply_dark_to_tab(g_app.active_tab); repaint(); } return;
            case HIT_ADBLOCK: if (g_app.active_tab >= 0) { const char *u = g_app.tabs[g_app.active_tab].url; lb_toggle_adblock_for_url(g_app.brain, (const uint8_t *)u, strlen(u)); sync_adblock_filter(g_app.active_tab); repaint(); } return;
            case HIT_STAR:
                if (g_app.active_tab >= 0) {
                    Tab *t = &g_app.tabs[g_app.active_tab];
                    int added = lb_toggle_bookmark(g_app.brain, (const uint8_t *)t->title, strlen(t->title), (const uint8_t *)t->url, strlen(t->url));
                    refresh_bookmarks_bar(); set_toast(added ? "Bookmarked" : "Bookmark removed");
                } return;
            case HIT_DOWNLOADS: show_downloads_popup(hb.rc); return;
            case HIT_MENU: show_hamburger_menu(hb.rc); return;
            case HIT_BM_ITEM: if (hb.index >= 0 && hb.index < g_app.bm_bar_count) navigate_tab(g_app.active_tab, g_app.bm_bar[hb.index].url); return;
            case HIT_FIND_PREV: trigger_find(TRUE); return;
            case HIT_FIND_NEXT: trigger_find(FALSE); return;
            case HIT_FIND_CLOSE: g_app.find_visible = FALSE; layout_ui(); repaint(); return;
            case HIT_BANNER_OK:
                if (g_app.banner_kind == BANNER_VERTICAL) { lb_set_flag(g_app.brain, (const uint8_t *)"vertical_tabs", 13, 1); clear_active_banner(FALSE); }
                else clear_active_banner(TRUE);
                return;
            case HIT_BANNER_NO: clear_active_banner(FALSE); return;
            case HIT_BANNER_NEVER: lb_set_flag(g_app.brain, (const uint8_t *)"suppress_vertical_tabs_suggestion", 33, 1); clear_active_banner(FALSE); return;
            default: break;
        }
    }
}

static LRESULT CALLBACK main_wnd_proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_NCCALCSIZE && wp) {
        NCCALCSIZE_PARAMS *p = (NCCALCSIZE_PARAMS *)lp;
        int b = GetSystemMetrics(SM_CXFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER);
        if (IsZoomed(hwnd)) p->rgrc[0].top += b;
        p->rgrc[0].left += b; p->rgrc[0].right -= b; p->rgrc[0].bottom -= b;
        return 0;
    }
    switch (msg) {
        case WM_ERASEBKGND: return 1;
        case WM_ACTIVATE:
            if (LOWORD(wp) == WA_INACTIVE) {
                HWND other = (HWND)lp;
                if (other != g_app.suggest_popup && other != g_app.palette_popup) hide_popups();
            } else if (!HIWORD(wp)) {
                HWND foc = GetFocus();
                if (foc != g_app.omnibox && foc != g_app.find_edit && foc != g_app.palette_edit && g_app.active_tab >= 0 && g_app.tabs[g_app.active_tab].controller) {
                    void **cvt = *(void ***)g_app.tabs[g_app.active_tab].controller;
                    ((HRESULT (STDMETHODCALLTYPE *)(void *, int))cvt[12])(g_app.tabs[g_app.active_tab].controller, 0);
                }
            }
            break;
        case WM_MOVE: hide_popups(); break;
        case WM_SIZE:
            hide_popups();
            if (wp == SIZE_MINIMIZED) { EmptyWorkingSet(GetCurrentProcess()); return 0; }
            layout_ui(); repaint(); return 0;
        case WM_PAINT: paint_chrome(); return 0;
        case WM_CTLCOLOREDIT: SetTextColor((HDC)wp, COL_TEXT); SetBkColor((HDC)wp, COL_INPUT_BG); return (LRESULT)g_app.br_input;
        case WM_COMMAND:
            if (LOWORD(wp) == ID_OMNIBOX) {
                if (HIWORD(wp) == EN_CHANGE) update_suggestions();
                else if (HIWORD(wp) == EN_KILLFOCUS) {
                    POINT pt; RECT pr;
                    if (!GetCursorPos(&pt) || !GetWindowRect(g_app.suggest_popup, &pr) || !PtInRect(&pr, pt)) ShowWindow(g_app.suggest_popup, SW_HIDE);
                }
            }
            return 0;
        case WM_MOUSEWHEEL:
            if (sidebar_w() > 0) {
                POINT pt = { (short)LOWORD(lp), (short)HIWORD(lp) }; ScreenToClient(hwnd, &pt);
                if (pt.x < sidebar_w() && pt.y >= tab_bar_h() + sc(70)) {
                    g_app.vtab_scroll -= ((short)HIWORD(wp) / 120) * sc(34);
                    if (g_app.vtab_scroll < 0) g_app.vtab_scroll = 0;
                    repaint();
                }
            }
            return 0;
        case WM_NCHITTEST: {
            POINT pt = { (short)LOWORD(lp), (short)HIWORD(lp) }; RECT wr; GetWindowRect(hwnd, &wr); int b = sc(6);
            if (!IsZoomed(hwnd)) {
                BOOL l = pt.x < wr.left + b, r = pt.x >= wr.right - b, t = pt.y < wr.top + b, bt = pt.y >= wr.bottom - b;
                if (t && l) return HTTOPLEFT; if (t && r) return HTTOPRIGHT; if (bt && l) return HTBOTTOMLEFT; if (bt && r) return HTBOTTOMRIGHT;
                if (l) return HTLEFT; if (r) return HTRIGHT; if (t) return HTTOP; if (bt) return HTBOTTOM;
            }
            POINT cl = pt; ScreenToClient(hwnd, &cl);
            if (cl.y < tab_bar_h()) {
                for (int i = 0; i < g_app.hit_count; i++) if (PtInRect(&g_app.hits[i].rc, cl)) return HTCLIENT;
                return HTCAPTION;
            }
            return HTCLIENT;
        }
        case WM_SETCURSOR:
            if (LOWORD(lp) == HTCLIENT) {
                POINT pt; int sb = sidebar_w();
                if (GetCursorPos(&pt) && ScreenToClient(hwnd, &pt)) {
                    if (sb > 0 && abs(pt.x - sb) <= sc(4) && pt.y >= tab_bar_h()) { SetCursor(LoadCursorW(NULL, IDC_SIZEWE)); return 1; }
                    if (g_app.split_tab >= 0) {
                        RECT cr = content_rect();
                        int div_x = cr.left + (int)((cr.right - cr.left) * g_app.split_ratio);
                        if (abs(pt.x - div_x) <= sc(5) && pt.y >= cr.top) { SetCursor(LoadCursorW(NULL, IDC_SIZEWE)); return 1; }
                    }
                }
            }
            break;
        case WM_MOUSEMOVE: {
            int x = (short)LOWORD(lp), y = (short)HIWORD(lp);
            if (g_app.dragging_split) {
                RECT cr = content_rect(); int cw = cr.right - cr.left;
                if (cw > 100) {
                    double r = (double)(x - cr.left) / (double)cw;
                    if (r < 0.25) r = 0.25; if (r > 0.75) r = 0.75;
                    g_app.split_ratio = r; layout_ui(); repaint();
                }
                return 0;
            }
            if (g_app.dragging_sidebar) {
                int logical = (x * 96) / g_app.dpi; if (logical < 196) logical = 196; if (logical > 440) logical = 440;
                lb_set_sidebar_width(g_app.brain, logical); layout_ui(); repaint(); return 0;
            }
            if (g_app.drag_tab_idx >= 0) {
                g_app.drag_cur.x = x; g_app.drag_cur.y = y;
                if (!g_app.drag_active && (abs(x - g_app.drag_start.x) > sc(6) || abs(y - g_app.drag_start.y) > sc(6))) {
                    g_app.drag_active = TRUE;
                }
                if (g_app.drag_active) {
                    int sb = sidebar_w();
                    BOOL out = (sb > 0) ? (x < -sc(12) || x > sb + sc(32)) : (y < -sc(14) || y > tab_bar_h() + sc(28));
                    if (out != g_app.drag_outside) {
                        g_app.drag_outside = out;
                        if (out) set_toast("Release to detach / merge tab");
                    }
                    if (!out) {
                        POINT pt = { x, y };
                        for (int i = 0; i < g_app.hit_count; i++) {
                            if (g_app.hits[i].kind == HIT_TAB && PtInRect(&g_app.hits[i].rc, pt) && g_app.hits[i].index != g_app.drag_tab_idx) {
                                int dst = g_app.hits[i].index;
                                move_tab_index(g_app.drag_tab_idx, dst);
                                g_app.drag_tab_idx = dst;
                                break;
                            }
                        }
                    }
                    SetCursor(LoadCursorW(NULL, out ? IDC_SIZEALL : IDC_HAND));
                }
                return 0;
            }
            POINT pt = { x, y }; HitKind hk = HIT_NONE; int hi = -1;
            for (int i = 0; i < g_app.hit_count; i++) if (PtInRect(&g_app.hits[i].rc, pt)) { hk = g_app.hits[i].kind; hi = g_app.hits[i].index; break; }
            if (hk != g_app.hover_kind || hi != g_app.hover_idx) { g_app.hover_kind = hk; g_app.hover_idx = hi; repaint(); }
            return 0;
        }
        case WM_LBUTTONDOWN: {
            int x = (short)LOWORD(lp), y = (short)HIWORD(lp), sb = sidebar_w();
            if (sb > 0 && abs(x - sb) <= sc(4) && y >= tab_bar_h()) { g_app.dragging_sidebar = TRUE; SetCapture(hwnd); return 0; }
            if (g_app.split_tab >= 0) {
                RECT cr = content_rect();
                int div_x = cr.left + (int)((cr.right - cr.left) * g_app.split_ratio);
                if (abs(x - div_x) <= sc(5) && y >= cr.top) { g_app.dragging_split = TRUE; SetCapture(hwnd); return 0; }
            }
            POINT pt = { x, y };
            BOOL hit_close = FALSE;
            int hit_tab = -1;
            for (int i = 0; i < g_app.hit_count; i++) {
                if (PtInRect(&g_app.hits[i].rc, pt)) {
                    if (g_app.hits[i].kind == HIT_TAB_CLOSE) { hit_close = TRUE; break; }
                    if (g_app.hits[i].kind == HIT_TAB) { hit_tab = g_app.hits[i].index; break; }
                }
            }
            if (!hit_close && hit_tab >= 0) {
                switch_to_tab(hit_tab);
                g_app.drag_tab_idx = hit_tab;
                g_app.drag_active = FALSE;
                g_app.drag_outside = FALSE;
                g_app.drag_start = pt;
                g_app.drag_cur = pt;
                SetCapture(hwnd);
                return 0;
            }
            on_click(x, y); return 0;
        }
        case WM_LBUTTONUP:
            if (g_app.dragging_split) { g_app.dragging_split = FALSE; ReleaseCapture(); repaint(); return 0; }
            if (g_app.dragging_sidebar) { g_app.dragging_sidebar = FALSE; ReleaseCapture(); return 0; }
            if (g_app.drag_tab_idx >= 0) {
                int idx = g_app.drag_tab_idx;
                BOOL detach = g_app.drag_active && g_app.drag_outside;
                g_app.drag_tab_idx = -1; g_app.drag_active = FALSE; g_app.drag_outside = FALSE;
                ReleaseCapture();
                if (detach) {
                    POINT sp; GetCursorPos(&sp);
                    tear_off_or_merge_tab(idx, sp);
                }
                repaint();
                return 0;
            }
            return 0;
        case WM_MBUTTONDOWN: {
            POINT pt = { (short)LOWORD(lp), (short)HIWORD(lp) };
            for (int i = 0; i < g_app.hit_count; i++) if (g_app.hits[i].kind == HIT_TAB && PtInRect(&g_app.hits[i].rc, pt)) { close_tab(g_app.hits[i].index); break; }
            return 0;
        }
        case WM_RBUTTONUP: {
            POINT pt = { (short)LOWORD(lp), (short)HIWORD(lp) };
            for (int i = 0; i < g_app.hit_count; i++) {
                if (g_app.hits[i].kind == HIT_TAB && PtInRect(&g_app.hits[i].rc, pt)) {
                    g_app.ctx_tab_idx = g_app.hits[i].index;
                    DarkMenuItem items[] = {
                        { SC_TAB_SLEEP,        RI_MOON,  "Soft-Sleep Tab",   "", FALSE, FALSE },
                        { SC_TAB_DISCARD,      RI_CLOSE, "Hard-Discard Tab", "", FALSE, FALSE },
                        { SC_TAB_DUP,          RI_ADD,   "Duplicate Tab",    "", FALSE, FALSE },
                        { 0, NULL, "", "", FALSE, TRUE },
                        { SC_TAB_CLOSE_OTHERS, RI_CLOSE, "Close Other Tabs", "", FALSE, FALSE },
                    };
                    POINT sp = pt; ClientToScreen(hwnd, &sp);
                    uint32_t cmd = show_dark_popup_menu(hwnd, sp.x, sp.y, FALSE, 200, g_app.dpi, g_app.font_ui, g_app.font_sm, g_app.font_icon_sm, items, 5);
                    if (cmd) handle_shortcut((int)cmd);
                    break;
                }
            }
            return 0;
        }
        case WM_TIMER:
            if (wp == TIMER_PIP_ADOPT) {
                int found = 0; EnumWindows(enum_pip_windows, (LPARAM)&found);
                if (found || --g_app.pip_adopt_ticks <= 0) KillTimer(hwnd, TIMER_PIP_ADOPT);
            } else if (wp == TIMER_DL_SHAKE) {
                if (GetTickCount() - g_app.dl_shake_start >= 480) { g_app.dl_shake_start = 0; KillTimer(hwnd, TIMER_DL_SHAKE); }
                repaint();
            } else if (wp == TIMER_TAB_SLEEP) {
                DWORD now = GetTickCount();
                BOOL low = lb_get_flag(g_app.brain, (const uint8_t *)"low_ram_mode", 12) != 0;
                DWORD soft_ms = low ? 45000 : 300000;
                DWORD hard_ms = low ? 300000 : 1200000;
                for (int i = 0; i < g_app.tab_count; i++) {
                    if (i == g_app.active_tab || i == g_app.split_tab) continue;
                    DWORD idle = now - g_app.tabs[i].last_active;
                    if (idle >= hard_ms && !g_app.tabs[i].discarded) hard_discard_tab(i);
                    else if (idle >= soft_ms && !g_app.tabs[i].sleeping && !g_app.tabs[i].discarded) soft_sleep_tab(i);
                }
                // Automatic Low-RAM Ceiling Enforcer: trim oldest background tab if over ceiling
                if (low) {
                    uint64_t ceil_mb = lb_get_ram_ceiling(g_app.brain);
                    if (ceil_mb < 150) ceil_mb = 400;
                    if ((g_app.shell_mb + g_app.wv_mb) > (double)ceil_mb) {
                        int oldest_active = -1, oldest_sleep = -1;
                        DWORD best_a = 0, best_s = 0;
                        for (int i = 0; i < g_app.tab_count; i++) {
                            if (i == g_app.active_tab || i == g_app.split_tab || g_app.tabs[i].discarded) continue;
                            DWORD age = now - g_app.tabs[i].last_active;
                            if (!g_app.tabs[i].sleeping && age >= best_a) { best_a = age; oldest_active = i; }
                            else if (g_app.tabs[i].sleeping && age >= best_s) { best_s = age; oldest_sleep = i; }
                        }
                        if (oldest_active >= 0) soft_sleep_tab(oldest_active);
                        else if (oldest_sleep >= 0) hard_discard_tab(oldest_sleep);
                        EmptyWorkingSet(GetCurrentProcess());
                    }
                }
            }
            return 0;
        case WM_APP_OMNI_ENTER:
            if (g_app.suggest_sel >= 0 && g_app.suggest_sel < g_app.suggest_count) execute_suggest(g_app.suggest_sel);
            else {
                hide_popups(); wchar_t wbuf[1024] = {0}; GetWindowTextW(g_app.omnibox, wbuf, 1024);
                char *raw = wstr_to_utf8(wbuf); uint8_t res[2048];
                uint32_t rn = lb_resolve_omnibox(g_app.brain, (const uint8_t *)raw, strlen(raw), res, sizeof(res) - 1);
                res[rn] = 0; navigate_tab(g_app.active_tab, (const char *)res); free(raw);
            }
            return 0;
        case WM_APP_SUGGEST_NAV:
            if (g_app.suggest_count > 0) {
                int d = (int)(intptr_t)wp;
                g_app.suggest_sel = (g_app.suggest_sel < 0) ? (d > 0 ? 0 : g_app.suggest_count - 1) : (g_app.suggest_sel + d + g_app.suggest_count) % g_app.suggest_count;
                InvalidateRect(g_app.suggest_popup, NULL, FALSE);
            }
            return 0;
        case WM_APP_SUGGEST_TAB: tab_complete_suggest(); return 0;
        case WM_APP_SUGGEST_ESC: hide_popups(); return 0;
        case WM_APP_SUGGEST_DATA: merge_remote_suggestions((LONG)wp); return 0;
        case WM_APP_FIND_ENTER: trigger_find(wp != 0); return 0;
        case WM_APP_FIND_ESC: g_app.find_visible = FALSE; layout_ui(); repaint(); return 0;
        case WM_APP_PALETTE_ESC: hide_popups(); return 0;
        case WM_APP_PALETTE_EXEC: {
            int sel = (int)SendMessageW(g_app.palette_list, LB_GETCURSEL, 0, 0);
            hide_popups();
            if (sel >= 0 && sel < g_app.palette_count) {
                if (g_app.palette_tab_idxs[sel] >= 0) switch_to_tab(g_app.palette_tab_idxs[sel]);
                else if (g_app.palette_cmd_ids[sel] > 0) handle_shortcut(g_app.palette_cmd_ids[sel]);
            }
            return 0;
        }
        case WM_APP_SHORTCUT: handle_shortcut((int)wp); return 0;
        case WM_APP_RAM_UPDATED: repaint(); return 0;
        case WM_APP_IMPORT_COOKIES_FILE: {
            int tidx = find_tab_by_id((int)wp);
            if (tidx >= 0 && g_app.tabs[tidx].webview) import_netscape_cookies_from_file(g_app.tabs[tidx].webview);
            return 0;
        }
        case WM_APP_VAULT_AUTH: {
            if (wp == 1) {
                g_app.vault_unlock_until = GetTickCount() + 60000;
                execute_pending_pw_action();
            } else {
                int tidx = find_tab_by_id(g_app.pending_pw_tab_id);
                g_app.pending_pw_action = 0;
                if (tidx >= 0 && g_app.tabs[tidx].webview) {
                    void **wvt = *(void ***)g_app.tabs[tidx].webview;
                    ((HRESULT (STDMETHODCALLTYPE *)(void *, LPCWSTR, void *))wvt[29])(g_app.tabs[tidx].webview, L"window.__liteResetRevealButtons && window.__liteResetRevealButtons();", NULL);
                }
                set_toast("Windows verification cancelled");
            }
            return 0;
        }
        case WM_APP_UPDATE_STATE: {
            if (wp == 1) {
                clear_active_banner(FALSE);
                g_app.banner_kind = BANNER_UPDATE;
                layout_ui(); repaint();
            } else if (wp == 3) {
                wchar_t exe[MAX_PATH] = {0}; GetModuleFileNameW(NULL, exe, MAX_PATH);
                STARTUPINFOW si; ZeroMemory(&si, sizeof(si)); si.cb = sizeof(si);
                PROCESS_INFORMATION pi; ZeroMemory(&pi, sizeof(pi));
                if (CreateProcessW(exe, NULL, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) {
                    CloseHandle(pi.hProcess); CloseHandle(pi.hThread);
                }
                PostMessageW(hwnd, WM_CLOSE, 0, 0);
            } else if (wp == 4) {
                set_toast("LiteBrowser Blood is up to date (v" BLOOD_VERSION ")");
            } else if (wp == 5) {
                set_toast("Update check/download failed");
            }
            return 0;
        }
        case WM_COPYDATA: {
            const COPYDATASTRUCT *cds = (const COPYDATASTRUCT *)lp;
            if (cds && cds->dwData == LBTB_MAGIC && cds->lpData && cds->cbData > 2) {
                const char *payload = (const char *)cds->lpData;
                const char *bar = strchr(payload, '|');
                if (bar && bar[1]) {
                    BOOL priv = (payload[0] == '1');
                    open_new_tab_ex(bar + 1, priv);
                    if (IsIconic(hwnd)) ShowWindow(hwnd, SW_RESTORE);
                    SetForegroundWindow(hwnd);
                    return 1;
                }
            }
            return 0;
        }
        case WM_APP_FILTERS_DONE:
            load_cached_filters_from_disk(); set_toast("Filter lists updated!");
            if (g_app.active_tab >= 0 && strcmp(g_app.tabs[g_app.active_tab].url, "lite://settings") == 0) render_internal(g_app.active_tab, "lite://settings");
            return 0;
        case WM_KEYDOWN: {
            BOOL ctrl = (GetKeyState(VK_CONTROL) & 0x8000) != 0, shift = (GetKeyState(VK_SHIFT) & 0x8000) != 0;
            if (ctrl && !shift && wp == 'T') handle_shortcut(SC_NEW_TAB);
            else if (ctrl && shift && wp == 'N') handle_shortcut(SC_NEW_PRIVATE);
            else if (ctrl && !shift && wp == 'W') handle_shortcut(SC_CLOSE_TAB);
            else if (ctrl && shift && wp == 'T') handle_shortcut(SC_REOPEN_TAB);
            else if (ctrl && !shift && (wp == 'L' || wp == 'E')) handle_shortcut(SC_FOCUS_OMNI);
            else if (ctrl && !shift && wp == 'H') handle_shortcut(SC_HISTORY);
            else if (ctrl && !shift && wp == 'J') handle_shortcut(SC_DOWNLOADS);
            else if (ctrl && !shift && wp == 'F') handle_shortcut(SC_FIND);
            else if (ctrl && !shift && wp == 'K') handle_shortcut(SC_COMMAND_PALETTE);
            else if (ctrl && shift && wp == 'B') handle_shortcut(SC_BOOKMARKS_BAR);
            else if (ctrl && shift && wp == 'S') handle_shortcut(SC_TOGGLE_SPLIT);
            else if (ctrl && !shift && wp == VK_TAB) handle_shortcut(SC_NEXT_TAB);
            else if (ctrl && shift && wp == VK_TAB) handle_shortcut(SC_PREV_TAB);
            return 0;
        }
        case WM_CLOSE:
            clear_active_banner(FALSE);
            lb_set_flag(g_app.brain, (const uint8_t *)"window_maximized", 16, IsZoomed(hwnd) ? 1 : 0);
            DestroyWindow(hwnd);
            return 0;
        case WM_DESTROY: PostQuitMessage(0); return 0;
    }
    return DefWindowProcW(hwnd, msg, wp, lp);
}

typedef HRESULT (STDMETHODCALLTYPE *PFN_CreateEnvInternal)(BOOL, int, LPCWSTR, void *, void *);

static BOOL try_create_env_from_reg(HKEY root, const wchar_t *subkey, const wchar_t *env_var, const wchar_t *app_dir, const wchar_t *udf, void *handler) {
    HKEY hk = NULL;
    if (RegOpenKeyExW(root, subkey, 0, KEY_READ, &hk) != ERROR_SUCCESS) return FALSE;
    wchar_t ver[64] = {0}, base[MAX_PATH] = {0}, dll[MAX_PATH] = {0};
    DWORD cb = sizeof(ver), ty = 0;
    BOOL ok = (RegQueryValueExW(hk, L"pv", NULL, &ty, (BYTE *)ver, &cb) == ERROR_SUCCESS && ver[0] && wcscmp(ver, L"0.0.0.0") != 0);
    RegCloseKey(hk);
    if (!ok) return FALSE;
    GetEnvironmentVariableW(env_var, base, MAX_PATH);
    if (!base[0]) return FALSE;
    _snwprintf(dll, MAX_PATH, L"%ls\\%ls\\%ls\\EBWebView\\x64\\EmbeddedBrowserWebView.dll", base, app_dir, ver);
    if (GetFileAttributesW(dll) == INVALID_FILE_ATTRIBUTES) return FALSE;
    HMODULE mod = LoadLibraryExW(dll, NULL, LOAD_WITH_ALTERED_SEARCH_PATH);
    if (!mod) return FALSE;
    PFN_CreateEnvInternal fn = (PFN_CreateEnvInternal)GetProcAddress(mod, "CreateWebViewEnvironmentWithOptionsInternal");
    if (!fn) { FreeLibrary(mod); return FALSE; }
    return SUCCEEDED(fn(TRUE, 0, udf, NULL, handler));
}

static void create_webview2_env_standalone(const wchar_t *udf, void *handler) {
    static const wchar_t *WV2_GUID  = L"{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
    static const wchar_t *EDGE_GUID = L"{56EB18F8-B008-4CBD-B6D2-8C97FE7E9062}";
    wchar_t key[256];
    _snwprintf(key, 256, L"SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\%ls", WV2_GUID);
    if (try_create_env_from_reg(HKEY_LOCAL_MACHINE, key, L"ProgramFiles(x86)", L"Microsoft\\EdgeWebView\\Application", udf, handler)) return;
    _snwprintf(key, 256, L"SOFTWARE\\Microsoft\\EdgeUpdate\\Clients\\%ls", WV2_GUID);
    if (try_create_env_from_reg(HKEY_LOCAL_MACHINE, key, L"ProgramFiles(x86)", L"Microsoft\\EdgeWebView\\Application", udf, handler)) return;
    _snwprintf(key, 256, L"Software\\Microsoft\\EdgeUpdate\\Clients\\%ls", WV2_GUID);
    if (try_create_env_from_reg(HKEY_CURRENT_USER, key, L"LOCALAPPDATA", L"Microsoft\\EdgeWebView\\Application", udf, handler)) return;
    _snwprintf(key, 256, L"SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\%ls", EDGE_GUID);
    if (try_create_env_from_reg(HKEY_LOCAL_MACHINE, key, L"ProgramFiles(x86)", L"Microsoft\\Edge\\Application", udf, handler)) return;
    // Fallback to WebView2Loader.dll if present
    wchar_t exe_dir[MAX_PATH] = {0}; GetModuleFileNameW(NULL, exe_dir, MAX_PATH);
    wchar_t *slash = wcsrchr(exe_dir, L'\\'); if (slash) *(slash + 1) = 0;
    wchar_t dll_path[MAX_PATH]; _snwprintf(dll_path, MAX_PATH, L"%lsWebView2Loader.dll", exe_dir);
    HMODULE wv2 = LoadLibraryW(dll_path); if (!wv2) wv2 = LoadLibraryW(L"WebView2Loader.dll");
    if (wv2) {
        PFN_CreateEnv create_env = (PFN_CreateEnv)GetProcAddress(wv2, "CreateCoreWebView2EnvironmentWithOptions");
        if (create_env) create_env(NULL, udf, NULL, handler);
    }
}

int lb_run_browser(uint64_t brain_handle) {
    memset(&g_app, 0, sizeof(g_app));
    g_app.brain = brain_handle; g_app.suggest_sel = -1; g_app.split_tab = -1; g_app.split_ratio = 0.5; g_app.drag_tab_idx = -1;
    InitializeCriticalSection(&g_app.suggest_cs);
    cleanup_old_update_binary();

    // Parse CLI arguments (--open-url, --private, --pos X,Y, or bare URL from default browser launch)
    {
        int argc = 0; wchar_t **argv = CommandLineToArgvW(GetCommandLineW(), &argc);
        if (argv) {
            for (int i = 1; i < argc; i++) {
                if (wcscmp(argv[i], L"--private") == 0) { g_app.startup_private = TRUE; }
                else if (wcscmp(argv[i], L"--open-url") == 0 && i + 1 < argc) {
                    char *u = wstr_to_utf8(argv[++i]);
                    strncpy(g_app.startup_url, u, sizeof(g_app.startup_url) - 1); free(u);
                } else if (wcscmp(argv[i], L"--pos") == 0 && i + 1 < argc) {
                    if (swscanf(argv[++i], L"%d,%d", &g_app.startup_x, &g_app.startup_y) == 2) g_app.has_startup_pos = TRUE;
                } else if (argv[i][0] != L'-' && !g_app.startup_url[0]) {
                    char *u = wstr_to_utf8(argv[i]);
                    strncpy(g_app.startup_url, u, sizeof(g_app.startup_url) - 1); free(u);
                }
            }
            LocalFree(argv);
        }
    }

    disable_eco_qos();
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    SetCurrentProcessExplicitAppUserModelID(L"LiteBrowserBlood.Browser");
    CoInitializeEx(NULL, COINIT_APARTMENTTHREADED);

    load_cached_filters_from_disk();
    {
        wchar_t el_path[MAX_PATH]; get_appdata_subpath(L"filters\\easylist.txt", el_path, MAX_PATH);
        if (GetFileAttributesW(el_path) == INVALID_FILE_ATTRIBUTES) {
            HANDLE fth = CreateThread(NULL, 0, filter_update_thread, NULL, 0, NULL);
            if (fth) CloseHandle(fth);
        }
    }
    refresh_bookmarks_bar();

    SetEnvironmentVariableW(L"WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
        L"--disable-features=msEdgeSidebarV2,msSmartScreenProtection,msEdgeShopping,msEdgeCollections,Translate,InterestFeedContentSuggestions,OptimizationHints,BackForwardCache,Prerender2,MediaRouter,DialMediaRouteProvider,LiveCaption "
        L"--process-per-site "
        L"--disable-background-timer-throttling --disable-renderer-backgrounding "
        L"--force-webrtc-ip-handling-policy=disable_non_proxied_udp "
        L"--disable-hyperlink-auditing --disable-domain-reliability --disable-sync --metrics-recording-only --no-first-run --disk-cache-size=104857600");

    HINSTANCE hinst = GetModuleHandleW(NULL);
    DWORD font_cnt = 0; g_app.font_mem_h = AddFontMemResourceEx((void *)REMIXICON_TTF, REMIXICON_TTF_LEN, NULL, &font_cnt);
    g_app.icon_big = (HICON)LoadImageW(hinst, MAKEINTRESOURCEW(1), IMAGE_ICON, 32, 32, LR_DEFAULTCOLOR);
    g_app.icon_sm  = (HICON)LoadImageW(hinst, MAKEINTRESOURCEW(1), IMAGE_ICON, 16, 16, LR_DEFAULTCOLOR);

    WNDCLASSW wc = {0}; wc.lpfnWndProc = main_wnd_proc; wc.hInstance = hinst; wc.lpszClassName = L"LiteBrowserBloodWindow"; wc.hIcon = g_app.icon_big; wc.hCursor = LoadCursorW(NULL, IDC_ARROW); RegisterClassW(&wc);
    WNDCLASSW pwc = {0}; pwc.lpfnWndProc = suggest_wnd_proc; pwc.hInstance = hinst; pwc.lpszClassName = L"LiteBrowserBloodSuggest"; pwc.hCursor = LoadCursorW(NULL, IDC_ARROW); RegisterClassW(&pwc);
    WNDCLASSW kwc = {0}; kwc.lpfnWndProc = palette_wnd_proc; kwc.hInstance = hinst; kwc.lpszClassName = L"LiteBrowserBloodPalette"; kwc.hCursor = LoadCursorW(NULL, IDC_ARROW); RegisterClassW(&kwc);

    int wx = g_app.has_startup_pos ? g_app.startup_x : CW_USEDEFAULT;
    int wy = g_app.has_startup_pos ? g_app.startup_y : CW_USEDEFAULT;
    g_app.hwnd = CreateWindowExW(0, L"LiteBrowserBloodWindow", L"LiteBrowser Blood", WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, wx, wy, 1280, 820, NULL, NULL, hinst, NULL);
    if (!g_app.hwnd) return 1;
    if (g_app.icon_big) SendMessageW(g_app.hwnd, WM_SETICON, ICON_BIG, (LPARAM)g_app.icon_big);
    if (g_app.icon_sm)  SendMessageW(g_app.hwnd, WM_SETICON, ICON_SMALL, (LPARAM)g_app.icon_sm);
    apply_app_identity(g_app.hwnd);

    g_app.dpi = (int)GetDpiForWindow(g_app.hwnd); if (g_app.dpi < 96) g_app.dpi = 96;
    BOOL dark = TRUE; DwmSetWindowAttribute(g_app.hwnd, 20, &dark, sizeof(dark));
    MARGINS m = { 0, 0, 1, 0 }; DwmExtendFrameIntoClientArea(g_app.hwnd, &m);

    g_app.font_ui      = CreateFontW(-sc(13), 0, 0, 0, FW_NORMAL, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, L"Segoe UI");
    g_app.font_sm      = CreateFontW(-sc(12), 0, 0, 0, FW_MEDIUM, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, L"Segoe UI");
    g_app.font_bold    = CreateFontW(-sc(13), 0, 0, 0, FW_SEMIBOLD, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, L"Segoe UI");
    g_app.font_icon    = CreateFontW(-sc(15), 0, 0, 0, FW_NORMAL, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, L"remixicon");
    g_app.font_icon_sm = CreateFontW(-sc(13), 0, 0, 0, FW_NORMAL, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, L"remixicon");
    g_app.br_input     = CreateSolidBrush(COL_INPUT_BG);
    g_app.br_popup     = CreateSolidBrush(COL_TAB_ACT);

    g_app.omnibox = CreateWindowExW(0, L"EDIT", L"", WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL, 0, 0, 400, 20, g_app.hwnd, (HMENU)ID_OMNIBOX, hinst, NULL);
    SendMessageW(g_app.omnibox, WM_SETFONT, (WPARAM)g_app.font_ui, TRUE);
    SetWindowSubclass(g_app.omnibox, omni_subclass, 1, (DWORD_PTR)g_app.hwnd);

    g_app.find_edit = CreateWindowExW(0, L"EDIT", L"", WS_CHILD | ES_AUTOHSCROLL, 0, 0, 220, 20, g_app.hwnd, (HMENU)ID_FIND_EDIT, hinst, NULL);
    SendMessageW(g_app.find_edit, WM_SETFONT, (WPARAM)g_app.font_ui, TRUE);
    SetWindowSubclass(g_app.find_edit, find_subclass, 2, (DWORD_PTR)g_app.hwnd);

    g_app.suggest_popup = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, L"LiteBrowserBloodSuggest", L"", WS_POPUP, 0, 0, 340, 180, g_app.hwnd, NULL, hinst, NULL);
    DWORD corner = 2, bcol = COL_BORDER;
    DwmSetWindowAttribute(g_app.suggest_popup, 33, &corner, sizeof(corner));
    DwmSetWindowAttribute(g_app.suggest_popup, 34, &bcol, sizeof(bcol));

    g_app.palette_popup = CreateWindowExW(WS_EX_TOOLWINDOW, L"LiteBrowserBloodPalette", L"", WS_POPUP | WS_BORDER, 0, 0, 480, 300, g_app.hwnd, NULL, hinst, NULL);
    DwmSetWindowAttribute(g_app.palette_popup, 33, &corner, sizeof(corner));
    g_app.palette_edit = CreateWindowExW(0, L"EDIT", L"", WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL, 10, 10, 460, 24, g_app.palette_popup, (HMENU)ID_PALETTE_EDIT, hinst, NULL);
    SendMessageW(g_app.palette_edit, WM_SETFONT, (WPARAM)g_app.font_ui, TRUE);
    SetWindowSubclass(g_app.palette_edit, palette_edit_subclass, 3, (DWORD_PTR)g_app.hwnd);
    g_app.palette_list = CreateWindowExW(0, L"LISTBOX", L"", WS_CHILD | WS_VISIBLE | WS_VSCROLL | LBS_NOTIFY | LBS_NOINTEGRALHEIGHT, 8, 42, 464, 250, g_app.palette_popup, (HMENU)ID_PALETTE_LIST, hinst, NULL);
    SendMessageW(g_app.palette_list, WM_SETFONT, (WPARAM)g_app.font_ui, TRUE);

    {
        wchar_t appdata[MAX_PATH] = {0}, udf[MAX_PATH] = {0};
        GetEnvironmentVariableW(L"LOCALAPPDATA", appdata, MAX_PATH);
        _snwprintf(udf, MAX_PATH, L"%ls\\LiteBrowserBlood\\WebView2", appdata[0] ? appdata : L".");
        create_webview2_env_standalone(udf, make_handler(on_env_created, NULL));
    }

    HANDLE rth = CreateThread(NULL, 0, ram_monitor_thread, NULL, 0, NULL);
    if (rth) CloseHandle(rth);
    SetTimer(g_app.hwnd, TIMER_TAB_SLEEP, 15000, NULL);
    SetWindowPos(g_app.hwnd, NULL, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER);
    ShowWindow(g_app.hwnd, (!g_app.has_startup_pos && lb_get_flag(g_app.brain, (const uint8_t *)"window_maximized", 16)) ? SW_MAXIMIZE : SW_SHOW);
    layout_ui();
    {
        wchar_t wn_path[MAX_PATH]; get_appdata_subpath(L"whats_new.txt", wn_path, MAX_PATH);
        if (GetFileAttributesW(wn_path) != INVALID_FILE_ATTRIBUTES) {
            DeleteFileW(wn_path);
            set_toast("Updated to LiteBrowser Blood v" BLOOD_VERSION "!");
        }
    }
    spawn_update_check(FALSE, 4500);

    MSG msg;
    while (GetMessageW(&msg, NULL, 0, 0)) { TranslateMessage(&msg); DispatchMessageW(&msg); }

    InterlockedExchange(&g_app.ram_stop, 1);
    KillTimer(g_app.hwnd, TIMER_TAB_SLEEP);
    if (g_app.font_mem_h) RemoveFontMemResourceEx(g_app.font_mem_h);
    DeleteCriticalSection(&g_app.suggest_cs);
    CoUninitialize();
    return 0;
}
