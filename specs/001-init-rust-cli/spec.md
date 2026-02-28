# Feature Specification: Initialize Rust CLI Project

**Feature Branch**: `001-init-rust-cli`
**Created**: 2026-02-28
**Status**: Draft
**Input**: User description: "An initialized rust project for producing a CLI tool with capabilities described in proposals/MVP.md"

## User Scenarios & Testing *(mandatory)*

### User Story 1 — Buildable CLI Scaffold (Priority: P1)

A developer clones the repository, builds the project without errors, and can invoke the binary with `--help` to see documented subcommands. The binary exposes three subcommands — `generate`, `analyze`, and `execute` — each with their own `--help` output describing expected arguments. No subcommand does meaningful work yet; each prints a "not yet implemented" message and exits cleanly.

**Why this priority**: Without a compilable project with the right command surface, no subsequent work is possible. Establishing the subcommand structure early means every future implementation task has a clear home to land in.

**Independent Test**: Can be fully tested by building the project from source and running `crossfold --help`, `crossfold generate --help`, `crossfold analyze --help`, and `crossfold execute --help`. All commands must exit 0 and produce legible output.

**Acceptance Scenarios**:

1. **Given** a freshly cloned repository with no prior build artifacts, **When** the developer builds the project, **Then** the build completes without errors or warnings and produces a single binary.

2. **Given** the built binary, **When** the developer runs it with `--help`, **Then** it outputs a usage summary listing `generate`, `analyze`, and `execute` as available subcommands and exits 0.

3. **Given** the built binary, **When** the developer runs `crossfold generate --help`, **Then** it outputs argument documentation showing that `generate` accepts a user goal as input and a path for the output gram file, and exits 0.

4. **Given** the built binary, **When** the developer runs `crossfold analyze --help`, **Then** it outputs argument documentation showing that `analyze` accepts a gram file path as input, and exits 0.

5. **Given** the built binary, **When** the developer runs `crossfold execute --help`, **Then** it outputs argument documentation showing that `execute` accepts a gram file path as input, and exits 0.

6. **Given** the built binary, **When** any subcommand is invoked without the `--help` flag and without other arguments, **Then** a descriptive usage message is emitted to stderr and the binary exits non-zero.

---

### User Story 2 — Subcommand Argument Validation (Priority: P2)

A developer invokes each subcommand with documented arguments and receives structured output or structured errors. Valid arguments are accepted and produce a "not yet implemented" confirmation on stdout. Invalid or missing required arguments produce a clear error on stderr describing what is wrong, and the binary exits non-zero.

**Why this priority**: Argument contracts must be established before capability implementation begins. Locking in the CLI surface — argument names, types, and error messages — prevents interface churn when functionality is added and ensures the constitution's CLI-first principle is satisfied from the start.

**Independent Test**: Can be fully tested by invoking each subcommand with correct arguments and verifying stdout contains a stub acknowledgement, then with incorrect arguments and verifying stderr contains a meaningful error and the exit code is non-zero.

**Acceptance Scenarios**:

1. **Given** the built binary, **When** `crossfold generate` is invoked with a non-empty goal string, **Then** stdout contains an acknowledgement of the goal text and exits 0.

2. **Given** the built binary, **When** `crossfold generate` is invoked with an empty string as the goal, **Then** a descriptive error is emitted to stderr and the binary exits non-zero.

3. **Given** the built binary, **When** `crossfold analyze` is invoked with a path to an existing file, **Then** stdout contains an acknowledgement of the file path and exits 0.

4. **Given** the built binary, **When** `crossfold analyze` is invoked with a path to a non-existent file, **Then** a descriptive error is emitted to stderr and the binary exits non-zero.

5. **Given** the built binary, **When** `crossfold execute` is invoked with a path to an existing file, **Then** stdout contains an acknowledgement of the file path and exits 0.

6. **Given** the built binary, **When** `crossfold execute` is invoked with a path to a non-existent file, **Then** a descriptive error is emitted to stderr and the binary exits non-zero.

---

### User Story 3 — Development Quality Baseline (Priority: P3)

A developer runs the project's test suite, linter, and formatter and all pass without manual intervention. The test suite includes at least one test per subcommand verifying argument parsing. A CI-compatible check command exists that runs all quality checks in sequence.

