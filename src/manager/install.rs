use super::package::*;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
use semver::Version;
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::SystemTime,
};
use windows::Win32::{
    Foundation::{CloseHandle, ERROR_NO_MORE_FILES},
    System::Diagnostics::ToolHelp::*,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Package,
    Older,
    Conflict,
    Account,
    Orca,
    Busy,
    Check,
    Files,
    Rollback,
    Changed,
    Save,
    Folder,
    Startup,
    Link,
    Tray,
}

impl From<io::Error> for Error {
    fn from(_: io::Error) -> Self {
        Self::Files
    }
}

pub fn running() -> Result<bool, Error> {
    // Enumerate executable names only. No window, printer or network queries.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).map_err(|_| Error::Check)?;
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut next = Process32FirstW(snap, &mut entry);
        let result = loop {
            if let Err(e) = next {
                break if e.code() == ERROR_NO_MORE_FILES.to_hresult() {
                    Ok(false)
                } else {
                    Err(Error::Check)
                };
            }
            let name = String::from_utf16_lossy(&entry.szExeFile).to_ascii_lowercase();
            if matches!(
                name.trim_end_matches('\0'),
                "orca-slicer.exe" | "orcaslicer.exe" | "orcabridge.exe"
            ) {
                break Ok(true);
            }
            next = Process32NextW(snap, &mut entry);
        };
        let _ = CloseHandle(snap);
        result
    }
}

#[derive(Clone, Debug)]
pub struct Paths {
    pub home: PathBuf,
    pub orca: PathBuf,
}
#[derive(Default, Debug, PartialEq, Clone)]
pub struct Status {
    pub version: Option<Version>,
    pub enabled: bool,
    pub helper: bool,
    pub preset: bool,
    pub agent: bool,
    pub state: bool,
}
impl Status {
    pub fn complete(&self) -> bool {
        self.agent && self.helper && self.preset && self.state
    }
    pub fn any(&self) -> bool {
        self.helper || self.agent || self.preset || self.state
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Apply,
    Enable(bool),
    Remove,
}

fn read(path: &Path) -> Result<Option<Vec<u8>>, Error> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_file() && m.len() <= LIMIT => Ok(Some(fs::read(path)?)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        _ => Err(Error::Conflict),
    }
}
fn state_value(bytes: &[u8]) -> Result<Value, Error> {
    let s: Value = serde_json::from_slice(bytes).map_err(|_| Error::Conflict)?;
    if s["plugin_name"] != "OrcaBridge" || !s["enabled"].is_boolean() {
        return Err(Error::Conflict);
    }
    Ok(s)
}
fn data(value: &Value) -> Result<Vec<u8>, Error> {
    serde_json::to_vec_pretty(value).map_err(|_| Error::Files)
}

impl Paths {
    pub fn detect() -> Self {
        Self {
            home: super::home(),
            orca: PathBuf::from(std::env::var_os("APPDATA").expect("APPDATA")).join("OrcaSlicer"),
        }
    }

