use roxmltree::Document;
use std::{
    fs::{self, File},
    io::{Read, Seek},
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};
use zip::ZipArchive;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Problem {
    Read,
    Unsliced,
    MultiPlate,
    Corrupt,
    Changed,
    Outside,
    NoConnect,
    Auto,
    Slot,
    Mismatch,
    Timeout,
    Missing,
    Save,
    Copy,
}

#[derive(Clone, Debug)]
pub struct Job {
    pub file: PathBuf,
    pub name: String,
    pub machine: String,
    pub nozzle: String,
    pub bed: String,
    pub grams: f32,
    pub seconds: u32,
    pub material: String,
    pub filament_count: usize,
    pub color: Option<[u8; 3]>,
    pub thumbnail: Vec<u8>,
    pub warning: bool,
    pub stamp: (u64, SystemTime),
    pub digest: md5::Digest,
}
pub fn color(s: &str) -> Option<[u8; 3]> {
    let c = s.trim_start_matches('#');
    if !(c.len() == 6 || c.len() == 8) || !c.is_ascii() {
        return None;
    }
    let n = u32::from_str_radix(&c[..6], 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}
pub fn stamp(p: &Path) -> Option<(u64, SystemTime)> {
    let m = fs::metadata(p).ok()?;
    Some((m.len(), m.modified().ok()?))
}
fn entry<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    path: &str,
    max: u64,
) -> Result<Vec<u8>, Problem> {
    let f = zip.by_name(path).map_err(|_| Problem::Unsliced)?;
    if f.size() > max {
        return Err(Problem::Corrupt);
    }
    let mut v = vec![];
    f.take(max + 1)
        .read_to_end(&mut v)
        .map_err(|_| Problem::Corrupt)?;
    if v.len() as u64 > max {
        return Err(Problem::Corrupt);
    }
    Ok(v)
}
pub fn stem(name: &str) -> String {
    let base = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("Orca");
    let mut s = base;
    for ext in [".3mf", ".gcode", ".step", ".stp", ".stl", ".obj"] {
        if s.to_ascii_lowercase().ends_with(ext) {
            s = &s[..s.len() - ext.len()]
        }
    }
    let clean: String = s
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || " .-_()".contains(c) {
                c
            } else {
                '_'
            }
        })
        .take(48)
        .collect();
    let clean = clean.trim_matches([' ', '.']);
    if clean.is_empty() {
        "Orca".to_owned()
    } else {
        clean.to_string()
    }
}
pub fn load(path: &Path) -> Result<Job, Problem> {
    let before = stamp(path).ok_or(Problem::Read)?;
    if before.0 > 1024 * 1024 * 1024
        || !path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("3mf"))
    {
        return Err(Problem::Unsliced);
    }
    let file = File::open(path).map_err(|_| Problem::Read)?;
    let mut zip = ZipArchive::new(file).map_err(|_| Problem::Corrupt)?;
    if zip.len() > 2048 {
        return Err(Problem::Corrupt);
    }
    let xml = entry(&mut zip, "Metadata/slice_info.config", 2_000_000)?;
    let doc = Document::parse(std::str::from_utf8(&xml).map_err(|_| Problem::Corrupt)?)
        .map_err(|_| Problem::Corrupt)?;
    let mut plates = doc.descendants().filter(|n| n.has_tag_name("plate"));
    let plate = plates.next().ok_or(Problem::Unsliced)?;
    if plates.next().is_some()
        || zip
            .file_names()
            .filter(|n| n.to_ascii_lowercase().ends_with(".gcode"))
            .count()
            > 1
    {
        return Err(Problem::MultiPlate);
    }
    let meta = |key: &str| {
        plate
            .children()
            .find(|n| n.has_tag_name("metadata") && n.attribute("key") == Some(key))
            .and_then(|n| n.attribute("value"))
            .unwrap_or_default()
    };
    if meta("outside") == "true" {
        return Err(Problem::Outside);
    }
    let filaments: Vec<_> = plate
        .children()
        .filter(|n| n.has_tag_name("filament"))
        .take(65)
        .collect();
    let first = filaments.first().ok_or(Problem::Unsliced)?;
    let filament_count = filaments.len();
    if filament_count > 64 {
        return Err(Problem::Corrupt);
    }
    let types = filaments
        .iter()
        .map(|f| {
            f.attribute("type")
                .unwrap_or_default()
                .trim()
                .to_uppercase()
        })
        .collect::<Vec<_>>();
    if types
        .iter()
        .any(|s| s.is_empty() || s.len() > 128 || s.chars().any(|c| c.is_control()))
    {
        return Err(Problem::Corrupt);
    }
    let material = types.join(" + ");
    let color = color(first.attribute("color").unwrap_or(""));
    let index = meta("index").parse::<u16>().unwrap_or(1);
    let prefix = format!("Metadata/plate_{index}");
    let gc = format!("{prefix}.gcode");
    let digest = {
        let f = zip.by_name(&gc).map_err(|_| Problem::Unsliced)?;
        if f.size() == 0 || f.size() > 1024 * 1024 * 1024 {
            return Err(Problem::Corrupt);
        }
        let mut ctx = md5::Context::new();
        let size = std::io::copy(&mut f.take(1024 * 1024 * 1024 + 1), &mut ctx)
            .map_err(|_| Problem::Corrupt)?;
        if size == 0 || size > 1024 * 1024 * 1024 {
            return Err(Problem::Corrupt);
        }
        ctx.finalize()
    };
    let checksum = format!("{gc}.md5");
    if zip.index_for_name(&checksum).is_some() {
        let value = entry(&mut zip, &checksum, 128)?;
        if !String::from_utf8_lossy(&value)
            .trim_matches(['\0', ' ', '\r', '\n'])
            .eq_ignore_ascii_case(&format!("{digest:x}"))
        {
            return Err(Problem::Corrupt);
        }
    }
    let thumbnail = entry(&mut zip, &format!("{prefix}.png"), 4_000_000).unwrap_or_default();
    let config = entry(&mut zip, "Metadata/project_settings.config", 4_000_000)
        .ok()
        .and_then(|v| serde_json::from_slice::<serde_json::Value>(&v).ok())
        .unwrap_or_default();
    let machine = config["printer_model"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| match meta("printer_model_id") {
            "C12" => "Bambu Lab P1S",
            s => s,
        })
        .to_owned();
    let bed = config["curr_bed_type"].as_str().unwrap_or("—").to_owned();
    let title = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let name = if title.starts_with('.') {
        let objects: Vec<_> = plate
            .children()
            .filter(|n| n.has_tag_name("object") && n.attribute("skipped") != Some("true"))
            .collect();
        if objects.len() == 1 {
            stem(objects[0].attribute("name").unwrap_or("Orca"))
        } else {
            format!("Orca • {}", objects.len())
        }
    } else {
        stem(title)
    };
    let warning = plate.children().any(|n| n.has_tag_name("warning"));
    let seconds = meta("prediction").parse().unwrap_or(0);
    let grams = meta("weight")
        .replace(',', ".")
        .parse::<f32>()
        .ok()
        .filter(|n| n.is_finite() && *n > 0.)
        .unwrap_or(0.);
    let nozzle = meta("nozzle_diameters").to_string();
    if stamp(path) != Some(before) {
        return Err(Problem::Changed);
    }
    Ok(Job {
        file: path.to_owned(),
        name,
        machine,
        nozzle,
        bed,
        grams,
        seconds,
        material,
        filament_count,
        color,
        thumbnail,
        warning,
        stamp: before,
        digest,
    })
}
fn files(dir: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|f| f.file_type().is_ok_and(|t| !t.is_symlink()))
        .map(|f| f.path())
}
pub fn recent(folder: Option<&Path>) -> Option<PathBuf> {
    let now = SystemTime::now();
    let candidates: Vec<_> = if let Some(dir) = folder {
        files(dir)
            .filter(|p| {
                p.file_name()
                    .is_some_and(|f| f.to_string_lossy().to_lowercase().ends_with(".gcode.3mf"))
            })
            .collect()
    } else {
        files(&std::env::temp_dir().join("orcaslicer_model"))
            .flat_map(|d| files(&d))
            .flat_map(|d| files(&d.join("Metadata")))
            .filter(|p| {
                let s = p.file_name().unwrap_or_default().to_string_lossy();
                if !s.starts_with('.') || !s.ends_with(".3mf") || s.contains("config") {
                    return false;
                }
                let Some((_, t)) = stamp(p) else { return false };
                if now.duration_since(t).unwrap_or_default() > Duration::from_secs(86400) {
                    return false;
                }
                stamp(&p.with_extension("gcode")).is_some_and(|(_, g)| g <= t)
            })
            .collect()
    };
    candidates
        .into_iter()
        .filter(|p| p.is_file())
        .filter_map(|p| Some((stamp(&p)?.1, p)))
        .max()
        .map(|p| p.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, io::Write};
    #[test]
    fn file_and_color() {
        assert_eq!(color("FF8000FF"), Some([255, 128, 0]));
        assert_eq!(color("#000001"), Some([0, 0, 1]));
        assert_eq!(color("♥♥"), None);
        assert_eq!(stem("Žluťoučký držák.gcode.3mf"), "Žluťoučký držák");
    }
    #[test]
    fn archives() {
        let dir = env::current_dir()
            .unwrap()
            .join("tmp")
            .join(format!("case{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("sample.gcode.3mf");
        let make = |body: &str, hash: &str| {
            let mut z = zip::ZipWriter::new(File::create(&p).unwrap());
            for (k, v) in [
                ("Metadata/slice_info.config", body),
                ("Metadata/plate_1.gcode", "G1"),
                ("Metadata/plate_1.gcode.md5", hash),
            ] {
                z.start_file(k, zip::write::SimpleFileOptions::default())
                    .unwrap();
                z.write_all(v.as_bytes()).unwrap();
            }
            z.finish().unwrap();
        };
        let single = r#"<config><plate><filament type="PLA"/></plate></config>"#;
        make(single, "bad");
        assert_eq!(load(&p).unwrap_err(), Problem::Corrupt);
        make(single, &format!("{:x}", md5::compute("G1")));
        assert_eq!(load(&p).unwrap().material, "PLA");
        make("<config/>", "");
        assert_eq!(load(&p).unwrap_err(), Problem::Unsliced);
        make("<config><plate/><plate/></config>", "");
        assert_eq!(load(&p).unwrap_err(), Problem::MultiPlate);
        make("<config><plate><filament/><filament/></plate></config>", "");
        assert_eq!(load(&p).unwrap_err(), Problem::Corrupt);
        make(
            r#"<config><plate><filament type="PLA"/><filament type="PETG"/></plate></config>"#,
            &format!("{:x}", md5::compute("G1")),
        );
        assert_eq!(load(&p).unwrap().filament_count, 2);
        assert_eq!(recent(Some(&dir)), Some(p.clone()));
        fs::remove_file(p).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
