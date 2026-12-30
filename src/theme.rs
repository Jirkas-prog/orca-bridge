use eframe::egui::*;
use std::sync::Arc;
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}
impl Appearance {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];
    pub fn title(self, lang: crate::settings::Language) -> &'static str {
        match self {
            Self::System => lang.t("Systém", "System"),
            Self::Light => lang.t("Světlý", "Light"),
            Self::Dark => lang.t("Tmavý", "Dark blue"),
        }
    }
    pub fn apply(self, ctx: &Context) {
        let (preference, frame) = match self {
            Self::System => (ThemePreference::System, SystemTheme::SystemDefault),
            Self::Light => (ThemePreference::Light, SystemTheme::Light),
            Self::Dark => (ThemePreference::Dark, SystemTheme::Dark),
        };
        let id = Id::new("window-appearance");
        if ctx.data(|d| d.get_temp::<Self>(id)) != Some(self) {
            ctx.data_mut(|d| d.insert_temp(id, self));
            ctx.set_theme(preference);
            ctx.send_viewport_cmd(ViewportCommand::SetTheme(frame));
            ctx.request_repaint();
        }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub header: Color32,
    pub card: Color32,
    pub hover: Color32,
    pub edge: Color32,
    pub label: Color32,
    pub muted: Color32,
    pub green: Color32,
    pub amber: Color32,
    pub red: Color32,
    pub on_green: Color32,
    pub selected: Color32,
    pub action: Color32,
    pub pressed: Color32,
    pub outline: Color32,
}
pub const ON_HEADER: Color32 = Color32::from_rgb(215, 233, 255);
pub fn palette(ctx: &Context) -> Palette {
    palette_for(ctx.theme())
}
fn palette_for(mode: Theme) -> Palette {
    let dark = mode == Theme::Dark;
    let color = |light: u32, navy: u32| {
        let c = if dark { navy } else { light };
        Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
    };
    Palette {
        bg: color(0xe9f2ff, 0x101621),
        header: color(0x0e459c, 0x091d40),
        card: color(0xffffff, 0x192333),
        hover: color(0xe5efff, 0x233f60),
        edge: color(0xb5c8e5, 0x435875),
        label: color(0x112746, 0xf2f6ff),
        muted: color(0x485f7e, 0xbdcde4),
        green: color(0x00654c, 0x76edc3),
        amber: color(0x804508, 0xffd28e),
        red: color(0xa22338, 0xffadb7),
        on_green: color(0xffffff, 0x081c15),
        selected: color(0xd9f6ec, 0x103d35),
        action: color(0x155fd2, 0x154989),
        pressed: color(0x104ca4, 0x205791),
        outline: color(0x155fd2, 0x84beff),
    }
}
pub fn configure(ctx: &Context) {
    let mut font = FontDefinitions::default();
    let dir = std::env::var_os("WINDIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
        .join("Fonts");
    for (name, file) in [("base", "segoeui.ttf"), ("bold", "seguisb.ttf")] {
        if let Ok(data) = std::fs::read(dir.join(file)) {
            font.font_data
                .insert(name.to_owned(), Arc::new(FontData::from_owned(data)));
        }
    }
    let mut normal = font.families[&FontFamily::Proportional].clone();
    if font.font_data.contains_key("base") {
        normal.insert(0, "base".into())
    }
    font.families
        .insert(FontFamily::Proportional, normal.clone());
    if font.font_data.contains_key("bold") {
        normal.insert(0, "bold".into())
    }
    font.families
        .insert(FontFamily::Name("strong".into()), normal);
    ctx.set_fonts(font);
    for mode in [Theme::Light, Theme::Dark] {
        let mut v = if mode == Theme::Dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        let colors = palette_for(mode);
        v.window_fill = colors.card;
        v.panel_fill = colors.bg;
        v.override_text_color = Some(colors.label);
        v.selection.bg_fill = colors.selected;
        v.widgets.hovered.weak_bg_fill = colors.hover;
        v.widgets.active.weak_bg_fill = colors.hover;
        v.widgets.active.bg_stroke = Stroke::new(1.5_f32, colors.pressed);
        ctx.set_visuals_of(mode, v);
    }
}
pub fn font(size: f32, strong: bool) -> FontId {
    if strong {
        FontId::new(size, FontFamily::Name("strong".into()))
    } else {
        FontId::proportional(size)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn check(fg: Color32, bg: Color32) {
        fn luminance(c: Color32) -> f64 {
            let channel = |x: u8| {
                let v = f64::from(x) / 255.0;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
        }
        let (a, b) = (luminance(fg), luminance(bg));
        let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
        assert!(ratio >= 4.5, "{fg:?} on {bg:?}: {ratio}");
    }
    #[test]
    fn auto_and_manual_contrast() {
        let ctx = Context::default();
        for system in [Theme::Dark, Theme::Light] {
            for appearance in Appearance::ALL {
                let _ = ctx.run(
                    RawInput {
                        system_theme: Some(system),
                        ..Default::default()
                    },
                    |ctx| {
                        appearance.apply(ctx);
                        let p = palette(ctx);
                        if appearance == Appearance::System {
                            assert_eq!(ctx.theme(), system);
                        }
                        for bg in [p.bg, p.card, p.hover] {
                            for fg in [p.label, p.muted, p.green, p.amber, p.red] {
                                check(fg, bg)
                            }
                        }
                        check(p.green, p.selected);
                        check(p.on_green, p.green);
                        check(ON_HEADER, p.header);
                        check(Color32::WHITE, p.action);
                        check(Color32::WHITE, p.pressed);
                    },
                );
            }
        }
    }
}
