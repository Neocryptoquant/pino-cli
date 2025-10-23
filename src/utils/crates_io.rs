use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Deserialize)]
struct CrateResponse {
    #[serde(rename = "crate")]
    crate_info: CrateInfo,
}

#[derive(Deserialize)]
struct CrateInfo {
    max_version: String,
}

/// Fetch the latest version of a crate from crates.io
pub async fn get_latest_version(crate_name: &str) -> Result<String> {
    let url = format!("https://crates.io/api/v1/crates/{}", crate_name);

    let response: CrateResponse = ureq::get(&url)
        .set("User-Agent", "pino-cli")
        .call()
        .context(format!("Failed to fetch crate info for {}", crate_name))?
        .into_json()
        .context("Failed to parse crates.io response")?;

    Ok(response.crate_info.max_version)
}
