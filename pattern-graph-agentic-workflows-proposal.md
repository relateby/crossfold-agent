# Pattern Graph Agentic Workflows (crossfold-agent)

*A Proposal for Structured, Delegating, Self-Extending Agent Systems*

**February 2026 — Draft v0.1**

---

## 1. Motivation

Agentic systems built on large language models are proliferating rapidly, yet they share a structural weakness: the behavior that makes them useful --- flexible, contextual reasoning --- is precisely what makes them unreliable, unauditable, and difficult to compose at scale. The field has largely responded by adding more scaffolding around probabilistic cores: better prompts, more elaborate system messages, post-hoc output parsers. These are palliatives, not solutions.

The deeper problem is that agentic behavior today is almost entirely implicit. Workflows live as prose in system prompts. Reasoning traces exist as log strings. Delegation happens through unstructured text passed between model calls. The structure that would make these systems legible --- the DAG of tasks, the preconditions and postconditions, the capability requirements, the execution trace --- exists only in the developer's head or, at best, in markdown files that tools consume opaquely.

This proposal describes a system that makes that structure explicit, persistent, and executable. It is grounded in the pattern-hs and pattern-rs libraries, which provide a graph representation capable of encoding the full complexity of agentic workflows while remaining portable, composable, and queryable.

> *The central claim: the gap between probabilistic LLM reasoning and deterministic system requirements is not a prompt engineering problem. It is a representational problem. Solving it requires a structural layer between the two.*

---

## 2. The Problem Space

### 2.1 Implicit Structure in Agentic Workflows

Consider a developer working with a speckit-style markdown specification. The document describes a hierarchy of tasks with sequential and parallel branches, preconditions, and handoffs to code generation tools. It is consumed by an agent CLI that executes it linearly. The document is useful --- it is a significant improvement over one-shot prompting --- but it linearises an inherently non-linear structure.

The implicit DAG hiding inside the markdown is the artifact that actually matters. It encodes which tasks depend on which, which can run in parallel, what each task requires before it starts and guarantees when it finishes. This structure cannot be queried. Redundancies --- two tasks writing to the same artifact, two branches producing equivalent outputs --- are not visible until execution forces the issue. Right-sizing failures, where a task is doing the work of three or a specification is under-specified for its complexity, are caught only by experience.

The markdown approach also makes comparative analysis invisible. When a developer tries two different approaches to the same goal --- different model, different tool composition, different task decomposition --- the comparison lives in their head. There is no persistent record of the structural difference between variants, no query that surfaces which approach was more efficient, no accumulation of evidence across runs.

### 2.2 The Probabilistic–Deterministic Tension

Large language models are probabilistic engines. The systems built on them --- products, workflows, enterprise processes --- need to be deterministic enough to be reliable, auditable, and composable. This tension is currently managed primarily through prompting and hope.

What is missing is a structural layer that sits between the probabilistic core and the deterministic requirements. This layer must be expressive enough to represent the full complexity of agentic behavior, portable enough to run across deployment environments, and formal enough to support pre-execution validation and post-execution analysis.

Neurosymbolic AI research has identified this gap clearly. The most promising architectures --- described in recent work from Google DeepMind, and in the broader neurosymbolic literature --- place a symbolic layer between neural generation and deterministic execution. The LLM's job is reasoning and planning. The symbolic layer's job is representing the plan structurally and executing it correctly. The interface between them is structured data, not prose.

### 2.3 The Discarded Architecture Problem

Spec-driven development workflows produce software as their primary output. That software is not an undifferentiated mass of text --- it is a modularised system with architectural, file-level, and source-level interdependencies. It has layers that must not be violated, interfaces that must be satisfied, dependency graphs that constrain what may import what, and module boundaries that encode design decisions. This structure is formal, known, and deliberately designed. It precedes implementation.

The current feed-forward process discards this structure at the moment of handoff to code generation. The coding agent receives a task and produces code into a void. It has no model of the target system's module structure, its layering conventions, its existing interfaces, its file organisation. It infers what it can from context and produces something that may be locally correct but structurally incoherent --- a function placed in the wrong module, a dependency introduced that violates a layering rule, a file that duplicates existing functionality the agent could not see. The developer then performs structural correction that the system should never have required, because the structural constraints were known before the first line was generated.

This is the core failure mode that CASE tools identified in the 1980s and 1990s: software has formal structure, and tools should know about it. The reason CASE tools failed was not that the insight was wrong but that the diagram and the implementation were maintained separately and immediately diverged. The tool became irrelevant because it had no mechanism for keeping the architectural model and the code synchronised.

