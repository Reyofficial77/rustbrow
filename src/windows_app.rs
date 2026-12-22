use crate::{favicon, ui};


use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::cell::RefCell;

use serde::{Deserialize, Serialize};
use tao::dpi::{LogicalSize, PhysicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Window, WindowBuilder};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
    COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN, ICoreWebView2_15, ICoreWebView2Controller,
};
use webview2_com::{
    AcceleratorKeyPressedEventHandler, FaviconChangedEventHandler,
    GetFaviconCompletedHandler,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows_core::Interface;
use wry::{PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder, WebViewExtWindows};

use crate::store::{data_dir, Store};
use crate::tabs::{
    display_title, extract_host, extract_origin, is_http_url, is_internal_url, normalize_input,
    TabManager, TabMeta, BOOKMARKS_URL, HISTORY_URL, NEWTAB_URL,
};

const CHROME_HEIGHT: f64 = 80.0;

#[derive(Debug)]
enum UserEvent {
    ChromeIpc(String),
    ContentIpc { tab_id: u64, raw: String },
    TitleChanged { tab_id: u64, title: String },
    PageLoad { tab_id: u64, started: bool, url: String },
    NavigationChanged { tab_id: u64, url: String },
    FaviconBytes { host: String, bytes: Vec<u8> },
    Shortcut(ShortcutAction),
    OpenInNewTab(String),
}

#[derive(Debug, Clone, Copy)]
enum ShortcutAction {
    NewTab,
    CloseTab,
    FocusAddress,
    NextTab,
    PrevTab,
    Back,
    Forward,
    Reload,
}

#[derive(Deserialize)]
struct IpcMessage {
    cmd: String,
    id: Option<u64>,
    url: Option<String>,
}

#[derive(Serialize)]
struct ChromeState<'a> {
    tabs: &'a [TabMeta],
    active_id: Option<u64>,
    is_bookmarked: bool,
}

#[derive(Serialize)]
struct ViewItem {
    id: u64,
    title: String,
    url: String,
    favicon: Option<String>,
    ts: u64,
}

struct AppState {
    window: Window,
    web_context: WebContext,
    proxy: EventLoopProxy<UserEvent>,
    chrome: WebView,
    content_views: HashMap<u64, WebView>,
    tab_mgr: TabManager,
    store: Store,
    favicon_cache: HashMap<String, (String, String)>, // host -> (filename, data_uri)
    fetching_hosts: HashSet<String>,
}

impl AppState {
    fn chrome_bounds(&self) -> (Rect, Rect) {
        let size: PhysicalSize<u32> = self.window.inner_size();
        let scale = self.window.scale_factor();
        let chrome_h = (CHROME_HEIGHT * scale).round() as u32;
        let width = size.width.max(1);
        let content_h = size.height.saturating_sub(chrome_h).max(1);

        let chrome_rect = Rect {
            position: wry::dpi::LogicalPosition::new(0.0, 0.0).into(),
            size: wry::dpi::PhysicalSize::new(width, chrome_h.min(size.height.max(1))).into(),
        };
        let content_rect = Rect {
            position: wry::dpi::PhysicalPosition::new(0, chrome_h as i32).into(),
            size: wry::dpi::PhysicalSize::new(width, content_h).into(),
        };
        (chrome_rect, content_rect)
    }

    fn layout(&self) {
        let (chrome_rect, content_rect) = self.chrome_bounds();
        let _ = self.chrome.set_bounds(chrome_rect);
        if let Some(active) = self.tab_mgr.active_id() {
            for (&id, view) in &self.content_views {
                let _ = view.set_bounds(content_rect);
                let _ = view.set_visible(id == active);
            }
        }
    }