**Why this priority**: A quality baseline established at project initialization prevents accumulated debt. It also gives contributors a single command to verify their changes are coherent before committing.

**Independent Test**: Can be fully tested by running the quality check command and verifying zero warnings, zero test failures, and zero formatting violations.

**Acceptance Scenarios**:

1. **Given** the initialized project, **When** the test suite runs, **Then** all tests pass and at least one test per subcommand verifies argument parsing behavior.

2. **Given** the initialized project, **When** the linter runs, **Then** it reports zero warnings or errors on the project source.

3. **Given** the initialized project, **When** the formatter check runs, **Then** it reports all source files are correctly formatted.

4. **Given** the initialized project, **When** the single quality check command runs, **Then** it executes tests, linting, and formatting checks in sequence and exits 0 only if all three pass.

---

### Edge Cases

- What happens when the binary is invoked with an unrecognized subcommand? It should print a "unknown subcommand" error to stderr and exit non-zero.
- What happens when the binary is invoked with a recognized subcommand and an unrecognized flag? It should print a descriptive flag error to stderr and exit non-zero.
- What if the goal string passed to `generate` consists only of whitespace? It should be treated as empty and rejected with a descriptive error.
- What if the path passed to `analyze` or `execute` resolves to a directory rather than a file? It should emit a descriptive error to stderr and exit non-zero.

---

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The binary MUST expose three subcommands: `generate`, `analyze`, and `execute`.
- **FR-002**: Each subcommand MUST document its expected arguments in its `--help` output.
- **FR-003**: The `generate` subcommand MUST accept a user goal as a required positional or named argument.
- **FR-004**: The `analyze` subcommand MUST accept a gram file path as a required argument.
- **FR-005**: The `execute` subcommand MUST accept a gram file path as a required argument.
- **FR-006**: All subcommands MUST emit primary output to stdout and errors to stderr.
- **FR-007**: All subcommands MUST exit 0 on success and non-zero on any error.
- **FR-008**: Invalid or missing required arguments MUST produce a descriptive error on stderr identifying what is wrong.
- **FR-009**: The project MUST include a test suite with at least one argument-parsing test per subcommand.
- **FR-010**: The project MUST pass linting and formatting checks with zero violations.
- **FR-011**: A single command MUST exist that runs tests, linting, and formatting checks in sequence.
- **FR-012**: The `generate` subcommand MUST reject an empty or whitespace-only goal with a descriptive error to stderr and a non-zero exit.
- **FR-013**: The `analyze` and `execute` subcommands MUST reject a path to a non-existent or non-file target with a descriptive error to stderr and a non-zero exit.

### Key Entities

- **Binary**: The single compiled executable. Exposes all three subcommands under a unified command surface.
- **Subcommand**: A named mode of invocation (`generate`, `analyze`, `execute`). Each has its own argument schema and stub implementation.
- **UserGoal**: The natural language string accepted by `generate`. Must be non-empty and non-whitespace.
- **GramFilePath**: A filesystem path accepted by `analyze` and `execute`. Must resolve to an existing regular file.

---

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The project builds from a clean checkout in a single step with no manual prerequisite installation beyond the language toolchain.
- **SC-002**: All three subcommands respond to `--help` within one second and exit 0.
- **SC-003**: All three subcommands reject invalid input with a non-zero exit and a descriptive stderr message that names the offending argument.
- **SC-004**: The test suite completes in under 10 seconds and reports 100% pass rate.
- **SC-005**: The linter and formatter both report zero violations on the initial project source.
- **SC-006**: The single quality check command exits 0 when all checks pass and non-zero when any check fails.

---

## Assumptions

- Rust (stable toolchain) is the fixed technology constraint for this project per the project constitution. This feature does not evaluate alternative languages.
- The binary name is `crossfold`, matching the repository and project name.
- Argument parsing conventions follow standard CLI patterns: positional arguments for primary input, `--flag` style for options. Exact flag names (`--goal`, `--output`, etc.) are determined during planning.
- The gram file path validation in this feature is limited to existence and file-vs-directory checks; gram syntax validation is out of scope and belongs to later features.
- CI configuration (e.g., GitHub Actions) is out of scope for this feature; the quality check command must be runnable locally without CI infrastructure.
- The subcommand stubs do not need to produce valid gram output. A human-readable acknowledgement on stdout is sufficient.
