use super::*;
use std::fs;
#[path = "previews.rs"]
mod previews;
use crate::{theme, Language, Manager, Page, Settings};
use eframe::egui::{self, vec2, Context, Pos2, RawInput, Rect};
use std::io::Cursor;
use zip::{write::SimpleFileOptions, ZipWriter};

fn fixture(id: &str) -> Paths {
    let base = PathBuf::from("tmp").join(format!(
        "správce-{}-{}-{id}",
        std::process::id(),
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let paths = Paths {
        home: base.join("local"),
        orca: base.join("orca"),
    };
    fs::create_dir_all(paths.orca.join("user/default/machine")).unwrap();
    fs::create_dir_all(paths.orca.join("user/123/machine")).unwrap();
    fs::write(paths.orca.join("OrcaSlicer.conf"), "{}").unwrap();
    fs::create_dir_all(&paths.home).unwrap();
    paths
}

fn bundle(paths: &Paths, version: &str, invalid: &str) -> PathBuf {
    let mut helper = vec![0; 128];
    helper[..2].copy_from_slice(b"MZ");
    helper[60] = 68;
    helper[68..74].copy_from_slice(b"PE\0\0\x64\x86");
    let agent = include_str!("../plugin/orca_bridge_plugin_any.py")
        .replace(env!("CARGO_PKG_VERSION"), version)
        .into_bytes();
    let mut preset = include_bytes!("../plugin/OrcaBridge-P1S.json").to_vec();
    if invalid == "profile" {
        preset = b"{}".to_vec()
    }
    let mut manifest = json!({"schema":1,"product":"OrcaBridge","version":version,"sha256":{(AGENT):hash(&agent),(PRESET):hash(&preset),(HELPER):hash(&helper)}});
    if invalid == "hash" {
        helper.push(2)
    }
    if invalid == "version" {
        manifest["version"] = json!("0.9.9")
    }
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in [
        (HELPER, helper),
        (AGENT, agent),
        (PRESET, preset),
        ("manifest.json", data(&manifest).unwrap()),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(&data).unwrap();
    }
    if invalid == "path" {
        zip.start_file("../outside", SimpleFileOptions::default())
            .unwrap();
    }
    let file = paths.home.join(format!("release-{version}-{invalid}.zip"));
    fs::write(&file, zip.finish().unwrap().into_inner()).unwrap();
    file
}
fn idle() -> Result<bool, Error> {
    Ok(false)
}
fn do_change(p: &Paths, op: Action, package: Option<&Package>) -> Result<(), Error> {
    p.change(op, package, &p.inspect()?, idle)
}
#[test]
fn rejects_broken_or_unrelated_packages() {
    let p = fixture("package");
    for err in ["hash", "version", "path", "profile"] {
        assert!(matches!(
            Package::load(&bundle(&p, "0.3.0", err)),
            Err(Error::Package)
        ))
    }
    assert!(matches!(
        Package::load(&bundle(&p, "0.2.0", "")),
        Err(Error::Package)
    ));
}
#[test]
fn full_lifecycle_keeps_user_content() {
    let paths = fixture("cycle");
    let a = Package::load(&bundle(&paths, "0.3.0", "")).unwrap();
    let b = Package::load(&bundle(&paths, "0.4.0", "")).unwrap();
    let pref = paths.home.join("settings.json");
    fs::write(&pref, "{}").unwrap();
    let other = paths.orca.join("user/123/machine/P1S.json");
    fs::write(&other, "original").unwrap();
    let empty = paths.inspect().unwrap();
    assert_eq!(
        paths.change(Action::Apply, Some(&a), &empty, || Ok(true)),
        Err(Error::Busy)
    );
    assert!(!paths.plugin().exists());
    do_change(&paths, Action::Apply, Some(&a)).unwrap();
    assert!(paths.inspect().unwrap().complete());
    let state = paths.plugin().join(STATE);
    let agent = paths.plugin().join(AGENT);
    let mut v = state_value(&fs::read(&state).unwrap()).unwrap();
    v["permissions"] = json!({"threading":true});
    v["capabilities"] = json!([{"OrcaBridge":false}]);
    fs::write(&state, data(&v).unwrap()).unwrap();
    assert!(!paths.inspect().unwrap().enabled);
    do_change(&paths, Action::Enable(true), None).unwrap();
    assert!(paths.inspect().unwrap().enabled);
    assert_eq!(
        state_value(&fs::read(&state).unwrap()).unwrap()["permissions"],
        v["permissions"]
    );
    do_change(&paths, Action::Enable(false), None).unwrap();
    assert!(!paths.inspect().unwrap().enabled);
    do_change(&paths, Action::Apply, Some(&b)).unwrap();
    assert_eq!(fs::read(&agent).unwrap(), b.agent);
    assert!(!paths.inspect().unwrap().enabled);
    assert!(state_value(&fs::read(&state).unwrap()).unwrap()["permissions"].is_null());
    assert_eq!(
        do_change(&paths, Action::Apply, Some(&a)),
        Err(Error::Older)
    );
    assert!(paths
        .backups()
        .read_dir()
        .unwrap()
        .any(|d| fs::read(d.unwrap().path().join(AGENT)).is_ok_and(|bytes| bytes == a.agent)));
    fs::remove_file(paths.profile().unwrap()).unwrap();
    do_change(&paths, Action::Apply, Some(&b)).unwrap();
    assert!(paths.inspect().unwrap().complete());
    fs::write(paths.plugin().join("notes.txt"), "custom").unwrap();
    do_change(&paths, Action::Remove, None).unwrap();
    assert!(!paths.inspect().unwrap().any());
    assert!(paths.plugin().join("notes.txt").is_file());
    assert_eq!(fs::read(other).unwrap(), b"original");
    assert_eq!(fs::read(pref).unwrap(), b"{}");
    let cached = Package::load(&paths.cache()).unwrap();
    do_change(&paths, Action::Apply, Some(&cached)).unwrap();
    assert!(paths.inspect().unwrap().enabled)
}
#[test]
fn rejects_conflicts_and_concurrent_changes() {
    let p = fixture("conflict");
    let pkg = Package::load(&bundle(&p, "0.3.0", "")).unwrap();
    let before = p.inspect().unwrap();
    do_change(&p, Action::Apply, Some(&pkg)).unwrap();
    assert_eq!(
        p.change(Action::Remove, None, &before, idle),
        Err(Error::Changed)
    );
    let helper = p.home.join(HELPER);
    fs::write(&helper, b"modified").unwrap();
    assert_eq!(do_change(&p, Action::Remove, None), Err(Error::Conflict));
    assert_eq!(fs::read(&helper).unwrap(), b"modified");
    fs::write(p.profile().unwrap(), b"{}").unwrap();
    assert_eq!(p.inspect(), Err(Error::Conflict));
    fs::remove_file(p.profile().unwrap()).unwrap();
    fs::create_dir_all(p.orca.join("user/456/machine")).unwrap();
    assert_eq!(p.inspect(), Err(Error::Account));
    assert_eq!(p.select_account("../456"), Err(Error::Account));
    assert_eq!(p.accounts().unwrap(), vec!["123", "456"]);
    p.select_account("456").unwrap();
    assert!(p
        .profile()
        .unwrap()
        .ends_with("456/machine/OrcaBridge P1S 0.4.json"));
    assert!(p.inspect().is_ok());
}
#[test]
fn rollback_if_a_later_file_changes() {
    let p = fixture("rollback");
    let a = p.home.join("a");
    let b = p.home.join("b");
    fs::write(&a, "original").unwrap();
    let changes = [
        Change::new(a.clone(), Some(b"new".to_vec())).unwrap(),
        Change::new(b.clone(), Some(vec![0])).unwrap(),
    ];
    fs::write(&b, "concurrent").unwrap();
    assert_eq!(commit(&changes), Err(Error::Changed));
    assert_eq!(fs::read(&a).unwrap(), b"original");
    assert_eq!(fs::read(&b).unwrap(), b"concurrent")
}
#[test]
fn headless_settings_and_layout() {
    let paths = fixture("layout");
    let pkg = Package::load(&bundle(&paths, "0.3.0", "")).unwrap();
    do_change(&paths, Action::Apply, Some(&pkg)).unwrap();
    let ctx = Context::default();
    let mut app = Manager::new(&ctx, paths.clone());
    app.load(&bundle(&paths, "0.4.0", ""));
    app.busy = Ok(true);
    for appearance in theme::Appearance::ALL {
        for lang in [Language::En, Language::Cs] {
            let old = app.prefs.clone();
            app.prefs.language = lang;
            app.prefs.appearance = appearance;
            app.prefs.automatic = !old.automatic;
            app.prefs.virtual_slots = if lang == Language::Cs { 16 } else { 0 };
            app.save(old);
            assert!(app.prefs == Settings::read(&paths.home.join("settings.json")));
            app.notice = None;
            for (page, action) in [
                (Page::Overview, None),
                (Page::Preferences, None),
                (Page::Maintenance, None),
                (Page::Overview, Some(Action::Apply)),
                (Page::Maintenance, Some(Action::Remove)),
                (Page::Overview, Some(Action::Enable(false))),
            ] {
                app.page = page;
                app.confirm = action;
                for dpi in [1., 1.25, 1.5, 2.] {
                    for w in [585., 790.] {
                        let mut raw = RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, 675.))),
                            ..Default::default()
                        };
                        raw.viewports
                            .get_mut(&egui::ViewportId::ROOT)
                            .unwrap()
                            .native_pixels_per_point = Some(dpi);
                        let out = ctx.run(raw, |ctx| app.draw(ctx));
                        let mut count = 0;
                        let mut labels = Vec::new();
                        for s in &out.shapes {
                            if let egui::Shape::Text(t) = &s.shape {
                                count += 1;
                                let r = t.visual_bounding_rect();
                                labels.push(t.galley.text());
                                assert!(
                                    r.right() <= w + 1. && r.left() >= -1.,
                                    "width={w} dpi={dpi} {:?} {}",
                                    r,
                                    t.galley.text()
                                );
                            }
                        }
                        assert!(count >= 6);
                        if w == 790. && action.is_none() {
                            let button = match page {
                                Page::Guide => "English",
                                Page::Overview => lang.t("Aktualizovat", "Update"),
                                Page::Preferences => "English",
                                Page::Maintenance => lang.t("Odinstalovat…", "Uninstall…"),
                            };
                            assert!(labels.contains(&button), "{labels:?}");
                        }
                        assert!(!ctx.tessellate(out.shapes, out.pixels_per_point).is_empty());
                    }
                }
            }
        }
    }
}

