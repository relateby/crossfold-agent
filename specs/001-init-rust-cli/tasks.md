---

description: "Task list for 001-init-rust-cli"

---

# Tasks: Initialize Rust CLI Project

**Input**: Design documents from `specs/001-init-rust-cli/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/cli-contract.md

**Organization**: Tasks are grouped by user story to enable independent implementation and
testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on each other)
- **[Story]**: Which user story this task belongs to (US1, US2, US3)

---

## Phase 1: Project Initialization

**Purpose**: Create all configuration files and project manifest. No source code yet.
All [P]-marked tasks can be dispatched simultaneously after T001.

- [X] T001 Create `Cargo.toml` with package name `crossfold`, edition 2021, bin target, and runtime dependencies: `clap = { version = "4", features = ["derive"] }`, `anyhow = "1"`, `relateby-pattern = "0.1"`, `relateby-gram = "0.1"`
- [X] T002 [P] Create `rust-toolchain.toml` pinning `channel = "stable"` with `components = ["rustfmt", "clippy"]`
- [X] T003 [P] Create `rustfmt.toml` with `edition = "2021"` and `max_width = 100`
- [X] T004 [P] Create `.clippy.toml` with `msrv = "1.70"`
- [X] T005 [P] Create `justfile` with recipes: `ci` (chains fmt-check → lint → test, stops on first failure), `fmt-check` (`cargo fmt --check`), `lint` (`cargo clippy --all-targets -- -D warnings`), `test` (`cargo test --all-targets`), `fmt` (`cargo fmt`), `fix` (`cargo clippy --fix --allow-staged`), `build` (`cargo build`), `build-release` (`cargo build --release`), and `default` (lists available recipes)

---

## Phase 2: Foundational — Source Module Skeleton

**Purpose**: Establish the source tree structure with placeholder stubs that compile.
All [P]-marked tasks can be dispatched simultaneously after T006.

**⚠️ CRITICAL**: All user story phases depend on this phase completing successfully (T011 passing).

- [X] T006 Create `src/main.rs` with a placeholder `fn main() {}` only — no clap yet, just enough for `cargo check` to succeed
- [X] T007 [P] Create `src/commands/mod.rs` declaring `pub mod generate; pub mod analyze; pub mod execute;`
- [X] T008 [P] Create `src/commands/generate.rs` with `pub fn run() -> anyhow::Result<()> { Ok(()) }`
- [X] T009 [P] Create `src/commands/analyze.rs` with `pub fn run() -> anyhow::Result<()> { Ok(()) }`
- [X] T010 [P] Create `src/commands/execute.rs` with `pub fn run() -> anyhow::Result<()> { Ok(()) }`
- [X] T011 Run `cargo build` and fix any compilation errors before proceeding

**Checkpoint**: `cargo build` passes — source skeleton compiles.

---

## Phase 3: User Story 1 — Buildable CLI Scaffold (Priority: P1) 🎯 MVP

**Goal**: Developer can build and invoke `crossfold --help`, `generate --help`, `analyze --help`,
and `execute --help`. Each subcommand documents its arguments. Unrecognized subcommands produce
errors on stderr and exit non-zero. Stub handlers print a brief acknowledgement to stdout.

**Independent Test**: Build the project with `cargo build` and run each `--help` command per
the verification steps in `quickstart.md`. No test infrastructure required.

### Implementation for User Story 1

- [X] T012 [US1] Write `src/cli.rs` with three `#[derive(Args)]` structs: `GenerateArgs` (required `--goal <GOAL>: String`, optional `--output <PATH>: Option<PathBuf>`), `AnalyzeArgs` (required positional `input: PathBuf`), `ExecuteArgs` (required positional `input: PathBuf`)
- [X] T013 [US1] Rewrite `src/main.rs` with `#![deny(clippy::all)]`, `#![warn(clippy::pedantic)]`, a `#[derive(Parser)] struct Cli` owning a `#[command(subcommand)] command: Command`, a `#[derive(Subcommand)] enum Command` with variants `Generate(GenerateArgs)`, `Analyze(AnalyzeArgs)`, `Execute(ExecuteArgs)`, and a `main()` that parses `Cli`, matches on `command`, and delegates to the appropriate `commands::*::run()` function
- [X] T014 [P] [US1] Update `src/commands/generate.rs`: change `run()` signature to `run(args: GenerateArgs) -> anyhow::Result<()>` and print `generate: received goal "{}"` to stdout using the goal text from args
- [X] T015 [P] [US1] Update `src/commands/analyze.rs`: change `run()` signature to `run(args: AnalyzeArgs) -> anyhow::Result<()>` and print `analyze: received input "{}"` to stdout using the path from args
- [X] T016 [P] [US1] Update `src/commands/execute.rs`: change `run()` signature to `run(args: ExecuteArgs) -> anyhow::Result<()>` and print `execute: received input "{}"` to stdout using the path from args
- [X] T017 [US1] Update `src/commands/mod.rs` to re-export the updated `run` function from each module; run `cargo build` to confirm zero errors and zero warnings; manually verify `crossfold --help`, `crossfold generate --help`, `crossfold analyze --help`, `crossfold execute --help` all exit 0 with correct argument documentation

