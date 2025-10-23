use anyhow::Result;
use crate::templates::project::{Features, ProjectConfig, TestFramework};

pub fn generate_cargo_toml(config: &ProjectConfig) -> Result<String> {
    let mut cargo_toml = format!(
        r#"[package]
name = "{}"
version = "0.1.0"
edition = "{}"

[lib]
crate-type = ["cdylib"]

[dependencies]
bytemuck = "1.24.0"
pinocchio = "{}"
"#,
        config.name, config.edition, config.pinocchio_version
    );

    // Add optional Pinocchio dependencies
    if config.features.token {
        cargo_toml.push_str("pinocchio-token = \"0.4.0\"\n");
    }
    if config.features.ata {
        cargo_toml.push_str("pinocchio-associated-token-account = \"0.2.0\"\n");
    }
    if config.features.logging {
        cargo_toml.push_str("pinocchio-log = \"0.5.1\"\n");
    }
    if config.features.system {
        cargo_toml.push_str("pinocchio-system = \"0.3.0\"\n");
    }
    if config.features.pubkey {
        cargo_toml.push_str("pinocchio-pubkey = \"0.3.0\"\n");
    }

    // Add dev-dependencies based on test frameworks
    if !config.test_frameworks.is_empty() {
        cargo_toml.push_str("\n[dev-dependencies]\n");

        for framework in &config.test_frameworks {
            match framework {
                TestFramework::LiteSvm => {
                    cargo_toml.push_str("litesvm = \"0.8.1\"\n");
                    if config.features.token || config.features.ata {
                        cargo_toml.push_str("litesvm-token = \"0.8.1\"\n");
                    }
                }
                TestFramework::Surfpool => {
                    cargo_toml.push_str("surfpool = \"0.1.0\"\n");
                }
                TestFramework::SolanaProgramTest => {
                    cargo_toml.push_str(&format!(
                        "solana-program-test = \"{}\"\n",
                        config.solana_version
                    ));
                }
            }
        }

        // Common test dependencies
        cargo_toml.push_str(&format!("solana-instruction = \"{}\"\n", config.solana_version));
        cargo_toml.push_str(&format!("solana-keypair = \"{}\"\n", config.solana_version));
        cargo_toml.push_str(&format!("solana-message = \"{}\"\n", config.solana_version));
        cargo_toml.push_str(&format!("solana-native-token = \"{}\"\n", config.solana_version));
        cargo_toml.push_str(&format!("solana-pubkey = \"{}\"\n", config.solana_version));
        cargo_toml.push_str(&format!("solana-signer = \"{}\"\n", config.solana_version));
        cargo_toml.push_str(&format!("solana-transaction = \"{}\"\n", config.solana_version));

        if config.features.token || config.features.ata {
            cargo_toml.push_str("spl-associated-token-account = \"7.0.0\"\n");
        }
    }

    Ok(cargo_toml)
}

