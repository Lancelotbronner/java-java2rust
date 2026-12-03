# AST-Attached (DataKey) Architecture

This is the design record for the completed migration, not an active plan. The
implementation landed in November 2026; phase descriptions and test counts below
are historical acceptance criteria. Current behavior and test status live in
`AGENTS.md`, `README.md`, and `tests/Coverage.md`.

Migration off the shadow `Rust*` IR tree: instead of duplicating the Java AST
into a parallel object tree (`RustClass`/`RustMethod`/`RustField`/…), computed
Rust information is **stored directly on the Java AST nodes** using
javaparser's node-data API, with a thin registry for the module tree.

## Why

- The shadow tree duplicates the AST 1:1 and carries three parallel lists
  (`methods`/`statics`/`fields`) plus ordering state; every member kind is a
  class + a factory + a list + an analyze + a render.
- ~1,000 lines of the 2,633-line `RustVisitor` are dead declaration-level
  visits (only statement/expression/type/comment visits are ever invoked).
- The node-data API gives what the tree gave, for free: data survives
  reparenting, a call site and its declaration (possibly parsed from a
  `-sources.jar`) share one stored value, and cross-crate identity comes from
  node identity.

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

## Target architecture

### New classes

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

### Slimmed classes

- **`RustItem`** (was abstract, 5 subclasses) — one concrete class:
  `name`, `module`, `visibility`, `java` (the `TypeDeclaration` node, or the
  `ObjectCreationExpr` for anonymous classes), cached `id`. `analyze()`
  enumerates statics + functions **from the node's members in source order**
  (the parallel lists disappear). `toString()` delegates to `RustRender`.
  Anonymous-class name is stored on the `ObjectCreationExpr` node (replaces
  `JavaTranspiler.anonClasses` IdentityHashMap).
- **`RustPackage`** — same module tree; factories become thin
  `new RustItem(...)` + `setData(TYPE, new TypeInfo())`.
- **`JavaTranspiler`** — `Map<String, FunctionInfo> methods` (signature →
  info, populated in preanalyze); `method(MethodDeclaration)` reads node
  storage instead of the `new RustMethod(null, decl, resolved)` registry hack.
- **`RustVisitor`** — per-invocation context fields become
  `FunctionInfo method` / `RustItem item` (set once per `describe()` call, as
  today). All dead declaration-level visits and helpers are deleted.

### Kept unchanged (leaf helpers with exact caching/mutation semantics)

`RustParams`, `RustParam` (signature cached at analyze; later `isMutable`
mutation deliberately does NOT change the frozen signature — preserve
exactly), `RustTyParams`, `RustSelf`, `RustVisibility`, `RustCalls`
(callers/callees become `Set<FunctionInfo>`, `unresolvedCalls` resolution
unchanged), `RustJar`, `RustUnit`, `RustImport`, `RustPrinter` (minus the
dead `IRustCode`/`PRINTER_KEY` path), `TranspilerTypeSolver`,
`SourceZipTypeSolver`, `cli/*`.

### Deleted

`RustMethod`, `RustConstructor`, `RustInitializer`, `IRustFunction`,
`RustField`, `RustStatic`, `RustClass`, `RustEnum`, `RustRecord`,
`RustInterface`, `RustAnonClass`, `RustImpls`, `IRustCode`, `RustContext`
(dead record), `Import` (dead), `NameVisitor` (dead), and the dead
`RustVisitor` visits (all `*Declaration` type visits, `printMembers`,
`printJavadoc`, `printTypeParameters`, `replaceLengthAtEnd`, module
directives, …). `IdTracker`/`IdTrackerVisitor` are referenced only in
commented-out code inside `RustVisitor` — delete with the sweep (verify no
live reference first).

D7 superclass field flattening moves to `RustRender`: fields = own
declarators + ancestor-chain declarators farthest-first, deduped by node
identity (FieldInfo-on-node makes the sharing that the old code did by
copying `RustField` references natural).

## Behavior pins (historical migration acceptance criteria)

- **WS4** thrown-exception comment only on void fns/constructors.
- **D3** call initializers (`MethodCallExpr`/`ObjectCreationExpr`) dropped
  from struct field initializers.
- **D7** superclass field flattening (farthest ancestor first, dedup).
- **D8** tail-position switch → bare `match`; pattern arms keep
  `return match;`, yield keeps `return match …;`.
- **D10** string `+` chains → `format!`.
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

## Migration phases (completed)

1. **Functions.** Add `RustData`, `FunctionInfo`, `MethodInfo`,
   `ConstructorInfo`, `InitInfo`. `JavaPreanalyzer` creates + stores them
   (pushes them on its `functions` stack as today). `RustItem.method()`
   factories create+store+return (lists temporarily remain).
   `JavaTranspiler` registry → `FunctionInfo`; `RustVisitor.method` typed
   `FunctionInfo`. Delete `RustMethod`/`RustConstructor`/`RustInitializer`/
   `IRustFunction`.
2. **Fields & statics.** `FieldInfo`/`StaticInfo` on `VariableDeclarator`;
   `RustItem.analyze` and rendering enumerate declarators from the node.
   Delete `RustField`/`RustStatic`.
3. **Types.** `TypeInfo` on `TypeDeclaration`, slim `RustItem`,
   `RustRender`. Delete `RustClass`/`RustEnum`/`RustRecord`/`RustInterface`/
   `RustAnonClass`/`RustImpls`. Anonymous classes keyed by their
   `ObjectCreationExpr`.
4. **Sweep.** Delete dead `RustVisitor` visits/helpers, `IRustCode`/
   `RustContext`/`Import`/`NameVisitor` (+ `IdTracker` pair if confirmed
   dead), `RustPrinter` dead DataKey path.
5. **Decompose & docs.** Split `JavaTranspiler` into `NameRegistry`
   (names/items/errors), `TypeMapper` (JDK_TYPES as extension point,
   primitive map, `isSam`, `needsRef`); add a small `Diagnostics` collector
   (dedup, mirrors to stderr — default behavior unchanged). Update
   `AGENTS.md` (architecture section + this file's status) and README notes.

## Final verification at migration time

- `mvn -q test` — 124/124.
- `mvn -q compile exec:java` regeneration of `generated/` spot-check (same
  corpus).
- `tests` CLI subcommand if `~/.cargo/bin/rustfmt +nightly` available.
- `tests/Coverage.md` unchanged unless coverage changes (exact-output pins
  must not change).

## Status

**Complete** (finished 2026-11-08). All five phases landed. At that time, each
phase was gated by `mvn test` → 124/124. Final verification: `generated/` regenerated with
`mvn -q compile exec:java` and spot-checked; `tests/Coverage.md` unchanged
(exact-output pins are untouched). `AGENTS.md` is now the kept-current
architecture reference; this file is kept for the design rationale.
