use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Species {
    Ferrisaur,  // Rust
    Pytholing,  // Python
    Nodepuff,   // JavaScript / TypeScript
    Gophin,     // Go
    Segmantis,  // C / C++
    Javalisk,   // Java / Kotlin
    Rubygem,    // Ruby
    Pixeltail,  // HTML / CSS
    Swiftraptor,// Swift / Dart
    Shellpod,   // Shell / Nix / Other
}

impl Species {
    pub fn display_name(&self) -> &'static str {
        match self {
            Species::Ferrisaur => "Ferrisaur",
            Species::Pytholing => "Pytholing",
            Species::Nodepuff => "Nodepuff",
            Species::Gophin => "Gophin",
            Species::Segmantis => "Segmantis",
            Species::Javalisk => "Javalisk",
            Species::Rubygem => "Rubygem",
            Species::Pixeltail => "Pixeltail",
            Species::Swiftraptor => "Swiftraptor",
            Species::Shellpod => "Shellpod",
        }
    }

    pub fn element_type(&self) -> &'static str {
        match self {
            Species::Ferrisaur => "IRON / MOSS",
            Species::Pytholing => "FLORA / SAGE",
            Species::Nodepuff => "VOLT / EVENT",
            Species::Gophin => "AQUA / STREAM",
            Species::Segmantis => "STEEL / KERNEL",
            Species::Javalisk => "STONE / BYTE",
            Species::Rubygem => "PRISM / GEM",
            Species::Pixeltail => "PASTEL / DOM",
            Species::Swiftraptor => "WIND / AERO",
            Species::Shellpod => "EARTH / POSIX",
        }
    }

    pub fn lore(&self) -> &'static str {
        match self {
            Species::Ferrisaur => "An armored moss crab forged in zero-cost abstractions. Never drops a reference.",
            Species::Pytholing => "A serene leaf serpent that coils around clean whitespace and readable logic.",
            Species::Nodepuff => "A bouncy spark sprite powered by non-blocking loops and callbacks.",
            Species::Gophin => "A nimble stream otter that juggles lightweight channels with ease.",
            Species::Segmantis => "A razor-sharp mantis operating directly on bare metal and raw pointers.",
            Species::Javalisk => "A steadfast wyvern whose scales compile once and run anywhere.",
            Species::Rubygem => "A crystalline kitsune crafted for developer joy and expressive syntax.",
            Species::Pixeltail => "A pastel gecko that paints layouts and pixels across every viewport.",
            Species::Swiftraptor => "A swift aero-finch gliding smoothly across native frames.",
            Species::Shellpod => "An ancient terminal tortoise carrying dotfiles on its shell.",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EvolutionStage {
    Sproutling, // Stage 1
    Adept,      // Stage 2
    Elder,      // Stage 3
    Apex,       // Stage 4
}

impl EvolutionStage {
    pub fn label(&self) -> &'static str {
        match self {
            EvolutionStage::Sproutling => "STAGE I · SPROUTLING",
            EvolutionStage::Adept => "STAGE II · ADEPT",
            EvolutionStage::Elder => "STAGE III · ELDER",
            EvolutionStage::Apex => "STAGE IV · APEX",
        }
    }

    pub fn tier(&self) -> u8 {
        match self {
            EvolutionStage::Sproutling => 1,
            EvolutionStage::Adept => 2,
            EvolutionStage::Elder => 3,
            EvolutionStage::Apex => 4,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatureStats {
    pub hp: u32,
    pub atk: u32,
    pub spd: u32,
    pub intel: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubSnapshot {
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: String,
    pub profile_url: String,
    pub target_repo: Option<String>,
    pub public_repos: u32,
    pub followers: u32,
    pub total_stars: u32,
    pub total_forks: u32,
    pub primary_language: String,
    pub languages: Vec<(String, u32)>,
    pub account_age_years: u32,
    pub fetched_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Creature {
    pub id: String,
    pub nickname: String,
    pub species: Species,
    pub stage: EvolutionStage,
    pub level: u32,
    pub xp: u32,
    pub next_stage_xp: Option<u32>,
    pub shiny: bool,
    pub stats: CreatureStats,
    pub original_trainer: String,
    pub current_trainer: String,
    pub trade_count: u32,
    pub github: GitHubSnapshot,
    pub hatched_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeListing {
    pub listing_id: String,
    pub trainer_name: String,
    pub looking_for: String,
    pub creature: Creature,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeHistoryEntry {
    pub timestamp: String,
    pub sent_name: String,
    pub sent_species: Species,
    pub received_name: String,
    pub received_species: Species,
    pub partner: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SaveData {
    pub trainer_name: String,
    pub active_creature_id: Option<String>,
    pub collection: Vec<Creature>,
    pub trade_board: Vec<TradeListing>,
    pub trade_history: Vec<TradeHistoryEntry>,
}
