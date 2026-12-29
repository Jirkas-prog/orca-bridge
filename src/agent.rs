//! Local request/response transport for Orca's PrinterAgentBase.
//! The selected plate comes exclusively from PrintParams, never from 'latest'.
use crate::{
    ams::mapping,
    connect::{self, Phase},
    home,
    job::{self, Problem},
    view, Settings,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    io::{self, BufRead, Read, Write},
    path::{Path, PathBuf},
    sync::mpsc,
    time::Duration,
};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Snapshot {},
    Plate {
        path: PathBuf,
        use_ams: bool,
        mapping: Vec<i32>,
        title: String,
        #[serde(default)]
        import_only: bool,
    },
}

fn snapshot(prefs: &Settings) -> Value {
    json!({"ok":true,"available":connect::exe().is_some(),"virtual_slots":prefs.virtual_slots})
}
fn is_plate(path: &Path) -> bool {
    let local = matches!(path.components().next(), Some(std::path::Component::Prefix(p)) if matches!(p.kind(), std::path::Prefix::Disk(_)));
    local
        && path.is_absolute()
        && !path
            .components()
            .any(|c| c == std::path::Component::ParentDir)
        && path
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|s| s.eq_ignore_ascii_case("Metadata"))
        && path
            .file_name()
            .and_then(|s| s.to_str())
            .and_then(|s| s.strip_prefix('.'))
            .and_then(|s| s.strip_suffix(".3mf"))
            .and_then(|s| s.split_once('.'))
            .is_some_and(|(pid, plate)| {
                [pid, plate]
                    .iter()
                    .all(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            })
}

fn process(req: Request, prefs: &Settings) -> Result<Value, Problem> {
    let Request::Plate {
        path,
        use_ams,
        mapping: slots,
        title,
        import_only,
    } = req
    else {
        return Ok(snapshot(prefs));
    };
    if !is_plate(&path) {
        return Err(Problem::Read);
    }
    let slot = mapping(use_ams, &slots)?;
    let mut plate = job::load(&path)?;
    if !title.trim().is_empty() {
        plate.name = job::stem(&title)
    }
    let (tx, rx) = mpsc::channel();
    let automatic = prefs.automatic && !import_only;
    std::thread::spawn(move || connect::handoff(plate, slot, automatic, tx));
    // The result only describes handoff. Never report that a print started.
    // A fallback keeps the imported file open for review.
    let mut opened = false;
    while let Ok(phase) = rx.recv_timeout(Duration::from_secs(40)) {
        match phase {
            Phase::Import | Phase::Options | Phase::Choosing => opened = true,
            Phase::Verified => return Ok(json!({"ok":true,"result":"slot_verified"})),
            Phase::Manual => return Ok(json!({"ok":true,"result":"review_import"})),
            Phase::Failed(e) if !opened => return Err(e),
            Phase::Failed(_) => break,
            Phase::Opening => (),
        }
    }
    if opened {
        Ok(json!({"ok":true,"result":"review_import"}))
    } else {
        Err(Problem::Timeout)
    }
}
pub fn serve() -> i32 {
    let prefs = Settings::read(&home().join("settings.json"));
    let mut line = String::new();
    let read = io::stdin().lock().take(16385).read_line(&mut line);
    let result = if read.is_ok() && line.len() <= 16384 {
        serde_json::from_str::<Request>(&line)
            .map_err(|_| Problem::Read)
            .and_then(|r| process(r, &prefs))
    } else {
        Err(Problem::Read)
    };
    let code = if result.is_ok() { 0 } else { 2 };
    let msg =
        result.unwrap_or_else(|e| json!({"ok":false,"error":view::problem(e,prefs.language)}));
    let _ = writeln!(io::stdout().lock(), "{msg}");
    code
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshot_uses_only_configuration() {
        let mut p = Settings::default();
        assert_eq!(snapshot(&p)["virtual_slots"], 4);
        for n in 0..=16 {
            p.virtual_slots = n;
            assert_eq!(snapshot(&p)["virtual_slots"], n)
        }
    }
    #[test]
    fn require_explicit_job() {
        assert!(is_plate(Path::new(
            r"C:\T\orcaslicer_model\abc\Metadata\.77.0.3mf"
        )));
        assert!(!is_plate(Path::new(
            r"C:\T\orcaslicer_model\abc\Metadata\.77.0.config.3mf"
        )));
        assert!(!is_plate(Path::new(r"C:\T\older.gcode.3mf")));
        assert!(serde_json::from_str::<Request>(r#"{"op":"snapshot","print":true}"#).is_err());
        assert!(serde_json::from_str::<Request>(r#"{"op":"plate","mapping":[1]}"#).is_err());
    }
}
