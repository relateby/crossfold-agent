# Gram Notation and Pattern<Subject> Relationship

**Date:** 2026-02-07
**Purpose:** Definitive mapping between Gram notation syntax and the underlying Pattern<Subject> data structure.

---

## Table of Contents

1. [Fundamental Principle](#fundamental-principle)
2. [Pattern Notation Syntax](#pattern-notation-syntax)
3. [Path Notation Syntax](#path-notation-syntax)
4. [Subject Construction](#subject-construction)
5. [Complete Examples](#complete-examples)
6. [Parsing and Serialization](#parsing-and-serialization)
7. [Advanced Patterns](#advanced-patterns)

---

## Fundamental Principle

**Gram notation is syntactic sugar for Pattern<Subject> structures.**

Every gram construct:
1. Parses to a Pattern<Subject> tree
2. Can be serialized back to gram notation
3. Follows deterministic mapping rules

---

## Pattern Notation Syntax

Pattern notation uses square brackets `[...]` for explicit pattern construction.

### 1. Empty Pattern

**Gram:**
```gram
[]
```

**Pattern<Subject>:**
```rust
Pattern {
    value: None,
    elements: vec![]
}
```

### 2. Anonymous Pattern (Value Only)

**Gram:**
```gram
["hello"]
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::anonymous(),
        labels: hashset![],
        properties: hashmap!{
            "_" => Value::String("hello")
        }
    }),
    elements: vec![]
}
```

**Note:** Anonymous values stored in special `_` property.

### 3. Identified Pattern

**Gram:**
```gram
[a]
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::from("a"),
        labels: hashset![],
        properties: hashmap!{}
    }),
    elements: vec![]
}
```

### 4. Labeled Pattern

**Gram:**
```gram
[a:Person]
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::from("a"),
        labels: hashset!["Person"],
        properties: hashmap!{}
    }),
    elements: vec![]
}
```

### 5. Pattern with Properties

**Gram:**
```gram
[a {name: "Alice", age: 30}]
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::from("a"),
        labels: hashset![],
        properties: hashmap!{
            "name" => Value::String("Alice"),
            "age" => Value::Integer(30)
        }
    }),
    elements: vec![]
}
```

### 6. Pattern with Multiple Labels

**Gram:**
```gram
[a:Person:Employee]
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::from("a"),
        labels: hashset!["Person", "Employee"],
        properties: hashmap!{}
    }),
    elements: vec![]
}
```

### 7. Pattern with Elements (List)

**Gram:**
```gram
[root | a, b, c]
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::from("root"),
        labels: hashset![],
        properties: hashmap!{}
    }),
    elements: vec![
        Pattern { value: Some(subject_a), elements: vec![] },
        Pattern { value: Some(subject_b), elements: vec![] },
        Pattern { value: Some(subject_c), elements: vec![] }
    ]
}
```

**Key:** The pipe `|` separates value from elements.

### 8. Nested Patterns

**Gram:**
```gram
[outer | [inner | a, b]]
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject::from_id("outer")),
    elements: vec![
        Pattern {
            value: Some(Subject::from_id("inner")),
            elements: vec![
                Pattern { value: Some(Subject::from_id("a")), elements: vec![] },
                Pattern { value: Some(Subject::from_id("b")), elements: vec![] }
            ]
        }
    ]
}
```

---

## Path Notation Syntax

Path notation uses parentheses `(...)` for nodes and brackets `[...]` for relationships.

### 1. Simple Node

**Gram:**
```gram
(n)
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::from("n"),
        labels: hashset![],
        properties: hashmap!{}
    }),
    elements: vec![]
}
```

**Note:** Path notation nodes are always atomic (no elements).

### 2. Labeled Node

**Gram:**
```gram
(n:Person)
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::from("n"),
        labels: hashset!["Person"],
        properties: hashmap!{}
    }),
    elements: vec![]
}
```

### 3. Node with Properties

**Gram:**
```gram
(alice:Person {name: "Alice", age: 30})
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::from("alice"),
        labels: hashset!["Person"],
        properties: hashmap!{
            "name" => Value::String("Alice"),
            "age" => Value::Integer(30)
        }
    }),
    elements: vec![]
}
```

### 4. Simple Relationship (Directed)

**Gram:**
```gram
(a)-[r:KNOWS]->(b)
```

**Pattern<Subject> (equivalent to `[r | a, b]`):**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::from("r"),
        labels: hashset!["KNOWS"],
        properties: hashmap!{}
    }),
    elements: vec![
        Pattern { value: Some(Subject::from_id("a")), elements: vec![] },
        Pattern { value: Some(Subject::from_id("b")), elements: vec![] }
    ]
}
```

**Key Insight:** Relationships are patterns with exactly 2 elements.

### 5. Relationship with Properties

**Gram:**
```gram
(alice)-[r:KNOWS {since: 2020}]->(bob)
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::from("r"),
        labels: hashset!["KNOWS"],
        properties: hashmap!{
            "since" => Value::Integer(2020)
        }
    }),
    elements: vec![
        Pattern { value: Some(Subject::from_id("alice")), elements: vec![] },
        Pattern { value: Some(Subject::from_id("bob")), elements: vec![] }
    ]
}
```

### 6. Reverse Direction

**Gram:**
```gram
(a)<-[r:KNOWS]-(b)
```

**Pattern<Subject> (equivalent to `[r | b, a]`):**
```rust
Pattern {
    value: Some(Subject::from_id("r")),
    elements: vec![
        Pattern { value: Some(Subject::from_id("b")), elements: vec![] },
        Pattern { value: Some(Subject::from_id("a")), elements: vec![] }
    ]
}
```

**Key:** Direction controls element order. `<-` reverses from `->`.

### 7. Undirected Relationship

**Gram:**
```gram
(a)-[r:CONNECTED]-(b)
```

**Pattern<Subject> (equivalent to directed):**
```rust
Pattern {
    value: Some(Subject::from_id("r")),
    elements: vec![
        Pattern { value: Some(Subject::from_id("a")), elements: vec![] },
        Pattern { value: Some(Subject::from_id("b")), elements: vec![] }
    ]
}
```

**Note:** Structurally identical to directed; semantics differ only in interpretation.

### 8. Anonymous Relationship

**Gram:**
```gram
(a)-[:KNOWS]->(b)
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::anonymous(),
        labels: hashset!["KNOWS"],
        properties: hashmap!{}
    }),
    elements: vec![
        Pattern { value: Some(Subject::from_id("a")), elements: vec![] },
        Pattern { value: Some(Subject::from_id("b")), elements: vec![] }
    ]
}
```

### 9. Path (Multiple Relationships)

**Gram:**
```gram
(alice)-[:KNOWS]->(bob)-[:KNOWS]->(carol)
```

**Pattern<Subject> (list of relationships):**
```rust
vec![
    Pattern {  // alice-KNOWS->bob
        value: Some(Subject { identity: anon, labels: hashset!["KNOWS"], ... }),
        elements: vec![alice_pattern, bob_pattern]
    },
    Pattern {  // bob-KNOWS->carol
        value: Some(Subject { identity: anon, labels: hashset!["KNOWS"], ... }),
        elements: vec![bob_pattern, carol_pattern]
    }
]
```

**Alternative (walk pattern):**
```rust
Pattern {
    value: None,
    elements: vec![
        alice_pattern,
        alice_knows_bob_pattern,
        bob_pattern,
        bob_knows_carol_pattern,
        carol_pattern
    ]
}
```

---

## Subject Construction

### Identity Rules

1. **Explicit Identity:** `[id]`, `(id)` → `identity: Symbol::from("id")`
2. **Anonymous:** `[]`, `()`, `[:]`, `(-)` → `identity: Symbol::anonymous()`
3. **First Appearance Definition:** In path notation, first occurrence defines the pattern

### Label Rules

1. **Single Label:** `:Label` → `labels: hashset!["Label"]`
2. **Multiple Labels:** `:Label1:Label2` → `labels: hashset!["Label1", "Label2"]`
3. **No Labels:** No colon → `labels: hashset![]`

### Property Rules

1. **Record Syntax:** `{k1: v1, k2: v2}` → `properties: hashmap!{k1 => v1, k2 => v2}`
2. **No Properties:** No braces → `properties: hashmap!{}`
3. **Anonymous Values:** Bare string/number → stored in `_` property

### Value Type Mapping

| Gram Syntax | Value Type |
|-------------|------------|
| `42` | `Value::Integer(42)` |
| `3.14` | `Value::Decimal(3.14)` |
| `true` | `Value::Boolean(true)` |
| `"text"` | `Value::String("text")` |
| `symbol` | `Value::Symbol(Symbol::from("symbol"))` |
| `url"..."` | `Value::TaggedString { tag: "url", value: "..." }` |
| `[1, 2, 3]` | `Value::Array(vec![...])` |
| `{k: "v"}` | `Value::Map(hashmap!{...})` |
| `1..10` | `Value::Range { start: 1, end: 10, step: None }` |
| `5.2m` | `Value::Measurement { value: 5.2, unit: "m" }` |

---

## Complete Examples

### Example 1: Social Network

**Gram:**
```gram
(alice:Person {name: "Alice", age: 30})
(bob:Person {name: "Bob", age: 25})
(alice)-[r1:KNOWS {since: 2020}]->(bob)
```

**Pattern<Subject> (as list of 3 patterns):**
```rust
vec![
    Pattern {
        value: Some(Subject {
            identity: Symbol::from("alice"),
            labels: hashset!["Person"],
            properties: hashmap!{
                "name" => Value::String("Alice"),
                "age" => Value::Integer(30)
            }
        }),
        elements: vec![]
    },
    Pattern {
        value: Some(Subject {
            identity: Symbol::from("bob"),
            labels: hashset!["Person"],
            properties: hashmap!{
                "name" => Value::String("Bob"),
                "age" => Value::Integer(25)
            }
        }),
        elements: vec![]
    },
    Pattern {
        value: Some(Subject {
            identity: Symbol::from("r1"),
            labels: hashset!["KNOWS"],
            properties: hashmap!{
                "since" => Value::Integer(2020)
            }
        }),
        elements: vec![
            alice_pattern.clone(),
            bob_pattern.clone()
        ]
    }
]
```

### Example 2: Hierarchical Organization

**Gram (pattern notation):**
```gram
[company:Organization {name: "ACME Corp"} |
  [engineering:Department {name: "Engineering"} |
    [alice:Person {name: "Alice", role: "Engineer"}],
    [bob:Person {name: "Bob", role: "Engineer"}]
  ],
  [sales:Department {name: "Sales"} |
    [carol:Person {name: "Carol", role: "Sales Rep"}]
  ]
]
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::from("company"),
        labels: hashset!["Organization"],
        properties: hashmap!{ "name" => Value::String("ACME Corp") }
    }),
    elements: vec![
        Pattern {
            value: Some(Subject {
                identity: Symbol::from("engineering"),
                labels: hashset!["Department"],
                properties: hashmap!{ "name" => Value::String("Engineering") }
            }),
            elements: vec![
                Pattern {
                    value: Some(Subject {
                        identity: Symbol::from("alice"),
                        labels: hashset!["Person"],
                        properties: hashmap!{
                            "name" => Value::String("Alice"),
                            "role" => Value::String("Engineer")
                        }
                    }),
                    elements: vec![]
                },
                Pattern { /* bob */ ... }
            ]
        },
        Pattern { /* sales department */ ... }
    ]
}
```

### Example 3: Document Structure

**Gram:**
```gram
[doc:Document {title: "My Document"} |
  [section1:Section {title: "Introduction"} |
    [para1 {text: "This is the first paragraph."}],
    [para2 {text: "This is the second paragraph."}]
  ],
  [section2:Section {title: "Conclusion"} |
    [para3 {text: "This concludes the document."}]
  ]
]
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::from("doc"),
        labels: hashset!["Document"],
        properties: hashmap!{ "title" => Value::String("My Document") }
    }),
    elements: vec![
        Pattern {
            value: Some(Subject {
                identity: Symbol::from("section1"),
                labels: hashset!["Section"],
                properties: hashmap!{ "title" => Value::String("Introduction") }
            }),
            elements: vec![
                Pattern {
                    value: Some(Subject {
                        identity: Symbol::from("para1"),
                        properties: hashmap!{
                            "text" => Value::String("This is the first paragraph.")
                        },
                        ...
                    }),
                    elements: vec![]
                },
                Pattern { /* para2 */ ... }
            ]
        },
        Pattern { /* section2 */ ... }
    ]
}
```

---

## Parsing and Serialization

### Parsing Process

```
Gram text
  ↓ [Lexer]
