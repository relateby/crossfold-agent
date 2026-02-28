# Research: Initialize Rust CLI Project

**Branch**: `001-init-rust-cli` | **Date**: 2026-02-28 | **Phase**: 0

---

## Decision 1: Argument Parsing Library

**Decision**: Use `clap` 4.5.x with the derive API.

**Rationale**: clap is the de facto standard for Rust CLI argument parsing. The derive API maps argument structs directly to typed Rust fields, compile-time validates argument combinations, and auto-generates `--help` output from doc comments. This satisfies FR-002 (argument documentation in `--help`) without manual prose.

**Alternatives considered**:
- `argh`: Lighter but far less feature-complete; insufficient for multi-subcommand CLIs with rich help text.
- `structopt`: Superseded by clap 4's derive API; deprecated upstream.
- Builder API (within clap): Stringly-typed and verbose; derive is preferred for statically-known argument schemas.

**Cargo entry**:
```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

---

## Decision 2: Error Handling

**Decision**: Use `anyhow` in the binary layer; defer `thiserror` to any future library extraction.

**Rationale**: `anyhow::Result<()>` as the return type of `main` and each command handler provides clean user-facing error display with automatic non-zero exit. The `.context()` method annotates errors with what was being attempted. At scaffold stage there are no library boundaries requiring typed error matching.

**Alternatives considered**:
- `thiserror` alone: Requires defining an explicit error enum for the binary; over-engineered for a scaffold that delegates errors to subcommands.
- Custom error enum: More overhead, less ergonomic; no advantage at this stage.

**Cargo entry**:
```toml
[dependencies]
anyhow = "1"
```

---

## Decision 3: Integration Testing

**Decision**: Use `assert_cmd` + `predicates` for CLI integration tests.

**Rationale**: `assert_cmd` uses `Command::cargo_bin()` to locate the binary from `Cargo.toml`, avoiding path hardcoding. `predicates` allows substring and regex matching on stdout/stderr, keeping tests stable across minor output format changes. This satisfies FR-009 (argument-parsing tests per subcommand) in a way that tests the real binary rather than mocked internals.

**Alternatives considered**:
- `std::process::Command` directly: No ergonomic assert helpers; verbose failure messages.
- Unit tests only: Cannot catch integration-level issues like incorrect exit codes or help text rendering.

**Cargo entries**:
```toml
[dev-dependencies]
assert_cmd = "2"
predicates = "3"
```

---

## Decision 4: Quality Check Command

**Decision**: Use `just` (the command runner) with a `justfile` in the project root.

**Rationale**: A `justfile` provides a `just ci` recipe that chains `fmt-check`, `lint`, and `test` in sequence, stopping at first failure. This satisfies FR-011 (single quality command). `just` is simpler than `xtask` (which requires a workspace member) and more portable than a raw `Makefile`. Install via `cargo install just` or `brew install just`.

**Quality check command sequence**:
1. `cargo fmt --check` — zero formatting violations
2. `cargo clippy --all-targets -- -D warnings` — zero lint warnings
3. `cargo test --all-targets` — all tests pass

**Alternatives considered**:
- `xtask`: Appropriate when tasks need to import project crates; overkill for three cargo invocations.
- `Makefile`: Works but less ergonomic; `just` has better cross-platform behaviour and cleaner syntax.
- `cargo-make`: Another task runner; `just` has wider adoption and simpler configuration.

---

## Decision 5: Project Structure

**Decision**: Single Rust crate (not a workspace), binary name `crossfold`, source split into `src/commands/` modules.

**Rationale**: A workspace adds overhead that does not pay off until a companion library crate (`crossfold-core`) is split out. The `src/commands/` split keeps each subcommand's stub logic separate from argument parsing and dispatch in `main.rs`. The `tests/integration/` directory holds `assert_cmd`-based tests per subcommand.

**Alternatives considered**:
- Cargo workspace from the start: Premature; convert when a second crate is introduced.
- All subcommand logic in `main.rs`: Does not scale beyond stubs; discouraged by Rain's CLI guide.

---

## Decision 6: Graph Library Dependencies

**Decision**: Add `relateby-pattern` and `relateby-gram` as crates.io dependencies (version 0.1.0).

**Rationale**: Both crates are now published to crates.io under the `relateby-*` naming convention, corresponding to `pattern-core` and `gram-codec` from the `pattern-rs` workspace. Crates.io dependencies are reproducible, version-locked via `Cargo.lock`, and do not require network access to the GitHub repository at build time. This supersedes the prior git dependency approach.

**Crate roles**:
- `relateby-pattern` (≡ `pattern-core`): Provides `Pattern<V>`, `Subject`, `Symbol`, `Value`, and graph operations (`PatternGraph`, `topological_sort`, etc.).
- `relateby-gram` (≡ `gram-codec`): Provides `parse_gram()`, `to_gram()`, and `validate_gram()` — the parser and serializer for gram notation files. Pulls in `relateby-pattern` as a transitive dependency.

**Note**: `relateby-gram` declares `relateby-pattern` as a dependency, so declaring both is only necessary if direct access to `Pattern<V>` types is needed (which it will be). Declare both explicitly.

**Cargo entries**:
```toml
[dependencies]
relateby-pattern = "0.1"
relateby-gram    = "0.1"
```

**Alternatives considered**:
- Git dependency (`git = "https://github.com/relateby/pattern-rs"`): Was the prior approach before crates.io publication; no longer needed or preferred.

---

## Decision 7: gram-lint CLI Tool

**Decision**: `gram-lint` is a published binary crate (version 0.3.3 on crates.io). Install via `cargo install gram-lint`. Treat as an external runtime dependency invoked at validation time; not a `[dependencies]` or `[dev-dependencies]` entry.

**Rationale**: `gram-lint` is a standalone CLI linter for gram notation files backed by a tree-sitter grammar. It is separate from `relateby-gram`'s `validate_gram()` Rust API. For the scaffold feature, `gram-lint` does not need to be invoked — its presence on PATH should be confirmed when the `analyze` subcommand is implemented. Document it as a required runtime tool in the quickstart.

**Install command**: `cargo install gram-lint`

---

## Decision 8: Toolchain Pinning

**Decision**: Pin the stable toolchain via `rust-toolchain.toml` with `rustfmt` and `clippy` components.

**Rationale**: `pattern-rs` requires Rust 1.70.0 minimum. Pinning stable ensures consistent builds across contributors and CI without restricting to a specific point release. Including `rustfmt` and `clippy` in the `components` list ensures they are available after `rustup` resolves the toolchain.

**`rust-toolchain.toml`**:
```toml
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy"]
```

---

## Resolved Unknowns

| Unknown | Resolution |
|---|---|
| Argument parsing library | clap 4.5.x, derive API |
| Error handling | anyhow in binary layer |
| Integration testing | assert_cmd + predicates |
| Quality command | `just ci` via justfile |
| Project structure | Single crate, src/commands/ modules |
| pattern-rs dependency mechanism | crates.io: `relateby-pattern` and `relateby-gram` (both v0.1.0) |
| gram-lint status | Published binary crate (v0.3.3); `cargo install gram-lint`; runtime dep only |
| Toolchain version | Stable channel, MSRV 1.70.0 (from pattern-rs) |
