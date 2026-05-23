# SmellGuard AI

Deterministic CLI code smell scanner for local development and CI code review.

SmellGuard scans a project path, applies fast static rules, and prints stable findings that are easy to read in terminal output and CI logs. In the current version, rules do not execute source code and do not call external AI services.

## Status

Project is in early-stage and is only suitable for experimenting with rules, and internal CI pipelines.


Current capabilities:

- Recursive project scanning
- Extension filtering (include/exclude files)
- Per-project TOML configuration, scaffoldable with `smellguard init`
- Global rules:
  - `line-too-long`
  - `todo-comment`
  - `nested-code`
- Language rules:
  - TypeScript/TSX rule:
    - `ts-console-log`
- Beautiful CLI output


Planned capabilities:

- JSON and SARIF output
- Quality gate exit codes
- Parser-backed language rules
- Custom user rules
- Optional local/API LLM refactor advice


## Installation

From source:

```bash
git clone https://github.com/sim1-dev/smellguard-ai.git
cd smellguard-ai
cargo build --release
```


The compiled binary will be available at:

```bash
target/release/smellguard
target/release/sg
```

For local testing without installing:

```bash
cargo run -- scan --path .
```


## Quick Start

Scaffold the default config file in your project:

```bash
smellguard init
```

Run a scan:

```bash
smellguard scan
```

Scan only selected extensions:

```bash
smellguard scan --ext=ts
smellguard scan --exts=ts,tsx
```

Use an explicit config file:

```bash
smellguard scan --config ./smellguard.toml
```

Use the short alias:

```bash
sg scan
sg scan --exts=ts,tsx
```

## Configuration

Config resolution:

1. If `--config` path is provided as a command argument, SmellGuard loads that file first.
2. If a `smellguard.toml` exists in the target scan root, it overrides the main config.
3. If no config is found, built-in defaults are used.

This lets a monorepo or CI job provide a shared config while still allowing a scanned project root to override it.

Example:

```toml
[scan]
extensions = ["ts", "tsx"]
ignored_dirs = [".git", "node_modules", "dist", "build", "target"]

[rules.line-too-long]
max_length = 120

[rules.todo-comment]
markers = ["TODO", "FIXME"]

[rules.nested-code]
max_depth = 3
```

## Rules

### `line-too-long`

Flags lines longer than the configured limit.

```toml
[rules.line-too-long]
max_length = 120
```

### `todo-comment`

Flags configured TODO-style markers.

```toml
[rules.todo-comment]
markers = ["TODO", "FIXME"]
```

### `nested-code`

Flags code nested deeper than the configured brace depth.

```toml
[rules.nested-code]
max_depth = 3
```

This rule is currently text-based and counts braces. It is deterministic and fast, but braces inside comments or strings can affect the result until parser-backed rules are added.

### `ts-console-log`

Flags `console.log` in TypeScript and TSX files.

## GitHub Actions CI

Commit a `smellguard.toml` file to the root of the project you want to scan.

Example workflow for a Rust project that builds SmellGuard from source and scans a target repository path:

```yaml
name: SmellGuard

on:
  pull_request:
  push:
    branches:
      - main
      - develop

permissions:
  contents: read

jobs:
  smellguard:
    runs-on: ubuntu-latest

    steps:
      - name: Checkout
        uses: actions/checkout@v6

      - name: Install Rust
        uses: dtolnay/rust-toolchain@stable

      - name: Build SmellGuard
        run: cargo build --release

      - name: Run SmellGuard
        run: ./target/release/smellguard scan
```

Use a custom config file:

```yaml
- name: Run SmellGuard
  run: ./target/release/smellguard scan --config ./ci/smellguard.toml
```

For a different project inside a monorepo:

```yaml
- name: Run SmellGuard
  run: ./target/release/smellguard scan --path ./src/DistrictZero.Web
```

If `./src/DistrictZero.Web/smellguard.toml` exists, it overrides the main config for that scan.

## Release Workflow

A simple release flow is:

1. Update the version in `Cargo.toml`.
2. Run verification:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

3. Commit the release changes.
4. Create and push a tag:

```bash
git tag v0.1.0
git push origin v0.1.0
```

5. Let GitHub Actions build release binaries.

Example release workflow:

```yaml
name: Release

on:
  push:
    tags:
      - "v*.*.*"

permissions:
  contents: write

jobs:
  build:
    strategy:
      matrix:
        include:
          - os: ubuntu-latest
            artifact: smellguard-linux-x64
            binary: target/release/smellguard
            alias_artifact: sg-linux-x64
            alias_binary: target/release/sg
          - os: windows-latest
            artifact: smellguard-windows-x64.exe
            binary: target/release/smellguard.exe
            alias_artifact: sg-windows-x64.exe
            alias_binary: target/release/sg.exe
          - os: macos-latest
            artifact: smellguard-macos-x64
            binary: target/release/smellguard
            alias_artifact: sg-macos-x64
            alias_binary: target/release/sg

    runs-on: ${{ matrix.os }}

    steps:
      - name: Checkout
        uses: actions/checkout@v6

      - name: Install Rust
        uses: dtolnay/rust-toolchain@stable

      - name: Build
        run: cargo build --release

      - name: Upload release asset
        env:
          GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        shell: bash
        run: |
          cp "${{ matrix.binary }}" "${{ matrix.artifact }}"
          cp "${{ matrix.alias_binary }}" "${{ matrix.alias_artifact }}"
          gh release upload "${{ github.ref_name }}" \
            "${{ matrix.artifact }}" \
            "${{ matrix.alias_artifact }}" \
            --clobber
```

Before using this workflow, create the GitHub release for the tag or add a separate step that creates it with `gh release create`.

## Development

Run the full local check:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo check
```

Run against a sample project:

```bash
cargo run -- scan --path /path/to/project
```

## Design Principles

- Deterministic first
- No source code execution
- Configuration over hardcoded project policy
- Small rules with single responsibility
- CI-friendly output and behavior
- AI advice as a later optional layer, not part of core detection

## License

MIT
