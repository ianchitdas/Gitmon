use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemeKind {
    #[default]
    CyanAqua,
    ArcadeNight,
    PastelMint,
    SakuraBerry,
}

impl ThemeKind {
    pub fn label(&self) -> &'static str {
        match self {
            ThemeKind::CyanAqua => "GitMon Cyan",
            ThemeKind::ArcadeNight => "Arcade Night",
            ThemeKind::PastelMint => "Pastel Mint",
            ThemeKind::SakuraBerry => "Sakura Berry",
        }
    }

    pub const ALL: [ThemeKind; 4] = [
        ThemeKind::CyanAqua,
        ThemeKind::ArcadeNight,
        ThemeKind::PastelMint,
        ThemeKind::SakuraBerry,
    ];
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EvolutionStage {
    Egg,
    Hatchling,
    Child,
    Young,
    Adolescent,
    Adult,
    Advanced,
    Elite,
    Legendary,
    Ultimate,
}

impl EvolutionStage {
    pub const ALL: [EvolutionStage; 10] = [
        EvolutionStage::Egg,
        EvolutionStage::Hatchling,
        EvolutionStage::Child,
        EvolutionStage::Young,
        EvolutionStage::Adolescent,
        EvolutionStage::Adult,
        EvolutionStage::Advanced,
        EvolutionStage::Elite,
        EvolutionStage::Legendary,
        EvolutionStage::Ultimate,
    ];

    pub fn index(&self) -> usize {
        match self {
            EvolutionStage::Egg => 0,
            EvolutionStage::Hatchling => 1,
            EvolutionStage::Child => 2,
            EvolutionStage::Young => 3,
            EvolutionStage::Adolescent => 4,
            EvolutionStage::Adult => 5,
            EvolutionStage::Advanced => 6,
            EvolutionStage::Elite => 7,
            EvolutionStage::Legendary => 8,
            EvolutionStage::Ultimate => 9,
        }
    }

    pub fn tier(&self) -> u8 {
        (self.index() + 1) as u8
    }

    pub fn short_name(&self) -> &'static str {
        match self {
            EvolutionStage::Egg => "Egg",
            EvolutionStage::Hatchling => "Hatchling",
            EvolutionStage::Child => "Child",
            EvolutionStage::Young => "Young",
            EvolutionStage::Adolescent => "Adolescent",
            EvolutionStage::Adult => "Adult",
            EvolutionStage::Advanced => "Advanced",
            EvolutionStage::Elite => "Elite",
            EvolutionStage::Legendary => "Legendary",
            EvolutionStage::Ultimate => "Ultimate",
        }
    }

    pub fn label(&self) -> String {
        format!("STAGE {} · {}", self.tier(), self.short_name().to_uppercase())
    }

    pub fn unlock_xp(&self) -> u32 {
        match self {
            EvolutionStage::Egg => 0,
            EvolutionStage::Hatchling => 20,
            EvolutionStage::Child => 120,
            EvolutionStage::Young => 280,
            EvolutionStage::Adolescent => 500,
            EvolutionStage::Adult => 850,
            EvolutionStage::Advanced => 1300,
            EvolutionStage::Elite => 1900,
            EvolutionStage::Legendary => 2800,
            EvolutionStage::Ultimate => 4000,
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
    #[serde(default)]
    pub total_commits: u32,
    pub primary_language: String,
    pub languages: Vec<(String, u32)>,
    pub account_age_years: u32,
    pub fetched_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Creature {
    pub id: String,
    pub nickname: String,
    pub stage: EvolutionStage,
    pub level: u32,
    pub xp: u32,
    pub next_stage_xp: Option<u32>,
    pub stats: CreatureStats,
    pub github: GitHubSnapshot,
    pub hatched_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SaveData {
    #[serde(default)]
    pub theme: ThemeKind,
    pub creature: Option<Creature>,
}
