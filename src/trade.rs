use crate::creature::{level_from_xp, stage_from_xp, compute_stats};
use crate::models::{Creature, CreatureStats, EvolutionStage, GitHubSnapshot, Species, TradeListing};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chrono::Utc;
use rand::Rng;
use serde::{Deserialize, Serialize};

const TRADE_PREFIX: &str = "GITMON1:";

#[derive(Debug, Serialize, Deserialize)]
struct TradePacket {
    creature: Creature,
    checksum: u32,
}

fn simple_checksum(creature: &Creature) -> u32 {
    let serialized = serde_json::to_string(creature).unwrap_or_default();
    serialized
        .bytes()
        .fold(0x811c_9dc5u32, |acc, b| acc.wrapping_mul(0x0100_0193) ^ (b as u32))
}

pub fn export_trade_code(creature: &Creature) -> Result<String, String> {
    let packet = TradePacket {
        creature: creature.clone(),
        checksum: simple_checksum(creature),
    };
    let json = serde_json::to_vec(&packet).map_err(|e| format!("Failed to encode creature: {}", e))?;
    let encoded = URL_SAFE_NO_PAD.encode(json);
    Ok(format!("{}{}", TRADE_PREFIX, encoded))
}

pub fn import_trade_code(code: &str, new_trainer: &str) -> Result<Creature, String> {
    let trimmed = code.trim();
    let payload = trimmed
        .strip_prefix(TRADE_PREFIX)
        .ok_or_else(|| "Invalid trade code. Must start with 'GITMON1:'.".to_string())?;

    let bytes = URL_SAFE_NO_PAD
        .decode(payload)
        .map_err(|_| "Corrupted trade code (invalid base64).".to_string())?;

    let packet: TradePacket = serde_json::from_slice(&bytes)
        .map_err(|_| "Corrupted trade code (unreadable creature data).".to_string())?;

    if simple_checksum(&packet.creature) != packet.checksum {
        return Err("Trade code checksum mismatch — data may have been altered.".into());
    }

    let mut received = packet.creature;
    let mut rng = rand::thread_rng();
    received.id = format!("gm-{:06x}", rng.gen_range(0x100000u32..=0xFFFFFFu32));
    received.current_trainer = new_trainer.to_string();
    received.trade_count = received.trade_count.saturating_add(1);

    // Trade evolution bonus (+150 XP)
    received.xp = received.xp.saturating_add(150);
    let (stage, next_xp) = stage_from_xp(received.xp);
    received.stage = stage;
    received.next_stage_xp = next_xp;
    received.level = level_from_xp(received.xp);
    received.stats = compute_stats(&received.github, &received.stage, received.shiny);

    Ok(received)
}

pub fn default_trade_board() -> Vec<TradeListing> {
    vec![
        make_npc_listing(
            "plaza-rust",
            "matsakis-dev",
            "Any Stage II+ creature",
            "Borrow-Checker",
            Species::Ferrisaur,
            EvolutionStage::Elder,
            34,
            1350,
            true,
            "Rust",
            42,
            380,
            "https://github.com/rust-lang",
        ),
        make_npc_listing(
            "plaza-py",
            "guido-v",
            "Ferrisaur or Gophin",
            "Zen-Serpent",
            Species::Pytholing,
            EvolutionStage::Apex,
            52,
            3100,
            true,
            "Python",
            64,
            920,
            "https://github.com/python",
        ),
        make_npc_listing(
            "plaza-js",
            "evan-you",
            "Any language creature",
            "Vite-Wisp",
            Species::Nodepuff,
            EvolutionStage::Adept,
            24,
            640,
            false,
            "TypeScript",
            31,
            210,
            "https://github.com/vuejs",
        ),
        make_npc_listing(
            "plaza-go",
            "rob-pike",
            "Segmantis or Ferrisaur",
            "Channel-Otter",
            Species::Gophin,
            EvolutionStage::Elder,
            31,
            1120,
            false,
            "Go",
            28,
            195,
            "https://github.com/golang",
        ),
    ]
}

#[allow(clippy::too_many_arguments)]
fn make_npc_listing(
    listing_id: &str,
    trainer_name: &str,
    looking_for: &str,
    nickname: &str,
    species: Species,
    stage: EvolutionStage,
    level: u32,
    xp: u32,
    shiny: bool,
    primary_language: &str,
    public_repos: u32,
    total_stars: u32,
    profile_url: &str,
) -> TradeListing {
    let (_, next_stage_xp) = stage_from_xp(xp);
    let gh = GitHubSnapshot {
        username: trainer_name.to_string(),
        display_name: Some(trainer_name.to_string()),
        avatar_url: String::new(),
        profile_url: profile_url.to_string(),
        target_repo: None,
        public_repos,
        followers: total_stars / 3,
        total_stars,
        total_forks: total_stars / 5,
        total_commits: total_stars * 2,
        primary_language: primary_language.to_string(),
        languages: vec![(primary_language.to_string(), 20)],
        account_age_years: 6,
        fetched_at: Utc::now().to_rfc3339(),
    };
    let stats: CreatureStats = compute_stats(&gh, &stage, shiny);

    TradeListing {
        listing_id: listing_id.to_string(),
        trainer_name: trainer_name.to_string(),
        looking_for: looking_for.to_string(),
        creature: Creature {
            id: format!("npc-{}", listing_id),
            nickname: nickname.to_string(),
            species,
            stage,
            level,
            xp,
            next_stage_xp,
            shiny,
            stats,
            original_trainer: trainer_name.to_string(),
            current_trainer: trainer_name.to_string(),
            trade_count: 0,
            github: gh,
            hatched_at: Utc::now().to_rfc3339(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creature::hatch_creature;

    #[test]
    fn roundtrip_trade_code_grants_trade_xp() {
        let gh = GitHubSnapshot {
            username: "alice".into(),
            display_name: None,
            avatar_url: String::new(),
            profile_url: "https://github.com/alice".into(),
            target_repo: None,
            public_repos: 10,
            followers: 5,
            total_stars: 12,
            total_forks: 1,
            total_commits: 10,
            primary_language: "Rust".into(),
            languages: vec![("Rust".into(), 10)],
            account_age_years: 2,
            fetched_at: "2026-01-01T00:00:00Z".into(),
        };
        let c = hatch_creature(gh, "alice");
        let original_xp = c.xp;
        let code = export_trade_code(&c).unwrap();
        assert!(code.starts_with("GITMON1:"));

        let imported = import_trade_code(&code, "bob").unwrap();
        assert_eq!(imported.current_trainer, "bob");
        assert_eq!(imported.original_trainer, "alice");
        assert_eq!(imported.trade_count, 1);
        assert_eq!(imported.xp, original_xp + 150);
    }
}
