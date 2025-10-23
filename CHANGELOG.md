# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-01-23

### Added
- Initial release of pino-cli
- Interactive project initialization with beautiful prompts
- Non-interactive mode with comprehensive CLI flags
- Support for single program and workspace project types
- Feature selection for Pinocchio crates:
  - pinocchio-token
  - pinocchio-associated-token-account
  - pinocchio-log
  - pinocchio-system
  - pinocchio-pubkey
- Multiple test framework support:
  - litesvm
  - surfpool
  - solana-program-test
- Automatic program keypair generation with solana-keygen
- Auto-injection of program ID into lib.rs using declare_id!
- Smart Rust edition detection for build-sbf compatibility
- Dynamic crate version fetching from crates.io
- Generated project files:
  - Cargo.toml with all dependencies
  - src/lib.rs with proper imports and structure
  - Test files for selected frameworks
  - Makefile with common commands (build, test, deploy)
  - README.md with project documentation
  - .gitignore for Rust/Solana projects
- Automatic git repository initialization
- Progress indicators during project generation
- Comprehensive CLI help and documentation

### Features
- Zero-configuration quick start
- Customizable through flags or interactive prompts
- Latest crate versions by default
- Build-sbf compatible edition detection
- Ready-to-deploy project structure

[0.1.0]: https://github.com/neocryptoquant/pino-cli/releases/tag/v0.1.0
