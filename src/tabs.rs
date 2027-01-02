use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;
use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2, ICoreWebView2Controller};
use windows::Win32::Graphics::Gdi::{DeleteObject, HBITMAP};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabState {
    Active,
    SoftSlept,
    HardDiscarded,
}

pub struct Tab {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub state: TabState,
    pub last_active: Instant,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub is_loading: bool,
    pub blocked_count: u64,
    pub zoom_factor: f64,
    pub is_playing_audio: bool,
    pub is_muted: bool,
    pub in_pip: bool,
    pub mem_purged: bool,
    pub is_private: bool,
    pub favicon: Option<HBITMAP>,
    pub owner_hwnd: Rc<Cell<isize>>,
    pub controller: Option<ICoreWebView2Controller>,
    pub webview: Option<ICoreWebView2>,
}

impl Drop for Tab {
    fn drop(&mut self) {
        if let Some(hbmp) = self.favicon.take() {
            unsafe {
                let _ = DeleteObject(hbmp);
            }
        }
    }
}

impl Tab {
    pub fn new(id: u64, url: String, owner_hwnd_raw: isize) -> Self {
        Self {
            id,
            title: "New Tab".to_string(),
            url,
            state: TabState::Active,
            last_active: Instant::now(),
            can_go_back: false,
            can_go_forward: false,
            is_loading: false,
            blocked_count: 0,
            zoom_factor: 1.0,
            is_playing_audio: false,
            is_muted: false,
            in_pip: false,
            mem_purged: false,
            is_private: false,
            favicon: None,
            owner_hwnd: Rc::new(Cell::new(owner_hwnd_raw)),
            controller: None,
            webview: None,
        }
    }

    pub fn set_favicon(&mut self, next: Option<HBITMAP>) {
        if let Some(old) = self.favicon.take() {
            unsafe {
                let _ = DeleteObject(old);
            }
        }
        self.favicon = next;
    }

    pub fn display_title(&self) -> String {
        let mut prefix = String::new();
        if self.is_private {
            prefix.push_str("[P] ");
        }
        match self.state {
            TabState::Active => {}
            TabState::SoftSlept => prefix.push_str("[zZ] "),
            TabState::HardDiscarded => prefix.push_str("[*] "),
        }
        let base = if self.title.is_empty() {
            if self.url.is_empty() {
                "New Tab"
            } else {
                &self.url
            }
        } else {
            &self.title
        };
        format!("{}{}", prefix, base)
    }
}

#[derive(Debug, Clone)]
pub struct ClosedTab {
    pub url: String,
}
