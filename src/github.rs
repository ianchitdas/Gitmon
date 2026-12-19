use crate::models::GitHubSnapshot;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubTarget {
    pub username: String,
    pub repo: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GhUser {
    login: String,
    name: Option<String>,
    avatar_url: String,
    html_url: String,
    public_repos: u32,
    followers: u32,
    created_at: String,
}

#[derive(Debug, Deserialize)]
struct GhRepo {
    name: String,
    stargazers_count: u32,
    forks_count: u32,
    language: Option<String>,
    fork: bool,
}

#[derive(Debug, Deserialize)]
struct GhCommitSearch {
    total_count: u32,
}

#[derive(Debug, Deserialize)]
struct GhEvent {
    #[serde(rename = "type")]
    event_type: String,
    payload: Option<GhEventPayload>,
}

#[derive(Debug, Deserialize)]
struct GhEventPayload {
    size: Option<u32>,
}

pub fn parse_github_url(raw: &str) -> Result<GitHubTarget, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Please paste a GitHub profile or repository URL.".into());
    }

    // Handle @username or plain username
    if !trimmed.contains('/') && !trimmed.contains('.') {
        let user = trimmed.trim_start_matches('@').trim();
        if is_valid_gh_segment(user) {
            return Ok(GitHubTarget {
                username: user.to_string(),
                repo: None,
            });
        }
        return Err("Invalid GitHub username format.".into());
    }

    let without_proto = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);

    let without_www = without_proto
        .strip_prefix("www.")
        .unwrap_or(without_proto);

    let path = if let Some(rest) = without_www.strip_prefix("github.com/") {
        rest
    } else if without_www == "github.com" {
        return Err("Please include a username in the GitHub URL (e.g. https://github.com/octocat).".into());
    } else if without_www.contains("github.com") {
        return Err("Unrecognized GitHub URL format.".into());
    } else {
        // Maybe user pasted "username/repo"
        without_www
    };

    let clean_path = path.split(['?', '#']).next().unwrap_or("");
    let segments: Vec<&str> = clean_path
        .split('/')
        .filter(|s| !s.is_empty())
        .collect();

    if segments.is_empty() {
        return Err("Could not find a GitHub username in that link.".into());
    }

    let username = segments[0];
    if !is_valid_gh_segment(username) {
        return Err(format!("'{}' does not look like a valid GitHub username.", username));
    }

    let repo = if segments.len() >= 2 && is_valid_gh_segment(segments[1]) {
        Some(segments[1].trim_end_matches(".git").to_string())
    } else {
        None
    };

    Ok(GitHubTarget {
        username: username.to_string(),
        repo,
    })
}

fn is_valid_gh_segment(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
}

fn build_headers() -> reqwest::header::HeaderMap {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::USER_AGENT,
        reqwest::header::HeaderValue::from_static("GitMon-Arcade/0.1"),
    );
    headers.insert(
        reqwest::header::ACCEPT,
        reqwest::header::HeaderValue::from_static("application/vnd.github+json"),
    );
    if let Ok(token) = std::env::var("GITHUB_TOKEN") {
        if !token.trim().is_empty() {
            if let Ok(val) = reqwest::header::HeaderValue::from_str(&format!("Bearer {}", token.trim())) {
                headers.insert(reqwest::header::AUTHORIZATION, val);
            }
        }
    }
    headers
}