Token stream
  ↓ [Parser]
Abstract Syntax Tree (AST)
  ↓ [AST → Pattern converter]
Pattern<Subject> tree
```

### Serialization Process

```
Pattern<Subject> tree
  ↓ [Pattern → Gram converter]
Gram text
```

### Round-Trip Guarantee

For any valid Pattern<Subject>:
```
pattern == parse(serialize(pattern))
```

**Note:** Formatting may differ, but structure is preserved.

### Parser Implementations

- **Haskell:** Megaparsec-based parser (reference implementation)
- **Rust:** Nom-based parser (~95% test corpus compliance, actively improving)
- **Python/WASM:** Use Rust parser via FFI bindings

---

## Advanced Patterns

### Annotations (Metadata Wrappers)

**Gram:**
```gram
@timestamp(2024-01-15T10:30:00) (alice:Person)
```

**Pattern<Subject>:**
```rust
Pattern {
    value: Some(Subject {
        identity: Symbol::anonymous(),
        properties: hashmap!{
            "timestamp" => Value::String("2024-01-15T10:30:00")
        },
        ...
    }),
    elements: vec![
        Pattern {
            value: Some(Subject {
                identity: Symbol::from("alice"),
                labels: hashset!["Person"],
                ...
            }),
            elements: vec![]
        }
    ]
}
```

**Key:** Annotation becomes a wrapper pattern with the annotated pattern as its single element.

### References

**Gram:**
```gram
[a:Person {name: "Alice"}]
[b:Person {name: "Bob"}]
[group | a, b]  // References to previously defined patterns
```

**Pattern<Subject>:**
```rust
let a = Pattern { /* Alice */ ... };
let b = Pattern { /* Bob */ ... };

