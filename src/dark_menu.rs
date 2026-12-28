use std::cell::RefCell;
use std::sync::Once;
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreatePen, CreateSolidBrush,
    DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, GetMonitorInfoW, InvalidateRect,
    LineTo, MonitorFromPoint, MoveToEx, RoundRect, SelectObject, SetBkMode, SetTextColor,
    DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, HFONT,
    HDC, MONITORINFO, MONITOR_DEFAULTTONEAREST, PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, SetFocus, VK_BACK, VK_DOWN, VK_ESCAPE, VK_LEFT, VK_RETURN,
    VK_RIGHT, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetMessageW,
    GetWindowLongPtrW, GetWindowRect, LoadCursorW, RegisterClassW, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, TranslateMessage, CS_DROPSHADOW, GWLP_USERDATA, IDC_ARROW, MSG, SWP_NOACTIVATE,
    SWP_NOZORDER, SW_SHOW, WA_INACTIVE, WM_ACTIVATE, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WNDCLASSW, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

const MENU_BG: COLORREF = rgb(24, 25, 34);
const MENU_HOVER: COLORREF = rgb(44, 46, 62);
const MENU_BORDER: COLORREF = rgb(58, 60, 78);
const MENU_SEP: COLORREF = rgb(46, 48, 64);
const MENU_TEXT: COLORREF = rgb(236, 237, 244);
const MENU_MUTED: COLORREF = rgb(146, 148, 168);
const MENU_ACCENT: COLORREF = rgb(124, 102, 245);
const MENU_CHECK_BG: COLORREF = rgb(36, 152, 104);

const MENU_CLASS: windows::core::PCWSTR = w!("LiteBrowserDarkMenuClass");
const CMD_BACK_SUBMENU: u32 = u32::MAX - 1;

#[derive(Clone)]
pub enum DarkMenuEntry {
    Item {
        id: u32,
        icon: &'static str,
        label: String,
        shortcut: &'static str,
        checked: bool,
        submenu: Option<Vec<DarkMenuEntry>>,
    },
    Separator,
}

impl DarkMenuEntry {
    pub fn item(id: u32, icon: &'static str, label: impl Into<String>, shortcut: &'static str) -> Self {
        Self::Item {
            id,
            icon,
            label: label.into(),
            shortcut,
            checked: false,
            submenu: None,
        }
    }

    pub fn check_item(
        id: u32,
        icon: &'static str,
        label: impl Into<String>,
        shortcut: &'static str,
        checked: bool,
    ) -> Self {
        Self::Item {
            id,
            icon,
            label: label.into(),
            shortcut,
            checked,
            submenu: None,
        }
    }

    pub fn submenu(
        icon: &'static str,
        label: impl Into<String>,
        children: Vec<DarkMenuEntry>,
    ) -> Self {
        Self::Item {
            id: 0,
            icon,
            label: label.into(),
            shortcut: "",
            checked: false,
            submenu: Some(children),
        }
    }
}

struct MenuPage {
    title: Option<String>,
    entries: Vec<DarkMenuEntry>,
    scroll_offset: i32,
}

struct DarkMenuState {
    hwnd: HWND,
    owner: HWND,
    dpi: u32,
    font_ui: HFONT,
    font_small: HFONT,
    font_icon: HFONT,
    anchor_x: i32,
    anchor_y: i32,
    align_right: bool,
    width: i32,
    pages: Vec<MenuPage>,
    hovered_idx: Option<usize>,
    dragging_scrollbar: bool,
    hover_scrollbar: bool,
    selected_cmd: u32,
    done: bool,
}

impl DarkMenuState {
    fn scale(&self, px: i32) -> i32 {
        (px * self.dpi as i32 + 48) / 96
    }

    fn current_page(&self) -> &MenuPage {
        self.pages.last().unwrap()
    }

    fn current_page_mut(&mut self) -> &mut MenuPage {
        self.pages.last_mut().unwrap()
    }

    fn item_height(&self, entry: &DarkMenuEntry) -> i32 {
        match entry {
            DarkMenuEntry::Separator => self.scale(7),
            DarkMenuEntry::Item { .. } => self.scale(26),
        }
    }

    fn header_height(&self) -> i32 {
        if self.current_page().title.is_some() {
            self.scale(32)
        } else {
            0
        }
    }

