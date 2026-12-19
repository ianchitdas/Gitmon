use crate::models::{Creature, CreatureStats, EvolutionStage, GitHubSnapshot};
use chrono::Utc;
use rand::Rng;

pub fn calculate_xp(gh: &GitHubSnapshot) -> u32 {
    let commit_xp = gh.total_commits.min(5000)
        + (gh.total_commits.saturating_sub(5000) / 5).min(5000);
    let repo_xp = gh.public_repos.min(100).saturating_mul(5);
    let star_xp = gh.total_stars.min(200).saturating_mul(3)
        + (gh.total_stars.saturating_sub(200) / 5).min(2000);
    let follower_xp = gh.followers.min(100).saturating_mul(2);
    let age_xp = gh.account_age_years.min(20).saturating_mul(15);

    commit_xp
        .saturating_add(repo_xp)
        .saturating_add(star_xp)
        .saturating_add(follower_xp)
        .saturating_add(age_xp)
}

pub fn stage_from_xp(xp: u32) -> (EvolutionStage, Option<u32>) {
    let stages = EvolutionStage::ALL;
    for i in (0..stages.len()).rev() {
        if xp >= stages[i].unlock_xp() {
            let next = stages.get(i + 1).map(|s| s.unlock_xp());
            return (stages[i].clone(), next);
        }
    }
    (EvolutionStage::Egg, Some(EvolutionStage::Hatchling.unlock_xp()))
}

pub fn level_from_xp(xp: u32) -> u32 {
    let lvl = ((xp as f64).sqrt() * 0.95).floor() as u32;
    lvl.clamp(1, 99)
}

pub fn compute_stats(gh: &GitHubSnapshot, stage: &EvolutionStage) -> CreatureStats {
    let tier = stage.tier() as u32;
    let hp = 28 + tier * 12 + (gh.account_age_years * 4).min(40) + (gh.followers / 5).min(45);
    let atk = 14 + tier * 9 + (gh.total_commits / 10).min(60) + (gh.total_stars / 3).min(50);
    let spd = 16 + tier * 8 + (gh.public_repos * 2).min(55);
    let intel = 16 + tier * 8 + ((gh.languages.len() as u32) * 9).min(54);

    CreatureStats { hp, atk, spd, intel }
}

pub fn hatch_creature(gh: GitHubSnapshot) -> Creature {
    let xp = calculate_xp(&gh).max(20);
    let (stage, next_stage_xp) = stage_from_xp(xp);
    let level = level_from_xp(xp);
    let stats = compute_stats(&gh, &stage);
    let mut rng = rand::thread_rng();
    let id = format!("gm-{:06x}", rng.gen_range(0x100000u32..=0xFFFFFFu32));
    let nickname = format!("{}'s GitMon", gh.username);

    Creature {
        id,
        nickname,
        stage,
        level,
        xp,
        next_stage_xp,
        stats,
        github: gh,
        hatched_at: Utc::now().to_rfc3339(),
    }
}

pub fn sync_creature_with_github(creature: &mut Creature, new_gh: GitHubSnapshot) {
    let xp = calculate_xp(&new_gh).max(20);
    let (stage, next_stage_xp) = stage_from_xp(xp);
    let level = level_from_xp(xp);
    let stats = compute_stats(&new_gh, &stage);

    creature.xp = xp;
    creature.stage = stage;
    creature.next_stage_xp = next_stage_xp;
    creature.level = level;
    creature.stats = stats;
    creature.github = new_gh;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_gh(commits: u32, repos: u32, stars: u32) -> GitHubSnapshot {
        GitHubSnapshot {
            username: "dev".into(),
            display_name: Some("Dev".into()),
            avatar_url: String::new(),
            profile_url: "https://github.com/dev".into(),
            target_repo: None,
            public_repos: repos,
            followers: 0,
            total_stars: stars,
            total_forks: 0,
            total_commits: commits,
            primary_language: "Rust".into(),
            languages: vec![("Rust".into(), 10)],
            account_age_years: 0,
            fetched_at: "2026-01-01T00:00:00Z".into(),
        }
    }

    #[test]
    fn evolves_across_ten_stages() {
        let low = sample_gh(2, 1, 0);
        let c_low = hatch_creature(low);
        assert_eq!(c_low.stage, EvolutionStage::Hatchling);

        let mid = sample_gh(295, 10, 10);
        let c_mid = hatch_creature(mid);
        assert_eq!(c_mid.stage, EvolutionStage::Child);

        let high = sample_gh(12000, 60, 500);
        let c_high = hatch_creature(high);
        assert_eq!(c_high.stage, EvolutionStage::Ultimate);
    }
}
