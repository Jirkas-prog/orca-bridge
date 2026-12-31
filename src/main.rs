#![windows_subsystem = "windows"]
mod agent;
mod ams;
mod connect;
mod job;
mod storage;
mod view;

use ams::Slot;
use connect::Phase;
use eframe::egui::{self, ColorImage, Context, TextureHandle, TextureOptions};
use job::{Job, Problem};
mod settings;
mod theme;
use settings::{home, Language, Settings};
use std::{
    env,
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant, SystemTime},
};

type Source = (PathBuf, (u64, SystemTime));
struct Bridge {
    prefs: Settings,
    settings: bool,
    manager_error: bool,
    job: Option<Job>,
    preview: Option<TextureHandle>,
    icon: TextureHandle,
    bank: u8,
    selected: Option<Slot>,
    message: Option<Phase>,
    source: Option<Source>,
    follow: bool,
    loading: Option<Receiver<Result<Job, Problem>>>,
    transfer: Option<Receiver<Phase>>,
    scan: Instant,
}
fn picture(data: &[u8]) -> Option<ColorImage> {
    let reader =
        image::ImageReader::with_format(std::io::Cursor::new(data), image::ImageFormat::Png);
    let (w, h) = reader.into_dimensions().ok()?;
    if w == 0 || h == 0 || w > 2048 || h > 2048 {
        return None;
    }
    let rgba = image::load_from_memory_with_format(data, image::ImageFormat::Png)
        .ok()?
        .into_rgba8();
    Some(ColorImage::from_rgba_unmultiplied(
        [w as usize, h as usize],
        rgba.as_raw(),
    ))
}
impl Bridge {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::configure(&cc.egui_ctx);
        let prefs = Settings::read(&home().join("settings.json"));
        let icon = cc.egui_ctx.load_texture(
            "logo",
            picture(include_bytes!("../build/app.png")).unwrap(),
            TextureOptions::LINEAR,
        );
        let mut app = Self {
            follow: prefs.follow,
            prefs,
            settings: false,
            manager_error: false,
            job: None,
            preview: None,
            icon,
            bank: 0,
            selected: None,
            message: None,
            source: None,
            loading: None,
            transfer: None,
            scan: Instant::now(),
        };
        let arg = env::args_os().nth(1).map(PathBuf::from);
        if let Some(p) = arg {
            app.open(p, false)
        } else {
            app.latest(false)
        }
        app
    }
    fn save(&mut self) {
        if self.prefs.write(&home().join("settings.json")).is_err() {
            self.fail(Problem::Save)
        }
    }
    fn fail(&mut self, e: Problem) {
        self.message = Some(Phase::Failed(e))
    }
    fn busy(&self) -> bool {
        self.transfer.is_some() || self.loading.is_some()
    }
    fn open(&mut self, path: PathBuf, follow: bool) {
        if self.transfer.is_some() {
            return;
        }
        self.job = None;
        self.selected = None;
        self.preview = None;
        self.message = None;
        self.follow = follow && self.prefs.follow;
        self.source = job::stamp(&path).map(|s| (path.clone(), s));
        let (tx, rx) = mpsc::channel();
        self.loading = Some(rx);
        thread::spawn(move || {
            let _ = tx.send(job::load(&path));
        });
    }
    fn latest(&mut self, explicit: bool) {
        if self.busy() {
            return;
        }
        self.scan = Instant::now();
        if let Some(file) = job::recent(self.prefs.folder.as_deref()) {
            let info = job::stamp(&file);
            if explicit
                || !self
                    .source
                    .as_ref()
                    .is_some_and(|(path, s)| path == &file && info == Some(*s))
            {
                if !explicit
                    && info.is_some_and(|(_, t)| {
                        t.elapsed().unwrap_or_default() < Duration::from_secs(2)
                    })
                {
                    return;
                }
                self.open(file, true)
            }
        } else if explicit {
            self.job = None;
            self.preview = None;
            self.source = None;
            self.selected = None;
            self.follow = self.prefs.follow;
            self.fail(Problem::Missing)
        }
    }
    fn choose(&mut self) {
        if self.busy() {
            return;
        }
        let mut dialog = rfd::FileDialog::new()
            .set_title(self.prefs.language.t(
                "Nařezaná deska z OrcaSliceru",
                "Sliced plate from OrcaSlicer",
            ))
            .add_filter("G-code 3MF", &["3mf"]);
        if let Some(p) = &self.prefs.folder {
            dialog = dialog.set_directory(p)
        }
        if let Some(file) = dialog.pick_file() {
            self.open(file, false)
        }
    }
    fn refresh(&mut self) {
        let latest = Settings::read(&home().join("settings.json"));
        if self.prefs.virtual_slots != latest.virtual_slots {
            self.bank = 0;
            self.selected = None;
            self.message = None;
        }
        if self.prefs != latest {
            self.follow = latest.follow && self.selected.is_none();
            self.prefs = latest;
        }
    }
    fn pick(&mut self, slot: Slot) {
        if self.busy()
            || self.job.is_none()
            || matches!(slot,Slot::Ams(i) if i>=self.prefs.virtual_slots)
        {
            return;
        }
        self.selected = Some(slot);
        self.message = None;
        self.follow = false;
    }
    fn handoff(&mut self) {
        if self.busy() {
            return;
        }
        let (Some(j), Some(slot)) = (&self.job, self.selected) else {
            return;
        };
        let (job, auto) = (j.clone(), self.prefs.automatic);
        let slots = if job.filament_count > 1 {
            Vec::new()
        } else {
            vec![slot]
        };
        let (tx, rx) = mpsc::channel();
        self.transfer = Some(rx);
        self.message = Some(Phase::Opening);
        thread::spawn(move || connect::handoff(job, slots, auto, tx));
    }
    fn update_io(&mut self, ctx: &Context) {
        if ctx.input(|i| {
            i.events
                .iter()
                .any(|e| matches!(e, egui::Event::WindowFocused(true)))
        }) {
            self.refresh();
        }
        if let Some(rx) = &self.loading {
            if let Some(result) = receive(rx, Err(Problem::Read)) {
                self.loading = None;
                match result {
                    Ok(job) => {
                        self.preview = picture(&job.thumbnail)
                            .map(|image| ctx.load_texture("plate", image, TextureOptions::LINEAR));
                        self.job = Some(job);
                    }
                    Err(e) => self.fail(e),
                }
            }
        }
        if let Some(rx) = &self.transfer {
            if let Some(phase) = receive(rx, Phase::Failed(Problem::Auto)) {
                if matches!(phase, Phase::Failed(_) | Phase::Verified | Phase::Manual) {
                    self.transfer = None
                }
                self.message = Some(phase);
            }
        }
        if self.follow && self.scan.elapsed() >= Duration::from_secs(4) && !self.settings {
            self.latest(false)
        }
        if self.transfer.is_none() {
            if let Some(path) =
                ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
            {
                self.settings = false;
                self.open(path, false)
            }
        }
    }
}
fn receive<T>(rx: &Receiver<T>, fallback: T) -> Option<T> {
    match rx.try_recv() {
        Ok(v) => Some(v),
        Err(mpsc::TryRecvError::Disconnected) => Some(fallback),
        Err(mpsc::TryRecvError::Empty) => None,
    }
}
impl eframe::App for Bridge {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.update_io(ctx);
        self.draw(ctx);
        // A button in draw() may have started a transfer or changed watch mode.
        if self.busy() {
            ctx.request_repaint_after(Duration::from_millis(110));
        } else if self.follow && !self.settings {
            ctx.request_repaint_after(Duration::from_secs(4).saturating_sub(self.scan.elapsed()));
        }
    }
}
fn main() -> eframe::Result {
    if env::args_os().nth(1).is_some_and(|s| s == "--orca") {
        std::process::exit(agent::serve());
    }
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../build/app.png")).unwrap();
    let opt = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("OrcaBridge")
            .with_resizable(true)
            .with_maximize_button(true)
            .with_inner_size([960., 690.])
            .with_min_inner_size([620., 440.])
            .with_icon(icon),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "OrcaBridge",
        opt,
        Box::new(|cc| Ok(Box::new(Bridge::new(cc)))),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_round_trip() {
        let path =
            std::path::Path::new("tmp").join(format!("language-test-{}.json", std::process::id()));
        Settings::default().write(&path).unwrap();
        assert!(Settings::read(&path).language == Language::Cs);
        let s = Settings {
            language: Language::En,
            appearance: theme::Appearance::Dark,
            folder: Some("Zkouška".into()),
            automatic: false,
            virtual_slots: 9,
            follow: true,
        };
        s.write(&path).unwrap();
        let t = Settings::read(&path);
        assert!(t == s);
        std::fs::write(&path, br#"{"automatic":false}"#).unwrap();
        assert_eq!(Settings::read(&path).virtual_slots, 4);
        std::fs::write(&path, br#"{"virtual_slots":23}"#).unwrap();
        assert_eq!(Settings::read(&path).virtual_slots, 16);
        std::fs::remove_file(path).unwrap()
    }
    #[test]
    fn oversized_or_missing_thumbnail() {
        assert!(picture(&[]).is_none())
    }
}
