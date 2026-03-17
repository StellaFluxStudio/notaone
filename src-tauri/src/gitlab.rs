use crate::gitea::{GiteaActivity, GiteaHeatmapPoint, GiteaRepository, GiteaStats, GiteaUser, RepoStats};
use chrono::{DateTime, Duration, Utc};
use reqwest::header::{AUTHORIZATION, USER_AGENT};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
struct GitLabUser {
    id: i64,
    username: String,
    name: String,
    email: Option<String>,
    avatar_url: String,
}

#[derive(Debug, Deserialize)]
struct GitLabProject {
    id: i64,
    name: String,
    path_with_namespace: String,
    description: Option<String>,
    visibility: String,
    web_url: String,
    star_count: i64,
    forks_count: i64,
    open_issues_count: i64,
    last_activity_at: String,
}

#[derive(Debug, Deserialize)]
struct GitLabEvent {
    id: i64,
    action_name: String,
    target_type: Option<String>,
    project_id: Option<i64>,
    created_at: String,
}

#[derive(Debug, Deserialize)]
struct GitLabCommit {
    id: String,
    short_id: String,
    title: String,
    created_at: String,
    stats: Option<GitLabCommitStats>,
}

#[derive(Debug, Deserialize)]
struct GitLabCommitStats {
    additions: i64,
    deletions: i64,
    total: i64,
}

fn client(token: &str) -> reqwest::Client {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(USER_AGENT, "NotaOne/0.2".parse().unwrap());
    headers.insert(
        AUTHORIZATION,
        format!("Bearer {}", token).parse().unwrap(),
    );

    reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .unwrap()
}

pub async fn fetch_user(base_url: &str, token: &str) -> Result<GiteaUser, Box<dyn std::error::Error>> {
    let url = format!("{}/api/v4/user", base_url.trim_end_matches('/'));
    let response = client(token).get(&url).send().await?;

    if !response.status().is_success() {
        return Err(format!("GitLab API error: {}", response.status()).into());
    }

    let user: GitLabUser = response.json().await?;
    Ok(GiteaUser {
        id: user.id,
        login: user.username.clone(),
        full_name: user.name,
        email: user.email.unwrap_or_default(),
        avatar_url: user.avatar_url,
    })
}

pub async fn fetch_repositories(
    base_url: &str,
    token: &str,
) -> Result<Vec<GiteaRepository>, Box<dyn std::error::Error>> {
    let url = format!(
        "{}/api/v4/projects?owned=true&per_page=100",
        base_url.trim_end_matches('/')
    );
    let response = client(token).get(&url).send().await?;

    if !response.status().is_success() {
        return Err(format!("GitLab API error: {}", response.status()).into());
    }

    let projects: Vec<GitLabProject> = response.json().await?;
    Ok(projects
        .into_iter()
        .map(|p| GiteaRepository {
            id: p.id,
            name: p.name,
            full_name: p.path_with_namespace,
            description: p.description,
            private: p.visibility != "public",
            html_url: p.web_url,
            language: None,
            stars_count: p.star_count,
            forks_count: p.forks_count,
            open_issues_count: p.open_issues_count,
            updated_at: p.last_activity_at,
        })
        .collect())
}

pub async fn fetch_activities(
    base_url: &str,
    token: &str,
    username: &str,
) -> Result<Vec<GiteaActivity>, Box<dyn std::error::Error>> {
    // GitLab uses user ID for events, so we need to get user first
    let user = fetch_user(base_url, token).await?;
    let url = format!(
        "{}/api/v4/users/{}/events?per_page=100",
        base_url.trim_end_matches('/'),
        user.id
    );
    let response = client(token).get(&url).send().await?;

    if !response.status().is_success() {
        return Err(format!("GitLab API error: {}", response.status()).into());
    }

    let events: Vec<GitLabEvent> = response.json().await?;
    Ok(events
        .into_iter()
        .map(|e| {
            let op_type = match e.action_name.as_str() {
                "pushed to" | "pushed new" => "commit_repo",
                "opened" if e.target_type.as_deref() == Some("MergeRequest") => "create_pull_request",
                "created" => "create_repo",
                _ => "unknown",
            };

            GiteaActivity {
                id: e.id,
                op_type: op_type.to_string(),
                act_user: user.clone(),
                repo: None,
                ref_name: None,
                created: e.created_at,
            }
        })
        .collect())
}