pub async fn fetch_github_snapshot(
    client: &reqwest::Client,
    target: &GitHubTarget,
) -> Result<GitHubSnapshot, String> {
    let headers = build_headers();
    let user_url = format!("https://api.github.com/users/{}", target.username);
    let user_resp = client
        .get(&user_url)
        .headers(headers.clone())
        .send()
        .await
        .map_err(|e| format!("Network error reaching GitHub: {}", e))?;

    if user_resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(format!("GitHub user '{}' was not found.", target.username));
    }
    if user_resp.status() == reqwest::StatusCode::FORBIDDEN
        || user_resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS
    {
        return Err(
            "GitHub API rate limit reached. Try again in a few minutes or set GITHUB_TOKEN."
                .into(),
        );
    }
    if !user_resp.status().is_success() {
        return Err(format!("GitHub API returned status {}.", user_resp.status()));
    }

    let gh_user: GhUser = user_resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse GitHub user response: {}", e))?;

    let repos_url = format!(
        "https://api.github.com/users/{}/repos?per_page=100&sort=updated",
        gh_user.login
    );
    let repos_resp = client
        .get(&repos_url)
        .headers(headers.clone())
        .send()
        .await
        .map_err(|e| format!("Network error fetching repositories: {}", e))?;

    let repos: Vec<GhRepo> = if repos_resp.status().is_success() {
        repos_resp.json().await.unwrap_or_default()
    } else {
        Vec::new()
    };

    let mut total_stars = 0u32;
    let mut total_forks = 0u32;
    let mut lang_counts: HashMap<String, u32> = HashMap::new();

    for repo in &repos {
        total_stars = total_stars.saturating_add(repo.stargazers_count);
        total_forks = total_forks.saturating_add(repo.forks_count);
        if let Some(lang) = &repo.language {
            let weight = if repo.fork { 1 } else { 2 } + (repo.stargazers_count.min(20) / 5);
            *lang_counts.entry(lang.clone()).or_insert(0) += weight;
        }
    }

    // If a specific repository was linked, fetch its language breakdown and boost it
    if let Some(repo_name) = &target.repo {
        let langs_url = format!(
            "https://api.github.com/repos/{}/{}/languages",
            gh_user.login, repo_name
        );
        if let Ok(resp) = client.get(&langs_url).headers(headers.clone()).send().await {
            if resp.status().is_success() {
                if let Ok(repo_langs) = resp.json::<HashMap<String, u64>>().await {
                    if let Some((top_repo_lang, _)) =
                        repo_langs.iter().max_by_key(|(_, bytes)| *bytes)
                    {
                        *lang_counts.entry(top_repo_lang.clone()).or_insert(0) += 50;
                    }
                }
            }
        }
        // Also ensure we count the repo if it wasn't in the first 100
        if !repos.iter().any(|r| r.name.eq_ignore_ascii_case(repo_name)) {
            total_stars = total_stars.max(1);
        }
    }

    let mut languages: Vec<(String, u32)> = lang_counts.into_iter().collect();
    languages.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let primary_language = languages
        .first()
        .map(|(l, _)| l.clone())
        .unwrap_or_else(|| "Shell".to_string());

    // Fetch public commit count (search API + recent push events fallback)
    let mut total_commits = 0u32;
    let commits_url = format!("https://api.github.com/search/commits?q=author:{}", gh_user.login);
    if let Ok(resp) = client.get(&commits_url).headers(headers.clone()).send().await {
        if resp.status().is_success() {
            if let Ok(search) = resp.json::<GhCommitSearch>().await {
                total_commits = search.total_count;
            }
        }
    }
    if total_commits == 0 {
        let events_url = format!(
            "https://api.github.com/users/{}/events/public?per_page=100",
            gh_user.login
        );
        if let Ok(resp) = client.get(&events_url).headers(headers).send().await {
            if resp.status().is_success() {
                if let Ok(events) = resp.json::<Vec<GhEvent>>().await {
                    total_commits = events
                        .iter()
                        .filter(|e| e.event_type == "PushEvent")
                        .map(|e| e.payload.as_ref().and_then(|p| p.size).unwrap_or(1))
                        .sum();
                }
            }
        }
    }

    let account_age_years = DateTime::parse_from_rfc3339(&gh_user.created_at)
        .map(|dt| {
            let now = Utc::now();
            let days = (now.signed_duration_since(dt.with_timezone(&Utc))).num_days();
            (days.max(0) / 365) as u32
        })
        .unwrap_or(1);

    Ok(GitHubSnapshot {
        username: gh_user.login,
        display_name: gh_user.name,
        avatar_url: gh_user.avatar_url,
        profile_url: gh_user.html_url,
        target_repo: target.repo.clone(),
        public_repos: gh_user.public_repos,
        followers: gh_user.followers,
        total_stars,
        total_forks,
        total_commits,
        primary_language,
        languages: languages.into_iter().take(6).collect(),
        account_age_years,
        fetched_at: Utc::now().to_rfc3339(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_various_github_urls() {
        assert_eq!(
            parse_github_url("https://github.com/torvalds").unwrap(),
            GitHubTarget {
                username: "torvalds".into(),
                repo: None
            }
        );
        assert_eq!(
            parse_github_url("https://github.com/rust-lang/rust/").unwrap(),
            GitHubTarget {
                username: "rust-lang".into(),
                repo: Some("rust".into())
            }
        );
        assert_eq!(
            parse_github_url("github.com/octocat").unwrap(),
            GitHubTarget {
                username: "octocat".into(),
                repo: None
            }
        );
        assert_eq!(
            parse_github_url("@octocat").unwrap(),
            GitHubTarget {
                username: "octocat".into(),
                repo: None
            }
        );
        assert!(parse_github_url("   ").is_err());
    }
}
