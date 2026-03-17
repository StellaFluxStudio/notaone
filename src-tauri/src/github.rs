use crate::gitea::{GiteaActivity, GiteaActivityRepo, GiteaHeatmapPoint, GiteaRepository, GiteaStats, GiteaUser, RepoStats};
use chrono::{DateTime, Duration, Utc};
use reqwest::header::{ACCEPT, AUTHORIZATION, USER_AGENT};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
struct GitHubUser {
    id: i64,
    login: String,
    name: Option<String>,
    email: Option<String>,
    avatar_url: String,
}

#[derive(Debug, Deserialize)]
struct GitHubRepository {
    id: i64,
    name: String,
    full_name: String,
    description: Option<String>,
    private: bool,
    html_url: String,
    language: Option<String>,
    stargazers_count: i64,
    forks_count: i64,
    open_issues_count: i64,
    updated_at: String,
    owner: GitHubOwner,
}

#[derive(Debug, Deserialize)]
struct GitHubOwner {
    login: String,
}

#[derive(Debug, Deserialize)]
struct GitHubEvent {
    id: String,
    #[serde(rename = "type")]
    event_type: String,
    repo: Option<GitHubEventRepo>,
    created_at: String,
}

#[derive(Debug, Deserialize)]
struct GitHubEventRepo {
    name: String,
}

#[derive(Debug, Deserialize)]
struct GitHubCommitListItem {
    sha: String,
    commit: GitHubCommitBasic,
}

#[derive(Debug, Deserialize)]
struct GitHubCommitBasic {
    author: Option<GitHubCommitAuthor>,
}

#[derive(Debug, Deserialize)]
struct GitHubCommitAuthor {
    date: String,
}

#[derive(Debug, Deserialize)]
struct GitHubCommitDetail {
    sha: String,
    commit: GitHubCommitBasic,
    stats: Option<GitHubCommitStats>,
}

#[derive(Debug, Deserialize)]
struct GitHubCommitStats {
    additions: i64,
    deletions: i64,
}

fn client(token: &str) -> reqwest::Client {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(USER_AGENT, "NotaOne/0.1".parse().unwrap());
    headers.insert(ACCEPT, "application/vnd.github+json".parse().unwrap());
    headers.insert(
        AUTHORIZATION,
        format!("Bearer {}", token).parse().unwrap(),
    );

    reqwest::Client::builder().default_headers(headers).build().unwrap()
}

pub async fn fetch_user(token: &str) -> Result<GiteaUser, Box<dyn std::error::Error>> {
    let response = client(token)
        .get("https://api.github.com/user")
        .send()
        .await?;

    if !response.status().is_success() {
        return Err(format!("GitHub API error: {}", response.status()).into());
    }

    let user: GitHubUser = response.json().await?;
    Ok(GiteaUser {
        id: user.id,
        login: user.login,
        full_name: user.name.unwrap_or_default(),
        email: user.email.unwrap_or_default(),
        avatar_url: user.avatar_url,
    })
}

pub async fn fetch_repositories(token: &str, limit: i64) -> Result<Vec<GiteaRepository>, Box<dyn std::error::Error>> {
    let response = client(token)
        .get(format!("https://api.github.com/user/repos?per_page={}&sort=updated", limit))
        .send()
        .await?;

    if !response.status().is_success() {
        return Err(format!("GitHub API error: {}", response.status()).into());
    }

    let repos: Vec<GitHubRepository> = response.json().await?;
    Ok(repos
        .into_iter()
        .map(|repo| GiteaRepository {
            id: repo.id,
            name: repo.name,
            full_name: repo.full_name,
            description: repo.description,
            private: repo.private,
            html_url: repo.html_url,
            language: repo.language,
            stars_count: repo.stargazers_count,
            forks_count: repo.forks_count,
            open_issues_count: repo.open_issues_count,
            updated_at: repo.updated_at,
        })
        .collect())
}

pub async fn fetch_activities(token: &str, username: &str, limit: i64) -> Result<Vec<GiteaActivity>, Box<dyn std::error::Error>> {
    let user = fetch_user(token).await?;
    let response = client(token)
        .get(format!("https://api.github.com/users/{}/events?per_page={}", username, limit))
        .send()
        .await?;

    if !response.status().is_success() {
        return Err(format!("GitHub API error: {}", response.status()).into());
    }

    let events: Vec<GitHubEvent> = response.json().await?;
    Ok(events
        .into_iter()
        .map(|event| {
            let repo = event.repo.map(|repo| GiteaActivityRepo {
                id: 0,
                name: repo.name.split('/').next_back().unwrap_or(&repo.name).to_string(),
                full_name: repo.name,
            });

            GiteaActivity {
                id: event.id.parse().unwrap_or(0),
                op_type: map_event_type(&event.event_type).to_string(),
                act_user: user.clone(),
                repo,
                ref_name: None,
                created: event.created_at,
            }
        })
        .collect())
}

