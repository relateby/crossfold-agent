# Quickstart: crossfold CLI

**Branch**: `001-init-rust-cli` | **Date**: 2026-02-28

This document describes how to build, run, and verify the `crossfold` CLI from source.
It is the acceptance guide for the scaffold feature.

---

## Prerequisites

| Tool | Purpose | Install |
|------|---------|---------|
| Rust (stable toolchain) | Build the project | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| `just` | Run quality checks | `cargo install just` or `brew install just` |
| `gram-lint` | Gram notation validation (runtime dependency for later features) | `cargo install gram-lint` |

The project pins the stable Rust toolchain via `rust-toolchain.toml`. After installing Rust,
`rustup` will automatically fetch the pinned channel when you first build.

---

## Build

```sh
# Clone the repository
git clone <repository-url>
cd crossfold

# Build the binary (debug mode)
cargo build

# The binary is at:
./target/debug/crossfold
```

---

## Verify the CLI Surface

After building, run each of the following commands and confirm the listed outcomes.

### Help output

```sh
./target/debug/crossfold --help
```
Expected: Usage summary listing `generate`, `analyze`, and `execute` as subcommands. Exit 0.

```sh
./target/debug/crossfold generate --help
```
Expected: Documents `--goal <GOAL>` as a required argument. Exit 0.

```sh
./target/debug/crossfold analyze --help
```
Expected: Documents `<INPUT>` as a required positional argument. Exit 0.

```sh
./target/debug/crossfold execute --help
```
Expected: Documents `<INPUT>` as a required positional argument. Exit 0.

---

### Stub invocations (valid arguments)

```sh
./target/debug/crossfold generate --goal "a classic hello world python script that produces dynamic greetings"
```
Expected: stdout contains an acknowledgement of the goal text. Exit 0.

```sh
# Create a test file
echo "(test:Node)" > /tmp/test.gram

./target/debug/crossfold analyze /tmp/test.gram
./target/debug/crossfold execute /tmp/test.gram
```
Expected: stdout contains an acknowledgement of the file path for each. Exit 0.

---

### Error cases (invalid arguments)

```sh
./target/debug/crossfold generate --goal ""
```
Expected: stderr contains a descriptive error about empty goal. Exit non-zero.

```sh
./target/debug/crossfold analyze /tmp/does-not-exist.gram
```
Expected: stderr contains "no such file" or similar. Exit non-zero.

```sh
./target/debug/crossfold execute /tmp/does-not-exist.gram
```
Expected: stderr contains "no such file" or similar. Exit non-zero.

---

## Run Quality Checks

The `just ci` command runs all quality checks in sequence:

```sh
just ci
```

This runs:
1. `cargo fmt --check` — verifies all source files are correctly formatted
2. `cargo clippy --all-targets -- -D warnings` — zero lint warnings
3. `cargo test --all-targets` — all tests pass

Expected outcome: all three checks pass, `just ci` exits 0.

To auto-fix formatting and lint suggestions before committing:

```sh
just fmt    # auto-format
just fix    # apply clippy suggestions
```

---

## Success Criteria Verification

| Criterion | How to verify |
|-----------|--------------|
| SC-001: Builds from clean checkout in one step | `cargo build` from fresh clone, no errors |
| SC-002: All `--help` responses exit 0 in under 1s | Run `time crossfold --help`, `time crossfold generate --help`, etc. |
| SC-003: Invalid input rejected with descriptive stderr | Run the error case commands above; inspect exit code and stderr |
| SC-004: Test suite completes in under 10s | `time cargo test --all-targets` |
| SC-005: Zero linter and formatter violations | `just ci` passes |
| SC-006: Quality command exits 0 on pass, non-zero on fail | Introduce a deliberate formatting error, run `just ci`, confirm non-zero exit |