pub async fn fetch_stats(base_url: &str, token: &str) -> Result<GiteaStats, Box<dyn std::error::Error>> {
    let user = fetch_user(base_url, token).await?;
    let repos = fetch_repositories(base_url, token).await?;

    let mut total_commits_week = 0;
    let mut total_additions_week = 0;
    let mut total_deletions_week = 0;
    let mut repo_stats_list = Vec::new();
    let mut daily_commits: HashMap<String, i64> = HashMap::new();

    let one_week_ago = Utc::now() - Duration::days(7);

    for repo in &repos {
        let commits_url = format!(
            "{}/api/v4/projects/{}/repository/commits?since={}&per_page=100",
            base_url.trim_end_matches('/'),
            repo.id,
            one_week_ago.to_rfc3339()
        );

        let commits_response = client(token).get(&commits_url).send().await;
        if commits_response.is_err() {
            continue;
        }

        let commits_response = commits_response.unwrap();
        if !commits_response.status().is_success() {
            continue;
        }

        let commits: Vec<GitLabCommit> = commits_response.json().await.unwrap_or_default();
        let commit_count = commits.len() as i64;
        total_commits_week += commit_count;

        let mut repo_additions = 0;
        let mut repo_deletions = 0;

        for commit in &commits {
            // Get detailed commit stats
            let commit_detail_url = format!(
                "{}/api/v4/projects/{}/repository/commits/{}",
                base_url.trim_end_matches('/'),
                repo.id,
                commit.id
            );

            if let Ok(detail_response) = client(token).get(&commit_detail_url).send().await {
                if detail_response.status().is_success() {
                    if let Ok(detail) = detail_response.json::<GitLabCommit>().await {
                        if let Some(stats) = detail.stats {
                            repo_additions += stats.additions;
                            repo_deletions += stats.deletions;
                        }
                    }
                }
            }

            // Count daily commits
            if let Ok(dt) = DateTime::parse_from_rfc3339(&commit.created_at) {
                let date_key = dt.format("%Y-%m-%d").to_string();
                *daily_commits.entry(date_key).or_insert(0) += 1;
            }
        }

        total_additions_week += repo_additions;
        total_deletions_week += repo_deletions;

        if commit_count > 0 {
            repo_stats_list.push(RepoStats {
                repo_name: repo.name.clone(),
                repo_full_name: repo.full_name.clone(),
                commits_week: commit_count,
                additions_week: repo_additions,
                deletions_week: repo_deletions,
                total_changes_week: repo_additions + repo_deletions,
                last_commit_date: None,
            });
        }
    }

    // Build heatmap for last 14 days
    let mut heatmap = Vec::new();
    for i in (0..14).rev() {
        let date = Utc::now() - Duration::days(i);
        let date_key = date.format("%Y-%m-%d").to_string();
        let contributions = *daily_commits.get(&date_key).unwrap_or(&0);
        heatmap.push(GiteaHeatmapPoint {
            timestamp: date.timestamp(),
            contributions,
        });
    }

    repo_stats_list.sort_by(|a, b| b.commits_week.cmp(&a.commits_week));

    let active_days = daily_commits.len() as i64;
    let commits_per_day = if active_days > 0 {
        total_commits_week as f64 / active_days as f64
    } else {
        0.0
    };
    let lines_per_commit = if total_commits_week > 0 {
        (total_additions_week + total_deletions_week) as f64 / total_commits_week as f64
    } else {
        0.0
    };

    Ok(GiteaStats {
        total_repos: repos.len() as i64,
        total_commits_week,
        total_additions_week,
        total_deletions_week,
        commits_per_day,
        lines_per_commit,
        active_days_week: active_days,
        top_repos: repos.into_iter().take(5).collect(),
        repo_stats: repo_stats_list,
        recent_activities: vec![],
        heatmap,
    })
}