    fn sync_nav_flags(&mut self, tab_id: u64) {
        let Some(view) = self.content_views.get(&tab_id) else {
            return;
        };
        let (can_back, can_fwd, cur_url): (bool, bool, String) = unsafe {
            let Ok(webview) = view.controller().CoreWebView2() else {
                return;
            };
            // API COM: hasil ditulis lewat pointer BOOL
            let mut back = windows_core::BOOL::default();
            let mut fwd = windows_core::BOOL::default();
            let _ = webview.CanGoBack(&mut back);
            let _ = webview.CanGoForward(&mut fwd);
            let mut src_ptr = windows_core::PWSTR::null();
            let src = if webview.Source(&mut src_ptr).is_ok() && !src_ptr.is_null() {
                let s = src_ptr.to_string().unwrap_or_default();
                CoTaskMemFree(Some(src_ptr.as_ptr() as *const _));
                s
            } else {
                String::new()
            };
            (back.as_bool(), fwd.as_bool(), src)
        };

        if let Some(tab) = self.tab_mgr.get_mut(tab_id) {
            tab.can_go_back = can_back;
            tab.can_go_forward = can_fwd;
            if is_http_url(&cur_url) {
                tab.url = cur_url;
                if let Some(host) = extract_host(&tab.url)
                    && let Some((_, uri)) = self.favicon_cache.get(&host)
                {
                    tab.favicon = Some(uri.clone());
                }
            }
        }
    }

    fn push_chrome_state(&self) {
        let is_bookmarked = self
            .tab_mgr
            .active()
            .is_some_and(|t| is_http_url(&t.url) && self.store.is_bookmarked(&t.url));
        let payload = ChromeState {
            tabs: self.tab_mgr.list(),
            active_id: self.tab_mgr.active_id(),
            is_bookmarked,
        };
        if let Ok(json) = serde_json::to_string(&payload) {
            let script = format!("window.__rustbrow && window.__rustbrow.updateState({json});");
            let _ = self.chrome.evaluate_script(&script);
        }
    }

    fn icon_uri_for_record(&mut self, url: &str, icon_file: Option<&str>) -> Option<String> {
        if let Some(host) = extract_host(url) {
            if let Some((_, uri)) = self.favicon_cache.get(&host) {
                return Some(uri.clone());
            }
            if let Some((file, uri)) = favicon::load_cached_icon(&self.store.favicons_dir(), &host) {
                self.favicon_cache.insert(host, (file, uri.clone()));
                return Some(uri);
            }
        }
        if let Some(file) = icon_file {
            return favicon::load_icon_file(&self.store.favicons_dir(), file);
        }
        None
    }

    fn build_newtab_html(&mut self) -> String {
        let items: Vec<(u64, String, String, Option<String>)> = self
            .store
            .bookmarks
            .iter()
            .rev()
            .take(8)
            .map(|b| (b.id, b.title.clone(), b.url.clone(), b.icon_file.clone()))
            .collect();
        let views: Vec<ViewItem> = items
            .into_iter()
            .map(|(id, title, url, icon_file)| {
                let fav = self.icon_uri_for_record(&url, icon_file.as_deref());
                ViewItem {
                    id,
                    title,
                    url,
                    favicon: fav,
                    ts: 0,
                }
            })
            .collect();
        let json = serde_json::to_string(&views).unwrap_or_else(|_| "[]".to_string());
        ui::newtab_html(&json)
    }

    fn build_list_html(&mut self, kind: &str) -> String {
        let rows: Vec<(u64, String, String, Option<String>, u64)> = if kind == "history" {
            self.store
                .history
                .iter()
                .map(|h| (h.id, h.title.clone(), h.url.clone(), h.icon_file.clone(), h.visited_at))
                .collect()
        } else {
            self.store
                .bookmarks
                .iter()
                .rev()
                .map(|b| (b.id, b.title.clone(), b.url.clone(), b.icon_file.clone(), b.created_at))
                .collect()
        };
        let views: Vec<ViewItem> = rows
            .into_iter()
            .map(|(id, title, url, icon_file, ts)| {
                let fav = self.icon_uri_for_record(&url, icon_file.as_deref());
                ViewItem {
                    id,
                    title,
                    url,
                    favicon: fav,
                    ts,
                }
            })
            .collect();
        let json = serde_json::to_string(&views).unwrap_or_else(|_| "[]".to_string());
        ui::list_page_html(kind, &json)
    }

