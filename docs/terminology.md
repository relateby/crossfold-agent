# Terminology Dictionary

**Date:** 2026-02-07
**Purpose:** Definitive mapping of Pattern Plan terminology to industry standards and ecosystem-specific terms.

---

## Table of Contents

1. [Core Terms](#core-terms)
2. [Mapping to Standards](#mapping-to-standards)
3. [Ecosystem-Specific Terms](#ecosystem-specific-terms)
4. [Relationship Types](#relationship-types)
5. [Status Values](#status-values)

---

## Core Terms

### Design

**Definition:** Conceptual level of software development describing what should be built and why, independent of implementation details.

**Characteristics:**
- Exists at the planning/specification level
- Can span multiple Projects
- Related to user stories and goals (future scope)
- Contains Features that describe functional capabilities

**Example:** "Pattern Data" - the overall design for pattern-based data structures

**Not to be confused with:**
- Design artifacts (documentation, diagrams) - these are out of scope
- Implementation design patterns (Singleton, Factory, etc.)

---

### Feature

**Definition:** A distinct functional capability or area of functionality within a Design.

**Characteristics:**
- Part of a Design (via `(:Design)-[:INCLUDES]->(:Feature)`)
- Provides multiple Capabilities
- Implementation-agnostic (describes what, not how)
- Can have dependencies on other Features

**Example:** "Core Pattern Type" - the feature area covering fundamental pattern operations

**Not to be confused with:**
- Cargo features (Rust conditional compilation flags)
- Product features (user-facing functionality in product management)

---

### Capability

**Definition:** A specific, granular operation, function, or property that can be implemented.

**Characteristics:**
- Provided by a Feature (via `-[:PROVIDES]->`)
- Implemented by Modules (via `-[:IMPLEMENTS]->`)
- Has implementation status (complete, partial, missing, planned, blocked)
- Directly testable/verifiable

**Example:** `map()` - the specific function for transforming pattern values

**Not to be confused with:**
- General ability or competence
- Business capability (enterprise architecture term)

---

### Namespace

**Definition:** Top-level organizational grouping for related Projects, typically corresponding to an organization or project family.

**Characteristics:**
- Contains Projects (via `-[:CONTAINS]->`)
- Has associated domain, GitHub organization, package registries
- Provides brand/identity cohesion

**Example:** `patternof` - the namespace for pattern-related projects

**Mapping:**
- ≈ schema.org: `Organization` (when representing an org)
- ≈ GitHub: Organization
- ≈ Maven: `groupId`
- ≈ npm: Scope (`@patternof`)

---

### Project

**Definition:** A concrete software development effort, typically corresponding to a source code repository.

**Characteristics:**
- Produces one or more Modules (via `-[:PRODUCES]->`)
- Part of a Namespace (via `-[:PART_OF]->`)
- Has multiple `languages` (array) for polyglot projects
- Contains source code, build configuration, tests, documentation

**Example:** `pattern_rs_proj` - the Rust implementation project hosted on GitHub

**Identifier Convention:** Projects use `{repo_name}_proj` suffix (e.g., `pattern_rs_proj`, `gram_hs_proj`)

**Mapping:**
- ≈ schema.org: `SoftwareSourceCode` (code repository)
- ≈ CodeMeta: `codeRepository`
- ≈ GitHub: Repository
- ≈ Maven: Parent POM
- ≈ Cargo: Workspace

**Not to be confused with:**
- Module (the distributable output)
- Design (the conceptual plan)

---

### Module

**Definition:** A distributable unit of software (package, library, crate, artifact) produced by a Project and published to a registry.

**Characteristics:**
- Produced by a Project (via `-[:PRODUCES]->`)
- Has single `language` (singular)
- Implements Capabilities (via `-[:IMPLEMENTS {status}]->`)
- Can depend on other Modules (via `-[:DEPENDS_ON]->`)
- Published to Registries (via `-[:PUBLISHED_TO]->`)
- Has version, typically following SemVer

**Example:** `pattern_core_rs` - the Rust crate published to crates.io

**Identifier Convention:** Modules use `{module_name}_{lang}` suffix (e.g., `pattern_core_rs`, `patternof_py`, `pattern_js`)

**Why "Module"?**
The term "Module" strongly implies a unit of composition - modules combine to form larger systems. Despite overloading in some languages (Python module = file, Rust mod = namespace), it best captures the concept of distributable, composable units.

**Mapping:**
- ≈ schema.org: `SoftwareApplication` (distributable software)
- ≈ Rust: Crate (cargo package)
- ≈ Python: Package (PyPI package)
- ≈ JavaScript: Package (npm package)
- ≈ Java: Artifact (Maven artifact)
- ≈ Ruby: Gem
- ≈ .NET: NuGet package

**Module Subtypes (using labels):**
- `:Library` - Reusable library
- `:Application` - Standalone executable
- `:Bindings` - Language bindings to another library
- `:Plugin` - Extension to a framework
- `:Tool` - Development tool

---

### Registry

**Definition:** A package registry or repository where Modules are published and distributed.

**Examples:**
- `crates.io` (Rust)
- `PyPI` (Python)
- `npmjs.com` (JavaScript)
- `Maven Central` (Java)
- `RubyGems` (Ruby)
- `NuGet` (. NET)

---

### Person / Organization

**Definition:** Individuals or organizations involved in software development.

**Roles:**
- Author (original creator)
- Maintainer (current maintainer)
- Contributor
- Member (of organization)

**Mapping:**
- ≈ schema.org: `Person`, `Organization`
- ≈ CodeMeta: `author`, `contributor`, `maintainer`

---

### Dependency

**Definition:** A relationship where one Module requires another Module to function.

**Not a separate node** - dependency information is on the relationship:
```gram
(module_a_rs:Module)-[:DEPENDS_ON {
    package: "serde",
    version: "1.0",
    scope: "runtime",
    optional: false
}]->(serde_rs:Module)
```

**Dependency Scopes:**
- `runtime` - Required at runtime (default)
- `development` - Required for development/testing only
- `build` - Required for build scripts
- `peer` - Required peer dependency (plugin pattern)

---

## Mapping to Standards

### schema.org Mapping

| Our Term | schema.org | Notes |
|----------|------------|-------|
| Design | *(no equivalent)* | Conceptual level not in schema.org |
| Feature | *(no equivalent)* | Functional grouping not in schema.org |
| Capability | *(no equivalent)* | Granular operation not in schema.org |
| Namespace | `Organization` | When representing an org |
| Project | `SoftwareSourceCode` | Code repository |
| Module | `SoftwareApplication` | Distributable software |
| Registry | *(no equivalent)* | Infrastructure concept |
| Person | `Person` | Direct mapping |
| Organization | `Organization` | Direct mapping |

**schema.org Properties We Use:**
- `name`, `description`, `version`, `license`
- `author`, `contributor`, `maintainer`
- `codeRepository`, `homepage`, `documentation`
- `programmingLanguage`, `runtimePlatform`
- `softwareRequirements` (dependencies)

**schema.org Properties We Don't Use (yet):**
- `applicationCategory`, `operatingSystem`, `memoryRequirements`
- `screenshot`, `downloadUrl`, `installUrl`
- `featureList`, `releaseNotes`

---

### CodeMeta Mapping

| Our Term | CodeMeta | Notes |
|----------|----------|-------|
| Design | *(no equivalent)* | |
| Feature | *(no equivalent)* | |
| Capability | *(no equivalent)* | |
| Namespace | *(no equivalent)* | |
| Project | `codeRepository` | Repository URL |
| Module | `softwareApplication` | Distributable |
| Registry | *(no equivalent)* | |
| Person | `author`, `contributor` | Direct mapping |

**CodeMeta Properties We Use:**
- `name`, `version`, `description`, `license`
- `author`, `contributor`, `maintainer`
- `codeRepository`, `readme`, `buildInstructions`
- `programmingLanguage`, `softwareRequirements`
- `issueTracker`, `continuousIntegration`
- `developmentStatus`, `funding`

**Our Additions Beyond CodeMeta:**
- Design/Feature/Capability hierarchy
- Explicit Module vs Project distinction
- Granular implementation status tracking

---

## Ecosystem-Specific Terms

### Rust

| Our Term | Rust Term | Notes |
|----------|-----------|-------|
| Project | Workspace / Repository | Cargo workspace with multiple packages |
| Module | Crate / Package | Distributable unit on crates.io |
| Module (language) | `mod` | **Different** - namespace in Rust |
| Dependency | Dependency | In `[dependencies]` section |
| Feature (ours) | *(not equivalent)* | Functional capability |
| Feature (Cargo) | Cargo Feature | **Different** - conditional compilation |
| Registry | crates.io | Default Rust registry |
| Version | SemVer | Standard semantic versioning |

**Rust-Specific Properties:**
- `edition` - Rust language edition (2015, 2018, 2021, 2024)
- `msrv` - Minimum Supported Rust Version
- `build` - Build script (build.rs)

---

### Python

| Our Term | Python Term | Notes |
|----------|-------------|-------|
| Project | Repository | Source code repository |
| Module | Package | Distributable unit on PyPI |
| Module (language) | Module / Package | **Different** - Python code organization |
| Dependency | Dependency | In `dependencies` list |
| Optional Dependency | Extra | In `optional-dependencies` |
| Registry | PyPI | Python Package Index |
| Version | Version | PEP 440 version specifier |

**Python-Specific Properties:**
- `requires_python` - Python version requirement
- `classifiers` - Trove classifiers

---

### JavaScript / Node.js

| Our Term | JavaScript Term | Notes |
|----------|-----------------|-------|
| Project | Repository | Source code repository |
| Module | Package | Distributable unit on npm |
| Module (language) | Module | **Different** - ESM/CommonJS module |
| Dependency | Dependency | In `dependencies` object |
| Dev Dependency | devDependency | In `devDependencies` |
| Peer Dependency | peerDependency | Required peer (plugin pattern) |
| Registry | npm / npmjs.com | Default JavaScript registry |
| Version | SemVer | Standard semantic versioning |

**JavaScript-Specific Properties:**
- `type` - Module system (`module` for ESM, `commonjs`)
- `main` - Entry point
- `exports` - Conditional exports

---

### Java / Maven

| Our Term | Maven Term | Notes |
|----------|------------|-------|
| Project | Project / Parent POM | Source repository |
| Module | Artifact | Distributable JAR/WAR |
| Namespace | groupId | Organization identifier |
| Module name | artifactId | Module identifier |
| Dependency | Dependency | In `<dependencies>` |
| Registry | Maven Central | Default Java registry |
| Version | Version | Maven version |

**Maven-Specific Properties:**
- `groupId` - Namespace/organization
- `packaging` - Output type (jar, war, pom)
- `scope` - Dependency scope (compile, test, runtime, provided)

---

## Relationship Types

### Structural Relationships

| Relationship | Source | Target | Meaning |
|--------------|--------|--------|---------|
| `(:Namespace)-[:CONTAINS]->(:Project)` | Namespace | Project | Namespace owns/organizes Project |
| `(:Project)-[:PRODUCES]->(:Module)` | Project | Module | Project creates/builds Module |
| `(:Design)-[:INCLUDES]->(:Feature)` | Design | Feature | Design encompasses Feature |
| `(:Feature)-[:PROVIDES]->(:Capability)` | Feature | Capability | Feature offers Capability |

### Implementation Relationships

| Relationship | Source | Target | Meaning | Properties |
|--------------|--------|--------|---------|------------|
| `(:Module)-[:IMPLEMENTS]->(:Capability)` | Module | Capability | Module implements Capability | `status` |

**Implementation Status Values:**
- `"complete"` - Fully implemented and tested
- `"partial"` - Partially implemented
- `"missing"` - Not implemented
- `"planned"` - Planned for implementation
- `"blocked"` - Cannot implement (technical constraint)

### Dependency Relationships

| Relationship | Source | Target | Meaning | Properties |
|--------------|--------|--------|---------|------------|
| `(:Module)-[:DEPENDS_ON]->(:Module)` | Module | Module | Runtime dependency | `package`, `version`, `scope`, `optional` |
| `(:Feature)-[:REQUIRES]->(:Feature)` | Feature | Feature | Feature dependency | - |

**Dependency Properties:**
- `package` - Package name (may differ from Module name)
- `version` - Version constraint (e.g., "^1.0", ">=2.0")
- `scope` - Dependency scope: "runtime", "development", "build", "peer"
- `optional` - Boolean, whether dependency is optional

### Evolution Relationships

| Relationship | Source | Target | Meaning |
|--------------|--------|--------|---------|
| `(:Module)-[:PORTED_FROM]->(:Module)` | Module | Module | Port from another language |
| `(:Module)-[:BINDS_TO]->(:Module)` | Module | Module | Language bindings to core library |
| `(:Version)-[:SUPERSEDES]->(:Version)` | Version | Version | Newer version replaces older |

### Attribution Relationships

| Relationship | Source | Target | Meaning |
|--------------|--------|--------|---------|
| `(:Project)-[:AUTHORED_BY]->(:Person)` | Project | Person | Original author |
| `(:Project)-[:MAINTAINED_BY]->(:Person)` | Project/Module | Person | Current maintainer |
| `(:Person)-[:MEMBER_OF]->(:Organization)` | Person | Organization | Organizational membership |

### Publishing Relationships

| Relationship | Source | Target | Meaning |
|--------------|--------|--------|---------|
| `(:Module)-[:PUBLISHED_TO]->(:Registry)` | Module | Registry | Published to registry |

---

## Status Values

### Implementation Status

Used on `-[:IMPLEMENTS]->` relationships between Module and Capability.

| Gram Value | Markdown Display | Meaning |
|------------|------------------|---------|
| `"complete"` | ✅ Complete | Fully implemented and tested |
| `"partial"` | 🔄 Partial | Partially implemented, incomplete |
| `"missing"` | ❌ Missing | Not implemented |
| `"planned"` | 📝 Planned | Scheduled for implementation |
| `"blocked"` | ⚠️ Blocked | Cannot implement due to constraints |

**Usage in gram:**
```gram
(pattern_core_rs:Module)-[:IMPLEMENTS {status: "complete"}]->(map_capability:Capability)
```

**Usage in markdown:**
```markdown
| Capability | Rust |
|------------|------|
| map() | ✅ Complete |
```

### Development Status

Used on Project or Module to indicate lifecycle state.

| Value | Meaning |
|-------|---------|
| `"planning"` | Initial planning phase |
| `"active"` | Active development |
| `"maintenance"` | Maintenance mode (bug fixes only) |
| `"deprecated"` | Deprecated, use alternative |
| `"archived"` | No longer maintained |

---

## Related Documents

- **[Design/Feature/Capability Hierarchy](design-feature-capability.md)** - Detailed explanation of 3-level hierarchy
- **[Module vs Project Distinction](module-vs-project.md)** - Clear separation of concerns
- **[Pattern Data Structure](pattern-data-structure.md)** - Understanding Pattern<V>
- **[Project Metadata in Gram](project-metadata-in-gram.md)** - Using these terms in practice

---

**End of Terminology Dictionary**