The pattern graph resolves this. The architectural graph --- modules, dependencies, interfaces, layers --- is not a diagram sitting beside the code. It is a pattern graph that is the specification from which code generation tasks are derived and against which their outputs are verified. A code generation task node carries as its precondition the module's position in the dependency graph, the interfaces it must satisfy, the imports it is permitted, the layer it inhabits. Its postcondition includes structural verification: does the generated code respect module boundaries, implement the declared interface, introduce only permitted dependencies? These are graph queries, evaluated deterministically, before and after the execute slot fires.

Interdependency failures --- Task B requiring an interface that Task A's output does not satisfy --- are detectable at specification time rather than execution time, because the dependency is an explicit edge in the architectural graph rather than an implicit ordering in a markdown file. Pre-execution validation traverses the dependency graph and checks interface compatibility before any code is generated.

The architectural graph also accumulates across development sessions. It is not reconstructed from scratch for each speckit run. New modules are composed into the existing structure. Refactorings are decompositions and recompositions over the graph. The history of structural decisions is preserved and queryable. Every subsequent development task has access to the full architectural context --- not as a prompt, but as a graph that constrains and informs the task's preconditions. This is the longitudinal dimension that the feed-forward markdown process cannot support: a living architecture model that grows with the system it describes.

### 2.4 Delegation Without Governance

As agentic systems grow in ambition, they increasingly involve delegation: a planning agent assigns tasks to executing agents, which may themselves delegate to specialised subagents or human reviewers. Current systems treat delegation as task-splitting --- breaking a goal into sub-prompts and routing them. This is brittle.

Google DeepMind's recent Intelligent AI Delegation framework (Tomašev, Franklin, Osindero, 2026) formalises what delegation actually requires: transfer of authority and responsibility, explicit role and boundary specification, clarity of intent, verifiable task completion, and mechanisms for establishing trust between parties. The framework introduces contract-first decomposition: a task can only be delegated if its outcome can be verified. If it cannot, it must be recursively decomposed until verifiable leaves are reached.

This is a precise description of what pattern graph structures naturally support. A delegation chain is a walk. Preconditions and postconditions are Hoare assertions on nodes. Recursive decomposition is a pattern whose elements are further patterns. Verifiable leaves are nodes whose postconditions can be checked by deterministic rules. The graph is the contract.

---

## 3. Formal Setting

### 3.1 Hoare Logic and Effect Systems

The formal foundation for this system is Hoare logic and its functional programming descendants. A Hoare triple `{P} S {Q}` wraps a computation S in a precondition P that must hold before execution and a postcondition Q that must hold after. Sequential composition follows naturally: the postcondition of one step becomes the precondition of the next. Parallel composition requires that the preconditions of parallel branches do not interfere.

In functional programming, this maps onto algebraic effects and handlers. An effect declares what operations a computation may invoke --- read this file, invoke an LLM, write that artifact. A handler provides the implementation. The computation is a data structure, separate from its interpretation. The same computation can be interpreted by a dry-run handler, a logging handler, a test handler with mocked tools, and a production handler, without changing the computation itself.

This separation is the formal basis for the LLM–rule split. A task node declares its effects. Whether those effects are handled by a deterministic rule or an LLM call is a property of the handler, not the task. The preconditions and postconditions --- the envelope around the task --- are always deterministic. Pre-execution validation is always possible regardless of what the execute slot contains.

### 3.2 Pattern Graphs as the Representational Substrate

The pattern graph provides the data structure for this system. A Pattern is a recursive structure: a value (decoration, metadata, classification) paired with a sequence of elements, each of which is itself a Pattern. This gives the structure its expressive range:

- **Nodes** are zero-element patterns --- atomic tasks, capabilities, or artifacts.
- **Relationships** are two-element patterns --- dependencies, sequencing constraints, delegation edges.
- **Walks** are n-element relationship sequences --- execution paths through a workflow.
- **Annotations** are one-element patterns --- metadata attached to any other pattern element, including preconditions, postconditions, and handler specifications.

The pattern graph is not a fixed schema for agentic workflows. It is the substrate on which schemas are built and evolved. The initial workflow model will be simple. It will grow in complexity as the system is used and understood. The pattern graph accommodates that growth without requiring structural revision: new properties attach as annotations, new relationship types are classified without changing existing nodes, execution traces are separate graphs that share node identity with specification graphs.

