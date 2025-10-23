use anyhow::Result;
use console::style;
use dialoguer::{theme::ColorfulTheme, Confirm, Input, MultiSelect, Select};
use std::path::PathBuf;

use crate::templates::project::{ProjectConfig, ProjectType, TestFramework};
use crate::utils::{crates_io, rustc};

#[allow(clippy::too_many_arguments)]
pub async fn handle_init(
    name: Option<String>,
    single: bool,
    workspace: bool,
    token: bool,
    ata: bool,
    logging: bool,
    system: bool,
    pubkey: bool,
    test_frameworks: Vec<String>,
    solana_version: Option<String>,
    pinocchio_version: Option<String>,
    no_interactive: bool,
    edition: Option<String>,
) -> Result<()> {
    println!("{}", style("🌲 Pino CLI - Pinocchio Project Generator").bold().cyan());
    println!();

    let config = if no_interactive {
        // Non-interactive mode: use flags or defaults
        build_config_from_flags(
            name,
            single,
            workspace,
            token,
            ata,
            logging,
            system,
            pubkey,
            test_frameworks,
            solana_version,
            pinocchio_version,
            edition,
        )
        .await?
    } else {
        // Interactive mode
        build_config_interactive(
            name,
            single,
            workspace,
            token,
            ata,
            logging,
            system,
            pubkey,
            test_frameworks,
            solana_version,
            pinocchio_version,
            edition,
        )
        .await?
    };

    println!();
    println!("{}", style("📦 Configuration:").bold().green());
    println!("  Project name: {}", style(&config.name).yellow());
    println!("  Project type: {}", style(format!("{:?}", config.project_type)).yellow());
    println!("  Rust edition: {}", style(&config.edition).yellow());
    println!();

    // Generate the project
    crate::templates::project::generate_project(&config).await?;

    println!();
    println!("{}", style("✅ Project created successfully!").bold().green());
    println!();
    println!("Next steps:");
    println!("  cd {}", style(&config.name).cyan());
    println!("  {}", style("make build").cyan());
    println!("  {}", style("make test").cyan());
    println!();

    Ok(())
}

async fn build_config_from_flags(
    name: Option<String>,
    _single: bool,
    workspace: bool,
    token: bool,
    ata: bool,
    logging: bool,
    system: bool,
    pubkey: bool,
    test_frameworks: Vec<String>,
    solana_version: Option<String>,
    pinocchio_version: Option<String>,
    edition: Option<String>,
) -> Result<ProjectConfig> {
    let name = name.unwrap_or_else(|| "my-pinocchio-program".to_string());

    let project_type = if workspace {
        ProjectType::Workspace
    } else {
        ProjectType::Single
    };

    let edition = if let Some(ed) = edition {
        ed
    } else {
        rustc::detect_edition()?
    };

    let test_frameworks = parse_test_frameworks(&test_frameworks)?;

    // Fetch latest versions if not specified
    let pinocchio_version = if let Some(v) = pinocchio_version {
        v
    } else {
        crates_io::get_latest_version("pinocchio").await?
    };

    let solana_version = if let Some(v) = solana_version {
        v
    } else {
        crates_io::get_latest_version("solana-sdk").await?
    };

    Ok(ProjectConfig {
        name,
        project_type,
        features: crate::templates::project::Features {
            token,
            ata,
            logging,
            system,
            pubkey,
        },
        test_frameworks,
        solana_version,
        pinocchio_version,
        edition,
        path: PathBuf::from("."),
    })
}

