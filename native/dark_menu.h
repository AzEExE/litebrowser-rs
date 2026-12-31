#ifndef LB_DARK_MENU_H
#define LB_DARK_MENU_H

#include <windows.h>
#include <dwmapi.h>
#include <stdint.h>

typedef struct {
    uint32_t id;
    LPCWSTR icon;
    char label[128];
    char shortcut[32];
    BOOL checked;
    BOOL is_sep;
} DarkMenuItem;

typedef struct {
    HWND hwnd;
    int dpi;
    HFONT font_ui;
    HFONT font_sm;
    HFONT font_icon;
    DarkMenuItem *items;
    int count;
    int hover_idx;
    int scroll_y;
    int max_scroll;
    int content_h;
    int view_h;
    BOOL dragging_sb;
    uint32_t result_cmd;
    BOOL done;
} DarkMenuState;

static int dm_sc(int dpi, int px) { return (px * dpi + 48) / 96; }

static int dm_item_h(const DarkMenuState *st, int i) {
    return st->items[i].is_sep ? dm_sc(st->dpi, 11) : dm_sc(st->dpi, 32);
}

static int dm_hit_item(const DarkMenuState *st, int y) {
    int cur = dm_sc(st->dpi, 6) - st->scroll_y;
    for (int i = 0; i < st->count; i++) {
        int h = dm_item_h(st, i);
        if (y >= cur && y < cur + h) return st->items[i].is_sep ? -1 : i;
        cur += h;
    }
    return -1;
}