    fn create_tab(&mut self, target_url: &str) -> u64 {
        let canonical = normalize_input(target_url).unwrap_or_else(|_| NEWTAB_URL.to_string());
        let title = display_title("", &canonical);
        let tab_id = self.tab_mgr.add(canonical.clone(), title);

        let (_, content_rect) = self.chrome_bounds();
        let proxy_ipc = self.proxy.clone();
        let proxy_title = self.proxy.clone();
        let proxy_load = self.proxy.clone();
        let proxy_nav = self.proxy.clone();
        let proxy_new_win = self.proxy.clone();

        let builder = WebViewBuilder::new_with_web_context(&mut self.web_context)
            .with_bounds(content_rect)
            .with_ipc_handler(move |req| {
                // Keamanan: halaman web pihak ketiga tidak boleh mengirim perintah.
                if is_http_url(&req.uri().to_string()) {
                    return;
                }
                let _ = proxy_ipc.send_event(UserEvent::ContentIpc {
                    tab_id,
                    raw: req.body().to_string(),
                });
            })
            .with_document_title_changed_handler(move |t| {
                let _ = proxy_title.send_event(UserEvent::TitleChanged { tab_id, title: t });
            })
            .with_on_page_load_handler(move |ev, url| {
                let started = matches!(ev, PageLoadEvent::Started);
                let _ = proxy_nav.send_event(UserEvent::NavigationChanged {
                    tab_id,
                    url: url.clone(),
                });
                let _ = proxy_load.send_event(UserEvent::PageLoad {
                    tab_id,
                    started,
                    url,
                });
            })
            .with_new_window_req_handler(move |url, _| {
                if is_http_url(&url) {
                    let _ = proxy_new_win.send_event(UserEvent::OpenInNewTab(url));
                }
                wry::NewWindowResponse::Deny
            });

        let view = match builder.build_as_child(&self.window) {
            Ok(v) => v,
            Err(err) => {
                eprintln!("RustBrow: gagal membuat WebView tab: {err}");
                self.tab_mgr.remove(tab_id);
                return self.tab_mgr.active_id().unwrap_or(0);
            }
        };

        attach_webview2_hooks(view.controller(), self.proxy.clone());
        self.content_views.insert(tab_id, view);
        self.navigate_tab(tab_id, &canonical);
        self.layout();
        self.push_chrome_state();
        tab_id
    }

    fn navigate_tab(&mut self, tab_id: u64, raw_input: &str) {
        let normalized = match normalize_input(raw_input) {
            Ok(u) => u,
            Err(msg) => {
                if let Some(view) = self.content_views.get(&tab_id) {
                    let _ = view.load_html(&ui::error_html(raw_input, &msg));
                }
                if let Some(tab) = self.tab_mgr.get_mut(tab_id) {
                    tab.url = NEWTAB_URL.to_string(); // agar tombol di halaman error diterima
                    tab.loading = false;
                    tab.title = "URL tidak valid".to_string();
                }
                self.push_chrome_state();
                return;
            }
        };

        if let Some(tab) = self.tab_mgr.get_mut(tab_id) {
            tab.url = normalized.clone();
            tab.favicon = extract_host(&normalized)
                .and_then(|h| self.favicon_cache.get(&h).map(|(_, u)| u.clone()));
            if is_internal_url(&normalized) {
                tab.title = display_title("", &normalized);
                tab.loading = false;
            } else {
                tab.title = display_title("", &normalized);
                tab.loading = true;
            }
        }

        match normalized.as_str() {
            NEWTAB_URL => {
                let html = self.build_newtab_html();
                if let Some(view) = self.content_views.get(&tab_id) {
                    let _ = view.load_html(&html);
                }
            }
            BOOKMARKS_URL => {
                let html = self.build_list_html("bookmarks");
                if let Some(view) = self.content_views.get(&tab_id) {
                    let _ = view.load_html(&html);
                }
            }
            HISTORY_URL => {
                let html = self.build_list_html("history");
                if let Some(view) = self.content_views.get(&tab_id) {
                    let _ = view.load_html(&html);
                }
            }
            _ => {
                if let Some(host) = extract_host(&normalized) {
                    self.ensure_cached_icon_loaded(&host);
                    if !self.favicon_cache.contains_key(&host) {
                        self.spawn_favicon_fallback(&normalized, &host);
                    }
                }
                if let Some(view) = self.content_views.get(&tab_id) {
                    let _ = view.load_url(&normalized);
                }
            }
        }

        self.sync_nav_flags(tab_id);
        self.push_chrome_state();
    }