#[allow(clippy::too_many_arguments)]
async fn build_config_interactive(
    name: Option<String>,
    single: bool,
    workspace: bool,
    token: bool,
    ata: bool,
    logging: bool,
    system: bool,
    pubkey: bool,
    test_frameworks: Vec<String>,
    solana_version: Option<String>,
    pinocchio_version: Option<String>,
    edition: Option<String>,
) -> Result<ProjectConfig> {
    let theme = ColorfulTheme::default();

    // Project name
    let name = if let Some(n) = name {
        n
    } else {
        Input::with_theme(&theme)
            .with_prompt("Project name")
            .default("my-pinocchio-program".to_string())
            .interact_text()?
    };

    // Project type
    let project_type = if single || workspace {
        if workspace {
            ProjectType::Workspace
        } else {
            ProjectType::Single
        }
    } else {
        let options = vec!["Single program", "Workspace (multiple programs)"];
        let selection = Select::with_theme(&theme)
            .with_prompt("Project type")
            .items(&options)
            .default(0)
            .interact()?;

        if selection == 0 {
            ProjectType::Single
        } else {
            ProjectType::Workspace
        }
    };

    // Features
    let features = if token || ata || logging || system || pubkey {
        crate::templates::project::Features {
            token,
            ata,
            logging,
            system,
            pubkey,
        }
    } else {
        let feature_options = vec![
            "Token (pinocchio-token)",
            "Associated Token Account (pinocchio-associated-token-account)",
            "Logging (pinocchio-log)",
            "System (pinocchio-system)",
            "Pubkey (pinocchio-pubkey)",
        ];

        let selections = MultiSelect::with_theme(&theme)
            .with_prompt("Select features to include (use Space to select, Enter to confirm)")
            .items(&feature_options)
            .interact()?;

        crate::templates::project::Features {
            token: selections.contains(&0),
            ata: selections.contains(&1),
            logging: selections.contains(&2),
            system: selections.contains(&3),
            pubkey: selections.contains(&4),
        }
    };

    // Test frameworks
    let test_frameworks = if !test_frameworks.is_empty() {
        parse_test_frameworks(&test_frameworks)?
    } else {
        let framework_options = vec!["litesvm", "surfpool", "solana-program-test"];
        let selections = MultiSelect::with_theme(&theme)
            .with_prompt("Select test frameworks (use Space to select, Enter to confirm)")
            .items(&framework_options)
            .defaults(&[true, false, false]) // litesvm selected by default
            .interact()?;

        let mut frameworks = Vec::new();
        if selections.contains(&0) {
            frameworks.push(TestFramework::LiteSvm);
        }
        if selections.contains(&1) {
            frameworks.push(TestFramework::Surfpool);
        }
        if selections.contains(&2) {
            frameworks.push(TestFramework::SolanaProgramTest);
        }
        frameworks
    };

    // Edition detection
    let detected_edition = rustc::detect_edition()?;
    let edition = if let Some(ed) = edition {
        ed
    } else {
        let use_detected = Confirm::with_theme(&theme)
            .with_prompt(format!(
                "Use detected Rust edition {} (recommended for build-sbf compatibility)?",
                style(&detected_edition).yellow()
            ))
            .default(true)
            .interact()?;

        if use_detected {
            detected_edition
        } else {
            let edition_options = vec!["2021", "2024"];
            let selection = Select::with_theme(&theme)
                .with_prompt("Select Rust edition")
                .items(&edition_options)
                .default(0)
                .interact()?;
            edition_options[selection].to_string()
        }
    };

    // Fetch versions
    println!();
    println!("{}", style("📡 Fetching latest crate versions...").dim());

    let pinocchio_version = if let Some(v) = pinocchio_version {
        v
    } else {
        crates_io::get_latest_version("pinocchio").await?
    };

    let solana_version = if let Some(v) = solana_version {
        v
    } else {
        crates_io::get_latest_version("solana-sdk").await?
    };

    println!("  Pinocchio: {}", style(&pinocchio_version).green());
    println!("  Solana: {}", style(&solana_version).green());

    Ok(ProjectConfig {
        name,
        project_type,
        features,
        test_frameworks,
        solana_version,
        pinocchio_version,
        edition,
        path: PathBuf::from("."),
    })
}

fn parse_test_frameworks(frameworks: &[String]) -> Result<Vec<TestFramework>> {
    let mut result = Vec::new();
    for framework in frameworks {
        match framework.to_lowercase().as_str() {
            "litesvm" => result.push(TestFramework::LiteSvm),
            "surfpool" => result.push(TestFramework::Surfpool),
            "solana-program-test" => result.push(TestFramework::SolanaProgramTest),
            _ => anyhow::bail!("Unknown test framework: {}", framework),
        }
    }
    Ok(result)
}
