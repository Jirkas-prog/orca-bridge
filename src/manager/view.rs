use super::{
    theme::*, tray, Action, Desktop, Error, Language, Manager, Notice, Page, Status, VERSION,
};
use eframe::egui::*;

pub(super) const ORCA_URL: &str = "https://github.com/OrcaSlicer/OrcaSlicer/releases/tag/v2.5.5";
pub(super) const CONNECT_URL: &str = "https://wiki.bambulab.com/en/software/bambu-connect#download";
pub(super) const STUDIO_URL: &str = "https://bambulab.com/en/download/studio";

fn steps(ui: &mut Ui, lines: &[&str]) {
    let colors = palette(ui.ctx());
    for (n, text) in lines.iter().enumerate() {
        if n > 0 {
            line(ui);
        }
        ui.horizontal_top(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(25., 25.), Sense::hover());
            ui.painter().circle_filled(r.center(), 12., colors.green);
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                (n + 1).to_string(),
                font(14., true),
                colors.on_green,
            );
            ui.add(Label::new(txt(*text, 15., colors.label, false)).wrap());
        });
    }
}
fn txt(s: impl Into<String>, size: f32, color: Color32, bold: bool) -> RichText {
    RichText::new(s).font(font(size, bold)).color(color)
}
fn title(ui: &mut Ui, s: &str) {
    let colors = palette(ui.ctx());
    ui.label(txt(s, 18., colors.label, true));
}
fn note(ui: &mut Ui, s: impl Into<String>) {
    let colors = palette(ui.ctx());
    ui.label(txt(s, 14., colors.muted, false));
}
fn card(ui: &mut Ui, f: impl FnOnce(&mut Ui)) {
    let colors = palette(ui.ctx());
    Frame::NONE
        .fill(colors.card)
        .stroke(Stroke::new(1_f32, colors.edge))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(19, 15))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(10., 6.);
            f(ui)
        });
}
fn button(ui: &mut Ui, s: &str, active: bool, primary: bool) -> bool {
    let colors = palette(ui.ctx());
    let (fg, bg, outline) = if !active {
        (colors.muted, colors.hover, colors.edge)
    } else if primary {
        (Color32::WHITE, colors.action, colors.outline)
    } else {
        (colors.label, colors.hover, colors.edge)
    };
    let b = Button::new(txt(s, 14., fg, true))
        .fill(bg)
        .stroke(Stroke::new(1_f32, outline))
        .corner_radius(8)
        .min_size(vec2(82., 36.));
    readable_button(ui, b, active)
}
// egui's default disabled fade can make small labels unreadable.
fn readable_button(ui: &mut Ui, b: Button<'_>, active: bool) -> bool {
    let colors = palette(ui.ctx());
    if !active {
        ui.add(b.fill(colors.bg).sense(Sense::hover()));
        return false;
    }
    let response = ui.add(b).on_hover_cursor(CursorIcon::PointingHand);
    if response.hovered() || response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(2.),
            9,
            Stroke::new(1.5_f32, colors.outline),
            StrokeKind::Outside,
        );
    }
    response.clicked()
}
fn line(ui: &mut Ui) {
    let colors = palette(ui.ctx());
    ui.add_space(4.);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.), Sense::hover());
    ui.painter().rect_filled(rect, 0, colors.edge);
    ui.add_space(4.);
}
fn switch(ui: &mut Ui, l: Language, on: &mut bool) {
    let label = if *on {
        l.t("Zapnuto", "On")
    } else {
        l.t("Vypnuto", "Off")
    };
    if button(ui, label, true, *on) {
        *on = !*on
    }
}
fn row(ui: &mut Ui, name: &str, desc: &str, space: f32, control: impl FnOnce(&mut Ui)) {
    let colors = palette(ui.ctx());
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_width((ui.available_width() - space).max(125.));
            ui.label(txt(name, 16., colors.label, true));
            note(ui, desc);
        });
        ui.with_layout(Layout::right_to_left(Align::Center), control);
    });
}