    fn total_content_height(&self) -> i32 {
        let pad = self.scale(6);
        let mut h = pad * 2 + self.header_height();
        for e in &self.current_page().entries {
            h += self.item_height(e);
        }
        h
    }

    fn compute_window_rect(&self) -> RECT {
        let margin = self.scale(8);
        let mut max_bottom = self.anchor_y + self.scale(720);
        let mut min_left = i32::MIN;
        let mut max_right = i32::MAX;

        unsafe {
            // 1. Clamp inside the monitor work area
            let mon = MonitorFromPoint(
                POINT {
                    x: self.anchor_x,
                    y: self.anchor_y,
                },
                MONITOR_DEFAULTTONEAREST,
            );
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(mon, &mut mi).as_bool() {
                let work = mi.rcWork;
                max_bottom = max_bottom.min(work.bottom - margin);
                min_left = work.left + 4;
                max_right = work.right - 4;
            }

            // 2. Clamp inside the browser window so the menu never overflows below it
            //    or floats up above the toolbar when the browser is near the bottom of the screen
            let mut owner_rc = RECT::default();
            if GetWindowRect(self.owner, &mut owner_rc).is_ok() {
                max_bottom = max_bottom.min(owner_rc.bottom - margin);
                if min_left != i32::MIN {
                    min_left = min_left.max(owner_rc.left + 4);
                    max_right = max_right.min(owner_rc.right - 4);
                }
            }
        }

        let top = self.anchor_y;
        let avail_h = (max_bottom - top).max(self.scale(140));
        let w = self.width;
        let h = self.total_content_height().min(avail_h);

        let mut left = if self.align_right {
            self.anchor_x - w
        } else {
            self.anchor_x
        };
        if max_right != i32::MAX && left + w > max_right {
            left = max_right - w;
        }
        if min_left != i32::MIN && left < min_left {
            left = min_left;
        }

        RECT {
            left,
            top,
            right: left + w,
            bottom: top + h,
        }
    }

    fn resize_for_current_page(&self) {
        let r = self.compute_window_rect();
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                HWND::default(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = InvalidateRect(self.hwnd, None, false);
        }
    }

    fn is_in_scrollbar(&self, x: i32, client_w: i32, client_h: i32) -> bool {
        self.total_content_height() > client_h && x >= client_w - self.scale(14)
    }

    fn scroll_to_y(&mut self, y: i32, client_h: i32) {
        let total_h = self.total_content_height();
        if total_h <= client_h {
            return;
        }
        let pad = self.scale(6);
        let hh = self.header_height();
        let track_top = pad + hh + self.scale(2);
        let track_bot = client_h - pad - self.scale(2);
        let track_h = (track_bot - track_top).max(12);
        let thumb_h = ((client_h as f64 / total_h as f64) * track_h as f64)
            .round()
            .clamp(self.scale(24) as f64, track_h as f64) as i32;
        let usable = (track_h - thumb_h).max(1);
        let ratio = ((y - track_top - thumb_h / 2) as f64 / usable as f64).clamp(0.0, 1.0);
        let max_scroll = (total_h - client_h).max(1);
        self.current_page_mut().scroll_offset = (ratio * max_scroll as f64).round() as i32;
    }

    fn hit_test(&self, _x: i32, y: i32) -> Option<usize> {
        let pad = self.scale(6);
        let hh = self.header_height();
        if hh > 0 && y >= pad && y < pad + hh {
            return Some(usize::MAX); // back header
        }
        let mut cur_y = pad + hh - self.current_page().scroll_offset;
        for (i, e) in self.current_page().entries.iter().enumerate() {
            let ih = self.item_height(e);
            if y >= cur_y && y < cur_y + ih {
                return match e {
                    DarkMenuEntry::Separator => None,
                    DarkMenuEntry::Item { .. } => Some(i),
                };
            }
            cur_y += ih;
        }
        None
    }

    fn activate_index(&mut self, idx: usize) {
        if idx == usize::MAX {
            if self.pages.len() > 1 {
                self.pages.pop();
                self.hovered_idx = None;
                self.resize_for_current_page();
            }
            return;
        }
        let entry = self.current_page().entries.get(idx).cloned();
        if let Some(DarkMenuEntry::Item {
            id,
            label,
            submenu,
            ..
        }) = entry
        {
            if let Some(children) = submenu {
                let items = if children.is_empty() {
                    vec![DarkMenuEntry::item(0, "", "(Empty)", "")]
                } else {
                    children
                };
                self.pages.push(MenuPage {
                    title: Some(label),
                    entries: items,
                    scroll_offset: 0,
                });
                self.hovered_idx = None;
                self.resize_for_current_page();
            } else if id != 0 && id != CMD_BACK_SUBMENU {
                self.selected_cmd = id;
                self.done = true;
            }
        }
    }