Node identity is stable and explicit. This is the load-bearing requirement that enables comparison across variants, correlation between specification and trace, and accumulation of evidence across runs.

### 3.3 The Task Node Abstraction

The general encapsulation for the LLM–rule split is a task node with three slots. Preconditions are Hoare assertions that must hold before execution begins, evaluated deterministically. The execute slot is a black box --- a deterministic function, an LLM call, or a composed combination --- whose internal implementation is opaque to the graph structure. Postconditions are Hoare assertions evaluated over the output; failure triggers retry or escalation logic, which is itself deterministic.

From outside the task node, all implementations look identical. You request execution, you receive a result with verified postconditions. Whether the execute slot is a rule, an LLM, or a delegation to another agent is a configuration of the node, not a property of the workflow that depends on it. This is the encapsulation that makes experimentation possible: swap the handler, keep the graph.

### 3.4 Composition and Decomposition as Explicit Capabilities

Composition and decomposition are first-class operations in this system, not implementation details. They are the mechanisms by which the abstraction hierarchy is navigated in both directions, and their formal grounding in Hoare logic makes them tractable rather than ad hoc.

Decomposition takes a goal that is too large or too complex to verify directly and produces a set of sub-goals whose postconditions, taken together, imply the postcondition of the original. This is the operational meaning of contract-first delegation: a goal cannot be assigned to an executor until it has been decomposed to a level where its outcome is verifiable. The decomposition process is itself a graph transformation --- a single node expands into a subgraph of nodes and relationships, with the original node's precondition and postcondition becoming constraints on the boundary of the subgraph. Decomposition continues recursively until all leaves are verifiable by deterministic rules.

Composition inverts this. A set of components whose interfaces are compatible --- whose postconditions satisfy each other's preconditions, and whose effects do not interfere --- can be composed into a single higher-level goal node. The composed node's precondition is the weakest precondition that guarantees the entire subgraph executes correctly. Its postcondition is the strongest postcondition derivable from the components' individual guarantees. This is how executable components become part of a larger system of goals, and how the system grows upward in abstraction as well as downward.

This bidirectionality addresses the right-sizing problem directly. A goal that is too large to execute is decomposed. A component that is too granular to be meaningful in isolation is a candidate for composition. Right-sizing is no longer a judgment made at authoring time and discovered to be wrong at execution time --- it is a structural property that can be evaluated by querying the graph before any tool is invoked.

The bootstrapping argument also becomes more precise here. The system extends itself by decomposing its next development goal into executable components, executing them through the same engine used for any other workflow, and composing the results back into its own capability graph. Composition and decomposition are not special operations reserved for meta-level reasoning --- they are the same operations used throughout, applied reflexively.

---

## 4. Goals

### 4.1 Primary Goal

Build a system that makes the implicit structure of agentic workflows explicit, persistent, queryable, and executable --- beginning with the immediate practical problem of speckit-style markdown specifications, and growing toward a general infrastructure for delegating, self-extending agent systems.

### 4.2 Immediate Goals

Parse speckit markdown specifications into pattern graph DAGs, **making implicit structure explicit** and immediately surfacing redundancies, right-sizing issues, and parallelisation opportunities that the linear format conceals.

Execute those DAGs with a traversal engine that respects dependency ordering, **enforces preconditions and postconditions deterministically**, and invokes existing tools --- initially Cursor's agent CLI --- at appropriate leaf nodes.

**Enable comparative analysis** across multiple workflow variants against the same seed specification and gold standard, making visible the structural differences between approaches that currently live only in a developer's head.

### 4.3 Medium-term Goals

Extend the execution engine toward a minimal pattern-lisp runtime in Rust: a portable, embeddable interpreter whose native data structure is the pattern graph, and whose tool invocations are host-provided services. This runtime is the deterministic execution layer in the neurosymbolic architecture.

Introduce LLM-driven nodes alongside rule-based nodes, with the task node abstraction providing a uniform interface. Begin experimenting with LLM-generated workflow structures --- the LLM plans, the engine executes --- and evaluating the quality of that split empirically.

Build a capability registry from the pattern graph: tools, prompts, and models represented as graph nodes with queryable properties, enabling principled handler selection rather than heuristic routing.

### 4.4 Long-term Direction

Reach a system that can extend its own implementation: an agent-building agent that uses the delegation and execution infrastructure to generate, validate, and integrate new capabilities. The test of the architecture is whether it can bootstrap itself --- using the workflow engine to produce the next version of the workflow engine, with the pattern graph as the persistent shared representation throughout.