impl Error {
    pub(super) fn message(self, l: Language) -> &'static str {
        match self {
            Error::Startup=>l.t("Nelze změnit spouštění s Windows.","Could not change startup with Windows."),
            Error::Link=>l.t("Odkaz se nepodařilo otevřít. Adresa je v návodu.","Could not open the link. See the user guide for its address."),
            Error::Tray=>l.t("Okno správce se nepodařilo otevřít.","Could not open the manager window."),
            Error::Package => l.t(
                "ZIP není platný balíček OrcaBridge nebo nesouhlasí kontrolní součet.",
                "Invalid OrcaBridge ZIP or mismatched checksum.",
            ),
            Error::Older => l.t(
                "Balíček je starší než instalace. Vyber novější ZIP.",
                "This package is older than the installed plugin. Choose a newer ZIP.",
            ),
            Error::Conflict => l.t(
                "Soubor byl upraven nebo nepatří OrcaBridge. Zkontroluj instalaci.",
                "Modified or unrecognized file. Check the installation.",
            ),
            Error::Account => l.t(
                "Nelze určit účet Orcy. Zkontroluj profily ve 3. kroku průvodce.",
                "Check the Orca account folders in step 3 of Setup.",
            ),
            Error::Orca => l.t(
                "Chybí nastavení Orcy. Nejdřív spusť OrcaSlicer.",
                "Orca settings not found. Open OrcaSlicer first.",
            ),
            Error::Busy => l.t(
                "Pro změnu instalace zavři OrcaSlicer a samostatný OrcaBridge. Správce nech otevřený.",
                "To change the installation, close OrcaSlicer and standalone OrcaBridge. Keep the manager open.",
            ),
            Error::Check => l.t(
                "Nelze ověřit, zda Orca běží. Zkus to znovu.",
                "Unable to check whether Orca is running. Try again.",
            ),
            Error::Files => l.t(
                "Operace se nezdařila. Zkontroluj soubory a práva k zápisu.",
                "Operation failed. Check the files and write permissions.",
            ),
            Error::Rollback => l.t(
                "Obnova se nezdařila. Před spuštěním Orcy zkontroluj zálohy.",
                "Recovery failed. Check your backups before opening Orca.",
            ),
            Error::Changed => l.t(
                "Nastavení se mezitím změnilo. Zkontroluj je znovu.",
                "Settings changed in the meantime. Review them again.",
            ),
            Error::Save => l.t(
                "Nastavení se nepodařilo uložit.",
                "Could not save your settings.",
            ),
            Error::Folder => l.t("Složku nelze otevřít.", "Could not open the folder."),
        }
    }
}

impl Manager {
    pub(super) fn info(&self, colors: Palette) -> (Color32, &'static str) {
        let l = self.prefs.language;
        match self.notice {
            Some(Notice::Failed(e)) => (colors.red, e.message(l)),
            Some(Notice::Saved) => (
                colors.green,
                l.t(
                    "Nastavení uloženo. Použije se při příštím předání.",
                    "Settings saved. They apply to the next handoff.",
                ),
            ),
            Some(Notice::Refresh) => (
                colors.green,
                l.t(
                    "Stav instalace byl znovu načten.",
                    "Installation status refreshed.",
                ),
            ),
            Some(Notice::Done(Action::Remove)) => (
                colors.green,
                l.t(
                    "Doplněk byl odebrán. Správce i nastavení zůstaly.",
                    "Plugin removed. The manager and settings were kept.",
                ),
            ),
            Some(Notice::Done(_)) => (
                colors.green,
                l.t(
                    "Hotovo. Změny se projeví při příštím spuštění Orcy.",
                    "Done. Changes apply the next time Orca starts.",
                ),
            ),
            None if self.page == Page::Guide && self.confirm.is_none() => (
                colors.muted,
                l.t(
                    "Kontrola je místní. Odeslání tisku vždy potvrzuješ v Bambu Connectu.",
                    "Checks run locally. You always confirm the print in Bambu Connect.",
                ),
            ),
            None if self.page != Page::Preferences || self.confirm.is_some() => match self.busy {
                Err(e) => (colors.red, e.message(l)),
                Ok(true) => (colors.amber, Error::Busy.message(l)),
                Ok(false) => (
                    colors.muted,
                    l.t(
                        "Před změnou instalace se automaticky vytvoří záloha.",
                        "Installation changes are backed up automatically.",
                    ),
                ),
            },
            _ => (
                colors.muted,
                l.t(
                    "Změny se ukládají automaticky.",
                    "Changes are saved automatically.",
                ),
            ),
        }
    }

