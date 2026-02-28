# Naming & Project Structure

**Created**: 2026-02-28

---

## The Two Layers

**Pattern** is the library layer — the core capability. It provides the data structures,
graph operations, and formal substrate that everything else is built on. It does not have
opinions about what you build with it.

**Crossfold** is the application layer — what you do with pattern. Named for the operation
of folding across an axis, where the fold line becomes structural: flat, linear input is
transformed into something with explicit, queryable structure embedded in it. The name
rewards understanding — a new user hears an interesting word; a user who has worked with
the system understands exactly why it's called that.

---

## The Pattern Family

Infrastructure libraries providing graph data structures and operations. Available across
languages, designed for portability and behavioral fidelity.

- **pattern-hs** — Haskell reference implementation. The canonical specification for graph
  semantics and the formal foundation.
- **pattern-rs** — Rust port with Python and TypeScript bindings. The production substrate:
  performant, portable, embeddable.
- **pattern-ts** — TypeScript port for browser and Node environments.

The pattern family is the model layer. It does not surface directly to end users.

---

## The Crossfold Family

Application-layer products built on the pattern substrate. Each is a different expression
of the crossfold operation — taking structured or unstructured input and producing explicit
graph structure from it — suited to a different context and user.

- **Crossfold** (agent) — The primary application described in this project. Takes a user
  goal, produces a workflow graph, executes it, and accumulates execution traces for
  evaluation and variant exploration. An agent-building agent.

- **Crossfold** (spreadsheet) — A structural composition tool for working with pattern
  graphs in a tabular interface. Planned; deferred.

Further crossfold applications may follow as the pattern substrate matures and new
interaction contexts emerge.

---

## The Analogy

The relationship mirrors Claude: a model family (Claude Sonnet, Claude Opus) providing core
capability, and a set of application products (claude.ai, Claude Code, Claude for desktop)
providing user-facing interfaces to that capability. Pattern is the model family. Crossfold
is the application family.

---

## Self-Similarity

The pattern-* family exhibits self-similar, self-referential composition at every level.
Pattern structures describe patterns. The crossfold agent uses patterns to build patterns.
Workflows are patterns that produce patterns. The library describes its own operations in
the same structures it operates on. This is not incidental — it is the design principle
that makes the system composable, portable, and extensible without a fixed ceiling on
complexity.
