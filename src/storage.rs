use crate::models::SaveData;
use crate::trade::default_trade_board;
use std::path::PathBuf;

pub fn save_path() -> PathBuf {
    PathBuf::from("gitmon_save.json")
}

pub fn load_save() -> SaveData {
    let path = save_path();
    if let Ok(contents) = std::fs::read_to_string(&path) {
        if let Ok(mut data) = serde_json::from_str::<SaveData>(&contents) {
            if data.trainer_name.is_empty() {
                data.trainer_name = "Player-1".to_string();
            }
            if data.trade_board.is_empty() {
                data.trade_board = default_trade_board();
            }
            return data;
        }
    }

    SaveData {
        trainer_name: "Player-1".to_string(),
        active_creature_id: None,
        collection: Vec::new(),
        trade_board: default_trade_board(),
        trade_history: Vec::new(),
    }
}

pub fn persist_save(data: &SaveData) -> Result<(), String> {
    let json = serde_json::to_string_pretty(data)
        .map_err(|e| format!("Failed to serialize save data: {}", e))?;
    std::fs::write(save_path(), json).map_err(|e| format!("Failed to write save file: {}", e))
}