let group = Pattern {
    value: Some(Subject::from_id("group")),
    elements: vec![
        a.clone(),  // Reference by identity
        b.clone()   // Reference by identity
    ]
};
```

**Key:** Bare identifiers reference previously defined patterns.

### Multiple Patterns in Document

**Gram:**
```gram
(alice:Person)
(bob:Person)
(alice)-[:KNOWS]->(bob)
```

**Parsing Result:**
Option 1: List of patterns
```rust
vec![alice_pattern, bob_pattern, relationship_pattern]
```

Option 2: Root wrapper pattern
```rust
Pattern {
    value: Some(Subject { labels: hashset!["Gram.Root"], ... }),
    elements: vec![alice_pattern, bob_pattern, relationship_pattern]
}
```

---

## Summary: Key Mappings

| Gram Construct | Pattern Structure | Elements Count |
|----------------|-------------------|----------------|
| `(node)` or `[node]` | Atomic pattern | 0 |
| `@annotation (pattern)` | Wrapper pattern | 1 |
| `(a)-[r]->(b)` | Relationship pattern | 2 |
| `[v \| a, b, c, ...]` | General pattern | N |
| Nested `[outer \| [inner \| ...]]` | Tree pattern | Recursive |

---

## Related Documents

- **[Pattern Data Structure](pattern-data-structure.md)** - Deep dive into Pattern<V>
- **[Gram Notation Reference](gram-notation.md)** - Syntax reference
- **[Gram Semantics](gram-semantics.md)** - Semantic rules
- **[Gram Serialization](gram-serialization.md)** - Implementation specification

---

**End of Document**
