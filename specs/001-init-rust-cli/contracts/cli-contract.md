# CLI Contract: crossfold

**Branch**: `001-init-rust-cli` | **Date**: 2026-02-28

This document defines the command-line interface contract for the `crossfold` binary.
All subcommands MUST conform to this contract. Deviations are breaking changes.

---

## Top-Level Binary

```
crossfold [OPTIONS] <SUBCOMMAND>
```

### Global Options

| Flag | Type | Description |
|------|------|-------------|
| `--help`, `-h` | flag | Print help and exit 0 |
| `--version`, `-V` | flag | Print version string and exit 0 |

### Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success — primary output on stdout |
| 1 | User error — invalid arguments, precondition failure (message on stderr) |
| 2 | Internal error — unexpected failure (message on stderr) |

### Stream Assignment

| Stream | Content |
|--------|---------|
| stdout | Primary output (graph data, analysis report, acknowledgement) |
| stderr | Errors, warnings, diagnostics |

---

## Subcommand: generate

Produce a workflow graph (gram file) from a user goal expressed in natural language.

```
crossfold generate --goal <GOAL> [--output <PATH>]
```

### Arguments

| Argument | Required | Type | Description |
|----------|----------|------|-------------|
| `--goal <GOAL>` | Yes | Non-empty string | The user goal in natural language |
| `--output <PATH>` | No | Filesystem path | Where to write the output gram file (default: stdout) |

### Validation

- `--goal` value MUST be non-empty after trimming whitespace.
  - On failure: emit `error: goal must not be empty` to stderr, exit 1.
- `--output` parent directory MUST exist if specified.
  - On failure: emit `error: output directory does not exist: <path>` to stderr, exit 1.

### Stub Behaviour (this feature)

When invoked with valid arguments:
- Emit to stdout: `generate: received goal "<GOAL>"` (or similar acknowledgement)
- Exit 0

### Future Behaviour (later features)

- Parse `<GOAL>`, produce a workflow pattern graph, serialize to gram notation.
- Write gram file to `<PATH>` if `--output` is specified, otherwise to stdout.

---

## Subcommand: analyze

Analyze a workflow gram file and report structural properties (parallelism, shared outputs).

```
crossfold analyze <INPUT>
```

### Arguments

| Argument | Required | Type | Description |
|----------|----------|------|-------------|
| `<INPUT>` | Yes | Filesystem path | Path to the workflow gram file to analyze |

### Validation

- `<INPUT>` MUST refer to an existing regular file.
  - On missing: emit `error: no such file: <path>` to stderr, exit 1.
  - On directory: emit `error: expected a file, got a directory: <path>` to stderr, exit 1.

### Stub Behaviour (this feature)

When invoked with a valid path:
- Emit to stdout: `analyze: received input "<PATH>"` (or similar acknowledgement)
- Exit 0

### Future Behaviour (later features)

- Parse the gram file using `gram-codec`.
- Report parallel-eligible task sets, shared output artifact conflicts, and immediately executable nodes.
- Validate gram syntax via `gram-lint` before analysis.

---

## Subcommand: execute

Execute a workflow gram file by traversing the DAG in dependency order.

```
crossfold execute <INPUT>
```

### Arguments

| Argument | Required | Type | Description |
|----------|----------|------|-------------|
| `<INPUT>` | Yes | Filesystem path | Path to the workflow gram file to execute |

### Validation

- `<INPUT>` MUST refer to an existing regular file.
  - On missing: emit `error: no such file: <path>` to stderr, exit 1.
  - On directory: emit `error: expected a file, got a directory: <path>` to stderr, exit 1.

### Stub Behaviour (this feature)

When invoked with a valid path:
- Emit to stdout: `execute: received input "<PATH>"` (or similar acknowledgement)
- Exit 0

### Future Behaviour (later features)

- Parse and validate the gram file.
- Perform pre-execution DAG analysis (detect structural problems before any tool is invoked).
- Traverse the DAG in topological order, invoking the coding agent at code generation leaf nodes.
- Record each invocation in an execution trace gram file.

---

## Grammar of Accepted Invocations (summary)

```
crossfold --help
crossfold --version
crossfold generate --help
crossfold generate --goal <non-empty-string> [--output <path>]
crossfold analyze --help
crossfold analyze <existing-file-path>
crossfold execute --help
crossfold execute <existing-file-path>
```

Any other invocation MUST produce a descriptive error on stderr and exit non-zero.