pub fn generate_lib_rs(program_id: &str, features: &Features) -> Result<String> {
    let mut lib_rs = String::from("use pinocchio::{\n    account_info::AccountInfo,\n    entrypoint,\n    entrypoint::ProgramResult,\n    msg,\n    program_error::ProgramError,\n    pubkey::Pubkey,\n};\n");

    // Add feature-specific imports
    if features.logging {
        lib_rs.push_str("use pinocchio_log::log;\n");
    }
    if features.token {
        lib_rs.push_str("use pinocchio_token::instructions::*;\n");
    }
    if features.system {
        lib_rs.push_str("use pinocchio_system::instructions::*;\n");
    }

    lib_rs.push_str(&format!(
        r#"
pinocchio::declare_id!("{}");

entrypoint!(process_instruction);

pub fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {{
    // TODO: Implement your program logic here

    msg!("Hello from Pinocchio!");
    "#,
        program_id
    ));

    if features.logging {
        lib_rs.push_str(r#"
    log!("Processing instruction with {} accounts", accounts.len());
"#);
    }

    lib_rs.push_str(
        r#"

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_program_id() {
        // Verify the program ID is correctly declared
        assert_ne!(id(), Pubkey::default());
    }
}
"#,
    );

    Ok(lib_rs)
}

pub fn generate_litesvm_test(program_name: &str, program_id: &str) -> Result<String> {
    Ok(format!(
        r#"use litesvm::LiteSVM;
use solana_instruction::{{AccountMeta, Instruction}};
use solana_keypair::Keypair;
use solana_pubkey::Pubkey;
use solana_signer::Signer;
use solana_transaction::Transaction;

const PROGRAM_ID: &str = "{}";

#[test]
fn test_program() {{
    // Load the compiled program
    let program_data = include_bytes!("../target/deploy/{}.so");
    let program_id = PROGRAM_ID.parse::<Pubkey>().unwrap();

    // Create a new LiteSVM instance
    let mut svm = LiteSVM::new();

    // Add the program to the SVM
    svm.add_program(program_id, program_data);

    // Create a test keypair
    let payer = Keypair::new();

    // Airdrop some SOL to the payer
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();

    // Create an instruction
    let instruction = Instruction::new_with_bytes(
        program_id,
        &[], // Empty instruction data
        vec![
            AccountMeta::new(payer.pubkey(), true),
        ],
    );

    // Create and send transaction
    let tx = Transaction::new_signed_with_payer(
        &[instruction],
        Some(&payer.pubkey()),
        &[&payer],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(tx);
    assert!(result.is_ok(), "Transaction failed: {{:?}}", result.err());
}}
"#,
        program_id,
        program_name.replace('-', "_")
    ))
}

pub fn generate_surfpool_test(program_name: &str, program_id: &str) -> Result<String> {
    Ok(format!(
        r#"use surfpool::{{SurfPool, PoolBuilder}};
use solana_instruction::{{AccountMeta, Instruction}};
use solana_keypair::Keypair;
use solana_pubkey::Pubkey;
use solana_signer::Signer;
use solana_transaction::Transaction;

const PROGRAM_ID: &str = "{}";

#[test]
fn test_program_with_surfpool() {{
    // Load the compiled program
    let program_data = include_bytes!("../target/deploy/{}.so");
    let program_id = PROGRAM_ID.parse::<Pubkey>().unwrap();

    // Create a new SurfPool instance
    let mut pool = PoolBuilder::new()
        .add_program(program_id, program_data)
        .build();

    // Create a test keypair
    let payer = Keypair::new();

    // Airdrop some SOL to the payer
    pool.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();

    // Create an instruction
    let instruction = Instruction::new_with_bytes(
        program_id,
        &[], // Empty instruction data
        vec![
            AccountMeta::new(payer.pubkey(), true),
        ],
    );

    // Create and send transaction
    let tx = Transaction::new_signed_with_payer(
        &[instruction],
        Some(&payer.pubkey()),
        &[&payer],
        pool.latest_blockhash(),
    );

    let result = pool.process_transaction(tx);
    assert!(result.is_ok(), "Transaction failed: {{:?}}", result.err());
}}
"#,
        program_id,
        program_name.replace('-', "_")
    ))
}

pub fn generate_solana_program_test(program_name: &str, program_id: &str) -> Result<String> {
    Ok(format!(
        r#"use solana_program_test::{{tokio, ProgramTest}};
use solana_instruction::{{AccountMeta, Instruction}};
use solana_keypair::Keypair;
use solana_pubkey::Pubkey;
use solana_signer::Signer;
use solana_transaction::Transaction;

const PROGRAM_ID: &str = "{}";

#[tokio::test]
async fn test_program() {{
    let program_id = PROGRAM_ID.parse::<Pubkey>().unwrap();

    let mut program_test = ProgramTest::new(
        "{}",
        program_id,
        None, // Use the default processor
    );

    let (mut banks_client, payer, recent_blockhash) = program_test.start().await;

    // Create an instruction
    let instruction = Instruction::new_with_bytes(
        program_id,
        &[], // Empty instruction data
        vec![
            AccountMeta::new(payer.pubkey(), true),
        ],
    );

    // Create and send transaction
    let mut transaction = Transaction::new_with_payer(
        &[instruction],
        Some(&payer.pubkey()),
    );
    transaction.sign(&[&payer], recent_blockhash);

    let result = banks_client.process_transaction(transaction).await;
    assert!(result.is_ok(), "Transaction failed: {{:?}}", result.err());
}}
"#,
        program_id, program_name
    ))
}

pub fn generate_gitignore() -> Result<String> {
    Ok(r#"# Rust
target/
**/*.rs.bk
*.pdb

# Solana
test-ledger/
.anchor/

# IDE
.vscode/
.idea/
*.swp
*.swo
*~

# OS
.DS_Store
Thumbs.db

# Keypairs (keep deploy keypair in version control for consistency)
# *-keypair.json
"#
    .to_string())
}

pub fn generate_readme(config: &ProjectConfig) -> Result<String> {
    let mut readme = format!(
        r#"# {}

A Solana program built with Pinocchio.

## Features

"#,
        config.name
    );

    if config.features.token {
        readme.push_str("- Token support (pinocchio-token)\n");
    }
    if config.features.ata {
        readme.push_str("- Associated Token Account support (pinocchio-associated-token-account)\n");
    }
    if config.features.logging {
        readme.push_str("- Logging support (pinocchio-log)\n");
    }
    if config.features.system {
        readme.push_str("- System program support (pinocchio-system)\n");
    }
    if config.features.pubkey {
        readme.push_str("- Pubkey utilities (pinocchio-pubkey)\n");
    }

    readme.push_str(
        r#"
## Prerequisites

- Rust (latest stable)
- Solana CLI tools
- Anchor CLI (optional, for additional tooling)

## Building

```bash
make build
```

## Testing

```bash
make test
```

## Deployment

```bash
# Deploy to devnet
make deploy-devnet

# Deploy to mainnet
make deploy-mainnet
```

## Development

```bash
# Clean build artifacts
make clean

# Run clippy
make clippy

# Format code
make fmt
```

## Project Structure

```
.
├── src/
│   └── lib.rs          # Program entrypoint
├── tests/              # Integration tests
├── target/
│   └── deploy/         # Compiled program and keypair
├── Cargo.toml
├── Makefile
└── README.md
```

## Resources

- [Pinocchio Documentation](https://github.com/febo/pinocchio)
- [Solana Documentation](https://docs.solana.com/)

---

Generated with [pino-cli](https://github.com/yourusername/pino-cli)
"#,
    );

    Ok(readme)
}

pub fn generate_makefile(config: &ProjectConfig) -> Result<String> {
    let program_name = config.name.replace('-', "_");

    Ok(format!(
        r#".PHONY: build test clean deploy-devnet deploy-mainnet clippy fmt

# Build the program
build:
	cargo build-sbf

# Run tests
test: build
	cargo test

# Clean build artifacts
clean:
	cargo clean
	rm -rf test-ledger

# Deploy to devnet
deploy-devnet: build
	solana program deploy \
		--program-id target/deploy/{}-keypair.json \
		target/deploy/{}.so \
		--url devnet

# Deploy to mainnet (use with caution!)
deploy-mainnet: build
	@echo "WARNING: Deploying to mainnet!"
	@read -p "Are you sure? [y/N] " -n 1 -r; \
	echo; \
	if [[ $$REPLY =~ ^[Yy]$$ ]]; then \
		solana program deploy \
			--program-id target/deploy/{}-keypair.json \
			target/deploy/{}.so \
			--url mainnet-beta; \
	fi

# Run clippy
clippy:
	cargo clippy -- -D warnings

# Format code
fmt:
	cargo fmt

# Show program ID
program-id:
	@solana-keygen pubkey target/deploy/{}-keypair.json

# Create a new program keypair
new-keypair:
	solana-keygen new --no-bip39-passphrase -o target/deploy/{}-keypair.json --force
"#,
        program_name, program_name, program_name, program_name, program_name, program_name
    ))
}
