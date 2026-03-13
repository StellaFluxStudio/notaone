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
    pub top_repos: Vec<GiteaRepository>,
    pub recent_activities: Vec<GiteaActivity>,
    pub heatmap: Vec<GiteaHeatmapPoint>,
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
    
    // Calculate weekly commit stats from recent activities
    let now = chrono::Utc::now().timestamp();
    let week_ago = now - (7 * 24 * 60 * 60);
    
    let total_commits_week = recent_activities.iter()
        .filter(|a| {
            if let Ok(created) = chrono::DateTime::parse_from_rfc3339(&a.created) {
                created.timestamp() >= week_ago
            } else {
                false
            }
        })
        .filter(|a| a.op_type == "commit_repo")
        .count() as i64;
    
    // For additions/deletions, we'd need to fetch commit details
    // For now, return 0 as placeholder - can be enhanced later
    let total_additions_week = 0;
    let total_deletions_week = 0;
    
    Ok(GiteaStats {
        total_repos,
        total_commits_week,
        total_additions_week,
        total_deletions_week,
        top_repos,
        recent_activities,
        heatmap,
    })
}
