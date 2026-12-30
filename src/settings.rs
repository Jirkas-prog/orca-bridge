use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    path::{Path, PathBuf},
};
#[cfg_attr(feature = "offline-test", allow(dead_code))]
pub fn connect_exe() -> Option<PathBuf> {
    ["LOCALAPPDATA", "ProgramFiles"]
        .into_iter()
        .filter_map(env::var_os)
        .map(PathBuf::from)
        .flat_map(|base| {
            [
                base.join("Programs").join("bambu-connect"),
                base.join("Bambu Connect"),
                base.join("bambu-connect"),
            ]
        })
        .map(|p| p.join("Bambu Connect.exe"))
        .find(|p| p.is_file())
}

pub const MAX_SLOTS: u8 = 16;
pub fn home() -> PathBuf {
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join("OrcaBridge")
}
#[derive(Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    Cs,
    En,
}
impl Language {
    pub fn t<'a>(self, cs: &'a str, en: &'a str) -> &'a str {
        if self == Self::Cs {
            cs
        } else {
            en
        }
    }
}
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub language: Language,
    pub appearance: crate::theme::Appearance,
    pub folder: Option<PathBuf>,
    pub automatic: bool,
    pub virtual_slots: u8,
    pub follow: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::Cs,
            appearance: crate::theme::Appearance::default(),
            folder: None,
            automatic: true,
            virtual_slots: 4,
            follow: true,
        }
    }
}
impl Settings {
    pub fn read(path: &Path) -> Self {
        fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice::<Self>(&b).ok())
            .map(|mut prefs| {
                prefs.virtual_slots = prefs.virtual_slots.min(MAX_SLOTS);
                prefs
            })
            .unwrap_or_default()
    }
    pub fn write(&self, path: &Path) -> Result<(), ()> {
        let dir = path.parent().ok_or(())?;
        fs::create_dir_all(dir).map_err(|_| ())?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec_pretty(self).map_err(|_| ())?).map_err(|_| ())?;
        fs::rename(tmp, path).map_err(|_| ())
    }
}
