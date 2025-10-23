use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use std::process::Command;

/// Generate a Solana program keypair using solana-keygen
pub fn generate_program_keypair(output_path: &Path) -> Result<String> {
    // Ensure the parent directory exists
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)
            .context(format!("Failed to create directory: {:?}", parent))?;
    }

    // Run solana-keygen
    let output = Command::new("solana-keygen")
        .args(&["new", "--no-bip39-passphrase", "-o"])
        .arg(output_path)
        .arg("--force") // Overwrite if exists
        .arg("--silent") // Suppress output
        .output()
        .context("Failed to execute solana-keygen. Is it installed?")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("solana-keygen failed: {}", stderr);
    }

    // Read the generated keypair and extract the pubkey
    extract_pubkey_from_keypair(output_path)
}

/// Extract the public key from a keypair file
pub fn extract_pubkey_from_keypair(keypair_path: &Path) -> Result<String> {
    let output = Command::new("solana-keygen")
        .args(&["pubkey"])
        .arg(keypair_path)
        .output()
        .context("Failed to extract pubkey from keypair")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Failed to get pubkey: {}", stderr);
    }

    let pubkey = String::from_utf8_lossy(&output.stdout)
        .trim()
        .to_string();

    Ok(pubkey)
}
