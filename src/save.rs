//! Save data persisted to %APPDATA%/GeometryRush/save.json.
use crate::levels::LevelDef;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music: f32,
    pub sfx: f32,
    pub particles: f32,
    pub shake: f32,
    pub low: bool,
    pub fullscreen: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            music: 0.55,
            sfx: 0.75,
            particles: 1.0,
            shake: 1.0,
            low: false,
            fullscreen: false,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    pub best: u32,
    pub coins: Vec<i32>,
    pub done: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveData {
    pub records: HashMap<String, Record>,
    pub settings: Settings,
    pub last_level: usize,
    pub custom_level: Option<LevelDef>,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            records: HashMap::new(),
            settings: Settings::default(),
            last_level: 0,
            custom_level: None,
        }
    }
}

fn save_path() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        PathBuf::from(appdata).join("GeometryRush").join("save.json")
    } else {
        PathBuf::from("geometry_rush_save.json")
    }
}

impl SaveData {
    pub fn load() -> Self {
        let path = save_path();
        match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn persist(&self) {
        let path = save_path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, text);
        }
    }

    pub fn record_of(&self, id: &str) -> Record {
        self.records.get(id).cloned().unwrap_or_default()
    }

    pub fn set_record(&mut self, id: &str, rec: Record) {
        self.records.insert(id.to_string(), rec);
    }
}