This is the agentic equivalent of a self-compiling compiler. The fixpoint, if achieved, is a system that can reproduce and extend its own implementation on any host that provides a minimal substrate. The pattern graph is that substrate's language.

---

## 5. Base Technology Choices

These choices are fixed for the foreseeable future. Implementation details within this stack are left open and will be driven by experimentation.

### 5.1 pattern-hs and pattern-rs

The Haskell reference implementation (pattern-hs) provides the formal foundation and serves as the canonical specification for graph semantics. The Rust port (pattern-rs) is the production substrate: performant, portable, embeddable in Python and TypeScript via bindings, suitable for WASM deployment. All workflow graph operations --- construction, query, classification, transformation --- are expressed through this library.

### 5.2 Rust as the Execution Core

The workflow execution engine and, eventually, the pattern-lisp runtime are implemented in Rust. This choice is driven by portability across deployment targets, performance characteristics appropriate for single-threaded embedded contexts, and the existing Rust port of the core library. The engine is a library, not a service: it is embedded in whatever host environment needs it.

### 5.3 Gram Notation as the Interchange Format

Gram notation is the human-readable and machine-parseable representation of pattern graphs. It is the intermediate format between markdown specifications and the execution engine, the format in which workflow structures are stored and shared, and the notation used for comparative analysis. It is not a programming language; it is a data format with graph semantics.

### 5.4 Host Tool Integration

Tools --- including LLM APIs, CLI tools such as Cursor's agent interface, file system operations, and build systems --- are host services invoked by the execution engine through a defined interface. The engine does not own tool implementations. This separation is what makes the system portable and the execute slot swappable. Tool definitions are eventually themselves represented as pattern graph nodes, enabling the capability registry.

---

## 6. What This Is Not

This is not an agent framework in the sense of LangChain, CrewAI, or AutoGen. Those systems provide high-level abstractions for common agentic patterns. This system provides the structural layer that such frameworks currently lack: a formal, portable, queryable representation of workflow structure that is independent of any particular framework or model.

This is not a replacement for LLMs. The probabilistic reasoning capabilities of large language models are essential and irreplaceable for a large class of tasks. The goal is not to eliminate LLM involvement but to give it the right role: planning, reasoning, and content generation, within a structure that is itself deterministic and auditable.

This is not a finished product. It is a research and development programme grounded in immediate practical problems --- the developer's own workflow --- with a clear direction toward broader applicability. The worst-case outcome is a deeper understanding of where pattern graph abstractions do and do not fit agentic problems. That is a worthwhile outcome.

---

## 7. Evaluation Approach

The system is evaluated against concrete, verifiable outcomes from the start. The initial target --- parsing a speckit markdown file into a pattern graph DAG and executing it to produce the same result as the existing markdown-plus-CLI pipeline --- is a binary test: does it work?

Beyond correctness, the evaluation questions are structural. Does the explicit DAG surface redundancies that the markdown concealed? Does pre-execution validation catch specification errors before any tool is invoked? Do comparative analyses across variants produce insights that were previously only accessible through execution?

As LLM-driven nodes are introduced, the evaluation extends to the quality of the LLM–rule split: are the preconditions and postconditions strong enough to catch LLM failures? Is the retry and escalation logic catching real failures without over-triggering? Does swapping handlers produce measurably different outcomes, and are those differences attributable to the handler difference rather than noise?

The bootstrapping milestone --- using the system to extend its own implementation --- is the long-term evaluation target. It is the existence proof that the architecture is both expressive enough and reliable enough for the class of problem it claims to address.

---

## 8. Summary

Agentic systems need a structural layer between probabilistic LLM reasoning and deterministic execution requirements. That layer must be expressive enough to represent complex workflow structures, formal enough to support pre-execution validation, portable enough to run across deployment environments, and evolvable enough to grow with the complexity of the problems it addresses.

The pattern graph provides that layer. Hoare logic and algebraic effects provide the formal setting. A Rust execution engine with gram notation as interchange format provides the practical substrate. The immediate application is the developer's own workflow: making the implicit DAG in speckit-style specifications explicit, queryable, and executable.

From that starting point, the direction is clear: toward a portable pattern-lisp runtime, toward LLM-generated workflow structures executed by a deterministic engine, toward a system that can reason about and extend its own capabilities. The goal, ultimately, is a system that can produce itself --- the agentic equivalent of a self-compiling compiler, with the pattern graph as the language it speaks.

---

*End of Proposal*