    pub fn cache(&self) -> PathBuf {
        self.home.join(CACHE)
    }
    pub fn backups(&self) -> PathBuf {
        self.home.join("backups")
    }
    fn plugin(&self) -> PathBuf {
        self.orca.join("orca_plugins").join(AGENT)
    }
    // Only offer existing child directories, never a path supplied by a
    // package. A single existing OrcaBridge profile always takes precedence.
    pub fn accounts(&self) -> Result<Vec<String>, Error> {
        let mut choices = Vec::new();
        for entry in fs::read_dir(self.orca.join("user")).map_err(|_| Error::Account)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() || entry.file_name() == "default" {
                continue;
            }
            let machine = entry.path().join("machine");
            if machine.symlink_metadata().is_ok_and(|m| m.is_dir()) {
                if let Ok(name) = entry.file_name().into_string() {
                    choices.push(name);
                }
            }
        }
        choices.sort();
        Ok(choices)
    }
    pub fn select_account(&self, name: &str) -> Result<(), Error> {
        if !self.accounts()?.iter().any(|id| id == name) {
            return Err(Error::Account);
        }
        fs::create_dir_all(&self.home)?;
        fs::write(
            self.home.join("account.json"),
            serde_json::to_vec(name).map_err(|_| Error::Save)?,
        )?;
        Ok(())
    }
    fn profile(&self) -> Result<PathBuf, Error> {
        if !self.orca.join("OrcaSlicer.conf").is_file() {
            return Err(Error::Orca);
        }
        let mut users = Vec::new();
        let mut existing = Vec::new();
        let mut default = None;
        for entry in fs::read_dir(self.orca.join("user")).map_err(|_| Error::Account)? {
            let entry = entry?;
            let dir = entry.path().join("machine");
            if !entry.file_type()?.is_dir() || !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
                continue;
            }
            let file = dir.join("OrcaBridge P1S 0.4.json");
            if file.try_exists()? {
                existing.push(file.clone())
            }
            if entry.file_name() == "default" {
                default = Some(file)
            } else {
                users.push(file)
            }
        }
        match (existing.len(), users.len()) {
            (1, _) => Ok(existing.remove(0)),
            (0, 1) => Ok(users.remove(0)),
            (0, 0) => default.ok_or(Error::Account),
            (0, _) => {
                let name: String = read(&self.home.join("account.json"))?
                    .and_then(|b| serde_json::from_slice(&b).ok())
                    .ok_or(Error::Account)?;
                users
                    .into_iter()
                    .find(|file| {
                        file.parent()
                            .and_then(Path::parent)
                            .and_then(Path::file_name)
                            .is_some_and(|s| s == std::ffi::OsStr::new(&name))
                    })
                    .ok_or(Error::Account)
            }
            _ => Err(Error::Account),
        }
    }

    pub fn inspect(&self) -> Result<Status, Error> {
        let agent = read(&self.plugin().join(AGENT))?;
        let state = read(&self.plugin().join(STATE))?
            .map(|s| state_value(&s))
            .transpose()?;
        let preset = read(&self.profile()?)?;
        let version = agent
            .as_deref()
            .map(|b| agent_version(b).ok_or(Error::Conflict))
            .transpose()?;
        if preset.as_deref().is_some_and(|p| !profile_matches(p)) {
            return Err(Error::Conflict);
        }
        let enabled = state.as_ref().is_some_and(|s| {
            s["enabled"] == true
                && !s["capabilities"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|c| c["OrcaBridge"] == false))
        });
        let version = version.or_else(|| {
            state
                .as_ref()
                .and_then(|s| Version::parse(s["installed_version"].as_str()?).ok())
        });
        Ok(Status {
            version,
            enabled,
            state: state.is_some(),
            helper: self.home.join(HELPER).is_file(),
            preset: preset.is_some(),
            agent: agent.is_some(),
        })
    }

    // A previous standalone installation remains independent until the user
    // explicitly takes ownership by applying this manager's plugin package.
    pub fn remove_managed(&self) -> Result<(), Error> {
        let Some(raw) = read(&self.home.join("managed.json"))? else {
            return Ok(());
        };
        let receipt: Value = serde_json::from_slice(&raw).map_err(|_| Error::Conflict)?;
        if receipt["manager"].is_string() {
            self.execute(Action::Remove, None, &self.inspect()?)?;
        }
        Ok(())
    }

    pub fn execute(
        &self,
        op: Action,
        package: Option<&Package>,
        expected: &Status,
    ) -> Result<(), Error> {
        self.change(op, package, expected, running)
    }

    fn change(
        &self,
        op: Action,
        package: Option<&Package>,
        expected: &Status,
        check: impl Fn() -> Result<bool, Error>,
    ) -> Result<(), Error> {
        if check()? {
            return Err(Error::Busy);
        }
        fs::create_dir_all(&self.home)?;
        let guard = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.home.join("maintenance.lock"))?;
        guard.try_lock().map_err(|_| Error::Busy)?;
        let status = self.inspect()?;
        if &status != expected {
            return Err(Error::Changed);
        }
        let plugin = self.plugin();
        let state = plugin.join(STATE);
        let raw = read(&state)?;
        let mut meta = match raw.as_deref() {
            Some(b) => state_value(b)?,
            None => json!({"plugin_name":"OrcaBridge","installed_from":"local","enabled":true}),
        };
        let mut changes = Vec::new();
        if let Action::Enable(on) = op {
            if !status.complete() {
                return Err(Error::Changed);
            }
            meta["enabled"] = json!(on);
            if on {
                if let Some(caps) = meta["capabilities"].as_array_mut() {
                    for cap in caps {
                        if cap["OrcaBridge"] == false {
                            cap["OrcaBridge"] = json!(true);
                        }
                    }
                }
            }
            changes.push(Change::new(state, Some(data(&meta)?))?);
        } else {
            let profile = self.profile()?;
            let helper = self.home.join(HELPER);
            let agent = plugin.join(AGENT);
            let cache = Package::load(&self.cache()).ok();
            let receipt = self.home.join("managed.json");
            let hashes = read(&receipt)?
                .map(|b| serde_json::from_slice::<Value>(&b).map_err(|_| Error::Conflict))
                .transpose()?;
            // Only replace an exact bundled file, a known v0.2.0 predecessor or
            // the last version recorded by this manager. Keep edited files intact.
            for (file, key, legacy) in [
                (
                    &helper,
                    HELPER,
                    "d7d34daa98696a1204ece90de5341651cfa2af7f33dd61fd2803ac0df0b70adc",
                ),
                (
                    &agent,
                    AGENT,
                    "d15b48fea93bb95cbd1ffccb27b8152d57deea6370f97ca99904b87d1897baa6",
                ),
            ] {
                if let Some(bytes) = read(file)? {
                    let sum = hash(&bytes);
                    if sum != legacy
                        && !hashes.as_ref().is_some_and(|v| v[key] == sum)
                        && !cache.iter().chain(package).any(|p| {
                            bytes == if key == HELPER { &p.helper } else { &p.agent }.as_slice()
                        })
                    {
                        return Err(Error::Conflict);
                    }
                }
            }
            if op == Action::Apply {
                let p = package.ok_or(Error::Package)?;
                if status.version.as_ref().is_some_and(|v| v > &p.version) {
                    return Err(Error::Older);
                }
                meta["installed_version"] = json!(p.version.to_string());
                if read(&agent)?.as_ref() != Some(&p.agent) {
                    // An updated script must ask Orca for its own permissions.
                    meta.as_object_mut()
                        .ok_or(Error::Conflict)?
                        .remove("permissions");
                }
                let receipt_data = json!({(HELPER):hash(&p.helper),(AGENT):hash(&p.agent),
                    "manager":env!("CARGO_PKG_VERSION")});
                changes.push(Change::new(helper, Some(p.helper.clone()))?);
                if !status.preset {
                    changes.push(Change::new(profile, Some(p.preset.clone()))?)
                }
                changes.push(Change::new(state, Some(data(&meta)?))?);
                changes.push(Change::new(agent, Some(p.agent.clone()))?);
                changes.push(Change::new(receipt, Some(data(&receipt_data)?))?);
                changes.push(Change::new(self.cache(), Some(p.archive.clone()))?);
            } else {
                for file in [agent, state, profile, helper, receipt] {
                    changes.push(Change::new(file, None)?)
                }
            }
        }
        changes.retain(|c| c.before != c.after);
        if changes.is_empty() {
            return Ok(());
        }
        let backup = self.backups().join(format!(
            "{}-{}",
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos(),
            std::process::id()
        ));
        fs::create_dir_all(self.backups())?;
        fs::create_dir(&backup)?;
        for change in &changes {
            if let Some(b) = &change.before {
                let dest = backup.join(change.path.file_name().ok_or(Error::Files)?);
                fs::write(&dest, b)?;
                if fs::read(&dest)? != *b {
                    return Err(Error::Files);
                }
            }
        }
        if check()? {
            return Err(Error::Busy);
        }
        commit(&changes)?;
        if op == Action::Remove {
            let _ = fs::remove_dir(plugin);
        }
        Ok(())
    }
}

