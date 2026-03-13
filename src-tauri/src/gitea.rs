use reqwest;
use serde::{Deserialize, Serialize};

// Gitea user info
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GiteaUser {
    pub id: i64,
    pub login: String,
    pub full_name: String,
    pub email: String,
    pub avatar_url: String,
}

// Gitea repository
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GiteaRepository {
    pub id: i64,
    pub name: String,
    pub full_name: String,
    pub description: Option<String>,
    pub private: bool,
    pub html_url: String,
    pub language: Option<String>,
    pub stars_count: i64,
    pub forks_count: i64,
    pub open_issues_count: i64,
    pub updated_at: String,
}

// Gitea contribution heatmap point
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GiteaHeatmapPoint {
    pub timestamp: i64,
    pub contributions: i64,
}

// Gitea activity feed item
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GiteaActivity {
    pub id: i64,
    pub op_type: String,
    pub act_user: GiteaUser,
    pub repo: Option<GiteaActivityRepo>,
    pub ref_name: Option<String>,
    pub created: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GiteaActivityRepo {
    pub id: i64,
    pub name: String,
    pub full_name: String,
}

// Gitea commit
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GiteaCommit {
    pub sha: String,
    pub commit: GiteaCommitDetail,
    pub author: Option<GiteaUser>,
    pub stats: Option<GiteaCommitStats>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GiteaCommitDetail {
    pub message: String,
    pub author: GiteaCommitAuthor,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GiteaCommitAuthor {
    pub name: String,
    pub email: String,
    pub date: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GiteaCommitStats {
    pub total: i64,
    pub additions: i64,
    pub deletions: i64,
}

// Aggregated stats for dashboard
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GiteaStats {
    pub total_repos: i64,
    pub total_commits_week: i64,
    pub total_additions_week: i64,
    pub total_deletions_week: i64,
    pub commits_per_day: f64,
    pub lines_per_commit: f64,
    pub active_days_week: i64,
    pub top_repos: Vec<GiteaRepository>,
    pub repo_stats: Vec<RepoStats>,
    pub recent_activities: Vec<GiteaActivity>,
    pub heatmap: Vec<GiteaHeatmapPoint>,
}

// Per-repository statistics
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RepoStats {
    pub repo_name: String,
    pub repo_full_name: String,
    pub commits_week: i64,
    pub additions_week: i64,
    pub deletions_week: i64,
    pub total_changes_week: i64,
    pub last_commit_date: Option<String>,
}

pub async fn fetch_user(gitea_url: &str, token: &str) -> Result<GiteaUser, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let url = format!("{}/api/v1/user", gitea_url.trim_end_matches('/'));
    
    let response = client
        .get(&url)
        .header("Authorization", format!("token {}", token))
        .send()
        .await?;
    
    if !response.status().is_success() {
        return Err(format!("Gitea API error: {}", response.status()).into());
    }
    
    let user: GiteaUser = response.json().await?;
    Ok(user)
}

pub async fn fetch_repositories(gitea_url: &str, token: &str, limit: i64) -> Result<Vec<GiteaRepository>, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let url = format!("{}/api/v1/user/repos?limit={}", gitea_url.trim_end_matches('/'), limit);
    
    let response = client
        .get(&url)
        .header("Authorization", format!("token {}", token))
        .send()
        .await?;
    
    if !response.status().is_success() {
        return Err(format!("Gitea API error: {}", response.status()).into());
    }
    
    let repos: Vec<GiteaRepository> = response.json().await?;
    Ok(repos)
}

pub async fn fetch_heatmap(gitea_url: &str, token: &str, username: &str) -> Result<Vec<GiteaHeatmapPoint>, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let url = format!("{}/api/v1/users/{}/heatmap", gitea_url.trim_end_matches('/'), username);
    
    let response = client
        .get(&url)
        .header("Authorization", format!("token {}", token))
        .send()
        .await?;
    
    if !response.status().is_success() {
        return Err(format!("Gitea API error: {}", response.status()).into());
    }
    
    let heatmap: Vec<GiteaHeatmapPoint> = response.json().await?;
    Ok(heatmap)
}

pub async fn fetch_activities(gitea_url: &str, token: &str, username: &str, limit: i64) -> Result<Vec<GiteaActivity>, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let url = format!("{}/api/v1/users/{}/activities/feeds?only-performed-by=true&limit={}", 
        gitea_url.trim_end_matches('/'), username, limit);
    
    let response = client
        .get(&url)
        .header("Authorization", format!("token {}", token))
        .send()
        .await?;
    
    if !response.status().is_success() {
        return Err(format!("Gitea API error: {}", response.status()).into());
    }
    
    let activities: Vec<GiteaActivity> = response.json().await?;
    Ok(activities)
}

