use super::{ams::Slot, connect::Phase, Bridge, Language, Problem};
use crate::theme::*;
use eframe::egui::{self, *};
fn label(p: &Painter, at: Pos2, s: &str, size: f32, col: Color32, strong: bool) {
    p.text(at, Align2::LEFT_CENTER, s, font(size, strong), col);
}
fn middle(p: &Painter, at: Pos2, s: &str, size: f32, col: Color32, strong: bool) {
    p.text(at, Align2::CENTER_CENTER, s, font(size, strong), col);
}
fn fit(p: &Painter, r: Rect, s: &str, size: f32, col: Color32, strong: bool) {
    let mut j = egui::text::LayoutJob::simple_singleline(s.into(), font(size, strong), col);
    j.wrap.max_width = r.width().max(1.);
    j.wrap.max_rows = 1;
    j.wrap.break_anywhere = true;
    let galley = p.layout_job(j);
    p.galley(
        pos2(r.left(), r.center().y - galley.size().y / 2.),
        galley,
        col,
    )
}
fn r(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn boxy(p: &Painter, b: Rect, fill: Color32, edge: Color32, round: u8) {
    p.rect_filled(b, round, fill);
    p.rect_stroke(b, round, Stroke::new(1.0_f32, edge), StrokeKind::Inside);
}
fn touch(ui: &mut Ui, area: Rect, id: &str, on: bool) -> Response {
    let res = ui.interact(
        area,
        ui.id().with((id, ui.next_auto_id())),
        if on { Sense::click() } else { Sense::hover() },
    );
    ui.skip_ahead_auto_ids(1);
    if on {
        res.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        res
    }
}
fn button(ui: &mut Ui, b: Rect, s: &str, active: bool, primary: bool) -> bool {
    let colors = palette(ui.ctx());
    let response = touch(ui, b, s, active);
    let hover = active && response.hovered();
    let (fill, edge, col) = if !active {
        (colors.hover, colors.edge, colors.muted)
    } else if primary {
        (
            if hover { colors.pressed } else { colors.action },
            colors.outline,
            Color32::WHITE,
        )
    } else if hover {
        (colors.hover, colors.muted, colors.label)
    } else {
        (colors.card, colors.edge, colors.label)
    };
    boxy(
        ui.painter(),
        b,
        fill,
        if response.has_focus() {
            colors.green
        } else {
            edge
        },
        8,
    );
    middle(
        ui.painter(),
        b.center(),
        s,
        if primary { 15. } else { 14. },
        col,
        true,
    );
    response.clicked() && active
}
fn tick(p: &Painter, c: Pos2, col: Color32) {
    p.add(Shape::line(
        vec![c + vec2(-4., 0.), c + vec2(-1., 3.), c + vec2(5., -4.)],
        Stroke::new(2.0_f32, col),
    ));
}
fn status_icon(p: &Painter, c: Pos2, col: Color32) {
    p.circle_filled(c, 9., col.gamma_multiply(0.13));
    p.circle_filled(c, 4., col);
}
fn spool(p: &Painter, c: Pos2, color: Option<[u8; 3]>, scale: f32) {
    let color = color.unwrap_or([123, 137, 156]);
    let shade = |v: f32| {
        let [r, g, b] =
            color.map(|u| (u as f32 * v + (v - 1.).max(0.) * 60.).clamp(0., 255.) as u8);
        Color32::from_rgb(r, g, b)
    };
    let q = |x: f32, y: f32| c + vec2(x, y) * scale;
    let ellipse = |x: f32, y: f32, rx: f32, ry: f32, fill: Color32| {
        p.add(Shape::ellipse_filled(q(x, y), vec2(rx, ry) * scale, fill));
    };
    ellipse(1., 24., 36., 4., Color32::from_black_alpha(65));
    ellipse(21., 0., 12., 25., Color32::from_rgb(88, 97, 107));
    ellipse(19., 0., 12., 25., Color32::from_rgb(8, 11, 14));
    for n in -18..=19 {
        let t = n as f32 / 18.;
        let v = 0.73 + 0.38 * (1. - (t + 0.28).abs()).max(0.);
        let y = (n as f32).clamp(-18., 18.);
        let edge = 8. * (1. - (y / 19.).powi(2)).max(0.).sqrt();
        p.line_segment(
            [q(-20., y), q(19. + edge, y)],
            Stroke::new(scale * 1.35, shade(v)),
        );
    }
    for i in -7..9 {
        let x = i as f32 * 2.35;
        let pts = (0..=14)
            .map(|k| {
                let a = (k as f32 / 14. - 0.5) * std::f32::consts::PI;
                q(x + 8. * a.cos(), 18. * a.sin())
            })
            .collect();
        p.add(Shape::line(
            pts,
            Stroke::new(0.750_f32, Color32::from_black_alpha(56)),
        ));
    }
    ellipse(-17., 0., 13., 25., Color32::from_rgb(8, 11, 15));
    ellipse(-20., 0., 13., 25., Color32::from_rgb(97, 108, 124));
    ellipse(-20., 1., 12.5, 24., Color32::from_rgb(39, 45, 55));
    ellipse(-20., 0., 10., 20., Color32::from_rgb(22, 27, 34));
    ellipse(-20., 0., 7.8, 15.2, shade(0.82));
    ellipse(-19., 0., 5.3, 10., Color32::from_rgb(52, 59, 68));
    ellipse(-20., 0., 4., 7.6, Color32::from_rgb(9, 12, 15));
}
fn slot_tile(
    ui: &mut Ui,
    area: Rect,
    slot: Slot,
    selected: bool,
    enabled: bool,
    lang: Language,
) -> bool {
    let colors = palette(ui.ctx());
    let name = slot.label();
    let resp = touch(ui, area, &name, enabled);
    let p = ui.painter();
    let col = if selected {
        colors.green
    } else if enabled {
        colors.label
    } else {
        colors.muted
    };
    let fill = if selected {
        colors.selected
    } else if enabled && resp.hovered() {
        colors.hover
    } else {
        colors.card
    };
    boxy(
        p,
        area,
        fill,
        if selected || resp.has_focus() {
            colors.green
        } else if enabled && resp.hovered() {
            colors.muted
        } else {
            colors.edge
        },
        11,
    );
    if selected {
        p.rect_stroke(
            area.shrink(1.),
            10,
            Stroke::new(1.0_f32, colors.green),
            StrokeKind::Inside,
        );
    }
    let pt = area.min;
    label(p, pt + vec2(15., 20.), &name, 15., col, true);
    let mark = area.right_top() + vec2(-20., 20.);
    if selected {
        p.circle_filled(mark, 9., colors.green);
        tick(p, mark, colors.on_green)
    } else if enabled {
        p.circle_stroke(mark, 8., Stroke::new(1.40_f32, colors.muted));
    }
    let center = area.center() + vec2(0., 0.);
    let text = match slot {
        Slot::External => lang.t("Externí", "External"),
        Slot::Ams(_) => lang.t("Virtuální", "Virtual"),
    };
    spool(
        p,
        center,
        Some(if selected {
            [53, 217, 139]
        } else {
            [154, 166, 185]
        }),
        0.94,
    );
    middle(
        p,
        area.center_bottom() + vec2(0., -20.),
        text,
        14.,
        col,
        true,
    );
    resp.clicked() && enabled
}
pub(crate) fn problem(e: Problem, lang: Language) -> &'static str {
    use Problem::*;
    let (cs, en) = match e {
        Read => (
            "Soubor nelze otevřít. Zvol jiný export.",
            "File unavailable. Choose another export.",
        ),
        Unsliced => (
            "Vyber nařezanou desku .gcode.3mf.",
            "Choose a sliced .gcode.3mf plate.",
        ),
        MultiPlate => (
            "Exportuj z Orcy jen jednu desku.",
            "Export just one plate from Orca.",
        ),
        Corrupt => (
            "Neplatný soubor. Exportuj desku znovu.",
            "Invalid file. Export the plate again.",
        ),
        Outside => (
            "Model přesahuje tiskovou plochu.",
            "The model is outside the build area.",
        ),
        Changed => (
            "Soubor se změnil. Znovu ho načti.",
            "File changed. Reload the plate.",
        ),
        NoConnect => (
            "Bambu Connect nebyl nalezen.",
            "Bambu Connect was not found.",
        ),
        Auto => (
            "Dokonči výběr ručně v Connectu.",
            "Finish setup manually in Connect.",
        ),
        Slot => (
            "Zkontroluj výběr AMS v Connectu.",
            "Check the AMS slot in Connect.",
        ),
        Timeout => (
            "V Connectu zkontroluj import a přihlášení.",
            "Check import and login in Connect.",
        ),
        Mismatch => (
            "Ověř tiskárnu, trysku a materiál.",
            "Check printer, nozzle and material.",
        ),
        Missing => (
            "Žádná nová deska. Vyber soubor.",
            "No recent plate. Choose a file.",
        ),
        Save => (
            "Nastavení se nepodařilo uložit.",
            "Could not save your settings.",
        ),
        Copy => (
            "Nepodařilo se vytvořit kopii desky.",
            "Could not make a local plate copy.",
        ),
    };
    lang.t(cs, en)
}
impl Bridge {
    pub fn draw(&mut self, ctx: &Context) {
        self.prefs.appearance.apply(ctx);
        let colors = palette(ctx);
        let l = self.prefs.language;
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.settings = false
        }
        if !self.settings && !self.busy() {
            if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::O)) {
                self.choose()
            }
            if ctx.input(|i| i.key_pressed(Key::F5)) {
                self.refresh();
                if self.follow {
                    self.latest(true)
                }
            }
            if ctx.input(|i| i.modifiers.is_none() && i.key_pressed(Key::E)) {
                self.pick(Slot::External)
            }
            for (i, k) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4]
                .iter()
                .enumerate()
            {
                if ctx.input(|i| i.modifiers.is_none() && i.key_pressed(*k)) {
                    self.pick(Slot::Ams(self.bank * 4 + i as u8))
                }
            }
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(colors.bg))
            .show(ctx, |ui| {
                ScrollArea::both()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let w = ui.available_width().clamp(600., 1040.);
                        let h = ui.available_height().clamp(600., 735.);
                        let (area, _) = ui.allocate_exact_size(
                            vec2(ui.available_width().max(w), h),
                            Sense::hover(),
                        );
                        let x = area.center().x - w / 2.;
                        let y = area.top();
                        let p = ui.painter().clone();
                        p.rect_filled(r(area.left(), y, area.width(), 65.), 0, colors.header);
                        p.image(
                            self.icon.id(),
                            r(x + 22., y + 13., 39., 39.),
                            r(0., 0., 1., 1.),
                            Color32::WHITE,
                        );
                        label(
                            &p,
                            pos2(x + 69., y + 31.),
                            "OrcaBridge",
                            21.,
                            Color32::WHITE,
                            true,
                        );
                        if w > 720. {
                            p.vline(
                                x + 198.,
                                y + 22.0..=y + 43.,
                                Stroke::new(1.0_f32, colors.edge),
                            );
                            label(
                                &p,
                                pos2(x + 215., y + 33.),
                                "OrcaSlicer   →   Bambu Connect",
                                14.,
                                ON_HEADER,
                                false,
                            );
                        }
                        let s = if self.settings {
                            l.t("Zpět", "Back")
                        } else {
                            l.t("Nastavení", "Settings")
                        };
                        if button(
                            ui,
                            r(x + w - 129., y + 15., 105., 35.),
                            s,
                            !self.busy(),
                            false,
                        ) {
                            self.settings = !self.settings
                        }
                        let content = r(x + 24., y + 65., w - 48., h - 65.);
                        if self.settings {
                            self.preferences(ui, content)
                        } else {
                            self.main_panel(ui, content)
                        }
                    })
            });
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("drop")));
            let area = ctx.screen_rect();
            p.rect_filled(area, 0, Color32::from_black_alpha(222));
            middle(
                &p,
                area.center(),
                l.t("Pusť sem soubor .gcode.3mf", "Drop a .gcode.3mf here"),
                23.,
                Color32::WHITE,
                true,
            );
        }
    }
    fn main_panel(&mut self, ui: &mut Ui, content: Rect) {
        let colors = palette(ui.ctx());
        let l = self.prefs.language;
        let p = ui.painter().clone();
        let x = content.left();
        let y = content.top();
        let w = content.width();
        let right = content.right();
        let top = y + 61.;
        let preview_h = content.height() - 369.;
        let compact = w < 650.;
        let title = l.t("Tisková úloha", "Print job");
        label(&p, pos2(x, y + 31.), title, 18., colors.label, true);
        if button(
            ui,
            r(right - 246., y + 14., 106., 34.),
            l.t("Poslední", "Latest"),
            !self.busy(),
            false,
        ) {
            self.latest(true);
            self.refresh()
        }
        if button(
            ui,
            r(right - 130., y + 14., 130., 34.),
            l.t("Otevřít 3MF", "Open 3MF"),
            !self.busy(),
            false,
        ) {
            self.choose()
        }
        let panel = r(x, top, w, preview_h);
        boxy(&p, panel, colors.card, colors.edge, 12);
        let side = if compact { 159. } else { w * 0.31 };
        let thumb = r(x + 1., top + 1., side, preview_h - 2.);
        let crop = p.with_clip_rect(thumb.shrink(1.).intersect(ui.clip_rect()));
        crop.rect_filled(thumb, 10, colors.bg);
        let center = thumb.center();
        for n in -15..=15 {
            let offset = vec2(0., n as f32 * 14.);
            for d in [1., -1.] {
                let ray = vec2(side, side * 0.33 * d);
                crop.line_segment(
                    [center + offset - ray, center + offset + ray],
                    Stroke::new(0.60_f32, colors.edge),
                );
            }
        }
        if let Some(texture) = &self.preview {
            let size = texture.size_vec2();
            let factor = (side / size.x).min((preview_h - 8.) / size.y);
            crop.image(
                texture.id(),
                Rect::from_center_size(center, size * factor),
                r(0., 0., 1., 1.),
                Color32::WHITE,
            );
        } else {
            middle(&crop, center, "3MF", 32., colors.muted, true);
        }
        let dx = thumb.right() + if compact { 16. } else { 23. };
        let width = right - dx - 15.;
        if let Some(j) = &self.job {
            let name = r(dx, top + 12., width, 32.);
            fit(
                &p,
                name,
                &j.name,
                if compact { 18. } else { 21. },
                colors.label,
                true,
            );
            ui.interact(name, Id::new("source"), Sense::hover())
                .on_hover_text(j.file.display().to_string());
            let nozzle = j.nozzle.replace('.', l.t(",", "."));
            fit(
                &p,
                r(dx, top + 44., width, 23.),
                &format!("{}   ·   {} mm   ·   {}", j.machine, nozzle, j.bed),
                13.5,
                colors.muted,
                false,
            );
            let section_y = top + preview_h * 0.5;
            let metrics = [
                (l.t("Materiál", "Material"), j.material.clone()),
                (
                    l.t("Čas tisku", "Print time"),
                    if j.seconds == 0 {
                        "—".to_string()
                    } else {
                        format!("{} h {:02} min", j.seconds / 3600, j.seconds / 60 % 60)
                    },
                ),
                (
                    l.t("Spotřeba", "Filament"),
                    if j.grams == 0. {
                        "—".to_string()
                    } else {
                        format!("{:.2} g", j.grams).replace('.', l.t(",", "."))
                    },
                ),
            ];
            for (i, (key, val)) in metrics.iter().enumerate() {
                let at = dx + width * i as f32 / 3.;
                label(&p, pos2(at, section_y), key, 12.5, colors.muted, false);
                let mut xval = at;
                if i == 0 {
                    if let Some([a, b, c]) = j.color {
                        p.circle_filled(
                            pos2(at + 6., section_y + 24.),
                            6.,
                            Color32::from_rgb(a, b, c),
                        );
                        xval += 18.
                    }
                }
                fit(
                    &p,
                    r(xval, section_y + 11., width / 3. - (xval - at) - 3., 26.),
                    val,
                    if compact { 14.5 } else { 16. },
                    colors.label,
                    true,
                );
            }
            if j.warning {
                fit(
                    &p,
                    r(dx, panel.bottom() - 29., width, 22.),
                    l.t(
                        "Upozornění z Orcy • zkontroluj nastavení desky",
                        "Orca warning • check the plate settings",
                    ),
                    12.5,
                    colors.amber,
                    false,
                );
            }
        } else {
            fit(
                &p,
                r(dx, top + preview_h / 2. - 39., width, 30.),
                if self.loading.is_some() {
                    l.t("Načítám desku…", "Loading plate…")
                } else {
                    l.t("Přetáhni sem nařezaný soubor", "Drop a sliced plate here")
                },
                18.,
                colors.label,
                true,
            );
            fit(
                &p,
                r(dx, top + preview_h / 2. - 3., width, 24.),
                l.t(
                    "V Orce zvol „Exportovat nařezaný soubor desky“.",
                    "In Orca, choose “Export plate sliced file”.",
                ),
                14.,
                colors.muted,
                false,
            );
            label(
                &p,
                pos2(dx, top + preview_h / 2. + 33.),
                ".gcode.3mf",
                14.,
                colors.green,
                true,
            );
        }
        let y = panel.bottom() + 32.;
        label(
            &p,
            pos2(x, y),
            l.t("Virtuální pozice", "Virtual slots"),
            18.,
            colors.label,
            true,
        );
        let count = self.prefs.virtual_slots;
        let banks = count.div_ceil(4);
        if banks > 1 {
            for n in 0..banks {
                let name = format!("AMS {}", char::from(b'A' + n));
                if button(
                    ui,
                    r(right - 82. * f32::from(banks - n), y - 16., 76., 32.),
                    &name,
                    !self.busy(),
                    self.bank == n,
                ) && n != self.bank
                {
                    self.bank = n;
                    self.selected = None;
                    self.message = None;
                }
            }
        } else {
            fit(
                &p,
                r(x + 168., y - 13., w - 170., 26.),
                l.t(
                    "Bez kontroly materiálu • výběr ověříš v Connectu",
                    "Any material • review your choice in Connect",
                ),
                13.,
                colors.muted,
                false,
            );
        }
        let start = 4 * self.bank;
        let range = start..count.min(start + 4);
        let tiles = (range.len() + 1) as f32;
        let card_width = ((w - 10. * (tiles - 1.)) / tiles).min(202.);
        let enabled = !self.busy() && self.job.is_some();
        for (i, slot) in range
            .map(Slot::Ams)
            .chain(std::iter::once(Slot::External))
            .enumerate()
        {
            let bounds = r(x + i as f32 * (card_width + 10.), y + 28., card_width, 133.);
            if slot_tile(ui, bounds, slot, self.selected == Some(slot), enabled, l) {
                self.pick(slot)
            }
        }
        let foot = content.bottom() - 86.;
        p.hline(x..=right, foot, Stroke::new(1.0_f32, colors.edge));
        let id = self.selected.map(Slot::label).unwrap_or_default();
        let default_text = if self.selected.is_none() {
            if self.job.is_none() {
                l.t("Vyber soubor z Orcy", "Select an Orca file").into()
            } else {
                l.t("Vyber pozici nebo Ext", "Choose a slot or Ext").into()
            }
        } else {
            format!(
                "{}   ·   {}",
                id,
                self.job
                    .as_ref()
                    .map(|j| j.material.as_str())
                    .unwrap_or_default()
            )
        };
        let (headline, col) = match self.message {
            None => (
                default_text,
                if self.selected.is_some() {
                    colors.green
                } else {
                    colors.muted
                },
            ),
            Some(Phase::Opening) => (
                l.t("Připravuji kopii desky…", "Preparing plate copy…")
                    .into(),
                colors.green,
            ),
            Some(Phase::Import) => (
                l.t("Otevírám Bambu Connect…", "Opening Bambu Connect…")
                    .into(),
                colors.green,
            ),
            Some(Phase::Options) => (
                l.t("Načítám volby tisku…", "Reading print options…").into(),
                colors.green,
            ),
            Some(Phase::Choosing) => (
                format!("{} {}", l.t("Ověřuji", "Verifying"), id),
                colors.green,
            ),
            Some(Phase::Verified) => (
                format!(
                    "{}  ·  {}",
                    id,
                    l.t("Vybráno v Bambu Connect", "Selected in Bambu Connect")
                ),
                colors.green,
            ),
            Some(Phase::Manual) => (
                format!(
                    "{}  ·  {}",
                    id,
                    l.t("Vyber v Connectu", "Choose in Connect")
                ),
                colors.amber,
            ),
            Some(Phase::Failed(e)) => (problem(e, l).into(), colors.red),
        };
        let btn_w = if compact { 225. } else { 262. };
        let info_rect = r(x + 20., foot + 11., w - btn_w - 34., 30.);
        status_icon(&p, pos2(x + 6., info_rect.center().y), col);
        fit(&p, info_rect, &headline, 14.5, colors.label, true);
        ui.interact(info_rect, Id::new("status"), Sense::hover())
            .on_hover_text(headline);
        let note = if self.job.as_ref().is_some_and(|j| j.filament_count > 1) {
            l.t(
                "Více cívek přiřaď v Connectu.",
                "Map multiple spools in Connect.",
            )
        } else {
            l.t(
                "Ověř cívku a potvrď Send v Connectu.",
                "Check the spool and confirm Send in Connect.",
            )
        };
        fit(
            &p,
            r(x + 20., foot + 40., w - btn_w - 34., 22.),
            note,
            13.,
            colors.muted,
            false,
        );
        let on = self.selected.is_some() && !self.busy();
        if button(
            ui,
            r(right - btn_w, foot + 18., btn_w, 47.),
            l.t("Předat do Bambu Connect  →", "Open in Bambu Connect  →"),
            on,
            true,
        ) {
            self.handoff()
        }
    }
    fn preferences(&mut self, ui: &mut Ui, content: Rect) {
        let colors = palette(ui.ctx());
        let p = ui.painter().clone();
        let l = self.prefs.language;
        let x = content.left();
        let y = content.top();
        let w = content.width();
        let right = content.right();
        label(
            &p,
            pos2(x, y + 34.),
            l.t("Nastavení", "Settings"),
            21.,
            colors.label,
            true,
        );
        if button(
            ui,
            r(right - 182., y + 15., 182., 37.),
            l.t("Správa doplňku", "Plugin manager"),
            !self.busy(),
            false,
        ) {
            let installed = std::env::var_os("LOCALAPPDATA")
                .map(std::path::PathBuf::from)
                .map(|p| p.join("Programs/OrcaBridge/OrcaBridgeManager.exe"))
                .filter(|p| p.is_file());
            let manager = crate::home().join("OrcaBridgeManager.exe");
            let path = if let Some(path) = installed {
                path
            } else if manager.is_file() {
                manager
            } else {
                std::env::current_exe()
                    .unwrap_or_default()
                    .with_file_name("OrcaBridgeManager.exe")
            };
            self.manager_error = std::process::Command::new(path).spawn().is_err();
        }
        let mut change = false;
        label(
            &p,
            pos2(x + 18., y + 81.),
            l.t("Vzhled", "Appearance"),
            16.,
            colors.label,
            true,
        );
        for (i, choice) in Appearance::ALL.into_iter().enumerate() {
            if button(
                ui,
                r(right - 303. + 100. * i as f32, y + 63., 94., 36.),
                choice.title(l),
                true,
                self.prefs.appearance == choice,
            ) {
                self.prefs.appearance = choice;
                change = true;
            }
        }
        for i in 0..4 {
            let top = y + 112. + i as f32 * 81.;
            let b = r(x, top, w, 74.);
            boxy(&p, b, colors.card, colors.edge, 10);
            let (title, details) = match i {
                0 => (
                    l.t("Jazyk", "Language"),
                    l.t(
                        "Změna se uloží i pro příští spuštění.",
                        "The choice is saved for the next launch.",
                    )
                    .into(),
                ),
                1 => (
                    l.t("Zdroj desek", "Plate source"),
                    self.prefs
                        .folder
                        .as_ref()
                        .map(|v| v.display().to_string())
                        .unwrap_or_else(|| {
                            l.t(
                                "Poslední nařezaná deska z paměti Orcy",
                                "Latest sliced plate in Orca’s cache",
                            )
                            .into()
                        }),
                ),
                2 => (
                    l.t("Načítat nové desky", "Load new plates"),
                    l.t(
                        "Po výběru cívky zůstane deska beze změny.",
                        "Picking a spool pins the current plate.",
                    )
                    .into(),
                ),
                _ => (
                    l.t(
                        "Předvyplnit cívku v Connectu",
                        "Select the spool in Connect",
                    ),
                    l.t(
                        "Při vypnutí se otevře pouze import 3MF.",
                        "When off, only the 3MF import opens.",
                    )
                    .into(),
                ),
            };
            label(&p, pos2(x + 18., top + 25.), title, 16., colors.label, true);
            let note = r(x + 18., top + 39., w - 237., 26.);
            fit(&p, note, &details, 13., colors.muted, false);
            ui.interact(note, ui.id().with(("row", i)), Sense::hover())
                .on_hover_text(details);
            if i == 0 {
                for (k, (lang, name)) in [(Language::Cs, "Čeština"), (Language::En, "English")]
                    .into_iter()
                    .enumerate()
                {
                    if button(
                        ui,
                        r(right - 195. + 91. * k as f32, top + 22., 84., 36.),
                        name,
                        true,
                        l == lang,
                    ) {
                        self.prefs.language = lang;
                        change = true
                    }
                }
            } else if i == 1 {
                if button(
                    ui,
                    r(right - 195., top + 22., 72., 36.),
                    "Orca",
                    true,
                    false,
                ) {
                    self.prefs.folder = None;
                    change = true;
                    self.latest(true)
                }
                if button(
                    ui,
                    r(right - 115., top + 22., 100., 36.),
                    l.t("Složka…", "Folder…"),
                    true,
                    false,
                ) {
                    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                        self.prefs.folder = Some(folder);
                        change = true;
                        self.latest(true)
                    }
                }
            } else {
                let yes = if i == 2 {
                    self.prefs.follow
                } else {
                    self.prefs.automatic
                };
                if button(
                    ui,
                    r(right - 116., top + 22., 100., 36.),
                    if yes {
                        l.t("Zapnuto", "On")
                    } else {
                        l.t("Vypnuto", "Off")
                    },
                    true,
                    yes,
                ) {
                    if i == 2 {
                        self.prefs.follow = !yes;
                        self.follow = !yes && self.selected.is_none()
                    } else {
                        self.prefs.automatic = !yes
                    }
                    change = true;
                }
            }
        }
        if change {
            self.save()
        }
        fit(&p,r(x,y+438.,w,30.),l.t("Zkratky    Ctrl+O   otevřít soubor     /     1–4   pozice     /     E   externí     /     F5   obnovit","Shortcuts    Ctrl+O   open file     /     1–4   slot     /     E   external     /     F5   refresh"),14.,colors.muted,false);
        let msg = if self.manager_error {
            l.t(
                "Nelze otevřít OrcaBridgeManager.exe.",
                "Cannot start OrcaBridgeManager.exe.",
            )
        } else if self.message == Some(Phase::Failed(Problem::Save)) {
            problem(Problem::Save, l)
        } else {
            l.t(
                "OrcaBridge 1.1.0   ·   Počet pozic změníš ve Správě doplňku.",
                "OrcaBridge 1.1.0   ·   Change the number of slots in Plugin manager.",
            )
        };
        fit(&p, r(x, y + 474., w, 24.), msg, 13., colors.muted, false);
    }
}
