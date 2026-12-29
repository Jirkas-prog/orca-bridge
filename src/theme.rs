use eframe::egui::*;
use std::sync::Arc;
pub const BG: Color32 = Color32::from_rgb(16, 19, 24);
pub const HEADER: Color32 = Color32::from_rgb(10, 12, 16);
pub const CARD: Color32 = Color32::from_rgb(27, 31, 38);
pub const HOVER: Color32 = Color32::from_rgb(39, 45, 54);
pub const EDGE: Color32 = Color32::from_rgb(55, 61, 73);
pub const LABEL: Color32 = Color32::from_rgb(241, 244, 249);
pub const MUTED: Color32 = Color32::from_rgb(168, 177, 192);
pub const GREEN: Color32 = Color32::from_rgb(53, 217, 139);
pub const AMBER: Color32 = Color32::from_rgb(255, 196, 110);
pub const RED: Color32 = Color32::from_rgb(255, 144, 133);
pub const BLACK: Color32 = Color32::from_rgb(8, 28, 21);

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
    let mut v = Visuals::dark();
    v.panel_fill = BG;
    v.selection.bg_fill = GREEN;
    v.window_fill = CARD;
    v.override_text_color = Some(LABEL);
    ctx.set_visuals(v);
}
pub fn font(size: f32, strong: bool) -> FontId {
    if strong {
        FontId::new(size, FontFamily::Name("strong".into()))
    } else {
        FontId::proportional(size)
    }
}
