#![windows_subsystem = "windows"]
mod dashboard;
mod install;
mod package;
#[path = "../settings.rs"]
mod settings;
#[path = "../storage.rs"]
mod storage;
#[path = "../theme.rs"]
mod theme;
mod tray;
mod view;
#[path = "../web.rs"]
mod web;
use serde::{Deserialize, Serialize};
use tray::Event;

use eframe::egui::{self, Context, TextureHandle};
use install::{Action, Error, Paths, Status};
use package::Package;
use settings::{home, Language, Settings};
use std::{
    env,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const ICON: &[u8] = include_bytes!("../../build/app.png");
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(PartialEq, Copy, Clone)]
enum Page {
    Guide,
    Overview,
    Preferences,
    Maintenance,
}
#[derive(Clone, Copy)]
enum Notice {
    Saved,
    Refresh,
    Done(Action),
    Failed(Error),
}

#[derive(Copy, Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
struct Desktop {
    tray: bool,
    completed: bool,
    step: u8,
}

impl Desktop {
    fn read(paths: &Paths) -> Self {
        let mut d: Self = storage::load(&paths.home.join("manager.json"), |_| true)
            .ok()
            .flatten()
            .unwrap_or_default();
        d.step = d.step.min(5);
        d
    }
    fn save(self, paths: &Paths) -> Result<(), Error> {
        storage::save(&paths.home.join("manager.json"), &self)?;
        Ok(())
    }
}

struct Manager {
    surface: dashboard::Surface,
    desktop: Desktop,
    connect: bool,
    login: bool,
    exit: bool,
    paths: Paths,
    icon: TextureHandle,
    prefs: Settings,
    status: Result<Status, Error>,
    busy: Result<bool, Error>,
    package: Option<Package>,
    page: Page,
    confirm: Option<Action>,
    notice: Option<Notice>,
    poll: Instant,
}

impl Manager {
    fn new(ctx: &Context, paths: Paths) -> Self {
        theme::configure(ctx);
        let img = image::load_from_memory(ICON).unwrap().to_rgba8();
        let pixels = egui::ColorImage::from_rgba_unmultiplied(
            [img.width() as usize, img.height() as usize],
            img.as_raw(),
        );
        let icon = ctx.load_texture("OrcaBridge", pixels, Default::default());
        let prefs = Settings::read(&paths.home.join("settings.json"));
        let status = paths.inspect();
        let desktop = Desktop::read(&paths);
        let mut manager = Self {
            surface: Default::default(),
            desktop,
            connect: settings::connect_exe().is_some(),
            login: tray::startup(),
            exit: false,
            paths,
            icon,
            prefs,
            status,
            busy: install::running(),
            package: None,
            page: if desktop.completed {
                Page::Overview
            } else {
                Page::Guide
            },
            confirm: None,
            notice: None,
            poll: Instant::now(),
        };
        let bundled = env::current_exe()
            .ok()
            .map(|p| p.with_file_name("OrcaBridge-plugin.zip"));
        if let Some(path) = bundled.filter(|p| p.is_file()) {
            manager.load(&path);
        }
        let cache = manager.paths.cache();
        if cache.is_file() && manager.package.is_none() {
            manager.load(&cache);
        }
        manager
    }

    fn set_desktop(&mut self, next: Desktop) {
        if next.save(&self.paths).is_err() {
            self.notice = Some(Notice::Failed(Error::Save));
            return;
        }
        if next.tray != self.desktop.tray {
            tray::show(next.tray)
        }
        self.desktop = next;
        self.notice = Some(Notice::Saved);
    }

    fn set_login(&mut self, on: bool) {
        self.notice = Some(match tray::set_login(on) {
            Ok(()) => Notice::Saved,
            Err(e) => Notice::Failed(e),
        });
        self.login = tray::startup();
    }

    fn event(&mut self, event: Event) {
        if event == Event::Quit {
            self.exit = true;
            return;
        }
        if event == Event::Login {
            self.set_login(!tray::startup());
            return;
        }
        self.confirm = None;
        self.surface.section = None;
        self.refresh();
        self.notice = None;
        match event {
            Event::Guide => self.page = Page::Guide,
            Event::Options => self.page = Page::Preferences,
            Event::HideIcon => {
                self.page = Page::Preferences;
                self.set_desktop(Desktop {
                    tray: false,
                    ..self.desktop
                });
            }
            Event::Toggle(on) => {
                self.page = Page::Overview;
                self.preview(Action::Enable(on));
            }
            _ => {}
        }
    }

    fn refresh(&mut self) {
        self.connect = settings::connect_exe().is_some();
        self.login = tray::startup();
        self.status = self.paths.inspect();
        self.prefs = Settings::read(&self.paths.home.join("settings.json"));
        self.busy = install::running();
        self.notice = Some(Notice::Refresh);
    }

    fn load(&mut self, path: &Path) {
        self.package = None;
        match Package::load(path) {
            Ok(p)
                if self
                    .status
                    .as_ref()
                    .is_ok_and(|s| s.version.as_ref().is_some_and(|v| v > &p.version)) =>
            {
                self.notice = Some(Notice::Failed(Error::Older))
            }
            Ok(p) => {
                self.package = Some(p);
                self.notice = None;
            }
            Err(e) => self.notice = Some(Notice::Failed(e)),
        }
    }

    fn choose(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title(
                self.prefs
                    .language
                    .t("Vyber balíček OrcaBridge", "Choose an OrcaBridge package"),
            )
            .add_filter("OrcaBridge", &["zip"])
            .pick_file()
        {
            self.load(&path);
            if self.package.is_some() && self.status.is_ok() {
                self.preview(Action::Apply)
            }
        }
    }

