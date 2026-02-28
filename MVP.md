# Feature Specification: Workflow Graph MVP

**Status**: Proposal  
**Created**: 2026-02-28  
**Input**: Given a user goal, produce a workflow graph that achieves what the speckit
workflow achieves — research, data model, contracts, prioritised user stories,
dependency-ordered tasks — as a pattern graph whose execution produces the same functional
output as running the speckit workflow manually.

## Context

This is the first feature of the pattern-graph agentic workflows project. It targets the
developer's own workflow as the testbed.

Speckit is a validated workflow for decomposing a user goal into executable steps. It
embodies real knowledge about how to take a natural language goal, research it, model it,
contract it, and break it into independently testable increments. That knowledge is the core
of what the new system preserves and formalises. The difference is not in what goes in or
what comes out functionally — it is in the representational substrate. Speckit produces
markdown artifacts consumed linearly. The new system produces a pattern graph: the same
decomposition workflow expressed as structure rather than prose, making it queryable,
composable, and executable.

The `hello-spec` repository (`https://github.com/relateby/hello-spec`) serves a dual role.
Its input — the user goal "a classic hello world python script that produces dynamic
greetings" — is the seed for the MVP. Its output — `greeting.py` and the acceptance criteria
in `quickstart.md` — is the gold standard against which the system's output is evaluated.
The speckit artifacts in between (spec, plan, research, data model, contracts, tasks) are the
reference decomposition: the workflow graph the system should be able to produce independently
and improve upon.

This framing matters for growth. The workflow graph is not a one-time translation of a
markdown directory. It is a persistent artifact that accumulates across sessions: a record
of decomposition decisions, execution traces, and variant explorations. When the developer
is unhappy with an output and wants to try a different approach, the graph provides the
structure to make that exploration explicit, comparable, and evaluable — rather than a
private experiment that disappears into the next prompt.

### A Note on Representation

This system is being built in markdown using speckit conventions — the very workflow it is
formalising. That is a deliberate and appropriate starting point. The question of how much
to inline in gram notation versus wrap around markdown is an open design question to be
explored through use. The MVP will begin to answer it: which parts of the workflow benefit
most from explicit graph structure, and which parts are better left as prose with graph
annotations? That boundary will shift as the system matures.

---

## User Scenarios & Testing

### User Story 1 — Produce a Workflow Graph from a User Goal (Priority: P1)

A developer provides a user goal in natural language and receives a gram file representing
the decomposed workflow as an explicit DAG. The graph contains the same structural elements
that speckit produces through its multi-phase workflow — user stories, tasks, dependencies,
parallel opportunities, and code generation handoffs — derived directly from the goal rather
than from a pre-existing speckit directory.

**Why this priority**: This is the foundational capability and the restatement of what
speckit does. Without a workflow graph derived from a goal, nothing else is possible. The
`hello-spec` speckit artifacts serve as the reference decomposition — the graph the system
should converge toward independently.

**Independent Test**: Can be fully tested by providing the goal "a classic hello world python
script that produces dynamic greetings" and verifying that the output gram file contains user
story nodes with priorities, task nodes with dependency relationships, at least one parallel
relationship, and a code generation leaf node. The gram file must be valid and parseable by
the pattern-rs library. Structural correspondence with the `hello-spec` reference
decomposition is desirable but not required to be identical.

**Acceptance Scenarios**:

1. **Given** a user goal in natural language, **When** the system runs, **Then** a valid gram
   file is produced containing user story nodes, task nodes, and directed dependency
   relationships encoding a valid topological order.

2. **Given** the hello-spec goal as input, **When** the system runs, **Then** the gram file
   contains at least one parallel relationship between tasks that share a common predecessor
   and have no dependency between them.

3. **Given** the hello-spec goal as input, **When** the system runs, **Then** user story
   nodes carry priority annotations and at least one task node is classified as a code
   generation leaf.

4. **Given** an empty or trivially short goal, **When** the system runs, **Then** a
   descriptive error is emitted to stderr and no gram file is written.

---

### User Story 2 — Pre-execution DAG Analysis (Priority: P2)

A developer runs the analysis tool against the workflow graph and receives a report
identifying structural properties that are invisible in a linear markdown representation:
parallelisable tasks, tasks with shared output targets, and right-sizing candidates.

**Why this priority**: This is the first demonstration of value beyond functional parity.
If the workflow graph only replicates what a markdown workflow already says, it adds
representation overhead without benefit. The analysis report is the evidence that explicit
structure is worthwhile. It also produces the pre-execution validation the architecture
requires — catching structural problems before any tool is invoked.