    fn ensure_cached_icon_loaded(&mut self, host: &str) {
        if self.favicon_cache.contains_key(host) {
            return;
        }
        if let Some((file, uri)) = favicon::load_cached_icon(&self.store.favicons_dir(), host) {
            self.favicon_cache.insert(host.to_string(), (file, uri));
        }
    }

    fn spawn_favicon_fallback(&mut self, url: &str, host: &str) {
        if !self.fetching_hosts.insert(host.to_string()) {
            return;
        }
        let Some(origin) = extract_origin(url) else {
            return;
        };
        let host_owned = host.to_string();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            if let Some(bytes) = favicon::fetch_origin_favicon(&origin) {
                let _ = proxy.send_event(UserEvent::FaviconBytes {
                    host: host_owned,
                    bytes,
                });
            }
        });
    }

    fn close_tab(&mut self, id: u64) {
        self.content_views.remove(&id);
        if self.tab_mgr.remove(id).is_none() {
            // Keep app running cleanly on a fresh New Tab when closing the last tab.
            self.create_tab(NEWTAB_URL);
            return;
        }
        self.layout();
        self.push_chrome_state();
    }

    fn switch_tab(&mut self, id: u64) {
        if self.tab_mgr.set_active(id) {
            self.sync_nav_flags(id);
            self.layout();
            self.push_chrome_state();
        }
    }

    fn active_go_back(&mut self) {
        let Some(id) = self.tab_mgr.active_id() else {
            return;
        };
        if let Some(view) = self.content_views.get(&id) {
            unsafe {
                if let Ok(wv) = view.controller().CoreWebView2() {
                    let _ = wv.GoBack();
                }
            }
        }
        self.sync_nav_flags(id);
        self.push_chrome_state();
    }

    fn active_go_forward(&mut self) {
        let Some(id) = self.tab_mgr.active_id() else {
            return;
        };
        if let Some(view) = self.content_views.get(&id) {
            unsafe {
                if let Ok(wv) = view.controller().CoreWebView2() {
                    let _ = wv.GoForward();
                }
            }
        }
        self.sync_nav_flags(id);
        self.push_chrome_state();
    }

    fn active_reload_or_stop(&mut self) {
        let Some(id) = self.tab_mgr.active_id() else {
            return;
        };
        let (url, loading) = match self.tab_mgr.get(id) {
            Some(t) => (t.url.clone(), t.loading),
            None => return,
        };
        if is_internal_url(&url) {
            self.navigate_tab(id, &url);
            return;
        }
        if let Some(view) = self.content_views.get(&id) {
            unsafe {
                if let Ok(wv) = view.controller().CoreWebView2() {
                    if loading {
                        let _ = wv.Stop();
                        if let Some(t) = self.tab_mgr.get_mut(id) {
                            t.loading = false;
                        }
                    } else {
                        let _ = wv.Reload();
                    }
                }
            }
        }
        self.push_chrome_state();
    }

    fn toggle_active_bookmark(&mut self) {
        let Some(active) = self.tab_mgr.active().cloned() else {
            return;
        };
        if !is_http_url(&active.url) {
            return;
        }
        let icon_file = extract_host(&active.url)
            .and_then(|h| self.favicon_cache.get(&h).map(|(f, _)| f.clone()));
        self.store
            .toggle_bookmark(&active.title, &active.url, icon_file);
        self.push_chrome_state();
    }

    fn handle_shortcut(&mut self, action: ShortcutAction) {
        match action {
            ShortcutAction::NewTab => {
                self.create_tab(NEWTAB_URL);
            }
            ShortcutAction::CloseTab => {
                if let Some(id) = self.tab_mgr.active_id() {
                    self.close_tab(id);
                }
            }
            ShortcutAction::FocusAddress => {
                let _ = self.chrome.focus();
                let _ = self
                    .chrome
                    .evaluate_script("window.__rustbrow && window.__rustbrow.focusAddress();");
            }
            ShortcutAction::NextTab => {
                if let Some(id) = self.tab_mgr.cycle(true) {
                    self.switch_tab(id);
                }
            }
            ShortcutAction::PrevTab => {
                if let Some(id) = self.tab_mgr.cycle(false) {
                    self.switch_tab(id);
                }
            }
            ShortcutAction::Back => self.active_go_back(),
            ShortcutAction::Forward => self.active_go_forward(),
            ShortcutAction::Reload => self.active_reload_or_stop(),
        }
    }

    fn handle_chrome_ipc(&mut self, raw: &str) {
        let Ok(msg) = serde_json::from_str::<IpcMessage>(raw) else {
            return;
        };
        match msg.cmd.as_str() {
            "ready" => self.push_chrome_state(),
            "new_tab" => {
                self.create_tab(NEWTAB_URL);
            }
            "switch_tab" => {
                if let Some(id) = msg.id {
                    self.switch_tab(id);
                }
            }
            "close_tab" => {
                if let Some(id) = msg.id {
                    self.close_tab(id);
                }
            }
            "navigate" => {
                if let (Some(tab_id), Some(url)) = (self.tab_mgr.active_id(), msg.url) {
                    self.navigate_tab(tab_id, &url);
                }
            }
            "go_back" => self.active_go_back(),
            "go_forward" => self.active_go_forward(),
            "reload_or_stop" => self.active_reload_or_stop(),
            "toggle_bookmark" => self.toggle_active_bookmark(),
            "open_bookmarks" => {
                if let Some(tab_id) = self.tab_mgr.active_id() {
                    self.navigate_tab(tab_id, BOOKMARKS_URL);
                }
            }
            "open_history" => {
                if let Some(tab_id) = self.tab_mgr.active_id() {
                    self.navigate_tab(tab_id, HISTORY_URL);
                }
            }
            _ => {}
        }
    }

    fn handle_content_ipc(&mut self, tab_id: u64, raw: &str) {
        // Security: only honor IPC from internal rustbrow:// views, never third-party web pages.
        let is_internal = self
            .tab_mgr
            .get(tab_id)
            .is_some_and(|t| is_internal_url(&t.url));
        if !is_internal {
            return;
        }
        let Ok(msg) = serde_json::from_str::<IpcMessage>(raw) else {
            return;
        };
        match msg.cmd.as_str() {
            "navigate" => {
                if let Some(url) = msg.url {
                    self.navigate_tab(tab_id, &url);
                }
            }
            "reload_or_stop" => self.active_reload_or_stop(),
            "delete_bookmark" => {
                if let Some(id) = msg.id {
                    self.store.delete_bookmark(id);
                }
            }
            "delete_history" => {
                if let Some(id) = msg.id {
                    self.store.delete_history(id);
                }
            }
            "clear_history" => self.store.clear_history(),
            _ => {}
        }
    }
}

