//! The native window remains alive between egui sessions. It owns no printer
//! connection and uses no polling loop while the manager window is closed.
use super::{install, Error, Paths, Settings};
use eframe::egui;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        System::{LibraryLoader::GetModuleHandleW, Registry::*},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "OrcaBridgeManager";

fn read_value(key: &str, name: &str, kind: u32, data: &mut [u16]) -> Option<usize> {
    let mut size = std::mem::size_of_val(data) as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            wide(name).as_ptr(),
            kind,
            null_mut(),
            data.as_mut_ptr().cast(),
            &mut size,
        )
    };
    (rc == ERROR_SUCCESS).then_some(size as usize / 2)
}
fn startup_command() -> Result<String, ()> {
    let exe = std::env::current_exe().map_err(|_| ())?;
    Ok(format!("\"{}\" --startup", exe.display()))
}
pub fn startup() -> bool {
    let mut buffer = [0u16; 1024];
    let Some(n) = read_value(RUN, RUN_NAME, RRF_RT_REG_SZ, &mut buffer) else {
        return false;
    };
    let value = String::from_utf16_lossy(&buffer[..n]);
    startup_command().is_ok_and(|cmd| value.trim_end_matches('\0').eq_ignore_ascii_case(&cmd))
}
fn set_value(key: &str, name: &str, s: &str) -> Result<(), ()> {
    let value = wide(s);
    let rc = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            wide(name).as_ptr(),
            REG_SZ,
            value.as_ptr().cast(),
            (value.len() * 2) as u32,
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(());
    }
    Ok(())
}
pub fn set_startup(enabled: bool) -> Result<(), ()> {
    if enabled {
        set_value(RUN, RUN_NAME, &startup_command()?)
    } else {
        let rc = unsafe {
            RegDeleteKeyValueW(
                HKEY_CURRENT_USER,
                wide(RUN).as_ptr(),
                wide(RUN_NAME).as_ptr(),
            )
        };
        if rc != ERROR_SUCCESS && rc != ERROR_FILE_NOT_FOUND {
            return Err(());
        }
        Ok(())
    }
}

pub fn set_login(on: bool) -> Result<(), Error> {
    if !on && !startup() {
        return Ok(());
    }
    set_startup(on).map_err(|_| Error::Startup)?;
    if startup() != on {
        return Err(Error::Startup);
    }
    Ok(())
}