**Independent Test**: Can be fully tested against the gram file produced from the hello-spec
goal. The report must identify parallel-eligible tasks and must not report false positives on
tasks that share a single output file and cannot safely parallelise.

**Acceptance Scenarios**:

1. **Given** a workflow gram file, **When** the analysis runs, **Then** the report identifies
   all tasks with no mutual dependency and no shared output artifact as safely parallelisable,
   with the structural basis stated.

2. **Given** a workflow gram file where two tasks write to the same output artifact, **When**
   the analysis runs, **Then** the report flags those tasks as a sequencing constraint
   regardless of how they appear in the graph.

3. **Given** a workflow gram file, **When** the analysis runs, **Then** the report is emitted
   to stdout in human-readable format and exits 0; no files are modified.

---

### User Story 3 — Execute the Workflow Graph to Produce the Feature Output (Priority: P3)

A developer runs the executor against the workflow gram file and the tool traverses the DAG
in dependency order, invoking Cursor's agent CLI at code generation leaf nodes, producing
functional output that satisfies the gold standard acceptance criteria.

**Why this priority**: This closes the loop — the workflow graph is not only a structured
representation but an executable one. It is the most complex story and depends on a correct
workflow graph (US1) and validated structure (US2). For the MVP it is scoped to the
hello-spec goal and gold standard.

**Independent Test**: Can be fully tested by running the executor against the hello-spec
workflow gram file and verifying that `greeting.py` is produced, passes all five success
criteria from `hello-spec/specs/001-dynamic-greetings/quickstart.md`, and that the executor
respected dependency ordering — no task was invoked before its predecessors completed.

**Acceptance Scenarios**:

1. **Given** the hello-spec workflow gram file, **When** the executor runs, **Then**
   `greeting.py` is produced, is executable, and passes all five success criteria from the
   hello-spec quickstart.

2. **Given** the hello-spec workflow gram file, **When** the executor runs, **Then** the
   execution trace records each node invocation in topological order, with no task beginning
   before all its predecessors have completed.

3. **Given** a task node that fails (non-zero exit from the coding agent), **When** the
   executor encounters the failure, **Then** dependent tasks are not invoked, the failure is
   reported to stderr with the identity of the failed node, and the executor exits non-zero.

4. **Given** the hello-spec workflow gram file with parallel-eligible tasks, **When** the
   executor runs, **Then** those tasks are invoked concurrently and the execution trace
   records their overlapping execution.

---

### Edge Cases

- What happens when the goal is ambiguous enough that user story decomposition is
  non-deterministic across runs? Does the system produce meaningfully different graphs?
- How does the system handle a goal that implies a multi-file project rather than a
  single-file script?
- What if the coding agent produces output that fails postcondition checks — is the task
  retried, escalated, or failed?
- How does the executor behave if Cursor's agent CLI is not installed or not on PATH?
- What if a generated gram file contains a dangling node reference?

---

## Requirements

### Functional Requirements

- **FR-001**: The system MUST accept a user goal expressed in natural language as its primary
  input.
- **FR-002**: The system MUST produce a gram file containing user story nodes, task nodes,
  dependency relationship edges, and at least one code generation leaf node classification.
- **FR-003**: Task nodes MUST carry stable, unique identities that persist across multiple
  runs against the same goal, enabling correlation between workflow graphs and execution
  traces.
- **FR-004**: Dependency ordering MUST be encoded as directed relationship edges between task
  nodes such that a valid topological traversal is always possible.
- **FR-005**: Parallel-eligible tasks MUST be encoded as nodes sharing a common predecessor
  rather than as a sequential walk.
- **FR-006**: User story nodes MUST carry priority annotations.
- **FR-007**: The analysis tool MUST identify immediately executable task nodes (no
  incomplete predecessors) and safely parallelisable task sets.
- **FR-008**: The analysis tool MUST detect tasks with shared output artifacts and report
  them as sequencing constraints.
- **FR-009**: The executor MUST invoke the coding agent only at code generation leaf nodes.
- **FR-010**: The executor MUST record each node invocation and its outcome as an execution
  trace graph that shares node identity with the workflow graph.
- **FR-011**: All tools MUST accept input via arguments, emit primary output to stdout, and
  emit errors and diagnostics to stderr.
- **FR-012**: The execution trace MUST be preserved as a queryable artifact for
  post-execution analysis and variant comparison.

### Out of Scope for MVP

- Producing a workflow graph that is structurally identical to the hello-spec reference
  decomposition is not required; functional parity of the output artifact is the measure.
