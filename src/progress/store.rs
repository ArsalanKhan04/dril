use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ProgressStore {
    pub drills: HashMap<String, DrillProgress>,
    /// Last position: (module_index, drill_index)
    #[serde(default)]
    pub last_position: Option<(usize, usize)>,
    #[serde(skip)]
    path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrillProgress {
    pub best_stars: u8,
    pub best_keystrokes: u32,
    pub attempts: u32,
}

impl ProgressStore {
    pub fn load() -> Result<Self> {
        let dir = directories::ProjectDirs::from("com", "dril", "dril")
            .map(|d| d.data_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));

        std::fs::create_dir_all(&dir)?;
        let path = dir.join("progress.json");

        let mut store = if path.exists() {
            let data = std::fs::read_to_string(&path)?;
            serde_json::from_str(&data).unwrap_or_default()
        } else {
            ProgressStore::default()
        };

        store.path = path;
        Ok(store)
    }

    pub fn save(&self) -> Result<()> {
        let data = serde_json::to_string_pretty(self)?;
        std::fs::write(&self.path, data)?;
        Ok(())
    }

    pub fn record(&mut self, drill_id: &str, stars: u8, keystrokes: u32) {
        let entry = self
            .drills
            .entry(drill_id.to_string())
            .or_insert(DrillProgress {
                best_stars: 0,
                best_keystrokes: u32::MAX,
                attempts: 0,
            });
        entry.attempts += 1;
        if stars > entry.best_stars {
            entry.best_stars = stars;
        }
        if keystrokes < entry.best_keystrokes {
            entry.best_keystrokes = keystrokes;
        }
    }

    pub fn get_stars(&self, drill_id: &str) -> Option<u8> {
        self.drills.get(drill_id).map(|p| p.best_stars)
    }
}