    pub(super) fn draw(&mut self, ctx: &Context) {
        self.prefs.appearance.apply(ctx);
        let colors = palette(ctx);
        let l = self.prefs.language;
        TopBottomPanel::top("bar")
            .frame(
                Frame::NONE
                    .fill(colors.header)
                    .inner_margin(Margin::symmetric(24, 14)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add(Image::new(&self.icon).fit_to_exact_size(vec2(38., 38.)));
                    ui.add_space(2.);
                    ui.label(txt("OrcaBridge", 21., Color32::WHITE, true));
                    ui.add_space(6.);
                    ui.label(txt(
                        l.t("Správa doplňku", "Plugin manager"),
                        15.,
                        ON_HEADER,
                        false,
                    ));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(txt(format!("v{VERSION}"), 14., ON_HEADER, false));
                    });
                });
            });
        TopBottomPanel::bottom("notice")
            .frame(
                Frame::NONE
                    .fill(colors.card)
                    .inner_margin(Margin::symmetric(24, 12)),
            )
            .show(ctx, |ui| {
                let (color, text) = self.info(colors);
                ui.label(txt(text, 14., color, false));
            });
        CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(colors.bg)
                    .inner_margin(Margin::symmetric(24, 12)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().button_padding = vec2(13., 6.);
                ui.spacing_mut().item_spacing = vec2(10., 12.);
                if let Some(action) = self.confirm {
                    ScrollArea::vertical()
                        .id_salt("confirm")
                        .auto_shrink([false, false])
                        .show(ui, |ui| self.review(ui, action));
                    return;
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().button_padding.x = 7.;
                    for (page, name) in [
                        (Page::Guide, l.t("Průvodce", "Setup")),
                        (Page::Overview, l.t("Přehled", "Overview")),
                        (Page::Preferences, l.t("Nastavení", "Settings")),
                        (Page::Maintenance, l.t("Údržba", "Maintenance")),
                    ] {
                        let selected = self.page == page;
                        let response = ui
                            .add(
                                Button::new(txt(
                                    name,
                                    16.,
                                    if selected { colors.green } else { colors.muted },
                                    true,
                                ))
                                .frame(false)
                                .min_size(vec2(75., 38.)),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand);
                        if selected {
                            ui.painter().hline(
                                response.rect.x_range(),
                                response.rect.bottom(),
                                Stroke::new(2_f32, colors.green),
                            );
                        }
                        if response.clicked() {
                            self.page = page;
                            self.notice = None;
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if button(ui, l.t("Obnovit", "Refresh"), true, false) {
                            self.refresh()
                        }
                    });
                });
                ScrollArea::vertical()
                    .id_salt(("page", self.page as u8))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        match self.page {
                            Page::Guide => self.guide(ui),
                            Page::Overview => self.overview(ui),
                            Page::Preferences => self.preferences(ui),
                            Page::Maintenance => self.maintenance(ui),
                        }
                        ui.add_space(6.);
                    });
            });
    }

    fn guide(&mut self, ui: &mut Ui) {
        let colors = palette(ui.ctx());
        let l = self.prefs.language;
        let step = self.desktop.step;
        let status = self.status.clone().unwrap_or_default();
        let has_config = self.paths.orca.join("OrcaSlicer.conf").is_file();
        let installed = status.complete() && status.enabled;
        let titles = [
            l.t(
                "Propoj OrcaSlicer s Bambu Connectem",
                "Link OrcaSlicer to Bambu Connect",
            ),
            l.t("Připrav potřebné aplikace", "Get the required apps"),
            l.t(
                "Nastav profil tiskárny v Orce",
                "Set up your printer profile in Orca",
            ),
            l.t("Přidej doplněk do Orcy", "Add the plugin to Orca"),
            l.t(
                "Povol doplněk a nastav cívky",
                "Approve the plugin and choose your spools",
            ),
            l.t("Zkontroluj první desku", "Review your first plate"),
        ];
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(txt(
                    format!("{} {} / 6", l.t("KROK", "STEP"), step + 1),
                    13.,
                    colors.green,
                    true,
                ));
                ui.add_space(8.);
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 5.), Sense::hover());
                let w = (r.width() - 25.) / 6.;
                for i in 0..6 {
                    let start = r.left_top() + vec2((w + 5.) * i as f32, 0.);
                    ui.painter().rect_filled(
                        Rect::from_min_size(start, vec2(w, 5.)),
                        2,
                        if i <= step { colors.green } else { colors.edge },
                    );
                }
            });
            ui.add_space(4.);
            ui.label(txt(titles[step as usize], 21., colors.label, true));
            match step {
                0 => {
                    note(ui,l.t("Průvodce předpokládá Bambu Lab P1S s tryskou 0,4 mm. Připraví místní přenos jedné naslicované desky a volbu virtuálních pozic AMS.",
                    "This guide is for a Bambu Lab P1S with a 0.4 mm nozzle. Set up a local handoff for one sliced plate and map virtual AMS slots."));
                    line(ui);
                    row(
                        ui,
                        l.t("Jazyk", "Language"),
                        "Čeština  /  English",
                        218.,
                        |ui| {
                            for (choice, name) in
                                [(Language::En, "English"), (Language::Cs, "Čeština")]
                            {
                                if button(ui, name, true, l == choice) && choice != l {
                                    let prev = self.prefs.clone();
                                    self.prefs.language = choice;
                                    self.save(prev);
                                }
                            }
                        },
                    );
                    line(ui);
                    self.desktop_controls(ui);
                }
                1 => {
                    note(ui,l.t("Odkazy otevřou stránky autorů. Nainstaluj potřebné aplikace pro Windows x64 a klikni na Obnovit.",
                        "Links open the publishers’ websites. Install the required Windows x64 apps, then choose Refresh."));
                    for (name, desc, url, found) in [
                        (
                            "OrcaSlicer 2.5.5",
                            if has_config {
                                l.t(
                                    "Místní nastavení nalezeno. Ověř verzi v Nápovědě.",
                                    "Local settings found. Check the version in Help.",
                                )
                            } else {
                                l.t("Stáhni Windows installer (x64) nebo otevři již nainstalovanou Orcu.","Use Windows installer (x64) or open your existing Orca installation.")
                            },
                            ORCA_URL,
                            has_config,
                        ),
                        (
                            "Bambu Connect",
                            if self.connect {
                                l.t(
                                    "Nalezeno. Přihlas se a ověř výběr tiskárny.",
                                    "Found. Sign in and check the printer selection.",
                                )
                            } else {
                                l.t("Chybí. V části Download vyber Windows a použij výchozí složku.","Missing. Under Download choose Windows and use the default folder.")
                            },
                            CONNECT_URL,
                            self.connect,
                        ),
                        (
                            "Bambu Studio",
                            l.t(
                                "Volitelný slicer od Bambu Lab. Pro přenos potřebuješ Connect.",
                                "Optional slicer from Bambu Lab. This handoff needs Connect.",
                            ),
                            STUDIO_URL,
                            false,
                        ),
                    ] {
                        line(ui);
                        row(ui, name, desc, 148., |ui| {
                            if button(
                                ui,
                                if found || url == STUDIO_URL {
                                    l.t("Web výrobce", "Website")
                                } else {
                                    l.t("Stáhnout", "Download")
                                },
                                true,
                                !found && url != STUDIO_URL,
                            ) && tray::visit(url).is_err()
                            {
                                self.notice = Some(Notice::Failed(Error::Link))
                            }
                        });
                    }
                    if !self.connect || !has_config {
                        line(ui);
                        note(ui,l.t("Při prvním spuštění Orcy dokonči průvodce s profilem Bambu Lab P1S 0.4. Pokud právě tiskneš, počkej s ukončením aplikací.",
                                    "Finish Orca’s first run with the Bambu Lab P1S 0.4 preset. If printing, wait before closing any apps."));
                    }
                }
                2 => {
                    steps(ui,&[
                        l.t("V Orce otevři správu tiskáren a přidej Bambu Lab P1S s tryskou 0,4 mm. Původní profil si ponech.",
                            "In Orca’s printer list, add Bambu Lab P1S with the 0.4 mm nozzle. Keep the original profile."),
                        l.t("Přepni na správný účet a ulož nastavení. Po dokončení tisku zavři Orcu a samostatný přenos OrcaBridge.",
                            "Select the correct account and save. After printing finishes, close Orca and the standalone OrcaBridge helper."),
                        l.t("Nech správce otevřeného. Klikni na Obnovit pro kontrolu umístění předvolby.",
                            "Leave this manager open. Choose Refresh to check the preset location.")
                    ]);
                    line(ui);
                    if self.status == Err(Error::Account) {
                        if let Ok(choices) = self.paths.accounts() {
                            if choices.len() > 1 {
                                note(ui,l.t("Vyber místní účet Orcy pro nový profil. Pokud profil existuje vícekrát, nejdřív zkontroluj kopie.",
                                    "Choose a local Orca account for the new preset. If multiple copies already exist, review them first."));
                                ui.horizontal_wrapped(|ui| {
                                    for name in choices {
                                        if button(ui, &name, true, false) {
                                            match self.paths.select_account(&name) {
                                                Ok(()) => self.refresh(),
                                                Err(e) => self.notice = Some(Notice::Failed(e)),
                                            }
                                        }
                                    }
                                });
                            }
                        }
                    }
                    match self.status {
                        Err(e) => {
                            ui.label(txt(e.message(l), 14., colors.amber, true));
                        }
                        _ => {
                            ui.label(txt(
                                l.t("Umístění profilu nalezeno", "Preset location found"),
                                15.,
                                colors.green,
                                true,
                            ));
                        }
                    }
                    note(
                        ui,
                        l.t(
                            "Správce ověřuje složku. Model a trysku zkontroluj v Orce.",
                            "The check covers the folder. Verify the model and nozzle in Orca.",
                        ),
                    );
                }
                3 => {
                    let current = status
                        .version
                        .as_ref()
                        .map(ToString::to_string)
                        .unwrap_or_else(|| "–".into());
                    note(
                        ui,
                        format!("{}   {current}", l.t("Verze v Orce", "Installed plugin")),
                    );
                    if let Some(p) = &self.package {
                        line(ui);
                        row(
                            ui,
                            &format!("OrcaBridge {}", p.version),
                            l.t(
                                "Obsahuje doplněk, přenos a profil P1S.",
                                "Includes the adapter, helper and P1S preset.",
                            ),
                            154.,
                            |ui| {
                                if button(
                                    ui,
                                    self.caption(),
                                    self.busy == Ok(false) && self.status.is_ok(),
                                    true,
                                ) {
                                    self.preview(Action::Apply)
                                }
                            },
                        );
                    } else if button(ui, l.t("Vybrat ZIP…", "Choose ZIP…"), true, true) {
                        self.choose()
                    }
                    if let Err(e) = self.status {
                        note(ui, e.message(l))
                    }
                    if self.busy != Ok(false) {
                        ui.label(txt(l.t("Změny jsou zamčené. Až tisk skončí, zavři Orcu a přenosovou aplikaci.","Changes are locked. After printing finishes, close Orca and the standalone helper."),14.,colors.amber,true));
                    }
                    if status.complete() {
                        line(ui);
                        if !status.enabled
                            && button(
                                ui,
                                l.t("Povolit doplněk", "Enable plugin"),
                                self.busy == Ok(false),
                                true,
                            )
                        {
                            self.preview(Action::Enable(true));
                        } else if status.enabled {
                            ui.label(txt(
                                l.t(
                                    "Doplněk je nainstalovaný a povolený.",
                                    "Plugin installed and enabled.",
                                ),
                                15.,
                                colors.green,
                                true,
                            ));
                        }
                    }
                    note(ui,l.t("Změny nejprve zkontroluješ a potvrdíš. Před zápisem se vytvoří záloha.","Review and confirm the changes. A backup is made before writing."));
                }
                4 => {
                    steps(ui,&[
                        l.t("Spusť Orcu. V nabídce vedle Soubor otevři Pluginy a zaškrtni OrcaBridge.",
                            "Start Orca. Open the menu beside File, choose Plugins and check OrcaBridge."),
                        l.t("Ověř cestu k OrcaBridge.exe --orca. Povol jen očekávaný proces, vlákno a komunikaci přes standardní vstup a výstup.",
                            "Check the path to OrcaBridge.exe --orca. Approve only the expected process, worker thread and standard input/output pipes."),
                        l.t("Vyber OrcaBridge P1S 0.4. V konfiguraci doplňku zvol počet pozic AMS (0–16). Ext je externí cívka.",
                            "Select OrcaBridge P1S 0.4. In plugin Config select the AMS slot count (0–16). Ext means external spool.")
                    ]);
                    line(ui);
                    note(ui,l.t("Změny v Orce mají přednost před nastavením správce. Po změně pozic znovu připoj virtuální profil.",
                        "Orca overrides the manager defaults. Reconnect the virtual profile after changing slots."));
                }
                _ => {
                    steps(ui,&[
                        l.t("Po dokončení běžícího tisku naslicuj jednu desku a v nabídce tisku vyber Tisk desky.",
                            "Once any active print has finished, slice one plate and choose Print plate from the print menu."),
                        l.t("Vyber virtuální pozici nebo Ext. Otazníky označují neurčený materiál. Předáním otevřeš úlohu v Connectu.",
                            "Pick a virtual slot or Ext. Question marks indicate unspecified material. The handoff opens your job in Connect."),
                        l.t("V Connectu ověř soubor, tiskárnu, trysku, podložku a skutečnou cívku. Pro zkoušku skonči před Send.",
                            "Check the file, printer, nozzle, bed and physical spool in Connect. For a dry run, stop before Send.")
                    ]);
                    line(ui);
                    note(
                        ui,
                        l.t(
                            "Dokončení průvodce nic neodesílá. K průvodci se můžeš kdykoli vrátit.",
                            "Finishing setup sends nothing. You can reopen this guide at any time.",
                        ),
                    );
                }
            }
        });
        let can_continue = match step {
            1 => has_config && self.connect,
            2 => self.status.is_ok(),
            3 => installed,
            4 | 5 => installed && self.connect,
            _ => true,
        };
        ui.horizontal(|ui| {
            if button(ui, l.t("Zpět", "Back"), step > 0, false) {
                self.set_desktop(Desktop {
                    step: step.saturating_sub(1),
                    ..self.desktop
                });
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = if step == 5 {
                    l.t("Dokončit", "Finish")
                } else {
                    l.t("Pokračovat", "Continue")
                };
                if button(ui, label, can_continue, true) {
                    if step == 5 {
                        self.set_desktop(Desktop {
                            step: 0,
                            completed: true,
                            ..self.desktop
                        });
                        if self.desktop.step == 0 {
                            self.page = Page::Overview
                        }
                    } else {
                        self.set_desktop(Desktop {
                            step: step + 1,
                            ..self.desktop
                        });
                        self.refresh();
                    }
                }
            });
        });
        if step >= 4 && !can_continue {
            note(
                ui,
                l.t(
                    "Vrať se k instalaci a ověř doplněk i Bambu Connect.",
                    "Go back to check the plugin and Bambu Connect.",
                ),
            )
        }
    }
    pub(super) fn caption(&self) -> &'static str {
        let l = self.prefs.language;
        match self.status.as_ref() {
            Ok(s) if !s.any() => l.t("Nainstalovat", "Install"),
            Ok(s)
                if self
                    .package
                    .as_ref()
                    .is_some_and(|p| s.version.as_ref().is_some_and(|v| v < &p.version)) =>
            {
                l.t("Aktualizovat", "Update")
            }
            _ => l.t("Opravit", "Repair"),
        }
    }
    fn overview(&mut self, ui: &mut Ui) {
        let colors = palette(ui.ctx());
        let l = self.prefs.language;
        let s = self.status.clone().unwrap_or_default();
        let (color, status) = match &self.status {
            Err(_) => (colors.red, l.t("Stav nelze zjistit", "Status unavailable")),
            Ok(s) if !s.any() => (colors.muted, l.t("Nenainstalováno", "Not installed")),
            Ok(s) if !s.complete() => (
                colors.amber,
                l.t("Neúplná instalace", "Incomplete installation"),
            ),
            Ok(s) if s.enabled => (colors.green, l.t("Povoleno", "Enabled")),
            _ => (colors.amber, l.t("Vypnuto", "Disabled")),
        };
        card(ui, |ui| {
            ui.horizontal(|ui| {
                title(ui, "OrcaBridge");
                if let Some(v) = &s.version {
                    note(ui, format!("v{v}"))
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(txt(status, 15., color, true));
                    let (r, _) = ui.allocate_exact_size(vec2(10., 10.), Sense::hover());
                    ui.painter().circle_filled(r.center(), 4.5, color);
                });
            });
            if let Err(e) = self.status {
                ui.label(txt(e.message(l), 14., colors.red, false));
            } else {
                line(ui);
                ui.horizontal_wrapped(|ui| {
                    for (ok, name) in [
                        (s.state && s.agent, l.t("Doplněk", "Plugin")),
                        (s.helper, l.t("Přenos", "Helper")),
                        (s.preset, "OrcaBridge P1S 0.4"),
                    ] {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(15., 18.), Sense::hover());
                            let p = ui.painter();
                            let c = r.center();
                            if ok {
                                p.add(Shape::line(
                                    vec![c + vec2(-6., 0.), c + vec2(-2., 4.), c + vec2(6., -5.)],
                                    Stroke::new(2_f32, colors.green),
                                ));
                            } else {
                                p.hline(r.x_range(), c.y, Stroke::new(2_f32, colors.amber));
                            }
                            ui.label(txt(
                                name,
                                14.,
                                if ok { colors.label } else { colors.amber },
                                false,
                            ));
                        });
                        ui.add_space(6.);
                    }
                });
            }
        });
        let update = self
            .package
            .as_ref()
            .is_some_and(|p| s.version.as_ref().is_none_or(|v| v < &p.version));
        if update || !s.complete() {
            card(ui, |ui| {
                if let Some(p) = &self.package {
                    let name = format!("OrcaBridge {}", p.version);
                    row(
                        ui,
                        &name,
                        l.t(
                            "Balíček je připravený v počítači.",
                            "Package available on this PC.",
                        ),
                        158.,
                        |ui| {
                            if button(ui, self.caption(), self.status.is_ok(), true) {
                                self.preview(Action::Apply)
                            }
                        },
                    );
                } else if button(
                    ui,
                    l.t("Vybrat balíček ZIP…", "Choose ZIP package…"),
                    true,
                    true,
                ) {
                    self.choose()
                }
            });
        }
        card(ui, |ui| {
            title(
                ui,
                l.t("Kde doplněk najdu v Orce?", "Where is the plugin in Orca?"),
            );
            for (i, text) in [
                l.t(
                    "Otevři menu se třemi čárkami vedle Soubor a vyber Pluginy.",
                    "Open the menu next to File and choose Plugins.",
                ),
                l.t(
                    "Vyhledej OrcaBridge, zaškrtni jej a potvrď oprávnění.",
                    "Find OrcaBridge, tick its checkbox and review the permissions.",
                ),
                l.t(
                    "Vyber OrcaBridge P1S 0.4 a použij Tisková deska.",
                    "Select OrcaBridge P1S 0.4 and choose Print plate.",
                ),
                l.t(
                    "V Bambu Connectu zkontroluj AMS a potvrď Send.",
                    "Review AMS in Bambu Connect and confirm Send.",
                ),
            ]
            .into_iter()
            .enumerate()
            {
                ui.horizontal(|ui| {
                    ui.label(txt(format!("{}.", i + 1), 14., colors.green, true));
                    note(ui, text);
                });
            }
        });
        ui.horizontal_wrapped(|ui| {
            if s.complete()
                && button(
                    ui,
                    if s.enabled {
                        l.t("Vypnout doplněk", "Disable plugin")
                    } else {
                        l.t("Povolit doplněk", "Enable plugin")
                    },
                    true,
                    !s.enabled,
                )
            {
                self.preview(Action::Enable(!s.enabled))
            }
            if button(ui, l.t("Přejít na údržbu", "Open maintenance"), true, false) {
                self.page = Page::Maintenance;
                self.notice = None
            }
        });
    }

    fn desktop_controls(&mut self, ui: &mut Ui) {
        let l = self.prefs.language;
        let mut icon = self.desktop.tray;
        row(
            ui,
            l.t("Ikona u hodin", "Show tray icon"),
            if self.desktop.tray {
                l.t(
                    "Po zavření okna poběží správce na pozadí.",
                    "Closing the window keeps the manager running.",
                )
            } else {
                l.t(
                    "Zavřením správce ukončíš. Doplněk v Orce funguje dál.",
                    "Closing the window exits the manager. The plugin still works.",
                )
            },
            116.,
            |ui| switch(ui, l, &mut icon),
        );
        if icon != self.desktop.tray {
            self.set_desktop(Desktop {
                tray: icon,
                ..self.desktop
            })
        }
        line(ui);
        let mut login = self.login;
        row(
            ui,
            l.t("Spouštět s Windows", "Start with Windows"),
            if icon {
                l.t(
                    "Po přihlášení spustí správce skrytě.",
                    "Start quietly after sign-in.",
                )
            } else {
                l.t(
                    "Po přihlášení otevře okno správce.",
                    "Open the manager window at sign-in.",
                )
            },
            116.,
            |ui| switch(ui, l, &mut login),
        );
        if login != self.login {
            self.set_login(login)
        }
    }

    fn preferences(&mut self, ui: &mut Ui) {
        let colors = palette(ui.ctx());
        let old = self.prefs.clone();
        let l = old.language;
        card(ui, |ui| {
            row(
                ui,
                l.t("Jazyk", "Language"),
                l.t(
                    "Správce a samostatná aplikace",
                    "Manager and standalone app",
                ),
                206.,
                |ui| {
                    for (lang, name) in [(Language::En, "English"), (Language::Cs, "Čeština")] {
                        if button(ui, name, true, l == lang) {
                            self.prefs.language = lang
                        }
                    }
                },
            );
            line(ui);
            row(
                ui,
                l.t("Vzhled", "Appearance"),
                l.t(
                    "Správce a samostatná aplikace",
                    "Manager and standalone app",
                ),
                296.,
                |ui| {
                    for choice in Appearance::ALL.into_iter().rev() {
                        if button(ui, choice.title(l), true, choice == old.appearance) {
                            self.prefs.appearance = choice;
                        }
                    }
                },
            );
            line(ui);
            self.desktop_controls(ui);
            line(ui);
            let count = old.virtual_slots;
            let desc = if count == 0 {
                l.t("Pouze externí cívka", "External spool only")
                    .to_string()
            } else {
                format!(
                    "A1 – {}{}   +   {}",
                    char::from(b'A' + (count - 1) / 4),
                    (count - 1) % 4 + 1,
                    l.t("externí cívka", "external spool")
                )
            };
            row(
                ui,
                l.t("Virtuální pozice AMS", "Virtual AMS slots"),
                &desc,
                180.,
                |ui| {
                    let mut n = count;
                    let step = |ui: &mut Ui, title: &str, enabled: bool| {
                        let b = Button::new(txt(
                            title,
                            19.,
                            if enabled { colors.label } else { colors.muted },
                            true,
                        ))
                        .fill(colors.hover)
                        .stroke(Stroke::new(1_f32, colors.edge))
                        .min_size(vec2(38., 34.))
                        .corner_radius(8);
                        readable_button(ui, b, enabled)
                    };
                    if step(ui, "+", count < crate::settings::MAX_SLOTS) {
                        n = count + 1;
                    }
                    ui.add_sized(
                        [33., 34.],
                        Label::new(txt(count.to_string(), 17., colors.green, true)),
                    );
                    if step(ui, "−", count > 0) {
                        n = count - 1;
                    }
                    self.prefs.virtual_slots = n;
                },
            );
            note(ui,l.t("Všechny pozice přijmou libovolný materiál. Nastavení přímo v Orce má přednost.","All slots accept any material. An override in Orca takes priority."));
            line(ui);
            row(
                ui,
                l.t("Předvyplnit cívku AMS", "Preselect AMS tray"),
                l.t(
                    "Při vypnutí se otevře pouze import 3MF.",
                    "When off, only the 3MF import opens.",
                ),
                132.,
                |ui| switch(ui, l, &mut self.prefs.automatic),
            );
            note(
                ui,
                l.t(
                    "Volba „Pouze import“ přímo v Orce má přednost. Send vždy potvrdíš ručně.",
                    "Import only in Orca takes priority. You always confirm Send manually.",
                ),
            );
        });
        card(ui, |ui| {
            title(ui, l.t("Samostatná aplikace", "Standalone app"));
            note(
                ui,
                l.t(
                    "Tisk z Orcy vždy použije právě vybranou desku.",
                    "Printing from Orca always uses the selected plate.",
                ),
            );
            line(ui);
            row(
                ui,
                l.t("Načítat nové desky", "Load new plates"),
                l.t(
                    "Soubory se samy neodesílají.",
                    "Files are never sent automatically.",
                ),
                132.,
                |ui| switch(ui, l, &mut self.prefs.follow),
            );
            line(ui);
            let folder = old
                .folder
                .as_deref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| l.t("Mezipaměť Orcy", "Orca cache").into());
            row(
                ui,
                l.t("Zdroj desek", "Plate source"),
                &folder,
                218.,
                |ui| {
                    if button(ui, l.t("Složka…", "Folder…"), true, false) {
                        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                            self.prefs.folder = Some(dir)
                        }
                    }
                    if button(ui, "Orca", true, old.folder.is_none()) {
                        self.prefs.folder = None
                    }
                },
            );
        });
        if old != self.prefs {
            self.save(old)
        }
    }
    fn maintenance(&mut self, ui: &mut Ui) {
        let colors = palette(ui.ctx());
        let l = self.prefs.language;
        card(ui, |ui| {
            title(ui, l.t("Aktualizace a oprava", "Updates and repair"));
            note(ui,l.t("Použij důvěryhodný ZIP OrcaBridge od verze 0.3.0. Správce zkontroluje jeho obsah.","Choose a trusted OrcaBridge ZIP, version 0.3.0 or later. The manager checks its contents."));
            if let Some(p) = &self.package {
                ui.label(txt(
                    format!("OrcaBridge {}  ·  {}", p.version, p.source),
                    14.,
                    colors.green,
                    true,
                ));
            }
            ui.add_space(3.);
            ui.horizontal_wrapped(|ui| {
                if button(
                    ui,
                    l.t("Vybrat ZIP…", "Choose ZIP…"),
                    true,
                    self.package.is_none(),
                ) {
                    self.choose()
                }
                if self.package.is_some() && button(ui, self.caption(), self.status.is_ok(), true) {
                    self.preview(Action::Apply)
                }
                if self.paths.cache().is_file()
                    && button(ui, l.t("Místní balíček", "Local package"), true, false)
                {
                    self.load(&self.paths.cache())
                }
            });
        });
        card(ui, |ui| {
            title(ui, l.t("Místní soubory", "Local files"));
            note(ui, self.paths.home.display().to_string());
            ui.horizontal_wrapped(|ui| {
                if button(ui, l.t("Otevřít složku", "Open folder"), true, false) {
                    self.open_folder(self.paths.home.clone())
                }
                if button(
                    ui,
                    l.t("Zálohy", "Backups"),
                    self.paths.backups().is_dir(),
                    false,
                ) {
                    self.open_folder(self.paths.backups())
                }
            });
        });
        card(ui, |ui| {
            row(
                ui,
                l.t("Odinstalovat doplněk", "Uninstall plugin"),
                l.t(
                    "Správce, nastavení, zálohy a soubory desek zůstanou.",
                    "The manager, settings, backups and plates are kept.",
                ),
                175.,
                |ui| {
                    let active = self.status.as_ref().is_ok_and(Status::any);
                    let btn = Button::new(txt(
                        l.t("Odinstalovat…", "Uninstall…"),
                        14.,
                        if active { colors.red } else { colors.muted },
                        true,
                    ))
                    .min_size(vec2(135., 36.))
                    .corner_radius(8)
                    .fill(colors.card)
                    .stroke(Stroke::new(1_f32, colors.red));
                    if readable_button(ui, btn, active) {
                        self.preview(Action::Remove)
                    }
                },
            );
        });
    }
    fn review(&mut self, ui: &mut Ui, action: Action) {
        let colors = palette(ui.ctx());
        let l = self.prefs.language;
        let verb = match action {
            Action::Apply => self.caption(),
            Action::Enable(true) => l.t("Povolit", "Enable"),
            Action::Enable(false) => l.t("Vypnout", "Disable"),
            Action::Remove => l.t("Odinstalovat", "Uninstall"),
        };
        card(ui, |ui| {
            title(ui, &format!("{verb} OrcaBridge?"));
            line(ui);
            match action {
                Action::Apply => {
                    if let Some(p) = &self.package {
                        let current = self
                            .status
                            .as_ref()
                            .ok()
                            .and_then(|s| s.version.as_ref())
                            .map(ToString::to_string)
                            .unwrap_or_else(|| "–".into());
                        ui.label(txt(
                            format!("{current}  →  {}", p.version),
                            20.,
                            colors.green,
                            true,
                        ));
                        note(ui, &p.source);
                        note(ui, format!("SHA-256   {}", p.digest));
                        line(ui);
                        note(ui,l.t("Balíček změní doplněk, přenosovou aplikaci a případně doplní profil P1S. Správce zůstane ve stávající verzi.","The package updates the plugin and helper, and adds a missing P1S profile. The manager stays at its current version."));
                        ui.label(txt(l.t("Kontrolní součet neověřuje autora. Pokračuj jen s balíčkem z důvěryhodného zdroje.","Checksums do not verify the author. Proceed only with a trusted package."),14.,colors.amber,false));
                    }
                }
                Action::Enable(_) => note(
                    ui,
                    l.t(
                        "Změna se projeví při spuštění Orcy. Oprávnění potvrdíš přímo v Orce.",
                        "This takes effect when Orca starts. Review permissions in Orca.",
                    ),
                ),
                Action::Remove => {
                    ui.label(txt(l.t("Odeberu doplněk, jeho oprávnění, profil OrcaBridge P1S 0.4 a OrcaBridge.exe.","Removes the plugin, its permissions, OrcaBridge P1S 0.4 and OrcaBridge.exe."),16.,colors.red,true));
                    note(ui,l.t("Správce, nastavení, desky a instalační balíček zůstanou. Doplněk můžeš kdykoli znovu nainstalovat.","The manager, settings, plates and installation package stay on disk. You can reinstall at any time."));
                }
            }
            line(ui);
            note(
                ui,
                format!(
                    "{}  ·  {}",
                    l.t("Zálohy", "Backups"),
                    self.paths.backups().display()
                ),
            );
            ui.add_space(7.);
            ui.horizontal_wrapped(|ui| {
                if button(ui, l.t("Zrušit", "Cancel"), true, false) {
                    self.confirm = None
                }
                if button(ui, verb, self.busy == Ok(false), action != Action::Remove) {
                    self.apply(action)
                }
            });
        });
    }
}