fn attach_webview2_hooks(controller: ICoreWebView2Controller, proxy: EventLoopProxy<UserEvent>) {
    unsafe {
        // 1. Keyboard shortcuts handled natively across both chrome and content WebViews.
        let proxy_key = proxy.clone();
        let mut key_token = 0i64;
        let key_handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else {
                return Ok(());
            };
            let mut kind = COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN;
            let _ = args.KeyEventKind(&mut kind);
            if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
            {
                return Ok(());
            }
            let mut vk = 0u32;
            let _ = args.VirtualKey(&mut vk);
            let ctrl = is_key_down(0x11); // VK_CONTROL
            let shift = is_key_down(0x10); // VK_SHIFT
            let alt = is_key_down(0x12); // VK_MENU

            let action = if ctrl && vk == b'T' as u32 {
                Some(ShortcutAction::NewTab)
            } else if ctrl && vk == b'W' as u32 {
                Some(ShortcutAction::CloseTab)
            } else if ctrl && vk == b'L' as u32 {
                Some(ShortcutAction::FocusAddress)
            } else if ctrl && vk == 0x09 && shift {
                Some(ShortcutAction::PrevTab)
            } else if ctrl && vk == 0x09 {
                Some(ShortcutAction::NextTab)
            } else if alt && vk == 0x25 {
                Some(ShortcutAction::Back)
            } else if alt && vk == 0x27 {
                Some(ShortcutAction::Forward)
            } else if vk == 0x74 || (ctrl && vk == b'R' as u32) {
                Some(ShortcutAction::Reload)
            } else {
                None
            };

            if let Some(act) = action {
                let _ = args.SetHandled(true);
                let _ = proxy_key.send_event(UserEvent::Shortcut(act));
            }
            Ok(())
        }));
        let _ = controller.add_AcceleratorKeyPressed(&key_handler, &mut key_token);

        // 2. Original website favicon capture via ICoreWebView2_15::add_FaviconChanged + GetFavicon.
        if let Ok(base_wv) = controller.CoreWebView2()
            && let Ok(wv15) = base_wv.cast::<ICoreWebView2_15>()
        {
            let proxy_fav = proxy;
            let mut fav_token = 0i64;
            let fav_handler = FaviconChangedEventHandler::create(Box::new(move |sender, _| {
                let Some(wv) = sender else {
                    return Ok(());
                };
                let Ok(wv15_inner) = wv.cast::<ICoreWebView2_15>() else {
                    return Ok(());
                };
                let mut src_ptr = windows_core::PWSTR::null();
                let page_url = if wv.Source(&mut src_ptr).is_ok() && !src_ptr.is_null() {
                    let s = src_ptr.to_string().unwrap_or_default();
                    CoTaskMemFree(Some(src_ptr.as_ptr() as *const _));
                    s
                } else {
                    return Ok(());
                };
                let Some(host) = extract_host(&page_url) else {
                    return Ok(());
                };
                let proxy_stream = proxy_fav.clone();
                let completed = GetFaviconCompletedHandler::create(Box::new(move |hr, stream| {
                    if hr.is_err() {
                        return Ok(());
                    }
                    let Some(stream) = stream else {
                        return Ok(());
                    };
                    let mut buf = [0u8; 8192];
                    let mut data = Vec::new();
                    loop {
                        let mut read = 0u32;
                        let status = stream.Read(
                            buf.as_mut_ptr() as *mut _,
                            buf.len() as u32,
                            Some(&mut read),
                        );
                        if status.is_err() || read == 0 {
                            break;
                        }
                        if data.len() + read as usize > favicon::MAX_ICON_BYTES {
                            return Ok(());
                        }
                        data.extend_from_slice(&buf[..read as usize]);
                    }
                    if !data.is_empty() {
                        let _ = proxy_stream.send_event(UserEvent::FaviconBytes {
                            host: host.clone(),
                            bytes: data,
                        });
                    }
                    Ok(())
                }));
                let _ = wv15_inner.GetFavicon(COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG, &completed);
                Ok(())
            }));
            let _ = wv15.add_FaviconChanged(&fav_handler, &mut fav_token);
        }
    }
}