struct Change {
    path: PathBuf,
    before: Option<Vec<u8>>,
    after: Option<Vec<u8>>,
}
impl Change {
    fn new(path: PathBuf, after: Option<Vec<u8>>) -> Result<Self, Error> {
        Ok(Self {
            before: read(&path)?,
            path,
            after,
        })
    }
    fn replace(&self, bytes: Option<&[u8]>) -> Result<(), Error> {
        if let Some(bytes) = bytes {
            fs::create_dir_all(self.path.parent().ok_or(Error::Files)?)?;
            let tmp = self
                .path
                .with_extension(format!("{}.new", std::process::id()));
            let mut out = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp)?;
            let result = (|| -> Result<(), Error> {
                out.write_all(bytes)?;
                out.sync_all()?;
                drop(out);
                if fs::read(&tmp)? != bytes {
                    return Err(Error::Files);
                }
                fs::rename(&tmp, &self.path)?;
                Ok(())
            })();
            if result.is_err() {
                let _ = fs::remove_file(tmp);
            }
            result
        } else {
            Ok(fs::remove_file(&self.path)?)
        }
    }
}
fn commit(changes: &[Change]) -> Result<(), Error> {
    for (i, c) in changes.iter().enumerate() {
        let result = read(&c.path).and_then(|b| {
            if b != c.before {
                Err(Error::Changed)
            } else {
                c.replace(c.after.as_deref())
            }
        });
        if let Err(error) = result {
            let mut failed = false;
            for prev in changes[..i].iter().rev() {
                if !read(&prev.path).is_ok_and(|v| v == prev.after)
                    || prev.replace(prev.before.as_deref()).is_err()
                {
                    failed = true
                }
            }
            return Err(if failed { Error::Rollback } else { error });
        }
    }
    Ok(())
}
