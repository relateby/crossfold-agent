# Data Model: Initialize Rust CLI Project

**Branch**: `001-init-rust-cli` | **Date**: 2026-02-28

This feature is a scaffold — it establishes the CLI surface and project structure rather than
introducing persistent data. The entities below represent the runtime-visible domain objects
that the scaffold must correctly parse, validate, and pass through to stub handlers.

---

## Entities

### UserGoal

The primary input to the `generate` subcommand. A natural language description of what the
developer wants the workflow graph to produce.

**Fields**:
- `text: String` — The goal text as provided by the user. Must be non-empty after trimming whitespace.

**Validation rules**:
- MUST NOT be empty.
- MUST NOT consist solely of whitespace characters.
- No maximum length constraint at this stage (enforced by the workflow generator in a later feature).

**State**: Ephemeral — parsed from CLI arguments, passed to the generate handler, not persisted.

---

### GramFilePath

A filesystem path to a gram-notation file. Used by both the `analyze` and `execute` subcommands.

**Fields**:
- `path: PathBuf` — The resolved filesystem path provided by the user.

**Validation rules**:
- The path MUST refer to an existing filesystem entry.
- The entry MUST be a regular file, not a directory or symlink to a non-file.
- File extension is not validated at scaffold stage (`.gram` convention is expected but not enforced here).

**State**: Ephemeral — parsed from CLI arguments, existence-checked at invocation time, not stored.

---

### SubcommandResult

The outcome of any subcommand invocation. Represented as process exit semantics rather than a data structure.

**Values**:
- **Success** (exit 0): Primary output on stdout. For stubs: a human-readable acknowledgement of the received arguments.
- **Failure** (exit non-zero): Descriptive error on stderr identifying the failing argument or precondition. No output on stdout.

**Invariant**: Success and failure are mutually exclusive. A subcommand MUST NOT write to stdout and then exit non-zero.

---

## Relationships

```
Cli
 └─ Command (enum)
     ├─ Generate → GenerateArgs { goal: UserGoal }
     ├─ Analyze  → AnalyzeArgs  { input: GramFilePath }
     └─ Execute  → ExecuteArgs  { input: GramFilePath }
```

The `Cli` struct owns the `Command` enum. Each variant carries its typed argument struct.
Argument structs are validated by clap at parse time (presence, type) and by the command
handler at invocation time (semantic rules: non-empty goal, file existence).

---

## Notes on Future Evolution

- `UserGoal` will gain additional fields (optional output path, verbosity flags) when the
  `generate` subcommand is implemented in a later feature.
- `GramFilePath` will gain a gram-syntax validity check (calling `gram-lint` or `gram_codec::validate_gram`)
  when the `analyze` and `execute` subcommands are implemented.
- An `ExecutionTrace` entity will be introduced when the executor feature is implemented.
