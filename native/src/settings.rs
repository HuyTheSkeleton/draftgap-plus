use draftgap_native::{draft::Scoring, stats::SITES};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Unavailable {
    #[default]
    Bottom,
    InPlace,
    Hidden,
}

impl Unavailable {
    pub fn from_index(index: i32) -> Self {
        match index {
            1 => Self::InPlace,
            2 => Self::Hidden,
            _ => Self::Bottom,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct Settings {
    pub scoring: Scoring,
    pub analyze_hovers: bool,
    pub auto_minimize: bool,
    pub favorites_first: bool,
    pub pool_only: bool,
    pub unavailable: Unavailable,
    pub site: String,
    pub pool: [BTreeSet<String>; 5],
}

pub fn path() -> Option<PathBuf> {
    Some(
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("DraftGapPlus")
            .join("settings.json"),
    )
}

impl Settings {
    pub fn toggle(&mut self, key: &str, slot: usize) {
        let Some(role) = self.pool.get_mut(slot) else {
            return;
        };
        if !role.remove(key) {
            role.insert(key.into());
        }
    }

    pub fn site_index(&self) -> usize {
        SITES.iter().position(|s| *s == self.site).unwrap_or(0)
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        let bytes = match fs::read(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            result => result?,
        };
        let mut settings: Self = serde_json::from_slice(&bytes)?;
        if settings.scoring.risk > 4 {
            settings.scoring.risk = Scoring::default().risk;
        }
        if !matches!(settings.scoring.min_games, 1000 | 2500 | 5000 | 7500) {
            settings.scoring.min_games = Scoring::default().min_games;
        }
        Ok(settings)
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saves_role_specific_pool_and_preferences() {
        let path = std::env::temp_dir().join(format!(
            "draftgap-settings-test-{}.json",
            std::process::id()
        ));
        let mut prefs = Settings {
            site: "U.GG".into(),
            pool_only: true,
            unavailable: Unavailable::Hidden,
            analyze_hovers: true,
            auto_minimize: true,
            ..Default::default()
        };
        prefs.scoring.risk = 4;
        prefs.toggle("103", 2);
        prefs.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), prefs);
        prefs.toggle("103", 0);
        prefs.toggle("103", 2);
        prefs.save(&path).unwrap();
        let loaded = Settings::load(&path).unwrap();
        assert!(loaded.pool[0].contains("103"));
        assert!(!loaded.pool[2].contains("103"));
        fs::write(&path, br#"{"scoring":{"min_games":0,"risk":99}}"#).unwrap();
        let legacy = Settings::load(&path).unwrap();
        assert_eq!(legacy.scoring, Scoring::default());
        assert!(!legacy.auto_minimize);
        assert_eq!(legacy.unavailable, Unavailable::Bottom);
        fs::write(&path, b"invalid").unwrap();
        assert!(Settings::load(&path).is_err());
        fs::remove_file(path).unwrap();
    }
}
