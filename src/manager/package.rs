//! The manager reads three fixed payloads into memory. No installer or other
//! executable from the archive runs while inspecting or applying an update.
use super::install::Error;
use semver::Version;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::{Cursor, Read},
    path::Path,
};
use zip::ZipArchive;

pub const AGENT: &str = "orca_bridge_plugin_any.py";
pub const HELPER: &str = "OrcaBridge.exe";
pub const PRESET: &str = "OrcaBridge-P1S.json";
pub const STATE: &str = ".install_state.json";
pub const CACHE: &str = "current.zip";
pub const LIMIT: u64 = 64 * 1024 * 1024;

#[derive(Deserialize)]
struct Manifest {
    schema: u32,
    product: String,
    version: String,
    sha256: BTreeMap<String, String>,
}

pub struct Package {
    pub version: Version,
    pub source: String,
    pub digest: String,
    pub archive: Vec<u8>,
    pub helper: Vec<u8>,
    pub agent: Vec<u8>,
    pub preset: Vec<u8>,
}

pub fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}

pub fn profile_matches(b: &[u8]) -> bool {
    serde_json::from_slice::<Value>(b).is_ok_and(|v| {
        v == serde_json::from_str::<Value>(include_str!("../plugin/OrcaBridge-P1S.json")).unwrap()
    })
}

pub fn agent_version(b: &[u8]) -> Option<Version> {
    let s = std::str::from_utf8(b).ok()?;
    let header = s.lines().take(10).collect::<Vec<_>>();
    if !header.contains(&"# name = \"OrcaBridge\"") || !s.contains("AGENT = \"orcabridge\"") {
        return None;
    }
    let v = header
        .iter()
        .find_map(|line| line.strip_prefix("# version = \"")?.strip_suffix('"'))?;
    Version::parse(v).ok()
}

impl Package {
    pub fn load(path: &Path) -> Result<Self, Error> {
        if fs::metadata(path)?.len() > LIMIT {
            return Err(Error::Package);
        }
        let source = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        Self::parse(fs::read(path)?, source).ok_or(Error::Package)
    }
    fn parse(archive: Vec<u8>, source: String) -> Option<Self> {
        let mut zip = ZipArchive::new(Cursor::new(&archive)).ok()?;
        // zip 4 indexes by unique name. Also check the central-directory count.
        let end = archive.get(archive.len().checked_sub(22)?..)?;
        if !end.starts_with(b"PK\x05\x06")
            || u16::from_le_bytes([end[10], end[11]]) as usize != zip.len()
            || zip.len() > 32
            || zip.len() < 4
        {
            return None;
        }
        let mut names = HashSet::new();
        for name in zip.file_names() {
            if name.contains(['/', '\\', ':']) || !names.insert(name.to_ascii_lowercase()) {
                return None;
            }
        }
        let mut read = |name: &str, limit: u64| -> Option<Vec<u8>> {
            let file = zip.by_name(name).ok()?;
            if !file.is_file() || file.is_symlink() || file.size() > limit || file.encrypted() {
                return None;
            }
            let size = file.size();
            let mut out = Vec::new();
            file.take(limit + 1).read_to_end(&mut out).ok()?;
            (out.len() as u64 == size).then_some(out)
        };
        let manifest: Manifest = serde_json::from_slice(&read("manifest.json", 16384)?).ok()?;
        if manifest.product != "OrcaBridge" || manifest.schema != 1 {
            return None;
        }
        let version = Version::parse(&manifest.version).ok()?;
        if !version.pre.is_empty() || !version.build.is_empty() || version < Version::new(0, 3, 0) {
            return None;
        }
        let helper = read(HELPER, LIMIT)?;
        let agent = read(AGENT, 512 * 1024)?;
        let preset = read(PRESET, 64 * 1024)?;
        for (name, data) in [(HELPER, &helper), (AGENT, &agent), (PRESET, &preset)] {
            if !hash(data).eq_ignore_ascii_case(manifest.sha256.get(name)?) {
                return None;
            }
        }
        if agent_version(&agent).as_ref() != Some(&version)
            || !profile_matches(&preset)
            || !helper.starts_with(b"MZ")
        {
            return None;
        }
        let pe = u32::from_le_bytes(helper.get(60..64)?.try_into().ok()?) as usize;
        if helper.get(pe..pe + 6)? != b"PE\0\0\x64\x86" {
            return None;
        }
        let digest = hash(&archive);
        Some(Self {
            version,
            source,
            digest,
            archive,
            helper,
            agent,
            preset,
        })
    }
}
