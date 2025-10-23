mod init;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "pino-cli")]
#[command(author, version, about = "A CLI tool to bootstrap Pinocchio Solana programs", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new Pinocchio program or workspace
    Init {
        /// Name of the program/project
        name: Option<String>,

        /// Create a single program (default)
        #[arg(short, long, conflicts_with = "workspace")]
        single: bool,

        /// Create a workspace with multiple programs
        #[arg(short, long, conflicts_with = "single")]
        workspace: bool,

        /// Include pinocchio-token support
        #[arg(long)]
        token: bool,

        /// Include pinocchio-associated-token-account support
        #[arg(long)]
        ata: bool,

        /// Include pinocchio-log support
        #[arg(long)]
        logging: bool,

        /// Include pinocchio-system support
        #[arg(long)]
        system: bool,

        /// Include pinocchio-pubkey support
        #[arg(long)]
        pubkey: bool,

        /// Test framework to use (litesvm, surfpool, solana-program-test)
        /// Can be specified multiple times for multiple frameworks
        #[arg(long = "test", value_name = "FRAMEWORK")]
        test_frameworks: Vec<String>,

        /// Solana version to use for dev dependencies
        #[arg(long, value_name = "VERSION")]
        solana_version: Option<String>,

        /// Pinocchio version to use
        #[arg(long, value_name = "VERSION")]
        pinocchio_version: Option<String>,

        /// Skip interactive prompts and use defaults/flags only
        #[arg(long)]
        no_interactive: bool,

        /// Use a specific Rust edition (2021 or 2024)
        #[arg(long, value_name = "EDITION")]
        edition: Option<String>,
    },
}

pub async fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init {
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
            no_interactive,
            edition,
        } => {
            init::handle_init(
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
                no_interactive,
                edition,
            )
            .await?;
        }
    }

    Ok(())
}
