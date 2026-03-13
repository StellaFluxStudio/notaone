use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WakapiStats {
    pub data: WakapiStatsData,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WakapiStatsData {
    pub username: String,
    pub total_seconds: f64,
    pub daily_average: f64,
    pub human_readable_total: String,
    pub human_readable_daily_average: String,
    pub range: String,
    pub languages: Vec<WakapiItem>,
    pub editors: Vec<WakapiItem>,
    pub projects: Vec<WakapiItem>,
    pub operating_systems: Vec<WakapiItem>,
    pub categories: Vec<WakapiItem>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WakapiItem {
    pub name: String,
    pub total_seconds: f64,
    pub percent: f64,
    pub text: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WakapiAllTime {
    pub data: WakapiAllTimeData,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WakapiAllTimeData {
    pub total_seconds: f64,
    pub text: String,
}

/// Fetch stats from Wakapi API
pub async fn fetch_stats(
    wakapi_url: &str,
    api_key: &str,
    range: &str,
) -> Result<WakapiStats, String> {
    let url = format!(
        "{}/api/compat/wakatime/v1/users/current/stats/{}",
        wakapi_url.trim_end_matches('/'),
        range
    );

    // Encode API key to base64
    let encoded_key = STANDARD.encode(api_key);

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .header("Authorization", format!("Basic {}", encoded_key))
        .send()
        .await
        .map_err(|e| format!("Network error: {}", e))?;

    if !response.status().is_success() {
        let status = response.status();
        let error_text = response
            .text()
            .await
            .unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!("API error ({}): {}", status, error_text));
    }

    let stats = response
        .json::<WakapiStats>()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    Ok(stats)
}

/// Fetch all-time stats from Wakapi API
pub async fn fetch_all_time(wakapi_url: &str, api_key: &str) -> Result<WakapiAllTime, String> {
    let url = format!(
        "{}/api/compat/wakatime/v1/users/current/all_time_since_today",
        wakapi_url.trim_end_matches('/')
    );

    let encoded_key = STANDARD.encode(api_key);

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .header("Authorization", format!("Basic {}", encoded_key))
        .send()
        .await
        .map_err(|e| format!("Network error: {}", e))?;

    if !response.status().is_success() {
        let status = response.status();
        let error_text = response
            .text()
            .await
            .unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!("API error ({}): {}", status, error_text));
    }

    let all_time = response
        .json::<WakapiAllTime>()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    Ok(all_time)
}

/// Test Wakapi connection
pub async fn test_connection(wakapi_url: &str, api_key: &str) -> Result<String, String> {
    // Try to fetch last_7_days stats as a connection test
    let stats = fetch_stats(wakapi_url, api_key, "last_7_days").await?;
    Ok(format!(
        "Connected successfully! User: {}",
        stats.data.username
    ))
}