**Checkpoint**: User Story 1 complete — binary builds, all `--help` outputs work correctly,
stubs acknowledge valid invocations.

---

## Phase 4: User Story 2 — Subcommand Argument Validation (Priority: P2)

**Goal**: Each subcommand rejects invalid or missing arguments with a descriptive error on
stderr and a non-zero exit code. Valid arguments produce a stub acknowledgement on stdout
and exit 0.

**Independent Test**: Run each error-case invocation from `quickstart.md` and confirm stderr
contains a descriptive message and exit code is non-zero. Run valid invocations and confirm
stdout acknowledgement and exit 0.

### Implementation for User Story 2

- [X] T018 [P] [US2] Add `UserGoal` validation to `src/commands/generate.rs`: after receiving args, trim the goal string; if it is empty, use `anyhow::bail!("goal must not be empty")` to emit an error to stderr and exit non-zero; if `--output` is specified, verify the parent directory exists using `std::fs::metadata`, bail with a descriptive message if not
- [X] T019 [P] [US2] Add `GramFilePath` validation to `src/commands/analyze.rs`: check that `args.input` exists using `args.input.try_exists()?`; bail with `"no such file: {}"` if missing; check `args.input.is_file()`; bail with `"expected a file, got a directory: {}"` if it is a directory
- [X] T020 [P] [US2] Add `GramFilePath` validation to `src/commands/execute.rs`: apply the same file existence and file-vs-directory checks as T019, with the same error message format
- [X] T021 [US2] Run `cargo build` to confirm zero errors; manually execute all error-case verification steps from `quickstart.md` (empty goal, non-existent file paths for analyze and execute); confirm stderr messages and non-zero exit codes

**Checkpoint**: User Story 2 complete — all argument validation works correctly, error messages
are descriptive, exit codes are correct.

---

## Phase 5: User Story 3 — Development Quality Baseline (Priority: P3)

**Goal**: `just ci` runs format-check, lint, and tests in sequence and exits 0 with zero
violations. Integration tests cover at least one valid and one invalid invocation per subcommand.

**Independent Test**: Run `just ci` from the repository root and confirm it exits 0. Verify
test count covers all three subcommands. Introduce a deliberate formatting error and confirm
`just ci` exits non-zero.

### Implementation for User Story 3

- [X] T022 [US3] Add dev-dependencies to `Cargo.toml`: `assert_cmd = "2"` and `predicates = "3"` under `[dev-dependencies]`
- [X] T023 [P] [US3] Write `tests/integration/generate_cmd.rs` with at minimum: a test that invokes `crossfold generate --goal "hello world"` via `assert_cmd::Command::cargo_bin("crossfold")` and asserts `.success()` with stdout containing "generate"; a test that invokes `crossfold generate --goal ""` and asserts `.failure()` with stderr containing a non-empty error message
- [X] T024 [P] [US3] Write `tests/integration/analyze_cmd.rs` with at minimum: a test that creates a temp file with `tempfile` or a fixture path, invokes `crossfold analyze <path>`, and asserts `.success()`; a test that invokes `crossfold analyze /tmp/does-not-exist-crossfold-test.gram` and asserts `.failure()` with stderr containing an error message
- [X] T025 [P] [US3] Write `tests/integration/execute_cmd.rs` with the same pattern as T024 but for the `execute` subcommand
- [X] T026 [US3] Run `just ci` end-to-end; fix any rustfmt violations (`just fmt`), clippy warnings (`just fix`), or test failures before marking complete