#[test]
#[ignore = "Run after packaging with archives of 0.2.0, 0.3.0 and 0.4.0"]
fn upgrade_real_release_in_sandbox() {
    let p = fixture("upgrade");
    let old = Path::new("archive/0.2.0");
    fs::create_dir_all(p.plugin()).unwrap();
    fs::copy(old.join(AGENT), p.plugin().join(AGENT)).unwrap();
    fs::copy(old.join(HELPER), p.home.join(HELPER)).unwrap();
    fs::copy(old.join(PRESET), p.profile().unwrap()).unwrap();
    fs::write(p.plugin().join(STATE),br#"{"plugin_name":"OrcaBridge","installed_from":"local","installed_version":"0.2.0","enabled":true}"#).unwrap();
    let zip = PathBuf::from(format!(
        "dist/OrcaBridge-{}-windows-x64.zip",
        env!("CARGO_PKG_VERSION")
    ));
    let next = Package::load(&zip).unwrap();
    let prev = Package::load(Path::new("archive/0.3.0/OrcaBridge-0.3.0-windows-x64.zip")).unwrap();
    do_change(&p, Action::Apply, Some(&prev)).unwrap();
    assert_eq!(p.inspect().unwrap().version, Some(Version::new(0, 3, 0)));
    let legacy =
        Package::load(Path::new("archive/0.4.0/OrcaBridge-0.4.0-windows-x64.zip")).unwrap();
    do_change(&p, Action::Apply, Some(&legacy)).unwrap();
    assert_eq!(p.inspect().unwrap().version, Some(Version::new(0, 4, 0)));
    let state = p.plugin().join(STATE);
    let mut m = state_value(&fs::read(&state).unwrap()).unwrap();
    m["permissions"] = json!({"threading":true});
    m["capabilities"] = json!([{"OrcaBridge":true}]);
    fs::write(&state, data(&m).unwrap()).unwrap();
    do_change(&p, Action::Apply, Some(&next)).unwrap();
    let status = p.inspect().unwrap();
    assert!(status.complete() && status.enabled && status.version == Some(next.version));
    let saved = state_value(&fs::read(&state).unwrap()).unwrap();
    assert!(saved["permissions"].is_null());
    assert_eq!(saved["capabilities"], m["capabilities"]);
    assert_eq!(Package::load(&p.cache()).unwrap().agent, next.agent);
    // Upgrades keep the user's existing printer profile byte for byte.
    // The newly packaged preset can have different line endings on Windows.
    assert_eq!(
        fs::read(p.profile().unwrap()).unwrap(),
        fs::read(old.join(PRESET)).unwrap()
    );
    for (key, file) in [
        (HELPER, p.home.join(HELPER)),
        (AGENT, p.plugin().join(AGENT)),
    ] {
        assert_eq!(
            fs::read(file).unwrap(),
            fs::read(Path::new("dist").join(key)).unwrap()
        )
    }
    do_change(&p, Action::Remove, None).unwrap();
    assert!(!p.inspect().unwrap().any())
}