pub fn visit(url: &'static str) -> Result<(), Error> {
    if unsafe {
        ShellExecuteW(
            null_mut(),
            w!("open"),
            wide(url).as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    } as isize
        > 32
    {
        Ok(())
    } else {
        Err(Error::Link)
    }
}

#[cfg(test)]
const CLASS: *const u16 = w!("OrcaBridge.Manager.Test.1");
#[cfg(not(test))]
const CLASS: *const u16 = w!("OrcaBridge.Manager.Resident.1");
const TRAY: u32 = WM_APP + 1;
const OPEN: u32 = WM_APP + 2;
const EXIT: u32 = WM_APP + 3;
const RETRY: usize = 71;
thread_local! {
    static WINDOW:Cell<HWND>=const{Cell::new(null_mut())};
    static VISIBLE:Cell<bool>=const{Cell::new(false)};
    static EVENTS: RefCell<VecDeque<Event>>=const{RefCell::new(VecDeque::new())};
    static CONTEXT: RefCell<Option<egui::Context>>=const{RefCell::new(None)};
    static TASKBAR:u32=unsafe{RegisterWindowMessageW(w!("TaskbarCreated"))};
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Event {
    Open,
    Guide,
    Options,
    Toggle(bool),
    Login,
    HideIcon,
    Quit,
}

fn send(event: Event) {
    EVENTS.with_borrow_mut(|q| q.push_back(event));
    CONTEXT.with_borrow(|cx| {
        if let Some(ctx) = cx {
            ctx.request_repaint()
        }
    });
}
pub fn attach(ctx: Option<egui::Context>) {
    CONTEXT.set(ctx)
}
pub fn pop() -> Option<Event> {
    EVENTS.with_borrow_mut(VecDeque::pop_front)
}
pub fn wait() -> Event {
    unsafe {
        let mut m: MSG = zeroed();
        loop {
            if let Some(e) = pop() {
                return e;
            }
            if GetMessageW(&mut m, null_mut(), 0, 0) <= 0 {
                return Event::Quit;
            }
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}

unsafe fn menu(hwnd: HWND) {
    let h = CreatePopupMenu();
    if h.is_null() {
        return;
    }
    let paths = Paths::detect();
    let l = Settings::read(&paths.home.join("settings.json")).language;
    let state = paths.inspect();
    let enabled = state.as_ref().is_ok_and(|s| s.complete() && s.enabled);
    let ready = state.as_ref().is_ok_and(|s| s.complete()) && install::running() == Ok(false);
    let item = |id, label: &str, checked, available: bool| {
        AppendMenuW(
            h,
            (if checked { MF_CHECKED } else { MF_STRING }) | if available { 0 } else { MF_GRAYED },
            id,
            wide(label).as_ptr(),
        );
    };
    item(1, l.t("Otevřít OrcaBridge", "Open OrcaBridge"), false, true);
    item(2, l.t("Průvodce nastavením", "Setup guide"), false, true);
    AppendMenuW(h, MF_SEPARATOR, 0, null());
    item(3, l.t("Aktivní doplněk", "Plugin enabled"), enabled, ready);
    if !ready {
        item(
            9,
            if state.as_ref().is_ok_and(|s| s.complete()) {
                l.t("Změna po zavření Orcy", "Close Orca to change")
            } else {
                l.t("Dokonči nastavení", "Finish setup first")
            },
            false,
            false,
        );
    }
    item(
        4,
        l.t("Spouštět s Windows", "Start with Windows"),
        startup(),
        true,
    );
    item(
        5,
        l.t("Zobrazovat ikonu u hodin", "Show tray icon"),
        true,
        true,
    );
    item(6, l.t("Nastavení", "Settings"), false, true);
    AppendMenuW(h, MF_SEPARATOR, 0, null());
    item(7, l.t("Ukončit správce", "Exit manager"), false, true);
    let mut pt = zeroed();
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    let chosen = TrackPopupMenu(
        h,
        TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_WORKAREA,
        pt.x,
        pt.y,
        0,
        hwnd,
        null(),
    );
    DestroyMenu(h);
    PostMessageW(hwnd, WM_NULL, 0, 0);
    match chosen {
        1 => send(Event::Open),
        2 => send(Event::Guide),
        3 if ready => send(Event::Toggle(!enabled)),
        4 => send(Event::Login),
        5 => send(Event::HideIcon),
        6 => send(Event::Options),
        7 => send(Event::Quit),
        _ => {}
    }
}

pub fn show(enable: bool) {
    unsafe {
        let hwnd = WINDOW.get();
        if hwnd.is_null() {
            return;
        }
        VISIBLE.set(enable);
        KillTimer(hwnd, RETRY);
        let mut n: NOTIFYICONDATAW = zeroed();
        n.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        n.hWnd = hwnd;
        n.uID = 1;
        if !enable {
            Shell_NotifyIconW(NIM_DELETE, &n);
            return;
        }
        n.uFlags = NIF_MESSAGE | NIF_TIP | NIF_ICON;
        n.uCallbackMessage = TRAY;
        n.hIcon = LoadImageW(
            GetModuleHandleW(null()),
            std::ptr::without_provenance(1),
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_SHARED,
        );
        for (c, u) in n.szTip.iter_mut().zip("OrcaBridge".encode_utf16()) {
            *c = u
        }
        if Shell_NotifyIconW(NIM_ADD, &n) == 0 && Shell_NotifyIconW(NIM_MODIFY, &n) == 0 {
            SetTimer(hwnd, RETRY, 2000, None);
        }
    }
}
unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        TRAY if lp as u32 == WM_LBUTTONUP && VISIBLE.get() => {
            EndMenu();
            send(Event::Open)
        }
        TRAY if matches!(lp as u32, WM_RBUTTONUP | WM_CONTEXTMENU) && VISIBLE.get() => menu(hwnd),
        OPEN => {
            EndMenu();
            send(Event::Open)
        }
        WM_CLOSE | EXIT => {
            EndMenu();
            send(Event::Quit)
        }
        WM_TIMER if wp == RETRY && VISIBLE.get() => show(true),
        _ if msg != 0 && TASKBAR.with(|m| *m == msg) && VISIBLE.get() => show(true),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

pub struct Host(HWND);
impl Host {
    pub fn start(stop: bool, dir: &std::path::Path) -> Result<Option<Self>, Error> {
        // Also serialize simultaneous sign-in and Start menu launches.
        std::fs::create_dir_all(dir).map_err(|_| Error::Files)?;
        let guard = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join("launch.lock"))
            .map_err(|_| Error::Files)?;
        guard.lock().map_err(|_| Error::Busy)?;
        unsafe {
            let other = FindWindowW(CLASS, null());
            if !other.is_null() {
                if stop || !std::env::args_os().nth(1).is_some_and(|s| s == "--startup") {
                    PostMessageW(other, if stop { EXIT } else { OPEN }, 0, 0);
                }
                if stop {
                    for _ in 0..80 {
                        if IsWindow(other) == 0 {
                            return Ok(None);
                        }
                        std::thread::sleep(std::time::Duration::from_millis(50));
                    }
                    return Err(Error::Busy);
                }
                return Ok(None);
            }
            if stop {
                return Ok(None);
            }
            let wc = WNDCLASSW {
                lpfnWndProc: Some(procedure),
                lpszClassName: CLASS,
                hInstance: GetModuleHandleW(null()),
                ..zeroed()
            };
            if RegisterClassW(&wc) == 0 {
                return Err(Error::Tray);
            }
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                CLASS,
                CLASS,
                WS_POPUP,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                wc.hInstance,
                null(),
            );
            if hwnd.is_null() {
                return Err(Error::Tray);
            }
            WINDOW.set(hwnd);
            Ok(Some(Self(hwnd)))
        }
    }
}
impl Drop for Host {
    fn drop(&mut self) {
        show(false);
        WINDOW.set(null_mut());
        unsafe {
            DestroyWindow(self.0);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resident_handles_reopening_and_exit_without_a_gui() {
        let dir = std::path::Path::new("tmp").join(format!("resident-{}", std::process::id()));
        let host = Host::start(false, &dir).unwrap().unwrap();
        assert!(Host::start(false, &dir).unwrap().is_none());
        assert_eq!(wait(), Event::Open);
        VISIBLE.set(true);
        unsafe {
            PostMessageW(host.0, TRAY, 1, WM_LBUTTONUP as isize);
        }
        assert_eq!(wait(), Event::Open);
        VISIBLE.set(false);
        unsafe {
            PostMessageW(host.0, EXIT, 0, 0);
        }
        assert_eq!(wait(), Event::Quit);
        drop(host);
        assert!(Host::start(true, &dir).unwrap().is_none());
    }
}