    fn move_hover(&mut self, delta: i32) {
        let entries = &self.current_page().entries;
        if entries.is_empty() {
            return;
        }
        let len = entries.len() as i32;
        let mut idx = match self.hovered_idx {
            Some(i) if i < entries.len() => i as i32 + delta,
            _ => {
                if delta > 0 {
                    0
                } else {
                    len - 1
                }
            }
        };
        for _ in 0..len {
            if idx < 0 {
                idx = len - 1;
            } else if idx >= len {
                idx = 0;
            }
            if matches!(entries[idx as usize], DarkMenuEntry::Item { .. }) {
                self.hovered_idx = Some(idx as usize);
                unsafe {
                    let _ = InvalidateRect(self.hwnd, None, false);
                }
                return;
            }
            idx += delta;
        }
    }

    fn paint(&self) {
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(self.hwnd, &mut ps);
            let mut rc = RECT::default();
            let _ = GetClientRect(self.hwnd, &mut rc);
            let w = rc.right - rc.left;
            let h = rc.bottom - rc.top;
            if w <= 0 || h <= 0 {
                let _ = EndPaint(self.hwnd, &ps);
                return;
            }

            let mem_dc = CreateCompatibleDC(hdc);
            let bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, bmp);

            let bg_brush = CreateSolidBrush(MENU_BG);
            FillRect(mem_dc, &rc, bg_brush);
            let _ = DeleteObject(bg_brush);

            // Subtle outer 1px border (fallback for non-DWM systems)
            let border_pen = CreatePen(PS_SOLID, 1, MENU_BORDER);
            let old_pen = SelectObject(mem_dc, border_pen);
            let null_brush = windows::Win32::Graphics::Gdi::GetStockObject(
                windows::Win32::Graphics::Gdi::NULL_BRUSH,
            );
            let old_brush = SelectObject(mem_dc, null_brush);
            let _ = RoundRect(mem_dc, 0, 0, w, h, self.scale(10), self.scale(10));
            SelectObject(mem_dc, old_brush);
            SelectObject(mem_dc, old_pen);
            let _ = DeleteObject(border_pen);

            SetBkMode(mem_dc, TRANSPARENT);

            let pad = self.scale(6);
            let hh = self.header_height();
            let page = self.current_page();