**Checkpoint**: User Story 3 complete — `just ci` exits 0, all tests pass, zero lint warnings,
zero format violations.

---

## Phase 6: Polish & Verification

**Purpose**: Final validation against the quickstart and any housekeeping tasks.

- [X] T027 Run all verification steps from `quickstart.md` in sequence, confirming each of SC-001 through SC-006 is satisfied; document any discrepancy found
- [X] T028 [P] Create `src/error.rs` as an empty reserved module (`// Reserved for typed error types`) and declare it in `src/main.rs` with `mod error;` — establishes the extension point without adding complexity

---

## Dependencies & Execution Order

### Phase Dependencies

```
Phase 1 (Setup)         → no dependencies, start immediately
Phase 2 (Foundational)  → depends on Phase 1 (needs Cargo.toml for cargo build)
Phase 3 (US1)           → depends on Phase 2 (T011 must pass)
Phase 4 (US2)           → depends on Phase 3 (needs compiled CLI surface)
Phase 5 (US3)           → depends on Phase 4 (tests cover validation behaviour)
Phase 6 (Polish)        → depends on Phase 5
```

### User Story Dependencies

- **US1 (P1)**: Depends on Phase 2 — no dependency on US2 or US3
- **US2 (P2)**: Depends on US1 (argument structs must exist before validation is added)
- **US3 (P3)**: Depends on US2 (integration tests should exercise validation behaviour)

### Within Each Phase — Parallel Opportunities

**Phase 1**: T001 first, then T002/T003/T004/T005 in parallel
**Phase 2**: T006 first, then T007/T008/T009/T010 in parallel, then T011
**Phase 3**: T012 first, then T013, then T014/T015/T016 in parallel, then T017
**Phase 4**: T018/T019/T020 in parallel after Phase 3, then T021
**Phase 5**: T022 first, then T023/T024/T025 in parallel, then T026
**Phase 6**: T027 and T028 in parallel

---

## Parallel Execution Examples

### Phase 1 (after T001 completes)

```
Task: Create rust-toolchain.toml (T002)
Task: Create rustfmt.toml (T003)
Task: Create .clippy.toml (T004)
Task: Create justfile (T005)
```

### Phase 2 (after T006 completes)

```
Task: Create src/commands/mod.rs (T007)
Task: Create src/commands/generate.rs placeholder (T008)
Task: Create src/commands/analyze.rs placeholder (T009)
Task: Create src/commands/execute.rs placeholder (T010)
```

### Phase 3 (after T013 completes)

```
Task: Update generate.rs stub output (T014)
Task: Update analyze.rs stub output (T015)
Task: Update execute.rs stub output (T016)
```

### Phase 4 (all three validation tasks)

```
Task: Add UserGoal validation to generate.rs (T018)
Task: Add GramFilePath validation to analyze.rs (T019)
Task: Add GramFilePath validation to execute.rs (T020)
```

### Phase 5 (after T022 completes)

```
Task: Write tests/integration/generate_cmd.rs (T023)
Task: Write tests/integration/analyze_cmd.rs (T024)
Task: Write tests/integration/execute_cmd.rs (T025)
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Project Initialization
2. Complete Phase 2: Source Skeleton (T011 must pass)
3. Complete Phase 3: US1 — Buildable CLI Scaffold
4. **STOP and VALIDATE**: Run `crossfold --help` and all subcommand `--help` outputs
5. Binary is buildable and explorable — that is a demonstrable increment

### Incremental Delivery

1. Phase 1 + Phase 2 → compilable skeleton
2. Phase 3 (US1) → buildable scaffold with `--help` → demo/validate
3. Phase 4 (US2) → argument validation → demo/validate
4. Phase 5 (US3) → quality baseline + test coverage → `just ci` green
5. Phase 6 → verified against quickstart.md

---

## Notes

- All tasks produce files or changes to specific named files — no vague actions
- [P] tasks touch different files and carry no inter-task dependency within their phase
- Each user story phase ends with a manual or automated verification step
- `cargo build` must pass after every phase before the next phase begins
- Do not add `anyhow` context wrapping until the actual error surfaces — stubs return `Ok(())`
- `relateby-pattern` and `relateby-gram` are declared in Cargo.toml from Phase 1 but
  their APIs are not called in any stub — they are there to confirm the dependency resolves