fn map_event_type(event_type: &str) -> &'static str {
    match event_type {
        "PushEvent" => "commit_repo",
        "CreateEvent" => "create_repo",
        "WatchEvent" => "star_repo",
        _ => "activity",
    }
}

async fn fetch_repo_commit_list(token: &str, owner: &str, repo: &str) -> Result<Vec<GitHubCommitListItem>, Box<dyn std::error::Error>> {
    let since = (Utc::now() - Duration::days(7)).to_rfc3339();
    let response = client(token)
        .get(format!(
            "https://api.github.com/repos/{}/{}/commits?per_page=30&since={}",
            owner, repo, since
        ))
        .send()
        .await?;

    if response.status() == reqwest::StatusCode::CONFLICT || response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(Vec::new());
    }
    if !response.status().is_success() {
        return Err(format!("GitHub API error: {}", response.status()).into());
    }
    Ok(response.json().await?)
}

async fn fetch_commit_detail(token: &str, owner: &str, repo: &str, sha: &str) -> Result<GitHubCommitDetail, Box<dyn std::error::Error>> {
    let response = client(token)
        .get(format!("https://api.github.com/repos/{}/{}/commits/{}", owner, repo, sha))
        .send()
        .await?;
    if !response.status().is_success() {
        return Err(format!("GitHub API error: {}", response.status()).into());
    }
    Ok(response.json().await?)
}

pub async fn test_connection(token: &str) -> Result<GiteaUser, Box<dyn std::error::Error>> {
    fetch_user(token).await
}

pub async fn fetch_stats(token: &str) -> Result<GiteaStats, Box<dyn std::error::Error>> {
    let user = fetch_user(token).await?;
    let repos = fetch_repositories(token, 100).await?;
    let mut top_repos = repos.clone();
    top_repos.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    top_repos.truncate(5);

    let recent_activities = fetch_activities(token, &user.login, 20).await.unwrap_or_default();

    let mut repo_stats = Vec::new();
    let mut total_commits_week = 0;
    let mut total_additions_week = 0;
    let mut total_deletions_week = 0;
    let mut day_counts: HashMap<i64, i64> = HashMap::new();

    for repo in &repos {
        let parts: Vec<&str> = repo.full_name.split('/').collect();
        if parts.len() != 2 {
            continue;
        }
        let (owner, repo_name) = (parts[0], parts[1]);
        let commits = match fetch_repo_commit_list(token, owner, repo_name).await {
            Ok(commits) => commits,
            Err(_) => continue,
        };

        let mut repo_commits = 0;
        let mut repo_additions = 0;
        let mut repo_deletions = 0;
        let mut last_commit_date = None;

        for commit in commits {
            let Some(author) = commit.commit.author.as_ref() else { continue };
            let parsed = match DateTime::parse_from_rfc3339(&author.date) {
                Ok(v) => v,
                Err(_) => continue,
            };
            repo_commits += 1;
            total_commits_week += 1;
            *day_counts.entry(parsed.timestamp() / 86_400).or_insert(0) += 1;
            if last_commit_date.is_none() {
                last_commit_date = Some(author.date.clone());
            }

            if let Ok(detail) = fetch_commit_detail(token, owner, repo_name, &commit.sha).await {
                let _ = &detail.sha;
                let _ = &detail.commit;
                if let Some(stats) = detail.stats {
                    repo_additions += stats.additions;
                    repo_deletions += stats.deletions;
                    total_additions_week += stats.additions;
                    total_deletions_week += stats.deletions;
                }
            }
        }

        if repo_commits > 0 {
            repo_stats.push(RepoStats {
                repo_name: repo.name.clone(),
                repo_full_name: repo.full_name.clone(),
                commits_week: repo_commits,
                additions_week: repo_additions,
                deletions_week: repo_deletions,
                total_changes_week: repo_additions + repo_deletions,
                last_commit_date,
            });
        }
    }

    repo_stats.sort_by(|a, b| b.total_changes_week.cmp(&a.total_changes_week));

    let active_days_week = day_counts.len() as i64;
    let commits_per_day = if active_days_week > 0 {
        total_commits_week as f64 / active_days_week as f64
    } else {
        0.0
    };
    let lines_per_commit = if total_commits_week > 0 {
        (total_additions_week + total_deletions_week) as f64 / total_commits_week as f64
    } else {
        0.0
    };

    let mut heatmap_counts: Vec<GiteaHeatmapPoint> = day_counts
        .into_iter()
        .map(|(day, count)| GiteaHeatmapPoint {
            timestamp: day * 86_400,
            contributions: count,
        })
        .collect();
    heatmap_counts.sort_by_key(|item| item.timestamp);

    Ok(GiteaStats {
        total_repos: repos.len() as i64,
        total_commits_week,
        total_additions_week,
        total_deletions_week,
        commits_per_day,
        lines_per_commit,
        active_days_week,
        top_repos,
        repo_stats,
        recent_activities,
        heatmap: heatmap_counts,
    })
}