            // Submenu back header
            if let Some(title) = &page.title {
                let hr = RECT {
                    left: pad,
                    top: pad,
                    right: w - pad,
                    bottom: pad + hh - self.scale(4),
                };
                if self.hovered_idx == Some(usize::MAX) {
                    draw_round_fill(mem_dc, hr, MENU_HOVER, self.scale(6));
                }
                let arrow_r = RECT {
                    left: hr.left + self.scale(8),
                    top: hr.top,
                    right: hr.left + self.scale(26),
                    bottom: hr.bottom,
                };
                draw_txt(
                    mem_dc,
                    "\u{EA60}", // RI_ARROW_LEFT
                    arrow_r,
                    self.font_icon,
                    MENU_ACCENT,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
                let title_r = RECT {
                    left: hr.left + self.scale(30),
                    top: hr.top,
                    right: hr.right - self.scale(10),
                    bottom: hr.bottom,
                };
                draw_txt(
                    mem_dc,
                    title,
                    title_r,
                    self.font_ui,
                    MENU_TEXT,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                );

                // Divider under header
                let sep_y = pad + hh - self.scale(2);
                let sp = CreatePen(PS_SOLID, 1, MENU_SEP);
                let op = SelectObject(mem_dc, sp);
                let _ = MoveToEx(mem_dc, pad + self.scale(4), sep_y, None);
                let _ = LineTo(mem_dc, w - pad - self.scale(4), sep_y);
                SelectObject(mem_dc, op);
                let _ = DeleteObject(sp);
            }

            let total_h = self.total_content_height();
            let needs_scroll = total_h > h;
            let right_inset = if needs_scroll { pad + self.scale(8) } else { pad };

            let mut cur_y = pad + hh - page.scroll_offset;
            for (i, entry) in page.entries.iter().enumerate() {
                let ih = self.item_height(entry);
                if cur_y + ih < pad + hh || cur_y > h - pad {
                    cur_y += ih;
                    continue;
                }
                match entry {
                    DarkMenuEntry::Separator => {
                        let sep_y = cur_y + ih / 2;
                        let sp = CreatePen(PS_SOLID, 1, MENU_SEP);
                        let op = SelectObject(mem_dc, sp);
                        let _ = MoveToEx(mem_dc, pad + self.scale(6), sep_y, None);
                        let _ = LineTo(mem_dc, w - right_inset - self.scale(6), sep_y);
                        SelectObject(mem_dc, op);
                        let _ = DeleteObject(sp);
                    }
                    DarkMenuEntry::Item {
                        icon,
                        label,
                        shortcut,
                        checked,
                        submenu,
                        ..
                    } => {
                        let row_r = RECT {
                            left: pad,
                            top: cur_y,
                            right: w - right_inset,
                            bottom: cur_y + ih,
                        };
                        if self.hovered_idx == Some(i) {
                            draw_round_fill(mem_dc, row_r, MENU_HOVER, self.scale(6));
                        }

                        // Icon or check badge on left
                        let icon_r = RECT {
                            left: row_r.left + self.scale(8),
                            top: row_r.top,
                            right: row_r.left + self.scale(26),
                            bottom: row_r.bottom,
                        };
                        if !icon.is_empty() {
                            let ic_col = if *checked { MENU_CHECK_BG } else { MENU_MUTED };
                            draw_txt(
                                mem_dc,
                                icon,
                                icon_r,
                                self.font_icon,
                                ic_col,
                                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                            );
                        } else if *checked {
                            draw_txt(
                                mem_dc,
                                "✓",
                                icon_r,
                                self.font_ui,
                                MENU_CHECK_BG,
                                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                            );
                        }

                        // Right side: submenu arrow, checked pill, or shortcut hint
                        let mut text_right = row_r.right - self.scale(10);
                        if submenu.is_some() {
                            let chev_r = RECT {
                                left: row_r.right - self.scale(24),
                                top: row_r.top,
                                right: row_r.right - self.scale(6),
                                bottom: row_r.bottom,
                            };
                            draw_txt(
                                mem_dc,
                                "\u{EA6C}", // RI_ARROW_RIGHT
                                chev_r,
                                self.font_icon,
                                MENU_MUTED,
                                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                            );
                            text_right = chev_r.left - self.scale(4);
                        } else if !shortcut.is_empty() {
                            let sc_w = self.scale(82);
                            let sc_r = RECT {
                                left: row_r.right - sc_w - self.scale(10),
                                top: row_r.top,
                                right: row_r.right - self.scale(10),
                                bottom: row_r.bottom,
                            };
                            draw_txt(
                                mem_dc,
                                shortcut,
                                sc_r,
                                self.font_small,
                                MENU_MUTED,
                                DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                            );
                            text_right = sc_r.left - self.scale(6);
                        } else if *checked && !icon.is_empty() {
                            let chk_r = RECT {
                                left: row_r.right - self.scale(28),
                                top: row_r.top,
                                right: row_r.right - self.scale(10),
                                bottom: row_r.bottom,
                            };
                            draw_txt(
                                mem_dc,
                                "✓",
                                chk_r,
                                self.font_ui,
                                MENU_CHECK_BG,
                                DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                            );
                            text_right = chk_r.left - self.scale(4);
                        }

                        let lbl_r = RECT {
                            left: row_r.left + self.scale(32),
                            top: row_r.top,
                            right: text_right,
                            bottom: row_r.bottom,
                        };
                        draw_txt(
                            mem_dc,
                            label,
                            lbl_r,
                            self.font_ui,
                            MENU_TEXT,
                            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                        );
                    }
                }
                cur_y += ih;
            }

            // Visible clickable/draggable dark scrollbar when content overflows
            if needs_scroll {
                let track_top = pad + hh + self.scale(2);
                let track_bot = h - pad - self.scale(2);
                let track_h = (track_bot - track_top).max(12);
                let max_scroll = (total_h - h).max(1);
                let thumb_h = ((h as f64 / total_h as f64) * track_h as f64)
                    .round()
                    .clamp(self.scale(24) as f64, track_h as f64) as i32;
                let scroll_ratio = (page.scroll_offset as f64 / max_scroll as f64).clamp(0.0, 1.0);
                let thumb_top = track_top + ((track_h - thumb_h) as f64 * scroll_ratio).round() as i32;
                let sb_w = self.scale(6);
                let sb_x = w - self.scale(9);
                let track_r = RECT {
                    left: sb_x,
                    top: track_top,
                    right: sb_x + sb_w,
                    bottom: track_bot,
                };
                draw_round_fill(mem_dc, track_r, rgb(34, 36, 48), sb_w);
                let thumb_col = if self.dragging_scrollbar {
                    MENU_ACCENT
                } else if self.hover_scrollbar {
                    rgb(154, 158, 186)
                } else {
                    rgb(112, 116, 142)
                };
                let thumb_r = RECT {
                    left: sb_x,
                    top: thumb_top,
                    right: sb_x + sb_w,
                    bottom: thumb_top + thumb_h,
                };
                draw_round_fill(mem_dc, thumb_r, thumb_col, sb_w);
            }

            let _ = BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            let _ = DeleteObject(bmp);
            let _ = DeleteDC(mem_dc);
            let _ = EndPaint(self.hwnd, &ps);
        }
    }
}

