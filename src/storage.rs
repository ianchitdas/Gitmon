use crate::models::{SaveData, ThemeKind};
use std::path::PathBuf;

pub fn save_path() -> PathBuf {
    PathBuf::from("gitmon_save.json")
}

pub fn load_save() -> SaveData {
    let path = save_path();
    if let Ok(contents) = std::fs::read_to_string(&path) {
        if let Ok(data) = serde_json::from_str::<SaveData>(&contents) {
            return data;
        }
    }

    SaveData {
        theme: ThemeKind::default(),
        sfx_enabled: true,
        creature: None,
    }
}

pub fn persist_save(data: &SaveData) -> Result<(), String> {
    let json = serde_json::to_string_pretty(data)
        .map_err(|e| format!("Failed to serialize save data: {}", e))?;
    std::fs::write(save_path(), json).map_err(|e| format!("Failed to write save file: {}", e))
}
