# Implementation Plan: Initialize Rust CLI Project

**Branch**: `001-init-rust-cli` | **Date**: 2026-02-28 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `specs/001-init-rust-cli/spec.md`

## Summary

Initialize a single Rust binary crate named `crossfold` with three subcommands (`generate`,
`analyze`, `execute`) that accept documented arguments, validate inputs, emit stub output to
stdout, emit errors to stderr, and exit with appropriate codes. Add `relateby-pattern` and
`relateby-gram` as crates.io dependencies (confirming the graph substrate resolves at build
time). Establish a quality baseline: `just ci` chains format-check, lint, and test with zero
violations.

## Technical Context

**Language/Version**: Rust (stable channel), edition 2021, MSRV 1.70.0 (required by relateby-pattern)
**Primary Dependencies**: clap 4.5.x (`derive` feature), anyhow 1.x, relateby-pattern 0.1, relateby-gram 0.1
**Dev Dependencies**: assert_cmd 2.x, predicates 3.x
**Storage**: N/A — scaffold only, no persistent state
**Testing**: `cargo test` with `assert_cmd` integration tests; `#[cfg(test)]` unit tests for arg parsing
**Target Platform**: macOS and Linux command line
**Project Type**: CLI binary (single crate)
**Performance Goals**: `--help` response < 1s (trivially met for stubs)
**Constraints**: Zero clippy warnings (`-D warnings`), zero rustfmt violations, 100% test pass rate
**Scale/Scope**: Single binary, 3 subcommands, stub implementations with argument validation

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Graph-First Representation | ✅ Pass | No structural decisions are implicit; no workflow graphs produced in this feature. The subcommand surface establishes the entry points for future graph work. |
| II. Verifiable Contract Boundaries | ✅ Pass | No task nodes are invoked. CLI contract in `contracts/cli-contract.md` defines deterministic preconditions for each subcommand. |
| III. Deterministic Shell, Probabilistic Core | ✅ Pass | All code is deterministic: argument parsing, file existence checks, stub output. No LLM involvement. |
| IV. Stable Node Identity | ✅ Pass | Not applicable — no nodes created in this feature. |
| V. CLI-First Interface | ✅ Pass | This feature IS the CLI interface implementation. Arguments via args, output to stdout, errors to stderr, exit codes per contract. |
| Tech: Rust execution engine | ✅ Pass | Binary is Rust. |
| Tech: pattern-rs substrate | ✅ Pass | `relateby-pattern` and `relateby-gram` added as crates.io dependencies. |
| Tech: Gram notation interchange | ✅ Pass | No gram files produced in stubs; `gram-lint` (v0.3.3) documented as runtime install for future validation. |
| Tech: Tool integration model | ✅ Pass | No external tools invoked in stubs. |

**No violations. Complexity Tracking table not required.**

**Post-Phase 1 re-check**: All principles remain satisfied after design. The `contracts/cli-contract.md`
formalises the CLI interface deterministically. The data model is purely ephemeral (parsed args,
not persisted). No new violations introduced.

## Project Structure

### Documentation (this feature)

```text
specs/001-init-rust-cli/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/
│   └── cli-contract.md  # Phase 1 output
└── tasks.md             # Phase 2 output (from /speckit.tasks)
```

### Source Code (repository root)

```text
Cargo.toml               # single-crate manifest
Cargo.lock               # committed (binary project)
rust-toolchain.toml      # pins stable channel + rustfmt + clippy components
rustfmt.toml             # edition = "2021", max_width = 100
.clippy.toml             # msrv = "1.70"
justfile                 # ci, fmt-check, lint, test, fmt, fix, build recipes

src/
├── main.rs              # Cli struct, Command enum dispatch
├── cli.rs               # GenerateArgs, AnalyzeArgs, ExecuteArgs structs
├── commands/
│   ├── mod.rs           # re-exports run functions
│   ├── generate.rs      # generate::run(args) -> anyhow::Result<()>
│   ├── analyze.rs       # analyze::run(args) -> anyhow::Result<()>
│   └── execute.rs       # execute::run(args) -> anyhow::Result<()>
└── error.rs             # (reserved; anyhow used at scaffold stage)

tests/
└── integration/
    ├── generate_cmd.rs  # assert_cmd tests for generate subcommand
    ├── analyze_cmd.rs   # assert_cmd tests for analyze subcommand
    └── execute_cmd.rs   # assert_cmd tests for execute subcommand
```

**Structure Decision**: Single crate. `src/commands/` separates subcommand logic from
argument parsing in `main.rs`. `tests/integration/` uses `assert_cmd` to test the compiled
binary. Convert to a workspace when a `crossfold-core` library crate is extracted (deferred
to a later feature).
