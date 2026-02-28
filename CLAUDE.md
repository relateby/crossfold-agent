# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

**crossfold-agent** is the application layer of the crossfold system — an agent-building agent that takes a user goal, produces a workflow graph, executes it, and accumulates execution traces. It is built on the **pattern-*** library family (pattern-rs, pattern-hs) and uses gram notation as its interchange format.

The project is currently in the design/planning phase. No implementation code exists yet.

## Two-Layer Architecture

**Pattern** (library layer) — `pattern-hs` (Haskell canonical reference) and `pattern-rs` (Rust production substrate). Provides the `Pattern<V>` recursive data structure and graph operations. Not user-facing.

**Crossfold** (application layer) — this repository. Named for folding linear input into explicitly structured output. Takes speckit-style markdown specs and converts them to pattern graph DAGs for execution.

## Core Data Model

`Pattern<V>` is a recursive rose tree: `{ value: Option<V>, elements: Vec<Pattern<V>> }`. Semantic interpretation comes from element count:
- 0 elements → atomic node
- 1 element → annotation (wraps another pattern with metadata)
- 2 elements → relationship/edge between two nodes
- N elements → path/walk or general sequence

`Pattern<Subject>` is the canonical form — `Subject` carries `identity` (stable symbol), `labels` (classification), and `properties` (key-value map). This is what gram notation serializes.

## Gram Notation

Gram is the interchange format for all serialized pattern graphs — the format for workflow graphs, execution traces, and capability registries. Examples:

```gram
(task_a:Task {priority: "P1"})-[:DEPENDS_ON]->(task_b:Task)
(a:Task)-[:PARALLEL_WITH]->(b:Task)
```

See `docs/gram-notation.md` for full reference, `docs/gram-semantics.md` for semantic rules, and `docs/gram-pattern-relationship.md` for the mapping to `Pattern<Subject>`.

## Technology Stack (Fixed)

- **Execution engine**: Rust (library, not service — embedded in host)
- **Graph substrate**: `pattern-rs` (Rust); `pattern-hs` is the canonical reference for semantic ambiguities
- **Interchange format**: Gram notation only — no other graph serialization format as a primary artifact
- **Tool integration**: External tools (LLM APIs, CLI tools, file system) are host-provided services; the engine does not own tool implementations

## Constitution Principles

The project constitution (`.specify/memory/constitution.md`) governs all decisions:

1. **Graph-first**: All workflow structure as explicit pattern graphs before execution. Implicit DAGs are a design smell.
2. **Verifiable contracts**: Every task node declares deterministic pre/postconditions. Silent continuation on postcondition failure is prohibited.
3. **Deterministic shell, probabilistic core**: Execution engine, graph ops, and validation are fully deterministic. LLM involvement is confined to the `execute` slot of individual task nodes only.
4. **Stable node identity**: Node IDs derived from semantic properties (not timestamps or positions), so re-running against the same goal produces the same IDs.
5. **CLI-first**: stdin/args in, stdout out, stderr for errors. Zero exit on success, non-zero on failure.

## Development Workflow (Speckit)

This project is built using speckit conventions — the workflow it formalises. Every feature MUST follow: `spec.md` → `plan.md` → `tasks.md` before implementation begins.

Available slash commands (`.claude/commands/`):
- `/speckit.specify` — create/update feature spec from natural language
- `/speckit.clarify` — identify underspecified areas in current spec
- `/speckit.plan` — generate implementation plan from spec
- `/speckit.tasks` — generate dependency-ordered tasks from plan
- `/speckit.implement` — execute tasks defined in tasks.md
- `/speckit.analyze` — cross-artifact consistency analysis across spec/plan/tasks
- `/speckit.checklist` — generate feature checklist

## MVP Reference

The MVP feature spec is in `proposals/MVP.md`. The stable test input is: *"a classic hello world python script that produces dynamic greetings"* from the `hello-spec` repository. The gold standard is `hello-spec/specs/001-dynamic-greetings/quickstart.md`.

MVP delivers three user stories in priority order:
- **P1**: Produce a workflow graph (gram file) from a user goal
- **P2**: Pre-execution DAG analysis (identify parallelism, shared outputs, right-sizing)
- **P3**: Execute the workflow graph via Cursor's agent CLI at code generation leaf nodes

## Key Documents

| Document | Purpose |
|---|---|
| `docs/crossfold-agent-proposal.md` | Full design rationale and formal foundations |
| `docs/naming-and-structure.md` | Pattern vs Crossfold distinction, self-similarity |
| `docs/terminology.md` | Definitive term mapping (Design/Feature/Capability/Module hierarchy) |
| `docs/pattern-data-structure.md` | `Pattern<V>` structure, operations, and category theory properties |
| `docs/gram-notation.md` | Gram syntax → Pattern structure mapping |
| `.specify/memory/constitution.md` | Project constitution — principles and technology constraints |
| `proposals/MVP.md` | MVP feature specification with acceptance criteria |

## Active Technologies
- Rust (stable channel), edition 2021, MSRV 1.70.0 (required by pattern-rs) + clap 4.5.x (`derive` feature), anyhow 1.x, pattern-core (git), gram-codec (git) (001-init-rust-cli)
- N/A — scaffold only, no persistent state (001-init-rust-cli)
- Rust (stable channel), edition 2021, MSRV 1.70.0 (required by relateby-pattern) + clap 4.5.x (`derive` feature), anyhow 1.x, relateby-pattern 0.1, relateby-gram 0.1 (001-init-rust-cli)

## Recent Changes
- 001-init-rust-cli: Added Rust (stable channel), edition 2021, MSRV 1.70.0 (required by pattern-rs) + clap 4.5.x (`derive` feature), anyhow 1.x, pattern-core (git), gram-codec (git)