- LLM-driven task nodes are out of scope; all execution invokes Cursor's agent CLI as a
  deterministic external tool.
- Variant comparison and evaluation tooling are deferred to the next feature (see Next
  Steps).
- The capability registry and handler selection machinery are deferred.
- Pattern-lisp runtime is deferred.
- Multi-session architectural graph accumulation is deferred.

---

## Success Criteria

- **SC-001**: Given the hello-spec goal as input, the system produces a valid gram file that
  the pattern-rs library can parse without error.
- **SC-002**: The workflow gram file contains user story nodes with priority annotations,
  task nodes with dependency relationships, and at least one explicitly parallel task
  relationship, verifiable by graph traversal.
- **SC-003**: The analysis report correctly identifies parallel-eligible tasks and does not
  incorrectly mark tasks that share a single output file as parallelisable.
- **SC-004**: The executor produces a `greeting.py` that passes all five acceptance criteria
  from `hello-spec/specs/001-dynamic-greetings/quickstart.md` without manual intervention.
- **SC-005**: The executor produces an execution trace that is a valid topological sort of
  the workflow graph's dependency edges.
- **SC-006**: The execution trace is preserved as a gram file and is queryable using the
  pattern-rs library after execution completes.

---

## Key Entities

**UserGoal**: The primary input. A natural language description of what the developer wants
to build. The seed from which the workflow graph is derived and against which output is
eventually evaluated.

**WorkflowGraph**: The primary artifact. A pattern graph encoding the decomposed workflow:
user story nodes, task nodes, dependency relationships, parallel relationships, and code
generation leaf classifications. The structural equivalent of the speckit markdown artifact
set.

**ReferenceDecomposition**: The hello-spec speckit artifacts. Not an input to the system but
the reference decomposition against which the system's workflow graph is compared during
development and evaluation.

**GoldStandard**: The acceptance criteria from
`hello-spec/specs/001-dynamic-greetings/quickstart.md`. The postcondition the output
artifact must satisfy. Shared across all workflow variants for the hello-spec goal — the
fixed evaluation endpoint.

**TaskNode**: A node in the WorkflowGraph representing a single unit of work. Carries a
stable identity, user story association, parallel eligibility, and handler classification
(code generation leaf or orchestration step).

**ExecutionTrace**: A graph sharing node identity with the WorkflowGraph, recording
invocation order, outcomes, and timing. The persistent record that makes variant comparison
and evaluation tractable.

**GramFile**: The serialised representation of a WorkflowGraph or ExecutionTrace in gram
notation. The interchange format between all tools in the system.

---

## Assumptions

- The hello-spec goal and gold standard are stable reference points for the MVP and
  immediately following features.
- Cursor's agent CLI is available as an executable on PATH and accepts a task description as
  a positional argument.
- The pattern-rs library's gram parser and graph construction APIs are stable and available
  as a Rust crate dependency.
- Node identity stability is achieved by deriving identifiers from stable properties of the
  goal and task structure rather than from positions in a markdown file.
- The MVP runs in a single-threaded context for the workflow generator and analysis tool;
  the executor may use threads for parallel task invocation.
- The question of how much workflow structure to inline in gram versus wrap around markdown
  is an open design question. The MVP will produce fully explicit gram files; the wrapping
  model is a later refinement informed by what the MVP reveals about which structure is most
  useful to make explicit.

---

## Next Steps

The MVP establishes the workflow graph as a persistent, executable artifact derived from a
user goal. The natural next feature is **workflow variant evaluation**: the capability to
produce multiple workflow graphs from the same goal, execute them, and compare their outputs
against the shared gold standard.

This is the capability that turns the system from a one-shot workflow executor into a
learning system. The hello-spec greeting example is the right first target: if the output
of the baseline workflow is unsatisfactory in some dimension — greeting variety, style
quality, edge case handling — the developer can explore alternative decompositions and
evaluate them structurally and functionally rather than by re-running the whole workflow
and hoping.

The recommended next feature should address:

- A mechanism for producing workflow graph variants from the same seed goal (different
  research decisions, different task decompositions, different handler choices).
- A comparison query over two or more workflow graphs sharing the same gold standard,
  surfacing structural differences and their relationship to output differences.
- An evaluation function definition: what dimensions matter for the hello-spec goal, how
  are they measured, and how is the result recorded in the execution trace for future
  reference.
- The beginning of an evidence accumulation model: execution traces that feed back into
  future workflow graph generation as prior knowledge.

This next feature is where the system begins to embody the agent-building agent pattern
described in the proposal: using the workflow infrastructure to improve the workflow itself.
