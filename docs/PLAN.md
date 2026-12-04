# AST-Attached (DataKey) Architecture

Computed Rust information is **stored directly on JavaParser AST nodes** using
the node-data API, with a thin registry for the module tree. This document
records the design rationale and storage constraints; current behavior and
test status live in `AGENTS.md` and `tests/Coverage.md`.

## Why

- Keeping computed Rust data on JavaParser nodes avoids a separate declaration
  model and its member-ordering state.
- Node-attached data survives reparenting; a call site and its declaration
  (possibly parsed from a `-sources.jar`) share one stored value, and
  cross-crate identity comes from node identity.

### The storage API (this javaparser-core build)

This repo's `javaparser-core-3.28.2` jar is a **custom build**; it has **no**
`com.github.javaparser.storage.StorageHandler`. The mechanism in use:

- `Node.setData(DataKey<T>, T)` / `findData(DataKey<T>)` (Optional) /
  `getData` (throws if absent) / `removeData` — a lazily created
  `IdentityHashMap<DataKey, Object>` per node.
- Keys are matched by **reference**: each data kind gets exactly one
  `static final DataKey` instance.
- Data lives on the node instance ⇒ process-local only, no serialization —
  fine for a transpiler.

## Architecture components

### AST metadata

| Class | Stored on | Contents |
|---|---|---|
| `RustData` | — | all `DataKey` instances + accessor helpers |
| `FunctionInfo` (base) | — | `name`, `typarams`, `params`, `calls`, `thrown`, `returnType`, `body`, common `analyze(JavaTranspiler)` |
| `MethodInfo extends FunctionInfo` | `MethodDeclaration` | + orphans, attributes, `isGen`, `inline`, visibility; render modes fn/trait/class-trait/impl |
| `ConstructorInfo extends FunctionInfo` | `ConstructorDeclaration` | name `new`, `self=null`, `-> Type` return |
| `InitInfo extends FunctionInfo` | `InitializerDeclaration` | name `init` of declaring type |
| `FieldInfo` | `VariableDeclarator` (instance field) | name, rustType, rustInitializer |
| `StaticInfo` | `VariableDeclarator` (static field) | + visibility, id |
| `TypeInfo` | `TypeDeclaration` | ownTrait (class, pre-rendered String), traitImpls (String list), supertraits + typeParams (interface), constants/argValues/semicolon (enum), impls (pre-rendered String list), problems |
| `RustRender` | — | static render functions: `renderItem(RustItem)` dispatching on the attached node (class/trait/enum/record/anon) |

## Behavior invariants

- **WS4** thrown-exception comment only on void fns/constructors.
- **D3 (resolved)** instance field initializers, including calls and object
  creation expressions, print as Rust nightly `default_field_values`; constructors
  omit those fields and use functional update syntax.
- **D7** superclass field flattening (farthest ancestor first, dedup).
- **D8** tail-position switch → bare `match`; pattern arms keep
  `return match;`, yield keeps `return match …;`.
- **D10** Java string `+` chains remain plain `+` operations.
- **D13** `return null` → `unimplemented!()`; class bounds dropped in typarams.
- **D-T12-1** nested/local classes → top-level structs, no own-trait.
- **D-T12-2** SAM anon → closure (`printAnonClosure`); non-SAM anon →
  `struct Anon;` + name stored on the creation node.
- **WS7** enum match-accessors + trailing-comma logic + `Enum::Variant` printing.
- **`#[test]`** strips `&self`.
- **RustParams** caching semantics as described above.
- Analyze order per item: statics then methods (source order); class:
  super.analyze → fields → typarams → own-trait/impls computation → impl-for
  blocks. Rendering must not call `transpiler.describe`.

`NameRegistry` indexes registered names and signatures; AST nodes remain the
source of truth for attached metadata.
