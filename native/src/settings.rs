use draftgap_native::{draft::Scoring, stats::SITES};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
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

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct Settings {
    pub scoring: Scoring,
    pub analyze_hovers: bool,
    pub auto_minimize: bool,
    pub auto_open_on_turn: bool,
    pub favorites_first: bool,
    pub last_favorites_offer_utc: Option<i64>,
    pub unavailable: Unavailable,
    pub ban_placement: Unavailable,
    pub show_advanced_winrates: bool,
    pub disable_league_client_integration: bool,
    pub site: String,
    pub pool: [BTreeSet<String>; 5],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            scoring: Scoring::default(),
            analyze_hovers: false,
            auto_minimize: false,
            auto_open_on_turn: true,
            favorites_first: false,
            last_favorites_offer_utc: None,
            unavailable: Unavailable::Bottom,
            ban_placement: Unavailable::Bottom,
            show_advanced_winrates: true,
            disable_league_client_integration: false,
            site: "LoLTheory".into(),
            pool: Default::default(),
        }
    }
}

pub fn path() -> Option<PathBuf> {
    Some(
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("DraftGapPlus")
            .join("settings.json"),
    )
}

impl Settings {
    pub fn favorites_offer_due(&self, now: i64) -> bool {
        const WEEK: i64 = 7 * 24 * 60 * 60;
        self.last_favorites_offer_utc
            .is_none_or(|last| now.saturating_sub(last) >= WEEK)
    }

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

// Serialize writes to the same temporary file. Closing the sender drains pending saves.
pub fn save_worker(
    path: PathBuf,
    report: impl Fn(bool) + Send + 'static,
) -> (mpsc::Sender<Settings>, thread::JoinHandle<()>) {
    let (tx, rx) = mpsc::channel::<Settings>();
    let worker = thread::spawn(move || {
        while let Ok(first) = rx.recv() {
            let latest = rx.try_iter().last().unwrap_or(first);
            report(latest.save(&path).is_ok());
        }
    });
    (tx, worker)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closing_writer_persists_last_snapshot() {
        let path =
            std::env::temp_dir().join(format!("draftgap-writer-{}.json", std::process::id()));
        let (tx, worker) = save_worker(path.clone(), |saved| assert!(saved));
        let mut prefs = Settings::default();
        tx.send(prefs.clone()).unwrap();
        prefs.toggle("103", 2);
        tx.send(prefs.clone()).unwrap();
        drop(tx);
        worker.join().unwrap();
        assert_eq!(Settings::load(&path).unwrap(), prefs);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn saves_role_specific_pool_and_preferences() {
        let path = std::env::temp_dir().join(format!(
            "draftgap-settings-test-{}.json",
            std::process::id()
        ));
        let mut prefs = Settings {
            site: "U.GG".into(),
            favorites_first: true,
            last_favorites_offer_utc: Some(1_800_000_000),
            unavailable: Unavailable::Hidden,
            analyze_hovers: true,
            auto_minimize: true,
            auto_open_on_turn: false,
            ..Default::default()
        };
        prefs.scoring.risk = 4;
        prefs.toggle("103", 2);
        prefs.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), prefs);
        assert!(!fs::read_to_string(&path).unwrap().contains("pool_only"));
        prefs.toggle("103", 0);
        prefs.toggle("103", 2);
        prefs.save(&path).unwrap();
        let loaded = Settings::load(&path).unwrap();
        assert!(loaded.pool[0].contains("103"));
        assert!(!loaded.pool[2].contains("103"));
        fs::write(
            &path,
            br#"{"pool_only":true,"scoring":{"min_games":0,"risk":99}}"#,
        )
        .unwrap();
        let legacy = Settings::load(&path).unwrap();
        assert!(legacy.favorites_offer_due(1_800_000_000));
        assert!(!loaded.favorites_offer_due(1_800_604_799));
        assert!(loaded.favorites_offer_due(1_800_604_800));
        assert_eq!(legacy.scoring, Scoring::default());
        assert!(!legacy.auto_minimize);
        assert!(legacy.auto_open_on_turn);
        assert_eq!(legacy.unavailable, Unavailable::Bottom);
        assert_eq!(legacy.ban_placement, Unavailable::Bottom);
        assert!(legacy.show_advanced_winrates);
        assert!(!legacy.disable_league_client_integration);
        assert_eq!(legacy.site, "LoLTheory");
        fs::write(&path, b"invalid").unwrap();
        assert!(Settings::load(&path).is_err());
        fs::remove_file(path).unwrap();
    }
}
