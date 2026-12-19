use crate::models::{Creature, CreatureStats, EvolutionStage, GitHubSnapshot, Species};
use chrono::Utc;
use rand::Rng;

pub fn species_from_language(language: &str) -> Species {
    match language.to_ascii_lowercase().as_str() {
        "rust" => Species::Ferrisaur,
        "python" | "jupyter notebook" => Species::Pytholing,
        "javascript" | "typescript" | "vue" | "svelte" => Species::Nodepuff,
        "go" => Species::Gophin,
        "c" | "c++" | "assembly" | "zig" => Species::Segmantis,
        "java" | "kotlin" | "scala" | "c#" => Species::Javalisk,
        "ruby" | "elixir" => Species::Rubygem,
        "html" | "css" | "scss" => Species::Pixeltail,
        "swift" | "dart" | "objective-c" => Species::Swiftraptor,
        _ => Species::Shellpod,
    }
}

pub fn calculate_xp(gh: &GitHubSnapshot, trade_bonus_xp: u32) -> u32 {
    let repo_xp = gh.public_repos.saturating_mul(25);
    let star_xp = gh.total_stars.min(500).saturating_mul(15)
        + gh.total_stars.saturating_sub(500).min(5000).saturating_mul(2);
    let follower_xp = gh.followers.min(300).saturating_mul(10);
    let age_xp = gh.account_age_years.saturating_mul(45);
    let diversity_xp = (gh.languages.len() as u32).saturating_mul(30);

    repo_xp
        .saturating_add(star_xp)
        .saturating_add(follower_xp)
        .saturating_add(age_xp)
        .saturating_add(diversity_xp)
        .saturating_add(trade_bonus_xp)
        .max(20)
}

pub fn stage_from_xp(xp: u32) -> (EvolutionStage, Option<u32>) {
    if xp < 250 {
        (EvolutionStage::Sproutling, Some(250))
    } else if xp < 900 {
        (EvolutionStage::Adept, Some(900))
    } else if xp < 2500 {
        (EvolutionStage::Elder, Some(2500))
    } else {
        (EvolutionStage::Apex, None)
    }
}

pub fn level_from_xp(xp: u32) -> u32 {
    let lvl = ((xp as f64).sqrt() * 0.95).floor() as u32;
    lvl.clamp(1, 99)
}

pub fn compute_stats(gh: &GitHubSnapshot, stage: &EvolutionStage, shiny: bool) -> CreatureStats {
    let tier_mult = match stage {
        EvolutionStage::Sproutling => 10,
        EvolutionStage::Adept => 18,
        EvolutionStage::Elder => 28,
        EvolutionStage::Apex => 40,
    };
    let shiny_bonus = if shiny { 8 } else { 0 };

    let hp = 32 + tier_mult * 2 + (gh.account_age_years * 4).min(40) + (gh.followers / 5).min(45) + shiny_bonus;
    let atk = 16 + tier_mult + (gh.total_stars / 3).min(60) + (gh.total_forks / 2).min(25) + shiny_bonus;
    let spd = 18 + tier_mult + (gh.public_repos * 2).min(55) + shiny_bonus;
    let intel = 18 + tier_mult + ((gh.languages.len() as u32) * 9).min(54) + shiny_bonus;

    CreatureStats { hp, atk, spd, intel }
}

pub fn hatch_creature(gh: GitHubSnapshot, trainer_name: &str) -> Creature {
    let species = species_from_language(&gh.primary_language);
    let xp = calculate_xp(&gh, 0);
    let (stage, next_stage_xp) = stage_from_xp(xp);
    let level = level_from_xp(xp);

    let mut rng = rand::thread_rng();
    let shiny = gh.total_stars >= 100 || rng.gen_bool(0.12);
    let stats = compute_stats(&gh, &stage, shiny);
    let id = format!(
        "gm-{:06x}",
        rng.gen_range(0x100000u32..=0xFFFFFFu32)
    );

    let nickname = format!("{}'s {}", gh.username, species.display_name());

    Creature {
        id,
        nickname,
        species,
        stage,
        level,
        xp,
        next_stage_xp,
        shiny,
        stats,
        original_trainer: gh.username.clone(),
        current_trainer: trainer_name.to_string(),
        trade_count: 0,
        github: gh,
        hatched_at: Utc::now().to_rfc3339(),
    }
}

pub fn sync_creature_with_github(creature: &mut Creature, new_gh: GitHubSnapshot) {
    let trade_bonus = creature.trade_count.saturating_mul(150);
    let new_species = species_from_language(&new_gh.primary_language);
    let xp = calculate_xp(&new_gh, trade_bonus);
    let (stage, next_stage_xp) = stage_from_xp(xp);
    let level = level_from_xp(xp);
    let shiny = creature.shiny || new_gh.total_stars >= 100;
    let stats = compute_stats(&new_gh, &stage, shiny);

    creature.species = new_species;
    creature.xp = xp;
    creature.stage = stage;
    creature.next_stage_xp = next_stage_xp;
    creature.level = level;
    creature.shiny = shiny;
    creature.stats = stats;
    creature.github = new_gh;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_gh(lang: &str, repos: u32, stars: u32) -> GitHubSnapshot {
        GitHubSnapshot {
            username: "dev".into(),
            display_name: Some("Dev".into()),
            avatar_url: String::new(),
            profile_url: "https://github.com/dev".into(),
            target_repo: None,
            public_repos: repos,
            followers: 20,
            total_stars: stars,
            total_forks: 4,
            primary_language: lang.into(),
            languages: vec![(lang.into(), 10), ("TypeScript".into(), 4)],
            account_age_years: 3,
            fetched_at: "2026-01-01T00:00:00Z".into(),
        }
    }

    #[test]
    fn maps_languages_to_expected_species() {
        assert_eq!(species_from_language("Rust"), Species::Ferrisaur);
        assert_eq!(species_from_language("Python"), Species::Pytholing);
        assert_eq!(species_from_language("TypeScript"), Species::Nodepuff);
        assert_eq!(species_from_language("Go"), Species::Gophin);
        assert_eq!(species_from_language("C++"), Species::Segmantis);
    }

    #[test]
    fn evolves_with_xp() {
        let mut low = sample_gh("Rust", 1, 0);
        low.followers = 0;
        low.account_age_years = 0;
        low.languages = vec![("Rust".into(), 1)];
        let c_low = hatch_creature(low, "tester");
        assert_eq!(c_low.stage, EvolutionStage::Sproutling);

        let high = sample_gh("Rust", 40, 200);
        let c_high = hatch_creature(high, "tester");
        assert_eq!(c_high.stage, EvolutionStage::Apex);
        assert!(c_high.shiny);
    }
}