unsafe fn draw_round_fill(hdc: HDC, r: RECT, fill: COLORREF, radius: i32) {
    let br = CreateSolidBrush(fill);
    let pen = CreatePen(PS_SOLID, 1, fill);
    let ob = SelectObject(hdc, br);
    let op = SelectObject(hdc, pen);
    let _ = RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
    SelectObject(hdc, ob);
    SelectObject(hdc, op);
    let _ = DeleteObject(br);
    let _ = DeleteObject(pen);
}

unsafe fn draw_txt(
    hdc: HDC,
    text: &str,
    mut rect: RECT,
    font: HFONT,
    color: COLORREF,
    flags: windows::Win32::Graphics::Gdi::DRAW_TEXT_FORMAT,
) {
    let old_font = SelectObject(hdc, font);
    SetTextColor(hdc, color);
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    DrawTextW(hdc, &mut wide, &mut rect, flags);
    SelectObject(hdc, old_font);
}

static REGISTER_ONCE: Once = Once::new();

pub fn show_dark_menu(
    owner: HWND,
    screen_x: i32,
    screen_y: i32,
    align_right: bool,
    width_px: i32,
    dpi: u32,
    font_ui: HFONT,
    font_small: HFONT,
    font_icon: HFONT,
    entries: Vec<DarkMenuEntry>,
) -> u32 {
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        REGISTER_ONCE.call_once(|| {
            let wc = WNDCLASSW {
                style: CS_DROPSHADOW,
                lpfnWndProc: Some(dark_menu_wnd_proc),
                hInstance: hinst.into(),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: MENU_CLASS,
                ..Default::default()
            };
            RegisterClassW(&wc);
        });

        let state = Box::new(RefCell::new(DarkMenuState {
            hwnd: HWND::default(),
            owner,
            dpi,
            font_ui,
            font_small,
            font_icon,
            anchor_x: screen_x,
            anchor_y: screen_y,
            align_right,
            width: (width_px * dpi as i32 + 48) / 96,
            pages: vec![MenuPage {
                title: None,
                entries,
                scroll_offset: 0,
            }],
            hovered_idx: None,
            dragging_scrollbar: false,
            hover_scrollbar: false,
            selected_cmd: 0,
            done: false,
        }));

        let init_rect = state.borrow().compute_window_rect();
        let state_ptr = Box::into_raw(state);

        let Ok(hwnd) = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            MENU_CLASS,
            &HSTRING::new(),
            WS_POPUP | WS_VISIBLE,
            init_rect.left,
            init_rect.top,
            init_rect.right - init_rect.left,
            init_rect.bottom - init_rect.top,
            owner,
            None,
            hinst,
            None,
        ) else {
            let _ = Box::from_raw(state_ptr);
            return 0;
        };

        (*state_ptr).borrow_mut().hwnd = hwnd;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

        // Windows 11 DWM rounded corners (DWMWCP_ROUND = 2) + subtle border color
        let corner_pref: u32 = 2;
        let _ = DwmSetWindowAttribute(
            hwnd,
            windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(33),
            &corner_pref as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );
        let border_col: u32 = MENU_BORDER.0;
        let _ = DwmSetWindowAttribute(
            hwnd,
            windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(34),
            &border_col as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );

        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetFocus(hwnd);

        let mut msg = MSG::default();
        while !(*state_ptr).borrow().done {
            let ret = GetMessageW(&mut msg, HWND::default(), 0, 0);
            if ret.0 <= 0 {
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let selected = (*state_ptr).borrow().selected_cmd;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        let _ = DestroyWindow(hwnd);
        let _ = Box::from_raw(state_ptr);
        selected
    }
}

