use anyhow::{Context, Result};
use regex::Regex;
use std::process::Command;

/// Detect the appropriate Rust edition based on rustc version
/// Returns "2021" for older rustc versions, "2024" for newer ones
pub fn detect_edition() -> Result<String> {
    let output = Command::new("rustc")
        .arg("--version")
        .output()
        .context("Failed to execute rustc --version")?;

    let version_str = String::from_utf8_lossy(&output.stdout);
    let version = parse_rustc_version(&version_str)?;

    // Rust 2024 edition is stable from rustc 1.85.0+
    // For build-sbf compatibility, we need to be conservative
    // Use 2024 only if rustc >= 1.85.0
    if version.0 > 1 || (version.0 == 1 && version.1 >= 85) {
        Ok("2024".to_string())
    } else {
        Ok("2021".to_string())
    }
}

fn parse_rustc_version(version_str: &str) -> Result<(u32, u32, u32)> {
    let re = Regex::new(r"rustc (\d+)\.(\d+)\.(\d+)")?;
    let caps = re
        .captures(version_str)
        .context("Failed to parse rustc version")?;

    let major = caps[1].parse::<u32>()?;
    let minor = caps[2].parse::<u32>()?;
    let patch = caps[3].parse::<u32>()?;

    Ok((major, minor, patch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_rustc_version() {
        let version = parse_rustc_version("rustc 1.83.0 (90b35a623 2024-11-26)").unwrap();
        assert_eq!(version, (1, 83, 0));

        let version = parse_rustc_version("rustc 1.85.0-nightly (abc123 2024-12-01)").unwrap();
        assert_eq!(version, (1, 85, 0));
    }
}