    fn preview(&mut self, action: Action) {
        self.busy = install::running();
        self.notice = None;
        self.confirm = Some(action);
    }

    fn apply(&mut self, action: Action) {
        let res = self
            .status
            .as_ref()
            .map_err(|e| *e)
            .and_then(|status| self.paths.execute(action, self.package.as_ref(), status));
        self.refresh();
        self.confirm = None;
        self.notice = Some(match res {
            Ok(()) => {
                if self.page != Page::Guide {
                    self.page = Page::Overview;
                }
                Notice::Done(action)
            }
            Err(e) => Notice::Failed(e),
        });
    }

    fn save(&mut self, previous: Settings) {
        let file = self.paths.home.join("settings.json");
        let current = Settings::read(&file);
        if current != previous {
            self.prefs = current;
            self.notice = Some(Notice::Failed(Error::Changed));
        } else if self.prefs.write(&file).is_err() {
            self.prefs = previous;
            self.notice = Some(Notice::Failed(Error::Save));
        } else {
            self.notice = Some(Notice::Saved);
        }
    }
    fn open_folder(&mut self, folder: PathBuf) {
        let explorer = env::var_os("WINDIR")
            .map(PathBuf::from)
            .unwrap_or_default()
            .join("explorer.exe");
        if !folder.is_dir()
            || std::process::Command::new(explorer)
                .arg(folder)
                .spawn()
                .is_err()
        {
            self.notice = Some(Notice::Failed(Error::Folder))
        }
    }
}

impl eframe::App for Manager {
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        while let Some(event) = tray::pop() {
            self.event(event);
            if self.exit {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            if event != Event::Login || matches!(self.notice, Some(Notice::Failed(_))) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }
        // Tray messages wake egui directly. Do not enumerate processes or verify
        // the installation while another window is in use.
        let interested = ctx.input(|i| i.focused && i.viewport().minimized != Some(true))
            && (self.page != Page::Preferences || self.confirm.is_some());
        let period = Duration::from_secs(2);
        if interested && self.poll.elapsed() >= period {
            self.poll = Instant::now();
            let busy = install::running();
            self.login = tray::startup();
            if self.page == Page::Guide {
                self.connect = settings::connect_exe().is_some();
            }
            if (self.busy != busy || self.page == Page::Guide)
                && busy == Ok(false)
                && self.confirm.is_none()
            {
                self.status = self.paths.inspect();
            }
            self.busy = busy;
        }
        if interested {
            ctx.request_repaint_after(period.saturating_sub(self.poll.elapsed()));
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.confirm = None;
        }
        if self.confirm.is_none() && ctx.input(|i| i.key_pressed(egui::Key::F5)) {
            self.refresh()
        }
        if !self.surface(ctx, frame) {
            self.draw(ctx)
        }
    }
}

fn window(paths: Paths, event: Event, exit: std::rc::Rc<std::cell::Cell<bool>>) -> eframe::Result {
    let _sta = web::Apartment::enter();
    let icon = eframe::icon_data::from_png_bytes(ICON).unwrap();
    let opt = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon)
            .with_title("OrcaBridge")
            .with_resizable(true)
            .with_maximize_button(true)
            .with_inner_size([960., 690.])
            .with_min_inner_size([585., 410.]),
        centered: true,
        run_and_return: true,
        ..Default::default()
    };
    eframe::run_native(
        "OrcaBridgeManager",
        opt,
        Box::new(move |cc| {
            tray::attach(Some(cc.egui_ctx.clone()));
            let mut app = Manager::new(&cc.egui_ctx, paths);
            if event != Event::Open {
                app.event(event)
            }
            Ok(Box::new(Session(app, exit)))
        }),
    )
}

struct Session(Manager, std::rc::Rc<std::cell::Cell<bool>>);
impl eframe::App for Session {
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        self.0.update(ctx, frame);
        self.1.set(self.0.exit);
    }
}

fn run() -> Result<(), Error> {
    let arg = env::args_os().nth(1).unwrap_or_default();
    if arg == "--startup" && !tray::startup() {
        return Ok(());
    }
    let paths = Paths::detect();
    let removing = arg == "--uninstall";
    let host = tray::Host::start(removing || arg == "--stop", &paths.home)?;
    if removing {
        paths.remove_managed()?;
        return tray::set_login(false);
    }
    let Some(_host) = host else { return Ok(()) };
    let d = Desktop::read(&paths);
    tray::show(d.tray);
    let mut next = (!(arg == "--startup" && d.tray)).then_some(if arg == "--setup" {
        Event::Guide
    } else {
        Event::Open
    });
    loop {
        let event = next.take().unwrap_or_else(tray::wait);
        if event == Event::Quit {
            break;
        }
        if event == Event::Login {
            tray::set_login(!tray::startup())?;
            continue;
        }
        let exit = std::rc::Rc::new(std::cell::Cell::new(false));
        let result = window(paths.clone(), event, exit.clone());
        tray::attach(None);
        result.map_err(|_| Error::Tray)?;
        if exit.get() || !Desktop::read(&paths).tray {
            break;
        }
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    if let Err(e) = run() {
        let lang = Settings::read(&home().join("settings.json")).language;
        if !env::args_os().any(|a| a == "--stop" || a == "--uninstall") {
            rfd::MessageDialog::new()
                .set_title("OrcaBridge")
                .set_description(e.message(lang))
                .show();
        }
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
