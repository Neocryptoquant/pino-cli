use anyhow::{Context, Result};
use indicatif::{ProgressBar, ProgressStyle};
use std::fs;
use std::path::PathBuf;

use crate::utils::keypair;
use super::files;

#[derive(Debug, Clone)]
pub enum ProjectType {
    Single,
    Workspace,
}

#[derive(Debug, Clone)]
pub enum TestFramework {
    LiteSvm,
    Surfpool,
    SolanaProgramTest,
}

#[derive(Debug, Clone)]
pub struct Features {
    pub token: bool,
    pub ata: bool,
    pub logging: bool,
    pub system: bool,
    pub pubkey: bool,
}

#[derive(Debug, Clone)]
pub struct ProjectConfig {
    pub name: String,
    pub project_type: ProjectType,
    pub features: Features,
    pub test_frameworks: Vec<TestFramework>,
    pub solana_version: String,
    pub pinocchio_version: String,
    pub edition: String,
    pub path: PathBuf,
}

pub async fn generate_project(config: &ProjectConfig) -> Result<()> {
    let pb = ProgressBar::new(8);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}")?
            .progress_chars("#>-"),
    );

    // Step 1: Create project directory
    pb.set_message("Creating project directory...");
    let project_path = config.path.join(&config.name);
    fs::create_dir_all(&project_path)
        .context(format!("Failed to create project directory: {:?}", project_path))?;
    pb.inc(1);

    // Step 2: Create directory structure
    pb.set_message("Creating directory structure...");
    create_directory_structure(&project_path, &config.project_type)?;
    pb.inc(1);

    // Step 3: Generate program keypair
    pb.set_message("Generating program keypair...");
    let keypair_path = project_path.join("target/deploy").join(format!("{}-keypair.json", config.name.replace('-', "_")));
    let program_id = keypair::generate_program_keypair(&keypair_path)?;
    pb.inc(1);

    // Step 4: Generate Cargo.toml
    pb.set_message("Generating Cargo.toml...");
    let cargo_toml_content = files::generate_cargo_toml(config)?;
    fs::write(project_path.join("Cargo.toml"), cargo_toml_content)
        .context("Failed to write Cargo.toml")?;
    pb.inc(1);

    // Step 5: Generate program source
    pb.set_message("Generating program source...");
    let lib_rs_content = files::generate_lib_rs(&program_id, &config.features)?;
    fs::write(project_path.join("src/lib.rs"), lib_rs_content)
        .context("Failed to write src/lib.rs")?;
    pb.inc(1);

    // Step 6: Generate test files
    pb.set_message("Generating test files...");
    generate_test_files(&project_path, config, &program_id)?;
    pb.inc(1);

    // Step 7: Generate additional files
    pb.set_message("Generating additional files...");
    generate_additional_files(&project_path, config)?;
    pb.inc(1);

    // Step 8: Initialize git
    pb.set_message("Initializing git repository...");
    let _ = std::process::Command::new("git")
        .args(&["init"])
        .current_dir(&project_path)
        .output(); // Ignore errors if git is not installed
    pb.inc(1);

    pb.finish_with_message("Done!");

    Ok(())
}

fn create_directory_structure(project_path: &PathBuf, project_type: &ProjectType) -> Result<()> {
    // Common directories
    fs::create_dir_all(project_path.join("src"))?;
    fs::create_dir_all(project_path.join("tests"))?;
    fs::create_dir_all(project_path.join("target/deploy"))?;

    match project_type {
        ProjectType::Workspace => {
            fs::create_dir_all(project_path.join("programs"))?;
        }
        ProjectType::Single => {
            // Single program structure is already created above
        }
    }

    Ok(())
}

fn generate_test_files(
    project_path: &PathBuf,
    config: &ProjectConfig,
    program_id: &str,
) -> Result<()> {
    for framework in &config.test_frameworks {
        let test_content = match framework {
            TestFramework::LiteSvm => files::generate_litesvm_test(&config.name, program_id)?,
            TestFramework::Surfpool => files::generate_surfpool_test(&config.name, program_id)?,
            TestFramework::SolanaProgramTest => {
                files::generate_solana_program_test(&config.name, program_id)?
            }
        };

        let test_filename = match framework {
            TestFramework::LiteSvm => "test_litesvm.rs",
            TestFramework::Surfpool => "test_surfpool.rs",
            TestFramework::SolanaProgramTest => "test_program.rs",
        };

        fs::write(project_path.join("tests").join(test_filename), test_content)
            .context(format!("Failed to write test file: {}", test_filename))?;
    }

    Ok(())
}

fn generate_additional_files(project_path: &PathBuf, config: &ProjectConfig) -> Result<()> {
    // .gitignore
    let gitignore_content = files::generate_gitignore()?;
    fs::write(project_path.join(".gitignore"), gitignore_content)
        .context("Failed to write .gitignore")?;

    // README.md
    let readme_content = files::generate_readme(config)?;
    fs::write(project_path.join("README.md"), readme_content)
        .context("Failed to write README.md")?;

    // Makefile
    let makefile_content = files::generate_makefile(config)?;
    fs::write(project_path.join("Makefile"), makefile_content)
        .context("Failed to write Makefile")?;

    Ok(())
}