fn is_key_down(vk: i32) -> bool {
    // shortcut: direct GetAsyncKeyState import avoids pulling extra windows features
    unsafe extern "system" {
        fn GetAsyncKeyState(vkey: i32) -> i16;
    }
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

pub fn main() {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("RustBrow")
        .with_inner_size(LogicalSize::new(1280.0, 800.0))
        .with_min_inner_size(LogicalSize::new(640.0, 480.0))
        .build(&event_loop)
        .expect("gagal membuat jendela utama");

    let store = Store::open(data_dir());
    let mut web_context = WebContext::new(Some(store.webview_data_dir()));

    let size = window.inner_size();
    let scale = window.scale_factor();
    let chrome_h = (CHROME_HEIGHT * scale).round() as u32;
    let chrome_rect = Rect {
        position: wry::dpi::LogicalPosition::new(0.0, 0.0).into(),
        size: wry::dpi::PhysicalSize::new(size.width.max(1), chrome_h).into(),
    };

    let proxy_chrome = proxy.clone();
    let chrome = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_bounds(chrome_rect)
        .with_html(ui::chrome_html())
        .with_ipc_handler(move |req| {
            let _ = proxy_chrome.send_event(UserEvent::ChromeIpc(req.body().to_string()));
        })
        .build_as_child(&window)
        .expect("gagal membuat chrome WebView2");

    attach_webview2_hooks(chrome.controller(), proxy.clone());

    let state = Rc::new(RefCell::new(AppState {
        window,
        web_context,
        proxy,
        chrome,
        content_views: HashMap::new(),
        tab_mgr: TabManager::new(),
        store,
        favicon_cache: HashMap::new(),
        fetching_hosts: HashSet::new(),
    }));

    state.borrow_mut().create_tab(NEWTAB_URL);

    let app = Rc::clone(&state);
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                app.borrow().layout();
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                app.borrow().store.flush();
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(user_event) => {
                let mut st = app.borrow_mut();
                match user_event {
                    UserEvent::ChromeIpc(raw) => st.handle_chrome_ipc(&raw),
                    UserEvent::ContentIpc { tab_id, raw } => st.handle_content_ipc(tab_id, &raw),
                    UserEvent::Shortcut(action) => st.handle_shortcut(action),
                    UserEvent::OpenInNewTab(url) => {
                        st.create_tab(&url);
                    }
                    UserEvent::TitleChanged { tab_id, title } => {
                        let is_active = st.tab_mgr.active_id() == Some(tab_id);
                        let mut window_title = String::from("RustBrow");
                        if let Some(tab) = st.tab_mgr.get_mut(tab_id)
                            && !is_internal_url(&tab.url)
                        {
                            tab.title = display_title(&title, &tab.url);
                            window_title = format!("{} - RustBrow", tab.title);
                        }
                        if is_active {
                            st.window.set_title(&window_title);
                        }
                        st.push_chrome_state();
                    }
                    UserEvent::NavigationChanged { tab_id, url } => {
                        if is_http_url(&url) {
                            if let Some(tab) = st.tab_mgr.get_mut(tab_id) {
                                tab.url = url.clone();
                            }
                            if let Some(host) = extract_host(&url) {
                                st.ensure_cached_icon_loaded(&host);
                                if let Some((_, uri)) = st.favicon_cache.get(&host).cloned()
                                    && let Some(tab) = st.tab_mgr.get_mut(tab_id)
                                {
                                    tab.favicon = Some(uri);
                                }
                            }
                        }
                        st.sync_nav_flags(tab_id);
                        st.push_chrome_state();
                    }
                    UserEvent::PageLoad {
                        tab_id,
                        started,
                        url,
                    } => {
                        if let Some(tab) = st.tab_mgr.get_mut(tab_id) {
                            if is_http_url(&url) {
                                tab.url = url.clone();
                            }
                            tab.loading = started && is_http_url(&url);
                        }
                        st.sync_nav_flags(tab_id);

                        if !started && is_http_url(&url) {
                            let host = extract_host(&url);
                            if let Some(ref h) = host {
                                st.ensure_cached_icon_loaded(h);
                                if !st.favicon_cache.contains_key(h) {
                                    st.spawn_favicon_fallback(&url, h);
                                }
                            }
                            let icon_file = host
                                .as_deref()
                                .and_then(|h| st.favicon_cache.get(h).map(|(f, _)| f.clone()));
                            let title = st
                                .tab_mgr
                                .get(tab_id)
                                .map(|t| t.title.clone())
                                .unwrap_or_default();
                            st.store.record_history(&title, &url, icon_file);
                        }
                        st.push_chrome_state();
                    }
                    UserEvent::FaviconBytes { host, bytes } => {
                        let cache_dir = st.store.favicons_dir();
                        if let Some((filename, data_uri)) =
                            favicon::save_icon_bytes(&cache_dir, &host, &bytes)
                        {
                            st.favicon_cache
                                .insert(host.clone(), (filename.clone(), data_uri.clone()));
                            st.store.update_icon_for_host(&host, &filename);
                            for tab in st.tab_mgr.list().to_vec() {
                                if extract_host(&tab.url).as_deref() == Some(host.as_str())
                                    && let Some(tm) = st.tab_mgr.get_mut(tab.id)
                                {
                                    tm.favicon = Some(data_uri.clone());
                                }
                            }
                            st.push_chrome_state();
                        }
                    }
                }
            }
            _ => {}
        }
    });
}
