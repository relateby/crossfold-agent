# Pattern<V> Data Structure

**Date:** 2026-02-07
**Purpose:** Comprehensive guide to the Pattern<V> recursive data structure that underpins all gram notation and the pattern family of projects.

---

## Table of Contents

1. [Core Concept](#core-concept)
2. [Type Definition](#type-definition)
3. [Recursive Nature](#recursive-nature)
4. [Pattern as a Tree](#pattern-as-a-tree)
5. [Semantic Interpretations](#semantic-interpretations)
6. [Pattern Operations](#pattern-operations)
7. [Pattern<Subject> Specialization](#patternsubject-specialization)
8. [Examples Across Languages](#examples-across-languages)

---

## Core Concept

**Pattern<V>** is a recursive, generic data structure that represents a value with associated structure. Think of it as a tree where:
- Each node can carry a value of type `V`
- Each node can have zero or more child patterns (also of type `Pattern<V>`)

This simple recursive definition enables extraordinarily flexible representation of:
- Simple values (atoms)
- Collections and sequences
- Hierarchical structures
- Graphs (with proper interpretation)
- Documents with nested content

---

## Type Definition

### Conceptual Definition

```
Pattern<V> = {
  value: Option<V>,      // Optional value of generic type V
  elements: [Pattern<V>] // List of child patterns
}
```

### In Different Languages

**Haskell:**
```haskell
data Pattern a = Pattern
  { value    :: Maybe a
  , elements :: [Pattern a]
  }
```

**Rust:**
```rust
pub struct Pattern<V> {
    pub value: Option<V>,
    pub elements: Vec<Pattern<V>>,
}
```

**Python (conceptual):**
```python
@dataclass
class Pattern:
    value: Optional[V]
    elements: List['Pattern']
```

**Java (conceptual):**
```java
class Pattern<V> {
    Optional<V> value;
    List<Pattern<V>> elements;
}
```

**TypeScript:**
```typescript
interface Pattern<V> {
  value?: V;
  elements: Pattern<V>[];
}
```

---

## Recursive Nature

The power of Pattern comes from its recursive definition. Each element in `elements` is itself a full `Pattern<V>`, which can have its own value and elements.

### Recursion Depth

```
Pattern depth 0:  { value: V, elements: [] }
Pattern depth 1:  { value: V, elements: [Pattern depth 0, ...] }
Pattern depth 2:  { value: V, elements: [Pattern depth 1, ...] }
...
Pattern depth N:  { value: V, elements: [Pattern depth N-1, ...] }
```

### Example: Nested Structure

```
Book Pattern {
  value: "Pride and Prejudice",
  elements: [
    Chapter1 { value: "Ch 1: Opening", elements: [Para1, Para2, ...] },
    Chapter2 { value: "Ch 2: ...", elements: [...] }
  ]
}
```

---

## Pattern as a Tree

Every Pattern<V> is fundamentally a **rose tree** (multi-way tree) where:
- Each node has a value: `Option<V>`
- Each node has zero or more children: `[Pattern<V>]`

### Tree Terminology Mapping

| Pattern Term | Tree Term | Description |
|--------------|-----------|-------------|
| `value` | Node label | The data at this position |
| `elements` | Children | Subtrees rooted at this node |
| Empty elements `[]` | Leaf | Terminal node with no children |
| Pattern with elements | Internal node | Non-terminal node |

### Tree Properties

- **Size:** Total number of nodes (recursive count)
- **Depth:** Maximum path length from root to any leaf
- **Length:** Number of direct children (immediate elements)
- **Height:** Distance from this node to deepest descendant

---

## Semantic Interpretations

While Pattern<V> is structurally a tree, different **interpretations** overlay different semantics:

### 1. **Atomic Pattern** (Point)
- `value`: Some value
- `elements`: `[]` (empty)
- **Interpretation:** A single, indivisible entity

```
Pattern { value: "Hello", elements: [] }
```

### 2. **List/Sequence**
- `value`: Optional label for the sequence
- `elements`: Ordered list of patterns
- **Interpretation:** Sequential collection

```
Pattern {
  value: "Numbers",
  elements: [
    Pattern { value: 1, elements: [] },
    Pattern { value: 2, elements: [] },
    Pattern { value: 3, elements: [] }
  ]
}
```

### 3. **Hierarchy/Tree**
- `value`: Node data
- `elements`: Child nodes
- **Interpretation:** Parent-child relationships

```
Pattern {
  value: "Root",
  elements: [
    Pattern { value: "Branch1", elements: [Leaf1, Leaf2] },
    Pattern { value: "Branch2", elements: [Leaf3] }
  ]
}
```

### 4. **Graph (via Graph Lens)**
- Patterns with **0 elements** → **Nodes**
- Patterns with **2 elements** (both nodes) → **Edges/Relationships**
- Patterns with **alternating** nodes and edges → **Paths/Walks**
- **Interpretation:** Network of connected entities

```
// Node
Pattern { value: Person{id: "alice"}, elements: [] }

// Edge (relationship)
Pattern {
  value: Relationship{type: "KNOWS"},
  elements: [
    Pattern { value: Person{id: "alice"}, elements: [] },
    Pattern { value: Person{id: "bob"}, elements: [] }
  ]
}

// Path
Pattern {
  value: null,
  elements: [alice, alice_knows_bob, bob, bob_knows_carol, carol]
}
```

### 5. **Document/Markup**
- `value`: Text content or section label
- `elements`: Nested content (paragraphs, sections, etc.)
- **Interpretation:** Structured document

```
Pattern {
  value: "Document",
  elements: [
    Pattern { value: "Title: My Doc", elements: [] },
    Pattern {
      value: "Section 1",
      elements: [
        Pattern { value: "Paragraph 1 text...", elements: [] },
        Pattern { value: "Paragraph 2 text...", elements: [] }
      ]
    }
  ]
}
```

---

## Pattern Operations

### Query Operations (Read)

| Operation | Type | Description |
|-----------|------|-------------|
| `value()` | `Option<V>` | Get the value at this position |
| `elements()` | `[Pattern<V>]` | Get direct children |
| `length()` | `Int` | Count of direct children |
| `size()` | `Int` | Total node count (recursive) |
| `depth()` | `Int` | Maximum nesting depth |
| `values()` | `[V]` | All values as flat list |
| `anyValue(pred)` | `Bool` | Test if any value satisfies predicate |
| `allValues(pred)` | `Bool` | Test if all values satisfy predicate |

### Transformation Operations

| Operation | Type | Description |
|-----------|------|-------------|
| `map(f)` | `V → U` | Transform all values: `Pattern<V> → Pattern<U>` |
| `fold(init, f)` | `B → (B → V → B) → B` | Reduce to single value |
| `filter(pred)` | `V → Bool` | Keep patterns satisfying predicate |

### Structural Operations (Functor, Comonad)

| Operation | Type | Description |
|-----------|------|-------------|
| `extract()` | `Option<V>` | Get value at current focus |
| `extend(f)` | `(Pattern<V> → U) → Pattern<U>` | Context-aware map |
| `duplicate()` | `Pattern<Pattern<V>>` | Each position becomes full context |

### Category Theory Properties

Pattern<V> is:
- **Functor** - Can map over values while preserving structure
- **Foldable** - Can reduce to a single value
- **Traversable** - Can traverse with effects (Haskell)
- **Comonad** - Has extract and extend operations
- **Combinable** - Can merge patterns (Rust's Combinable trait)

---

## Pattern<Subject> Specialization

The most important specialization is **Pattern<Subject>** where:
- `V = Subject` (self-descriptive value with identity, labels, properties)
- This is what **Gram notation serializes/deserializes**

### Subject Type

```rust
struct Subject {
    identity: Symbol,               // Required: unique identifier
    labels: HashSet<String>,        // Optional: classification labels
    properties: HashMap<String, Value>, // Optional: key-value attributes
}
```

### Value Type (in Subject properties)

```rust
enum Value {
    Integer(i64),
    Decimal(f64),
    Boolean(bool),
    String(String),
    Symbol(Symbol),
    TaggedString { tag: String, value: String },
    Array(Vec<Value>),
    Map(HashMap<String, Value>),
    Range { start: i64, end: i64, step: Option<i64> },
    Measurement { value: f64, unit: String },
}
```

### Example: Pattern<Subject> for a Graph

```rust
// Alice (node)
let alice = Pattern {
    value: Some(Subject {
        identity: Symbol::from("alice"),
        labels: hashset!["Person"],
        properties: hashmap!{
            "name" => Value::String("Alice"),
            "age" => Value::Integer(30)
        }
    }),
    elements: vec![]
};

// KNOWS relationship
let knows = Pattern {
    value: Some(Subject {
        identity: Symbol::from("rel1"),
        labels: hashset!["KNOWS"],
        properties: hashmap!{
            "since" => Value::Integer(2020)
        }
    }),
    elements: vec![alice.clone(), bob.clone()]
};
```

---

## Examples Across Languages

### Example 1: Simple Atomic Pattern

**Haskell:**
```haskell
point = Pattern { value = Just "atom", elements = [] }
```

**Rust:**
```rust
let point = Pattern {
    value: Some("atom"),
    elements: vec![],
};
```

**Python:**
```python
point = Pattern(value="atom", elements=[])
```

### Example 2: List Pattern

**Haskell:**
```haskell
list = Pattern
  { value = Just "Colors"
  , elements =
      [ Pattern { value = Just "Red", elements = [] }
      , Pattern { value = Just "Green", elements = [] }
      , Pattern { value = Just "Blue", elements = [] }
      ]
  }
```

**Rust:**
```rust
let list = Pattern {
    value: Some("Colors"),
    elements: vec![
        Pattern { value: Some("Red"), elements: vec![] },
        Pattern { value: Some("Green"), elements: vec![] },
        Pattern { value: Some("Blue"), elements: vec![] },
    ],
};
```

### Example 3: Hierarchical Pattern

**TypeScript:**
```typescript
const hierarchy: Pattern<string> = {
  value: "Company",
  elements: [
    {
      value: "Engineering",
      elements: [
        { value: "Backend", elements: [] },
        { value: "Frontend", elements: [] }
      ]
    },
    {
      value: "Sales",
      elements: [
        { value: "Enterprise", elements: [] }
      ]
    }
  ]
};
```

### Example 4: Operations

**Haskell (map):**
```haskell
-- Transform all string values to uppercase
uppercase :: Pattern String -> Pattern String
uppercase = fmap (map toUpper)

-- Apply
uppercased = fmap (map toUpper) pattern
```

**Rust (map):**
```rust
// Transform all integer values by doubling
let doubled = pattern.map(|x| x * 2);
```

**Python (fold):**
```python
# Sum all integer values
total = pattern.fold(0, lambda acc, val: acc + val)
```

---

## Key Insights

### 1. Structural vs Semantic
- **Structural:** Pattern is always a tree (recursive data structure)
- **Semantic:** Interpretation determines meaning (graph, list, document, etc.)

### 2. Generic Over Values
- Pattern<V> works with any value type `V`
- Different value types enable different use cases
- Pattern<Subject> is the canonical form for gram notation

### 3. Composability
- Small patterns compose into larger patterns
- Recursive nature enables unlimited nesting
- Operations compose (map, fold, etc.)

### 4. Identity and References
- When `V = Subject`, the `identity` field enables references
- Multiple patterns can reference the same identity
- This enables graph structures in tree representation

### 5. Immutability (Functional)
- Pattern operations typically preserve immutability
- Transformations return new patterns
- Original patterns remain unchanged

---

## Related Documents

- **[Gram Notation Reference](gram-notation.md)** - How gram syntax maps to Pattern structures
- **[Gram Semantics](gram-semantics.md)** - Semantic rules for gram notation
- **[Gram and Pattern<Subject> Relationship](gram-pattern-relationship.md)** - Detailed mapping between gram and Pattern<Subject>
- **[Feature Parity Matrix](../src/feature-parity-matrix.md)** - Implementation status across languages

---

## Further Reading

### In the Haskell Reference Implementation
- `libs/gram-pattern/src/Data/Pattern.hs` - Core Pattern type and operations
- `libs/gram-subject/src/Data/Subject.hs` - Subject and Value types
- `libs/gram-graph/src/Data/Graph/Lens.hs` - Graph interpretation layer

### Category Theory Context
- **Functor:** Structure-preserving transformations
- **Comonad:** Context-aware computations
- **Foldable:** Reducing to summary values
- **Traversable:** Effectful traversals

---

**End of Document**