static void dm_paint(DarkMenuState *st) {
    PAINTSTRUCT ps;
    HDC hdc = BeginPaint(st->hwnd, &ps);
    RECT rc; GetClientRect(st->hwnd, &rc);
    int w = rc.right, h = rc.bottom;
    HDC mdc = CreateCompatibleDC(hdc);
    HBITMAP mbmp = CreateCompatibleBitmap(hdc, w, h);
    HGDIOBJ obmp = SelectObject(mdc, mbmp);
    SetBkMode(mdc, TRANSPARENT);

    HBRUSH bg = CreateSolidBrush(RGB(22, 19, 26));
    FillRect(mdc, &rc, bg);
    DeleteObject(bg);

    HPEN bp = CreatePen(PS_SOLID, 1, RGB(68, 46, 58));
    HGDIOBJ op = SelectObject(mdc, bp);
    MoveToEx(mdc, 0, 0, NULL); LineTo(mdc, w - 1, 0); LineTo(mdc, w - 1, h - 1); LineTo(mdc, 0, h - 1); LineTo(mdc, 0, 0);
    SelectObject(mdc, op); DeleteObject(bp);

    BOOL has_sb = st->max_scroll > 0;
    int right_pad = has_sb ? dm_sc(st->dpi, 14) : dm_sc(st->dpi, 6);
    int cur_y = dm_sc(st->dpi, 6) - st->scroll_y;

    for (int i = 0; i < st->count; i++) {
        int ih = dm_item_h(st, i);
        if (cur_y + ih >= 0 && cur_y <= h) {
            if (st->items[i].is_sep) {
                int sy = cur_y + ih / 2;
                HPEN sp = CreatePen(PS_SOLID, 1, RGB(50, 38, 46));
                HGDIOBJ osp = SelectObject(mdc, sp);
                MoveToEx(mdc, dm_sc(st->dpi, 12), sy, NULL);
                LineTo(mdc, w - right_pad - dm_sc(st->dpi, 6), sy);
                SelectObject(mdc, osp); DeleteObject(sp);
            } else {
                RECT rr = { dm_sc(st->dpi, 6), cur_y + 1, w - right_pad, cur_y + ih - 1 };
                if (i == st->hover_idx) {
                    HBRUSH hb = CreateSolidBrush(RGB(52, 38, 48));
                    HPEN hp = CreatePen(PS_SOLID, 1, RGB(96, 46, 62));
                    HGDIOBJ ohb = SelectObject(mdc, hb), ohp = SelectObject(mdc, hp);
                    RoundRect(mdc, rr.left, rr.top, rr.right, rr.bottom, dm_sc(st->dpi, 7), dm_sc(st->dpi, 7));
                    SelectObject(mdc, ohb); SelectObject(mdc, ohp); DeleteObject(hb); DeleteObject(hp);
                }
                if (st->items[i].icon && st->items[i].icon[0]) {
                    RECT ir = { rr.left + dm_sc(st->dpi, 6), rr.top, rr.left + dm_sc(st->dpi, 28), rr.bottom };
                    HGDIOBJ of = SelectObject(mdc, st->font_icon);
                    SetTextColor(mdc, st->items[i].checked ? RGB(72, 220, 146) : RGB(196, 178, 190));
                    DrawTextW(mdc, st->items[i].icon, -1, &ir, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                    SelectObject(mdc, of);
                }
                int sc_w = st->items[i].shortcut[0] ? dm_sc(st->dpi, 74) : (st->items[i].checked ? dm_sc(st->dpi, 24) : 0);
                RECT lr = { rr.left + dm_sc(st->dpi, 32), rr.top, rr.right - sc_w - dm_sc(st->dpi, 8), rr.bottom };
                int wn = MultiByteToWideChar(CP_UTF8, 0, st->items[i].label, -1, NULL, 0);
                wchar_t *wl = (wchar_t *)calloc((size_t)(wn > 0 ? wn : 1), sizeof(wchar_t));
                if (wn > 0) MultiByteToWideChar(CP_UTF8, 0, st->items[i].label, -1, wl, wn);
                HGDIOBJ of = SelectObject(mdc, st->font_ui);
                SetTextColor(mdc, RGB(240, 236, 240));
                DrawTextW(mdc, wl, -1, &lr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX);
                SelectObject(mdc, of);
                free(wl);

                if (st->items[i].shortcut[0]) {
                    RECT sr = { lr.right + dm_sc(st->dpi, 4), rr.top, rr.right - dm_sc(st->dpi, 10), rr.bottom };
                    int sn = MultiByteToWideChar(CP_UTF8, 0, st->items[i].shortcut, -1, NULL, 0);
                    wchar_t *ws = (wchar_t *)calloc((size_t)(sn > 0 ? sn : 1), sizeof(wchar_t));
                    if (sn > 0) MultiByteToWideChar(CP_UTF8, 0, st->items[i].shortcut, -1, ws, sn);
                    HGDIOBJ osf = SelectObject(mdc, st->font_sm);
                    SetTextColor(mdc, RGB(150, 138, 148));
                    DrawTextW(mdc, ws, -1, &sr, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                    SelectObject(mdc, osf);
                    free(ws);
                } else if (st->items[i].checked) {
                    RECT cr = { rr.right - dm_sc(st->dpi, 24), rr.top, rr.right - dm_sc(st->dpi, 8), rr.bottom };
                    HGDIOBJ osf = SelectObject(mdc, st->font_sm);
                    SetTextColor(mdc, RGB(72, 220, 146));
                    DrawTextW(mdc, L"\x2713", -1, &cr, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                    SelectObject(mdc, osf);
                }
            }
        }
        cur_y += ih;
    }

    if (has_sb) {
        int track_t = dm_sc(st->dpi, 6), track_b = h - dm_sc(st->dpi, 6);
        int track_h = track_b - track_t;
        int thumb_h = (track_h * st->view_h) / st->content_h;
        if (thumb_h < dm_sc(st->dpi, 24)) thumb_h = dm_sc(st->dpi, 24);
        int thumb_y = track_t + ((track_h - thumb_h) * st->scroll_y) / st->max_scroll;
        HBRUSH tb = CreateSolidBrush(RGB(110, 56, 72));
        HPEN tp = CreatePen(PS_SOLID, 1, RGB(110, 56, 72));
        HGDIOBJ otb = SelectObject(mdc, tb), otp = SelectObject(mdc, tp);
        RoundRect(mdc, w - dm_sc(st->dpi, 9), thumb_y, w - dm_sc(st->dpi, 3), thumb_y + thumb_h, dm_sc(st->dpi, 4), dm_sc(st->dpi, 4));
        SelectObject(mdc, otb); SelectObject(mdc, otp); DeleteObject(tb); DeleteObject(tp);
    }

    BitBlt(hdc, 0, 0, w, h, mdc, 0, 0, SRCCOPY);
    SelectObject(mdc, obmp); DeleteObject(mbmp); DeleteDC(mdc);
    EndPaint(st->hwnd, &ps);
}

static LRESULT CALLBACK dark_menu_wnd_proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    DarkMenuState *st = (DarkMenuState *)GetWindowLongPtrW(hwnd, GWLP_USERDATA);
    if (!st) return DefWindowProcW(hwnd, msg, wp, lp);
    switch (msg) {
        case WM_ERASEBKGND: return 1;
        case WM_PAINT: dm_paint(st); return 0;
        case WM_ACTIVATE:
            if (LOWORD(wp) == WA_INACTIVE) { st->done = TRUE; }
            return 0;
        case WM_KEYDOWN:
            if (wp == VK_ESCAPE) { st->done = TRUE; return 0; }
            return 0;
        case WM_MOUSEWHEEL:
            if (st->max_scroll > 0) {
                int delta = (short)HIWORD(wp);
                st->scroll_y -= (delta / 120) * dm_sc(st->dpi, 36);
                if (st->scroll_y < 0) st->scroll_y = 0;
                if (st->scroll_y > st->max_scroll) st->scroll_y = st->max_scroll;
                InvalidateRect(hwnd, NULL, FALSE);
            }
            return 0;
        case WM_MOUSEMOVE: {
            int x = (short)LOWORD(lp), y = (short)HIWORD(lp);
            RECT rc; GetClientRect(hwnd, &rc);
            if (st->dragging_sb && st->max_scroll > 0) {
                int th = rc.bottom - dm_sc(st->dpi, 12);
                int ny = ((y - dm_sc(st->dpi, 6)) * st->max_scroll) / (th > 1 ? th : 1);
                if (ny < 0) ny = 0; if (ny > st->max_scroll) ny = st->max_scroll;
                st->scroll_y = ny; InvalidateRect(hwnd, NULL, FALSE);
                return 0;
            }
            int idx = (st->max_scroll > 0 && x >= rc.right - dm_sc(st->dpi, 12)) ? -1 : dm_hit_item(st, y);
            if (idx != st->hover_idx) { st->hover_idx = idx; InvalidateRect(hwnd, NULL, FALSE); }
            return 0;
        }
        case WM_LBUTTONDOWN: {
            int x = (short)LOWORD(lp), y = (short)HIWORD(lp);
            RECT rc; GetClientRect(hwnd, &rc);
            if (st->max_scroll > 0 && x >= rc.right - dm_sc(st->dpi, 14)) {
                st->dragging_sb = TRUE; SetCapture(hwnd);
                int th = rc.bottom - dm_sc(st->dpi, 12);
                int ny = ((y - dm_sc(st->dpi, 6)) * st->max_scroll) / (th > 1 ? th : 1);
                if (ny < 0) ny = 0; if (ny > st->max_scroll) ny = st->max_scroll;
                st->scroll_y = ny; InvalidateRect(hwnd, NULL, FALSE);
                return 0;
            }
            int idx = dm_hit_item(st, y);
            if (idx >= 0 && idx < st->count && st->items[idx].id != 0) {
                st->result_cmd = st->items[idx].id;
                st->done = TRUE;
            }
            return 0;
        }
        case WM_LBUTTONUP:
            if (st->dragging_sb) { st->dragging_sb = FALSE; ReleaseCapture(); }
            return 0;
    }
    return DefWindowProcW(hwnd, msg, wp, lp);
}

static uint32_t show_dark_popup_menu(
    HWND owner, int anchor_x, int anchor_y, BOOL align_right, int width_logical,
    int dpi, HFONT font_ui, HFONT font_sm, HFONT font_icon,
    DarkMenuItem *items, int count
) {
    static BOOL reg = FALSE;
    HINSTANCE hinst = GetModuleHandleW(NULL);
    if (!reg) {
        WNDCLASSW wc = {0};
        wc.style = CS_DROPSHADOW;
        wc.lpfnWndProc = dark_menu_wnd_proc;
        wc.hInstance = hinst;
        wc.lpszClassName = L"LiteBrowserBloodDarkMenu";
        wc.hCursor = LoadCursorW(NULL, IDC_ARROW);
        RegisterClassW(&wc);
        reg = TRUE;
    }
    DarkMenuState st = {0};
    st.dpi = dpi; st.font_ui = font_ui; st.font_sm = font_sm; st.font_icon = font_icon;
    st.items = items; st.count = count; st.hover_idx = -1;

    int total_h = dm_sc(dpi, 12);
    for (int i = 0; i < count; i++) total_h += dm_item_h(&st, i);
    st.content_h = total_h;

    int pw = dm_sc(dpi, width_logical);
    HMONITOR mon = MonitorFromPoint((POINT){anchor_x, anchor_y}, MONITOR_DEFAULTTONEAREST);
    MONITORINFO mi = { sizeof(mi) };
    RECT wa = { 0, 0, 1920, 1080 };
    if (GetMonitorInfoW(mon, &mi)) wa = mi.rcWork;

    int max_h = (wa.bottom - wa.top) - dm_sc(dpi, 24);
    if (max_h > dm_sc(dpi, 560)) max_h = dm_sc(dpi, 560);
    int ph = total_h < max_h ? total_h : max_h;
    st.view_h = ph;
    st.max_scroll = total_h > ph ? (total_h - ph) : 0;

    int px = align_right ? (anchor_x - pw) : anchor_x;
    int py = anchor_y;
    if (px + pw > wa.right - 8) px = wa.right - pw - 8;
    if (px < wa.left + 8) px = wa.left + 8;
    if (py + ph > wa.bottom - 8) py = (wa.bottom - ph - 8 > wa.top + 8) ? (wa.bottom - ph - 8) : (wa.top + 8);

    HWND pop = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW, L"LiteBrowserBloodDarkMenu", L"", WS_POPUP,
        px, py, pw, ph, owner, NULL, hinst, NULL);
    if (!pop) return 0;
    st.hwnd = pop;
    SetWindowLongPtrW(pop, GWLP_USERDATA, (LONG_PTR)&st);
    DWORD corner = 2; DwmSetWindowAttribute(pop, 33, &corner, sizeof(corner));
    DWORD bcol = RGB(68, 46, 58); DwmSetWindowAttribute(pop, 34, &bcol, sizeof(bcol));
    ShowWindow(pop, SW_SHOW);
    SetFocus(pop);

    MSG msg;
    while (!st.done && GetMessageW(&msg, NULL, 0, 0)) {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    DestroyWindow(pop);
    return st.result_cmd;
}

#endif
