//! Only the official local import URI and visible Connect controls are used.
//! There is deliberately no action for sending a print or dismissing a warning.
use crate::{
    ams::Slot,
    job::{self, Job, Problem},
};
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::Sender,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use windows::{
    core::{w, PCWSTR, PWSTR},
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, POINT, WPARAM},
        Graphics::Gdi::ScreenToClient,
        System::{Com::*, Threading::*},
        UI::{Accessibility::*, WindowsAndMessaging::*},
    },
};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Opening,
    Import,
    Options,
    Choosing,
    Verified,
    Manual,
    Failed(Problem),
}
#[cfg(not(feature = "offline-test"))]
pub use crate::settings::connect_exe as exe;
#[cfg(feature = "offline-test")]
pub fn exe() -> Option<PathBuf> {
    let path = std::env::current_exe()
        .ok()?
        .with_file_name("OrcaBridgeFixture.exe");
    path.is_file().then_some(path)
}
fn link(file: &str, name: &str) -> String {
    let enc = |s: &str| utf8_percent_encode(s, NON_ALPHANUMERIC).to_string();
    format!(
        "bambu-connect://import-file?path={}&name={}&version=1.0.0",
        enc(file),
        enc(name)
    )
}
fn stage(job: &Job, slot: &str) -> Result<(PathBuf, String), Problem> {
    if job::stamp(&job.file) != Some(job.stamp) {
        return Err(Problem::Changed);
    }
    let base = crate::home().join("outbox");
    fs::create_dir_all(&base).map_err(|_| Problem::Copy)?;
    // A unique name binds all subsequent UI checks to this one import.
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_micros();
    let label = format!(
        "{}_{}_{:06x}",
        job::stem(&job.name).chars().take(33).collect::<String>(),
        slot,
        nonce & 0xffffff
    );
    let dst = base.join(format!("{label}.gcode.3mf"));
    let mut source = fs::File::open(&job.file).map_err(|_| Problem::Read)?;
    let mut out = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&dst)
        .map_err(|_| Problem::Copy)?;
    let write = std::io::copy(&mut source, &mut out);
    drop(out);
    if write.ok() != Some(job.stamp.0)
        || job::stamp(&job.file) != Some(job.stamp)
        || !job::load(&dst).is_ok_and(|j| {
            j.digest == job.digest
                && j.material == job.material
                && j.machine == job.machine
                && j.nozzle == job.nozzle
        })
    {
        let _ = fs::remove_file(&dst);
        return Err(Problem::Changed);
    }
    Ok((dst, label))
}
fn target_label(slots: &[Slot]) -> String {
    match slots {
        [] => "Connect".into(),
        many if many.len() > 16 => "Multi".into(),
        _ => slots
            .iter()
            .copied()
            .map(Slot::label)
            .collect::<Vec<_>>()
            .join("-"),
    }
}
pub fn handoff(job: Job, slots: Vec<Slot>, automatic: bool, tx: Sender<Phase>) {
    let result = (|| -> Result<Phase, Problem> {
        let target = target_label(&slots);
        let path = exe().ok_or(Problem::NoConnect)?;
        let (file, name) = stage(&job, &target)?;
        let uri = link(file.to_str().ok_or(Problem::Read)?, &name);
        Command::new(&path)
            .arg(uri)
            .spawn()
            .map_err(|_| Problem::NoConnect)?;
        if !automatic || job.filament_count != 1 || slots.len() > 1 {
            return Ok(Phase::Manual);
        }
        let _ = tx.send(Phase::Import);
        let request = Request {
            path: &path,
            file: &file,
            name: &name,
            slot: if matches!(slots.as_slice(), [Slot::Ams(_)]) {
                &target
            } else {
                ""
            },
            material: &job.material,
        };
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED)
                .ok()
                .map_err(|_| Problem::Auto)?;
            let result = run(&request, &tx);
            CoUninitialize();
            result
        }
    })();
    let _ = tx.send(result.unwrap_or_else(Phase::Failed));
}
struct Request<'a> {
    path: &'a Path,
    file: &'a Path,
    name: &'a str,
    slot: &'a str,
    material: &'a str,
}
struct Node {
    el: IUIAutomationElement,
    kind: UIA_CONTROLTYPE_ID,
    name: String,
}
unsafe fn window(path: &Path) -> Option<HWND> {
    #[cfg(feature = "offline-test")]
    let title = w!("OrcaBridge offline simulator");
    #[cfg(not(feature = "offline-test"))]
    let title = w!("Bambu Connect (Beta)");
    let hwnd = FindWindowW(PCWSTR::null(), title).ok()?;
    if GetForegroundWindow() != hwnd {
        return None;
    }
    let mut id = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut id));
    let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
    let mut buf = [0u16; 2048];
    let mut size = buf.len() as u32;
    let found = QueryFullProcessImageNameW(
        handle,
        PROCESS_NAME_FORMAT(0),
        PWSTR(buf.as_mut_ptr()),
        &mut size,
    );
    let _ = CloseHandle(handle);
    found.ok()?;
    let actual = String::from_utf16_lossy(&buf[..size as usize]);
    actual
        .eq_ignore_ascii_case(&path.to_string_lossy())
        .then_some(hwnd)
}
unsafe fn nodes(ui: &IUIAutomation, h: HWND) -> windows::core::Result<Vec<Node>> {
    let root = ui.ElementFromHandle(h)?;
    let cache = ui.CreateCacheRequest()?;
    cache.AddProperty(UIA_NamePropertyId)?;
    cache.AddProperty(UIA_ControlTypePropertyId)?;
    let list = root.FindAllBuildCache(TreeScope_Descendants, &ui.CreateTrueCondition()?, &cache)?;
    let mut result = Vec::new();
    for i in 0..list.Length()?.min(800) {
        let el = list.GetElement(i)?;
        let name = el.CachedName()?.to_string();
        let kind = el.CachedControlType()?;
        if !name.is_empty() {
            result.push(Node { el, kind, name })
        }
    }
    Ok(result)
}
fn only(mut nodes: impl Iterator<Item = usize>) -> Option<usize> {
    let index = nodes.next()?;
    nodes.next().is_none().then_some(index)
}
fn mapping_label(label: &str) -> bool {
    let Some((id, _)) = label.split_once(' ') else {
        return false;
    };
    matches!(id, "Ext" | "External" | "--" | "?")
        || matches!(id.as_bytes(), [b'A'..=b'D', b'1'..=b'4'])
}
fn choice(names: &[&str], slot: &str, kind: &str) -> Result<usize, Problem> {
    let unit = format!("AMS-{}", slot.chars().next().ok_or(Problem::Slot)?);
    let start = names.iter().position(|&s| s == unit).ok_or(Problem::Slot)?;
    let end = names
        .iter()
        .enumerate()
        .skip(start + 1)
        .find(|(_, s)| s.starts_with("AMS-") || **s == "External")
        .map(|(i, _)| i)
        .unwrap_or(names.len());
    let idx = only((start + 1..end).filter(|&i| names[i] == slot)).ok_or(Problem::Slot)?;
    if idx + 1 >= end || !names[idx + 1].eq_ignore_ascii_case(kind) {
        return Err(Problem::Mismatch);
    }
    Ok(idx)
}
unsafe fn invoke(n: &Node, h: HWND) -> Result<(), Problem> {
    // Both dialogs use the name "confirm". Only the import button is eligible.
    if !matches!(n.name.as_str(), "Import Gcode 3MF" | "confirm" | "Print")
        || n.kind != UIA_ButtonControlTypeId
        || GetForegroundWindow() != h
        || !n.el.CurrentIsEnabled().is_ok_and(|b| b.as_bool())
        || n.el.CurrentIsOffscreen().map_or(true, |b| b.as_bool())
        || n.el.CurrentName().map_or(true, |s| s != n.name.as_str())
    {
        return Err(Problem::Auto);
    }
    if let Ok(p) =
        n.el.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
    {
        return p.Invoke().map_err(|_| Problem::Auto);
    }
    let p =
        n.el.GetCurrentPatternAs::<IUIAutomationLegacyIAccessiblePattern>(
            UIA_LegacyIAccessiblePatternId,
        )
        .map_err(|_| Problem::Auto)?;
    p.DoDefaultAction().map_err(|_| Problem::Auto)
}
// Electron exposes the non-button swatches as plain text. Hit-test their live
// rectangles inside this verified, foreground Connect window only. No fixed coordinates.
unsafe fn swatch(ui: &IUIAutomation, h: HWND, n: &Node, list: &[Node]) -> Result<(), Problem> {
    if !(mapping_label(&n.name) || matches!(n.name.as_str(), "A1" | "A2" | "A3" | "A4")) {
        return Err(Problem::Slot);
    }
    let rect = n.el.CurrentBoundingRectangle().map_err(|_| Problem::Slot)?;
    if rect.right <= rect.left || rect.bottom <= rect.top {
        return Err(Problem::Slot);
    }
    let mut pt = POINT {
        x: (rect.left + rect.right) / 2,
        y: (rect.top + rect.bottom) / 2,
    };
    for btn in list.iter().filter(|x| x.kind == UIA_ButtonControlTypeId) {
        if let Ok(b) = btn.el.CurrentBoundingRectangle() {
            if pt.x >= b.left - 4
                && pt.x <= b.right + 4
                && pt.y >= b.top - 4
                && pt.y <= b.bottom + 4
            {
                return Err(Problem::Slot);
            }
        }
    }
    let hit = ui.ElementFromPoint(pt).map_err(|_| Problem::Slot)?;
    let walker = ui.ControlViewWalker().map_err(|_| Problem::Slot)?;
    let mut test = hit;
    let mut found = false;
    for _ in 0..5 {
        if ui.CompareElements(&test, &n.el).is_ok_and(|b| b.as_bool()) {
            found = true;
            break;
        }
        if let Ok(parent) = walker.GetParentElement(&test) {
            test = parent
        } else {
            break;
        }
    }
    let child = WindowFromPoint(pt);
    if !found
        || GetForegroundWindow() != h
        || GetAncestor(child, GA_ROOT) != h
        || !ScreenToClient(child, &mut pt).as_bool()
        || !(0..32768).contains(&pt.x)
        || !(0..32768).contains(&pt.y)
    {
        return Err(Problem::Slot);
    }
    let pos = LPARAM(((pt.y << 16) | pt.x) as isize);
    PostMessageW(child, WM_MOUSEMOVE, WPARAM(0), pos).map_err(|_| Problem::Auto)?;
    PostMessageW(child, WM_LBUTTONDOWN, WPARAM(1), pos).map_err(|_| Problem::Auto)?;
    PostMessageW(child, WM_LBUTTONUP, WPARAM(0), pos).map_err(|_| Problem::Auto)
}
unsafe fn run(req: &Request<'_>, tx: &Sender<Phase>) -> Result<Phase, Problem> {
    let ui: IUIAutomation =
        CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).map_err(|_| Problem::Auto)?;
    let start = Instant::now();
    let mut phase = Phase::Import;
    let mut options_requested = false;
    let mut slot_opened = false;
    let mut chosen = false;
    let mut seen = false;
    let mut ready_at = None;
    let file_label = format!("{}.3mf", req.name);
    let wanted = format!("{} {}", req.slot, req.material);
    while start.elapsed() < Duration::from_secs(22) {
        thread::sleep(Duration::from_millis(210));
        let Some(hwnd) = window(req.path) else {
            if seen {
                return Err(Problem::Auto);
            }
            continue;
        };
        seen = true;
        let Ok(all) = nodes(&ui, hwnd) else { continue };
        let names = all.iter().map(|n| n.name.as_str()).collect::<Vec<_>>();
        let has = |s: &str| names.contains(&s);
        let file_ok = has(&file_label) || has(req.name) || has(&format!("{}.gcode.3mf", req.name));
        let button = |name: &str| {
            only(
                all.iter()
                    .enumerate()
                    .filter(|(_, n)| n.kind == UIA_ButtonControlTypeId && n.name == name)
                    .map(|(i, _)| i),
            )
        };
        if phase == Phase::Import {
            if file_ok && !has("Cancel") {
                phase = Phase::Options;
                let _ = tx.send(phase);
                continue;
            }
            let own = names
                .iter()
                .any(|name| name.eq_ignore_ascii_case(&req.file.to_string_lossy()));
            if own
                && has("Import Gcode 3MF")
                && has("Cancel")
                && !has("Send")
                && !has("Send to print")
            {
                if let Some(i) = button("confirm").or_else(|| button("Import Gcode 3MF")) {
                    if all[i].name == "confirm" && names.get(i + 1) != Some(&"Import Gcode 3MF") {
                        return Err(Problem::Auto);
                    }
                    invoke(&all[i], hwnd)?;
                    phase = Phase::Options;
                    let _ = tx.send(phase);
                }
            }
            continue;
        }
        if !file_ok {
            continue;
        }
        if !options_requested
            && !has("Cancel")
            && !has("Send")
            && has("Compatible Printer")
            && has("Nozzle Diameter")
            && has(req.material)
        {
            if let Some(i) = button("Print") {
                invoke(&all[i], hwnd)?;
                if req.slot.is_empty() {
                    return Ok(Phase::Manual);
                }
                options_requested = true;
                phase = Phase::Choosing;
                let _ = tx.send(phase);
            }
            continue;
        }
        if !options_requested || !has("Refresh Printers") || !has("Print Options") || !has("Send") {
            continue;
        }
        if ready_at.get_or_insert_with(Instant::now).elapsed() < Duration::from_millis(780) {
            continue;
        }
        let Some(i) = only(
            all.iter()
                .enumerate()
                .filter(|(_, n)| n.kind == UIA_GroupControlTypeId && mapping_label(&n.name))
                .map(|(i, _)| i),
        ) else {
            continue;
        };
        if names.iter().any(|s| s.starts_with("AMS-")) {
            if !slot_opened || chosen {
                continue;
            }
            let idx = choice(&names, req.slot, req.material)?;
            if all[idx].kind != UIA_TextControlTypeId {
                return Err(Problem::Slot);
            }
            swatch(&ui, hwnd, &all[idx], &all)?;
            chosen = true;
        } else if all[i].name.eq_ignore_ascii_case(&wanted) {
            return Ok(Phase::Verified);
        } else if !slot_opened {
            swatch(&ui, hwnd, &all[i], &all)?;
            slot_opened = true;
        }
    }
    Err(if options_requested {
        Problem::Slot
    } else {
        Problem::Timeout
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn virtual_labels_and_connect_groups() {
        assert_eq!(
            target_label(&[Slot::Ams(2), Slot::External, Slot::Ams(12)]),
            "A3-Ext-D1"
        );
        assert_eq!(target_label(&[Slot::External]), "Ext");
        assert_eq!(
            choice(&["AMS-A", "A1", "PLA", "AMS-D", "D4", "ASA"], "D4", "ASA"),
            Ok(4)
        );
        assert!(mapping_label("D4 ASA"));
    }
    #[test]
    fn slot_must_match() {
        let n = [
            "A2", "PLA", "AMS-A", "A1", "Empty", "A2", "PLA", "A3", "ASA", "External", "A2", "PLA",
        ];
        assert_eq!(choice(&n, "A2", "PLA"), Ok(5));
        assert_eq!(choice(&n, "A3", "PLA"), Err(Problem::Mismatch));
        assert_eq!(choice(&n, "A1", "PLA"), Err(Problem::Mismatch));
        assert_eq!(choice(&n, "A4", "PLA"), Err(Problem::Slot));
        assert!(!mapping_label("Send"));
        assert!(!mapping_label("confirm"));
    }
    #[test]
    fn uri_is_encoded() {
        let uri = link(r"C:\Tisk A & B\žluť.3mf", "A&print=1");
        assert!(uri.contains("%C5%BE"));
        assert!(!uri.contains("&print="));
        assert_eq!(uri.matches('&').count(), 2);
        assert!(uri.ends_with("version=1.0.0"));
    }
}
