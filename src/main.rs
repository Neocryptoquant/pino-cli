// 0xAbim ++++++
// pino-cli - Bootstrap Pinocchio Solana programs instantly

mod cli;
mod templates;
mod utils;

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    cli::run().await
}
