<!--
SYNC IMPACT REPORT
==================
Version change: [TEMPLATE] → 1.0.0
Modified principles: N/A (initial population from template)
Added sections:
  - Core Principles (I–V)
  - Technology Stack Constraints
  - Development Workflow
  - Governance
Removed sections: None (template placeholders replaced)
Templates reviewed for alignment:
  - .specify/templates/plan-template.md          ✅ aligned (Constitution Check gate present)
  - .specify/templates/spec-template.md          ✅ aligned (requirements + success criteria structure)
  - .specify/templates/tasks-template.md         ✅ aligned (user-story-scoped phases match P1/P2/P3)
  - .specify/templates/constitution-template.md  ✅ source template, no changes needed
  - .claude/commands/*.md                        ✅ no agent-specific name conflicts found
Deferred TODOs: None
-->

# Crossfold Agent Constitution

## Core Principles

### I. Graph-First Representation

All workflow structure MUST be expressed as explicit, persistent, queryable pattern graphs.
Markdown prose and linear file sequences are valid *inputs* for transformation; they are not
the authoritative representation of any workflow. Every structural decision — task
dependencies, parallel eligibility, handler assignments, preconditions, postconditions —
MUST exist as an edge, node, or annotation in the pattern graph before any execution begins.

Implicit DAGs (structure that lives only in a developer's head or inferred from prose order)
are a design smell. If structure cannot be expressed as a graph query, it is not yet
sufficiently formalised.

**Rationale**: The central claim of this project is that the gap between probabilistic LLM
reasoning and deterministic execution is a representational problem, not a prompt engineering
problem. Graph-first representation is the architectural answer to that claim.

### II. Verifiable Contract Boundaries

Every task node MUST declare its preconditions and postconditions as deterministic assertions.
The execute slot is a black box — its internal implementation (deterministic rule, LLM call,
or delegation chain) is irrelevant to the node's contract. Pre-execution validation MUST be
runnable against any workflow graph without invoking any external tool or LLM. Postcondition
failure MUST trigger retry or escalation logic; silent continuation is prohibited.

A task that cannot be expressed with verifiable pre/postconditions MUST be recursively
decomposed until verifiable leaves are reached. Delegation MUST NOT proceed until the
delegated task's outcome is verifiable.

**Rationale**: Formalised in Hoare logic, this principle is the operational meaning of
contract-first delegation. It is what distinguishes this system from prompt-chaining
frameworks that lack pre/postcondition verification.

### III. Deterministic Shell, Probabilistic Core

The execution engine, graph construction, graph query operations, pre/postcondition checks,
and execution trace recording MUST all be deterministic and auditable. These operations MUST
produce identical results for identical inputs. LLM involvement is confined strictly to the
execute slot of individual task nodes.

The structural layer MUST NOT depend on LLM reasoning for correctness guarantees. No
graph operation, validation step, or execution ordering decision may rely on a probabilistic
output.

**Rationale**: This principle is the formal basis for the LLM–rule split. It is what makes
the system reliable, composable, and testable independent of any particular model or
model version.

### IV. Stable Node Identity

All nodes in a pattern graph MUST carry stable, unique identifiers derived from semantic
properties of the goal and task structure — not from file position, timestamp, or
auto-increment. Identifiers MUST be deterministic: re-running the workflow generator against
the same goal MUST produce the same node identifiers.

Stable identity is the load-bearing requirement that enables correlation between workflow
graphs and execution traces, comparison across workflow variants, and accumulation of
evidence across development sessions.

**Rationale**: Without stable identity, execution traces cannot be correlated to workflow
graphs, variant comparison degrades to prose diffing, and the longitudinal accumulation
that distinguishes this system from a one-shot workflow runner is impossible.

### V. CLI-First Interface

All tools in the system MUST accept their primary input via command-line arguments (or stdin
for streaming input). Primary output MUST be emitted to stdout. Errors, warnings, and
diagnostics MUST be emitted to stderr. No tool may require interactive input. All tools MUST
exit with a zero code on success and a non-zero code on any failure.

Tools MUST support both human-readable and machine-parseable output where practical. Gram
notation is the canonical machine-parseable format for graph artifacts.

**Rationale**: CLI-first ensures composability, scriptability, and debuggability. It is also
the interface contract that makes host tool integration well-defined: the execution engine
invokes tools as processes, not as libraries, preserving the separation between engine
and host services.

## Technology Stack Constraints

The choices in this section are fixed for the foreseeable future and MUST NOT be changed
without a MAJOR version amendment to this constitution.

**Graph substrate**: All graph operations MUST use the pattern-rs library (Rust) as the
production implementation. The pattern-hs Haskell library is the canonical reference for
graph semantics; any ambiguity in pattern-rs behaviour is resolved by the Haskell reference.

**Execution engine language**: The workflow execution engine and eventual pattern-lisp
runtime MUST be implemented in Rust. The engine is a library, not a service: it is embedded
in whatever host environment requires it, not deployed as a standalone process.

**Interchange format**: Gram notation is the sole interchange format for serialised pattern
graphs. Workflow graphs, execution traces, and capability registries MUST be stored and
exchanged as gram files. No other graph serialisation format is permitted as a primary
artifact.

**Tool integration model**: External tools — LLM APIs, CLI tools, file system operations,
build systems — are host-provided services. The execution engine MUST NOT own tool
implementations. Tool invocations cross the host boundary through a defined interface.
Tool definitions are eventually represented as pattern graph nodes in the capability
registry.

## Development Workflow

This project is built using speckit conventions — the same workflow it is designed to
formalise. Every feature MUST begin with a `spec.md`, proceed through a `plan.md`, and
produce a `tasks.md` before any implementation begins. This is not bureaucratic overhead;
it is the testbed. The developer's own workflow is the primary subject of study.

The `hello-spec` repository and the goal "a classic hello world python script that produces
dynamic greetings" are the stable reference inputs for the MVP and the immediately
following features. The gold standard acceptance criteria in
`hello-spec/specs/001-dynamic-greetings/quickstart.md` are the fixed evaluation endpoint.

Each feature MUST be independently testable: if only one user story is implemented, a
viable and demonstrable increment exists. User stories MUST be assigned priorities (P1,
P2, P3) and MUST be deliverable in priority order without requiring higher-priority stories
to be revisited.

Pre-execution validation MUST be run against any workflow graph before execution begins.
Structural problems — dangling node references, shared output artifacts between parallel
tasks, dependency cycles — are caught at validation time, not execution time.

## Governance

This constitution supersedes all other development practices. Where a practice conflicts
with a principle stated here, the principle takes precedence. Complexity MUST be justified
explicitly in the Complexity Tracking section of plan.md; unjustified complexity is a
constitution violation.

**Amendment procedure**: Any change to this constitution requires:
1. A Sync Impact Report (as an HTML comment at the top of this file) identifying all
   changes, affected templates, and deferred items.
2. A version bump following the semantic versioning policy below.
3. Review of all templates listed in the Sync Impact Report checklist.

**Versioning policy**:
- MAJOR bump: Removal or redefinition of an existing principle; removal of a fixed
  technology constraint; any backward-incompatible governance change.
- MINOR bump: New principle added; new mandatory section; materially expanded guidance
  that adds new requirements.
- PATCH bump: Clarifications, wording improvements, typo fixes, non-semantic refinements.

**Compliance review**: All speckit plan.md files include a Constitution Check gate that
MUST pass before Phase 0 research and MUST be re-checked after Phase 1 design. Any
violation identified during planning requires justification in the Complexity Tracking
table before implementation proceeds.

**Version**: 1.0.0 | **Ratified**: 2026-02-28 | **Last Amended**: 2026-02-28
