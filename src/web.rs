//! Window-scoped, offline WebView2 host. Only the packaged HTML document can submit commands.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    core::{HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::{HWND, RECT},
        System::Com::*,
        UI::WindowsAndMessaging::*,
    },
};

#[cfg(test)]
#[path = "web/tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
pub const FAILED: u32 = 95003;
pub fn expire(hwnd: Handle) {
    if active() && !ready() {
        fallback(HWND(hwnd), TICKET.get());
    }
}
pub fn fail(hwnd: Handle) {
    if active() {
        fallback(HWND(hwnd), TICKET.get());
    }
}
type Result<T> = windows::core::Result<T>;
type Handle = windows_sys::Win32::Foundation::HWND;

#[derive(Default)]
enum Surface {
    #[default]
    Closed,
    Starting,
    Loading(ICoreWebView2Controller),
    Ready(ICoreWebView2Controller),
    Fallback,
}

thread_local! {
    static VIEW: RefCell<Surface> = const { RefCell::new(Surface::Closed) };
    static TICKET: Cell<u64> = const { Cell::new(0) };
}
pub fn current(ticket: u64) -> bool {
    TICKET.get() == ticket
}
thread_local! {
    static WAKE: RefCell<Option<eframe::egui::Context>>= const {RefCell::new(None)};
    static ERROR: Cell<bool>=const {Cell::new(false)};
}
pub fn bind(ctx: &eframe::egui::Context) {
    WAKE.set(Some(ctx.clone()));
}
fn wake(_: HWND) {
    WAKE.with_borrow(|cx| {
        if let Some(c) = cx {
            c.request_repaint();
        }
    })
}
pub fn failed() -> bool {
    ERROR.take()
}
pub fn active() -> bool {
    VIEW.with_borrow(|v| !matches!(v, Surface::Closed | Surface::Fallback))
}
pub fn fallback_active() -> bool {
    VIEW.with_borrow(|v| matches!(v, Surface::Fallback))
}
pub fn ready() -> bool {
    VIEW.with_borrow(|v| matches!(v, Surface::Ready(_)))
}
fn controller() -> Option<ICoreWebView2Controller> {
    VIEW.with_borrow(|v| match v {
        Surface::Ready(c) | Surface::Loading(c) => Some(c.clone()),
        _ => None,
    })
}
pub fn resize(hwnd: Handle) {
    if let Some(c) = controller() {
        unsafe {
            let mut r = RECT::default();
            if GetClientRect(HWND(hwnd), &mut r).is_ok() && r.right > 0 && r.bottom > 0 {
                let _ = c.SetBounds(r);
            }
        }
    }
}
pub fn close() {
    INPUTS.with_borrow_mut(|v| v.clear());
    TICKET.set(TICKET.get().wrapping_add(1));
    ERROR.set(false);
    let old = VIEW.replace(Surface::Closed);
    if let Surface::Ready(c) | Surface::Loading(c) = old {
        unsafe {
            let _ = c.Close();
        }
    }
}
fn fallback(hwnd: HWND, ticket: u64) {
    if current(ticket) {
        close();
        VIEW.set(Surface::Fallback);
        wake(hwnd);
    }
}
pub fn send(message: String) {
    if !ready() {
        return;
    }
    if let Some(c) = controller() {
        unsafe {
            if let Ok(w) = c.CoreWebView2() {
                let _ = w.PostWebMessageAsJson(&HSTRING::from(message));
            }
        }
    }
}
pub fn open(
    hwnd: Handle,
    dir: &std::path::Path,
    document: String,
    command: fn(&str) -> Option<u32>,
) {
    if !VIEW.with_borrow(|v| matches!(v, Surface::Closed)) {
        return;
    }
    VIEW.set(Surface::Starting);
    let id = TICKET.get().wrapping_add(1);
    TICKET.set(id);
    let hwnd = HWND(hwnd);
    let path = HSTRING::from(dir.as_os_str());
    unsafe {
        let h = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |r, env| {
            if !current(id) {
                return Ok(());
            }
            let Some(env) = env.filter(|_| r.is_ok()) else {
                fallback(hwnd, id);
                return Ok(());
            };
            let h = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |r, c| {
                let Some(c) = c.filter(|_| r.is_ok()) else {
                    fallback(hwnd, id);
                    return Ok(());
                };
                if !current(id) {
                    let _ = c.Close();
                    return Ok(());
                }
                VIEW.set(Surface::Loading(c.clone()));
                if attach(hwnd, id, &c, document, command).is_err() {
                    fallback(hwnd, id)
                }
                Ok(())
            }));
            if env.CreateCoreWebView2Controller(hwnd, &h).is_err() {
                fallback(hwnd, id)
            }
            Ok(())
        }));
        if CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &path, None, &h).is_err() {
            fallback(hwnd, id)
        }
    }
}
unsafe fn attach(
    hwnd: HWND,
    id: u64,
    c: &ICoreWebView2Controller,
    document: String,
    command: fn(&str) -> Option<u32>,
) -> Result<()> {
    let w = c.CoreWebView2()?;
    let prefs = w.Settings()?;
    prefs.SetIsStatusBarEnabled(false)?;
    prefs.SetAreDefaultContextMenusEnabled(false)?;
    prefs.SetAreDevToolsEnabled(false)?;
    prefs.SetAreHostObjectsAllowed(false)?;
    prefs.SetIsZoomControlEnabled(false)?;
    prefs.SetAreDefaultScriptDialogsEnabled(false)?;
    let mut token = Default::default();
    let first = Rc::new(Cell::new(true));
    w.add_NavigationStarting(
        &NavigationStartingEventHandler::create(Box::new(move |_, args| {
            if let Some(a) = args {
                let mut p = PWSTR::null();
                a.Uri(&mut p)?;
                let url = take_pwstr(p);
                let initial = first.replace(false)
                    && (url == "about:blank" || url.starts_with("data:text/html"));
                a.SetCancel(!initial)?;
            }
            Ok(())
        })),
        &mut token,
    )?;
    w.add_NewWindowRequested(
        &NewWindowRequestedEventHandler::create(Box::new(|_, args| {
            if let Some(a) = args {
                a.SetHandled(true)?
            }
            Ok(())
        })),
        &mut token,
    )?;
    w.add_ProcessFailed(
        &ProcessFailedEventHandler::create(Box::new(move |_, args| {
            if current(id) {
                if let Some(a) = args {
                    let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                    a.ProcessFailedKind(&mut kind)?;
                    if matches!(
                        kind,
                        COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                            | COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                    ) {
                        ERROR.set(true);
                        wake(hwnd);
                    }
                }
            }
            Ok(())
        })),
        &mut token,
    )?;
    w.add_WebMessageReceived(
        &WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
            if !current(id) {
                return Ok(());
            }
            if let Some(a) = args {
                let mut p = PWSTR::null();
                a.Source(&mut p)?;
                if take_pwstr(p) != "about:blank" {
                    return Ok(());
                }
                let mut text = PWSTR::null();
                a.WebMessageAsJson(&mut text)?;
                let raw = take_pwstr(text);
                if raw.len() > 1024 {
                    return Ok(());
                }
                if let Ok(s) = serde_json::from_str::<String>(&raw) {
                    if s == "ready" && !ready() {
                        if let Some(ctrl) = controller() {
                            VIEW.set(Surface::Ready(ctrl));
                            wake(hwnd);
                        }
                    } else if s == "failed" {
                        ERROR.set(true);
                        wake(hwnd);
                    } else if ready() && command(&s).is_some() {
                        wake(hwnd);
                    }
                }
            }
            Ok(())
        })),
        &mut token,
    )?;
    resize(hwnd.0);
    c.SetIsVisible(true)?;
    w.NavigateToString(&HSTRING::from(document))
}

pub struct Apartment(bool);
impl Apartment {
    pub fn enter() -> Self {
        Self(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok() })
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        close();
        WAKE.set(None);
        if self.0 {
            unsafe { CoUninitialize() }
        }
    }
}

thread_local! {
    static INPUTS:RefCell<std::collections::VecDeque<String>>= const {RefCell::new(std::collections::VecDeque::new())};
}
pub const INPUT: u32 = 95004;
pub fn command(raw: &str) -> Option<u32> {
    INPUTS.with_borrow_mut(|v| {
        if v.len() >= 32 {
            return None;
        }
        v.push_back(raw.into());
        Some(INPUT)
    })
}
pub fn next() -> Option<String> {
    INPUTS.with_borrow_mut(|v| v.pop_front())
}
pub fn cache(app: &str) -> std::path::PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(app)
        .join("WebView2")
}