pub async fn fetch_repo_commits(
    gitea_url: &str, 
    token: &str, 
    owner: &str, 
    repo: &str, 
    limit: i64
) -> Result<Vec<GiteaCommit>, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let url = format!("{}/api/v1/repos/{}/{}/commits?limit={}&stat=true", 
        gitea_url.trim_end_matches('/'), owner, repo, limit);
    
    let response = client
        .get(&url)
        .header("Authorization", format!("token {}", token))
        .send()
        .await?;
    
    if !response.status().is_success() {
        return Err(format!("Gitea API error: {}", response.status()).into());
    }
    
    let commits: Vec<GiteaCommit> = response.json().await?;
    Ok(commits)
}

pub async fn test_connection(gitea_url: &str, token: &str) -> Result<GiteaUser, Box<dyn std::error::Error>> {
    fetch_user(gitea_url, token).await
}

pub async fn fetch_stats(gitea_url: &str, token: &str) -> Result<GiteaStats, Box<dyn std::error::Error>> {
    // Fetch user info first
    let user = fetch_user(gitea_url, token).await?;
    
    // Fetch repositories
    let repos = fetch_repositories(gitea_url, token, 100).await?;
    let total_repos = repos.len() as i64;
    
    // Get top 5 repos by update time
    let mut top_repos = repos.clone();
    top_repos.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    top_repos.truncate(5);
    
    // Fetch heatmap
    let heatmap = fetch_heatmap(gitea_url, token, &user.login).await?;
    
    // Fetch recent activities
    let recent_activities = fetch_activities(gitea_url, token, &user.login, 20).await?;
    
    // Calculate time boundaries
    let now = chrono::Utc::now().timestamp();
    let week_ago = now - (7 * 24 * 60 * 60);
    
    // Fetch detailed commit stats for each repo
    let mut repo_stats = Vec::new();
    let mut total_commits_week = 0;
    let mut total_additions_week = 0;
    let mut total_deletions_week = 0;
    let mut commit_dates = std::collections::HashSet::new();
    
    for repo in &repos {
        // Parse owner and repo name from full_name
        let parts: Vec<&str> = repo.full_name.split('/').collect();
        if parts.len() != 2 {
            continue;
        }
        let owner = parts[0];
        let repo_name = parts[1];
        
        // Fetch recent commits with stats for this repo
        match fetch_repo_commits(gitea_url, token, owner, repo_name, 50).await {
            Ok(commits) => {
                let mut repo_commits = 0;
                let mut repo_additions = 0;
                let mut repo_deletions = 0;
                let mut last_commit_date: Option<String> = None;
                
                for commit in commits {
                    // Parse commit date
                    if let Ok(commit_time) = chrono::DateTime::parse_from_rfc3339(&commit.commit.author.date) {
                        let commit_timestamp = commit_time.timestamp();
                        
                        // Check if within last week
                        if commit_timestamp >= week_ago {
                            repo_commits += 1;
                            total_commits_week += 1;
                            
                            // Track unique active days
                            let date_str = commit_time.format("%Y-%m-%d").to_string();
                            commit_dates.insert(date_str);
                            
                            // Add stats if available
                            if let Some(stats) = &commit.stats {
                                repo_additions += stats.additions;
                                repo_deletions += stats.deletions;
                                total_additions_week += stats.additions;
                                total_deletions_week += stats.deletions;
                            }
                            
                            // Track last commit date
                            if last_commit_date.is_none() {
                                last_commit_date = Some(commit.commit.author.date.clone());
                            }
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
            Err(e) => {
                eprintln!("Failed to fetch commits for {}: {}", repo.full_name, e);
            }
        }
    }
    
    // Sort repo_stats by total changes
    repo_stats.sort_by(|a, b| b.total_changes_week.cmp(&a.total_changes_week));
    
    // Calculate efficiency metrics
    let active_days_week = commit_dates.len() as i64;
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
    
    Ok(GiteaStats {
        total_repos,
        total_commits_week,
        total_additions_week,
        total_deletions_week,
        commits_per_day,
        lines_per_commit,
        active_days_week,
        top_repos,
        repo_stats,
        recent_activities,
        heatmap,
    })
}
