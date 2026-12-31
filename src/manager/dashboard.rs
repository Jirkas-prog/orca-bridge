use super::*;
use crate::web;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde_json::json;
fn document() -> String {
    include_str!("dashboard.html")
        .replace("/*STYLE*/", include_str!("dashboard.css"))
        .replace("/*SCRIPT*/", include_str!("dashboard.js"))
}
#[derive(Default)]
pub(super) struct Surface {
    last: String,
    started: Option<Instant>,
    pub(super) section: Option<&'static str>,
}
impl Manager {
    pub(super) fn surface(&mut self, ctx: &Context, frame: &eframe::Frame) -> bool {
        if web::fallback_active() {
            return false;
        }
        let Ok(handle) = frame.window_handle() else {
            return false;
        };
        let RawWindowHandle::Win32(native) = handle.as_raw() else {
            return false;
        };
        let hwnd = native.hwnd.get() as *mut std::ffi::c_void;
        if !web::active() {
            web::bind(ctx);
            self.surface.started = Some(Instant::now());
            web::open(hwnd, &web::cache("OrcaBridge"), document(), web::command);
            ctx.request_repaint_after(Duration::from_secs(12));
        }
        if web::failed() {
            web::fail(hwnd)
        }
        if self
            .surface
            .started
            .is_some_and(|s| s.elapsed() >= Duration::from_secs(12))
            && !web::ready()
        {
            web::expire(hwnd)
        }
        if !web::active() {
            return false;
        }
        web::resize(hwnd);
        if !web::ready() {
            return true;
        }
        while let Some(action) = web::next() {
            self.input(&action)
        }
        self.prefs.appearance.apply(ctx);
        let page = match self.page {
            Page::Overview => "home",
            Page::Guide => "guide",
            Page::Maintenance => "tool",
            Page::Preferences => self.surface.section.unwrap_or("gear"),
        };
        let s = self.status.clone().unwrap_or_default();
        let confirm = self.confirm.map(|c| match c {
            Action::Apply => "install",
            Action::Enable(true) => "enable",
            Action::Enable(false) => "disable",
            Action::Remove => "remove",
        });
        let accounts = if self.status == Err(Error::Account) && page == "guide" {
            self.paths.accounts().unwrap_or_default()
        } else {
            vec![]
        };
        let d=json!({"page":page,"cs":self.prefs.language==Language::Cs,"theme":self.prefs.appearance as usize,
   "desktop":self.desktop,"version":VERSION,"plugin":s.version.as_ref().map(ToString::to_string),
   "complete":s.complete(),"enabled":s.enabled,"helper":s.helper,"agent":s.agent&&s.state,"preset":s.preset,"any":s.any(),
   "error":self.status.as_ref().err().map(|e|e.message(self.prefs.language)),"busy":self.busy!=Ok(false),
   "config":self.paths.orca.join("OrcaSlicer.conf").is_file(),"connect":self.connect,"accounts":accounts,
   "package":self.package.as_ref().map(|p|json!({"version":p.version.to_string(),"source":p.source,"digest":p.digest})),
   "login":self.login,"slots":self.prefs.virtual_slots,"auto":self.prefs.automatic,"follow":self.prefs.follow,"folder":self.prefs.folder,
   "confirm":confirm,"caption":self.caption(),"backups":self.paths.backups(),"notice":self.info(theme::palette(ctx)).1}).to_string();
        if d != self.surface.last {
            self.surface.last = d.clone();
            web::send(d)
        }
        true
    }
    fn input(&mut self, a: &str) {
        if let Some(action) = self.confirm {
            match a {
                "cancel" => self.confirm = None,
                "confirm" if self.busy == Ok(false) => self.apply(action),
                "refresh" => {
                    self.busy = install::running();
                    self.notice = None
                }
                _ => {}
            }
            return;
        }
        let old = self.prefs.clone();
        self.notice = None;
        let status = self.status.clone().unwrap_or_default();
        match a {
            "home" => self.page = Page::Overview,
            "gear" | "spool" | "help" => {
                self.page = Page::Preferences;
                self.surface.section = Some(match a {
                    "spool" => "spool",
                    "help" => "help",
                    _ => "gear",
                })
            }
            "tool" => self.page = Page::Maintenance,
            "guide" => self.page = Page::Guide,
            "refresh" => self.refresh(),
            "install" if self.package.is_some() && self.status.is_ok() => {
                self.preview(Action::Apply)
            }
            "toggle" if status.complete() => self.preview(Action::Enable(!status.enabled)),
            "remove" if status.any() => self.preview(Action::Remove),
            "choose" => self.choose(),
            "backup" => self.open_folder(self.paths.backups()),
            "files" => self.open_folder(self.paths.home.clone()),
            "auto" => self.prefs.automatic = !self.prefs.automatic,
            "follow" => self.prefs.follow = !self.prefs.follow,
            "folder" => {
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    self.prefs.folder = Some(dir)
                }
            }
            "reset" => self.prefs.folder = None,
            "lang" => {
                self.prefs.language = if self.prefs.language == Language::Cs {
                    Language::En
                } else {
                    Language::Cs
                }
            }
            "tray" => self.set_desktop(Desktop {
                tray: !self.desktop.tray,
                ..self.desktop
            }),
            "login" => self.set_login(!self.login),
            "first" | "prev" | "next" => {
                self.page = Page::Guide;
                let n = self.desktop.step;
                let forward = a == "next";
                let finished = n == 5 && forward;
                if forward
                    && !match n {
                        1 => self.paths.orca.join("OrcaSlicer.conf").is_file() && self.connect,
                        2 => self.status.is_ok(),
                        3 => status.complete() && status.enabled,
                        4 | 5 => status.complete() && status.enabled && self.connect,
                        _ => true,
                    }
                {
                    return;
                }
                self.set_desktop(Desktop {
                    step: if finished || a == "first" {
                        0
                    } else if forward {
                        n + 1
                    } else {
                        n.saturating_sub(1)
                    },
                    completed: finished || self.desktop.completed,
                    ..self.desktop
                });
                if finished && self.desktop.step == 0 {
                    self.page = Page::Overview
                }
                if !matches!(self.notice, Some(Notice::Failed(_))) {
                    self.refresh()
                }
            }
            "orcaUrl" | "studioUrl" | "connectUrl" => {
                let url = match a {
                    "orcaUrl" => view::ORCA_URL,
                    "studioUrl" => view::STUDIO_URL,
                    _ => view::CONNECT_URL,
                };
                if tray::visit(url).is_err() {
                    self.notice = Some(Notice::Failed(Error::Link))
                }
            }
            _ => {
                if let Some((key, value)) = a.split_once(':') {
                    let Ok(i) = value.parse::<usize>() else {
                        return;
                    };
                    match key {
                        "theme" => {
                            if let Some(v) = theme::Appearance::ALL.get(i) {
                                self.prefs.appearance = *v
                            }
                        }
                        "slots" if i <= settings::MAX_SLOTS as usize => {
                            self.prefs.virtual_slots = i as u8
                        }
                        "account" if self.status == Err(Error::Account) => {
                            if let Ok(accounts) = self.paths.accounts() {
                                if let Some(name) = accounts.get(i) {
                                    match self.paths.select_account(name) {
                                        Ok(()) => self.refresh(),
                                        Err(e) => self.notice = Some(Notice::Failed(e)),
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        if self.prefs != old {
            self.save(old)
        }
    }
}
#[cfg(test)]
#[test]
#[ignore = "Requires WebView2"]
fn dashboard_windows() {
    let pages = ["home", "guide", "spool", "gear", "tool", "help", "confirm"];
    let mut cases = Vec::new();
    for cs in [true, false] {
        for p in pages {
            cases.push(json!({"page":p,"cs":cs,"theme":if cs{2}else{1},"desktop":Desktop::default(),"version":VERSION,
     "slots":16,"complete":true,"enabled":true,"helper":true,"accounts":[],"connect":true,"caption":"Install",
     "package":{"version":VERSION,"digest":"test","source":"test.zip"},"confirm":if p=="confirm"{Some("install")}else{None}}))
        }
    }
    web::tests::check(document(), cases)
}