extern "system" fn dark_menu_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<DarkMenuState>;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let state_cell = &*ptr;

        match msg {
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                state_cell.borrow().paint();
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let cw = rc.right - rc.left;
                let ch = rc.bottom - rc.top;
                let mut st = state_cell.borrow_mut();
                if st.is_in_scrollbar(x, cw, ch) {
                    st.dragging_scrollbar = true;
                    st.hovered_idx = None;
                    st.scroll_to_y(y, ch);
                    SetCapture(hwnd);
                    let _ = InvalidateRect(hwnd, None, false);
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let cw = rc.right - rc.left;
                let ch = rc.bottom - rc.top;
                let changed = {
                    let mut st = state_cell.borrow_mut();
                    if st.dragging_scrollbar {
                        st.scroll_to_y(y, ch);
                        true
                    } else {
                        let in_sb = st.is_in_scrollbar(x, cw, ch);
                        let next = if in_sb { None } else { st.hit_test(x, y) };
                        let chg = next != st.hovered_idx || in_sb != st.hover_scrollbar;
                        st.hovered_idx = next;
                        st.hover_scrollbar = in_sb;
                        chg
                    }
                };
                if changed {
                    let _ = InvalidateRect(hwnd, None, false);
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let was_drag = {
                    let mut st = state_cell.borrow_mut();
                    if st.dragging_scrollbar {
                        st.dragging_scrollbar = false;
                        true
                    } else {
                        false
                    }
                };
                if was_drag {
                    let _ = ReleaseCapture();
                    let _ = InvalidateRect(hwnd, None, false);
                    return LRESULT(0);
                }
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                if state_cell.borrow().is_in_scrollbar(x, rc.right - rc.left, rc.bottom - rc.top) {
                    return LRESULT(0);
                }
                let hit = state_cell.borrow().hit_test(x, y);
                if let Some(idx) = hit {
                    state_cell.borrow_mut().activate_index(idx);
                }
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let mut st = state_cell.borrow_mut();
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let visible_h = rc.bottom - rc.top;
                let total_h = st.total_content_height();
                if total_h > visible_h {
                    let max_scroll = total_h - visible_h;
                    let step = st.scale(32);
                    let page = st.current_page_mut();
                    page.scroll_offset = (page.scroll_offset - (delta / 120) * step)
                        .clamp(0, max_scroll);
                    let _ = InvalidateRect(hwnd, None, false);
                }
                LRESULT(0)
            }
            WM_KEYDOWN => {
                let vk = wparam.0 as u16;
                if vk == VK_ESCAPE.0 {
                    state_cell.borrow_mut().done = true;
                    return LRESULT(0);
                } else if vk == VK_DOWN.0 {
                    state_cell.borrow_mut().move_hover(1);
                    return LRESULT(0);
                } else if vk == VK_UP.0 {
                    state_cell.borrow_mut().move_hover(-1);
                    return LRESULT(0);
                } else if vk == VK_RETURN.0 || vk == VK_RIGHT.0 {
                    let hovered = state_cell.borrow().hovered_idx;
                    if let Some(idx) = hovered {
                        if vk == VK_RETURN.0
                            || matches!(
                                state_cell.borrow().current_page().entries.get(idx),
                                Some(DarkMenuEntry::Item { submenu: Some(_), .. })
                            )
                        {
                            state_cell.borrow_mut().activate_index(idx);
                        }
                    }
                    return LRESULT(0);
                } else if vk == VK_LEFT.0 || vk == VK_BACK.0 {
                    state_cell.borrow_mut().activate_index(usize::MAX);
                    return LRESULT(0);
                }
                LRESULT(0)
            }
            WM_ACTIVATE => {
                if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE {
                    state_cell.borrow_mut().done = true;
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}
