//! Render test frames directly from egui triangles. Never capture the desktop.
use super::*;
use crate::{Desktop, VERSION};
use egui::{epaint::Primitive, ClippedPrimitive, Color32, ImageData, TextureId};
use image::{Rgba, RgbaImage};
use std::collections::HashMap;

#[derive(Default)]
struct Textures(HashMap<TextureId, RgbaImage>);

impl Textures {
    fn apply(&mut self, delta: egui::TexturesDelta) {
        for (id, update) in delta.set {
            let [w, h] = update.image.size();
            let rgba = match update.image {
                ImageData::Color(c) => c.pixels.clone(),
                ImageData::Font(f) => f.srgba_pixels(None).collect::<Vec<_>>(),
            };
            let region = RgbaImage::from_fn(w as u32, h as u32, |x, y| {
                Rgba(rgba[y as usize * w + x as usize].to_array())
            });
            if let Some([x, y]) = update.pos {
                image::imageops::replace(self.0.get_mut(&id).unwrap(), &region, x as i64, y as i64);
            } else {
                self.0.insert(id, region);
            }
        }
    }

    fn render(
        &self,
        shapes: Vec<ClippedPrimitive>,
        width: u32,
        height: u32,
        scale: f32,
    ) -> RgbaImage {
        let mut canvas = RgbaImage::new(width, height);
        for clip in shapes {
            let Primitive::Mesh(mesh) = clip.primitive else {
                continue;
            };
            let tex = &self.0[&mesh.texture_id];
            for tri in mesh.indices.as_chunks::<3>().0 {
                let a = mesh.vertices[tri[0] as usize];
                let b = mesh.vertices[tri[1] as usize];
                let c = mesh.vertices[tri[2] as usize];
                let ab = b.pos - a.pos;
                let ac = c.pos - a.pos;
                let cross = |a: egui::Vec2, b: egui::Vec2| a.x * b.y - a.y * b.x;
                let det = cross(ab, ac);
                if det.abs() < 1e-6 {
                    continue;
                }
                let bounds =
                    egui::Rect::from_points(&[a.pos, b.pos, c.pos]).intersect(clip.clip_rect);
                for y in (bounds.min.y * scale).floor() as u32
                    ..((bounds.max.y * scale).ceil() as u32).min(height)
                {
                    for x in (bounds.min.x * scale).floor() as u32
                        ..((bounds.max.x * scale).ceil() as u32).min(width)
                    {
                        let p =
                            egui::pos2((x as f32 + 0.5) / scale, (y as f32 + 0.5) / scale) - a.pos;
                        let v = cross(p, ac) / det;
                        let w = cross(ab, p) / det;
                        let u = 1. - v - w;
                        if u.min(v).min(w) < -1e-6 {
                            continue;
                        }
                        let uv = a.uv.to_vec2() * u + b.uv.to_vec2() * v + c.uv.to_vec2() * w;
                        let tx = (uv.x * tex.width() as f32) as u32;
                        let ty = (uv.y * tex.height() as f32) as u32;
                        let t = tex.get_pixel(tx.min(tex.width() - 1), ty.min(tex.height() - 1));
                        let channel = |col: Color32, i: usize| col[i] as f32;
                        let value = |i: usize| {
                            (channel(a.color, i) * u
                                + channel(b.color, i) * v
                                + channel(c.color, i) * w)
                                * t[i] as f32
                                / 255.
                        };
                        let remain = 1. - value(3) / 255.;
                        let pixel = canvas.get_pixel_mut(x, y);
                        for i in 0..4 {
                            pixel[i] = (value(i) + pixel[i] as f32 * remain).round() as u8
                        }
                    }
                }
            }
        }
        canvas
    }
}

#[test]
fn guided_setup() {
    let paths = fixture("guide");
    let file = bundle(&paths, VERSION, "");
    let pkg = Package::load(&file).unwrap();
    do_change(&paths, Action::Apply, Some(&pkg)).unwrap();
    let ctx = Context::default();
    let mut m = Manager::new(&ctx, paths.clone());
    assert!(!m.desktop.tray, "a fresh install must exit on close");
    m.busy = Ok(false);
    m.connect = true;
    m.login = false;
    assert!(m.page == Page::Guide);
    let mut textures = Textures::default();
    let folder = Path::new("tmp/previews");
    fs::create_dir_all(folder).unwrap();
    for (appearance, suffix) in [
        (theme::Appearance::Dark, "-dark"),
        (theme::Appearance::Light, ""),
    ] {
        m.prefs.appearance = appearance;
        for lang in [Language::En, Language::Cs] {
            m.prefs.language = lang;
            let locale = lang.t("cs", "en");
            for step in 0..=7 {
                m.page = match step {
                    6 => Page::Overview,
                    7 => Page::Preferences,
                    _ => Page::Guide,
                };
                m.desktop.step = step.min(5);
                for (width, scale) in [
                    (585., 1.),
                    (585., 1.25),
                    (806., 2.),
                    (806., 1.5),
                    (1536., 1.),
                ] {
                    let height = 630.;
                    let mut out = egui::FullOutput::default();
                    for _ in 0..3 {
                        let mut raw = RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, height))),
                            ..Default::default()
                        };
                        raw.viewports
                            .get_mut(&egui::ViewportId::ROOT)
                            .unwrap()
                            .native_pixels_per_point = Some(scale);
                        out = ctx.run(raw, |ctx| m.draw(ctx));
                        textures.apply(std::mem::take(&mut out.textures_delta));
                    }
                    let mut has_next = false;
                    for s in &out.shapes {
                        if let egui::Shape::Text(t) = &s.shape {
                            let text = t.galley.text();
                            let r = t.visual_bounding_rect();
                            assert!(
                                r.right() <= width + 1. && r.left() >= -1.,
                                "step={step}, width={width}, {text}, {r:?}"
                            );
                            has_next |= text == lang.t("Pokračovat", "Continue")
                                || text == lang.t("Dokončit", "Finish");
                        }
                    }
                    if width > 585. && step < 6 {
                        assert!(has_next, "missing button, step {step}")
                    }
                    if width == 806. && scale == 1.5 {
                        let shapes = ctx.tessellate(out.shapes, scale);
                        let frame = textures.render(
                            shapes,
                            (width * scale) as u32,
                            (height * scale) as u32,
                            scale,
                        );
                        frame
                            .save(folder.join(format!("{locale}-{step}{suffix}.png")))
                            .unwrap();
                    }
                }
            }
        }
    }
    let d = Desktop {
        tray: true,
        completed: false,
        step: 3,
    };
    d.save(&paths).unwrap();
    assert_eq!(Desktop::read(&paths), d);
    fs::write(paths.home.join("manager.json"), br#"{"step":241}"#).unwrap();
    assert_eq!(Desktop::read(&paths).step, 5);
    assert!(!Desktop::read(&paths).tray);
    let settings = Settings {
        language: Language::En,
        virtual_slots: 8,
        automatic: false,
        ..Settings::default()
    };
    let file = paths.home.join("settings.json");
    settings.write(&file).unwrap();
    fs::remove_file(&file).unwrap();
    fs::write(paths.home.join("manager.json"), b"invalid").unwrap();
    assert!(Settings::read(&file) == settings);
    assert_eq!(Desktop::read(&paths).step, 5);
    assert!(!Desktop::read(&paths).tray);
}
