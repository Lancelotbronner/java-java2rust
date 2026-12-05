# Next Tasks

Open findings and follow-up edges across the pipeline, Rust lowering, and diagnostics. See [`TASK.md`](TASK.md) for architectural proposals and [`STDERR.md`](STDERR.md) for diagnostic families.

## CLI & Phase-Order Findings

### Bare `--sources <file>` emits an empty crate
- Omitting `--maven` no longer throws NPE (guarded at `src/cli/Main.java:42`), so `--maven` is optional.
- Passing `--sources <one.java>` still creates an empty crate (`Cargo.toml` + empty `src/`) with no `.rs` output or diagnostic (`src/cli/Main.java:67` calls `addSourceDirectory`). Pass a project directory whose `src/` subfolder holds the file when probing a snippet.

### A call named `new` on a type aborts `preanalyze`
- `Helper.new()` causes `TranspilerTypeSolver.visit` (`src/java2rust/TranspilerTypeSolver.java:63`) to call `resolve()` on a `TypeDeclaration` whose `CompilationUnit` has no symbol resolver attached (`IllegalStateException: Symbol resolution not configured`), aborting the run with no `stderr.log` or crate output.
- JavaParser places `Helper` in a type slot for `new()`; needs the same type-slot guard `RustVisitor` uses for method-reference qualifiers.

### Inherited field writes decide `&mut self` from declaration order
- `JavaPreanalyzer.reachableField` resolves inherited fields through `TypeInfo.supers` during `preanalyze`, before `JavaTranspiler.composeSupers()` runs. If subclass `B` (`void n() { x = 1; }`) is declared before superclass `A` (`int x;`), `n` prints `&self` while writing `self.base.x = 1` (`rustc` `E0594`).
- Assigning through `super.` (`super.x = 1`) also leaves the method `&self`: `JavaPreanalyzer.onSelf` classifies `SuperExpr` call receivers, not assignment targets.
- Fix: run receiver/field-mutability classification after `composeSupers()` and treat `super.`/`self.base.` writes as mutating `self`.

### Ambiguous-call `?` propagation (D-DET) still depends on declaration order
- Method bodies render during `analyze`, so `RustVisitor.propagates` / `RustItem.candidates` only see overloads analyzed earlier in the crate; overloads declared below the caller fall back to JavaParser.
- `RustCalls.unresolvedCalls` / `callees` still store JavaParser's own resolution picks, and `?` only prints inside a `try` block.

## Missing / Incomplete Rust Lowerings

### `self.base.` emitted on structs without a `base` field
- Two shapes still read `self.base.` without declaring `base`:
  1. Classes with no `extends` clause calling `super.clone()` (e.g. `str_tokenizer.rs:299`) — implicit `java.lang.Object` is filtered out by `composeSupers`.
  2. Anonymous classes calling `super.<member>` (e.g. `control_flow_logic.rs:268`, `:272`) — `RustItem` holds an `ObjectCreationExpr`, which `composeSupers` skips because it only handles `ClassOrInterfaceDeclaration`.
- Needs a consistent rule for `Object` / interface-default / anonymous `super.` hops (either comment out as `/* Java */` or compose a base field where appropriate).

### Constructor literal gaps (missing `fn new`, `unused_mut`)
- Field initializers now stay on struct fields as nightly `default_field_values`; constructors omit those entries and use `..` while still assigning Java defaults to uninitialized fields.
- 82 fielded structs print no `fn new` at all, so subclasses calling `base: <T>::new()` hit `rustc` `E0599` (`no associated function or constant named 'new'`).
- `ConstructorInfo.modeled` keeps enum, interface, and anonymous-class constructors in the old body-only form.
- Modeled constructors that reference their instance emit `let mut self_ = …`, even when they only read it; the remaining bindings can cause `unused_mut` warnings, and mutability could be derived via `RustCalls` minus calls on `self_`.

### `use` lines & import resolution edges
- **Source type shortening:** Package declarations now add `use crate::<package>::*;`, used `java.lang` types add `use java::lang::*;`, and explicit imports (including JDK imports) permit simple type names; unimported qualified types keep their registered or D-JDK path. Package wildcards now print `::*`.
- **Package glob scope:** Generated package modules contain file modules, not their Java types, so `use crate::<package>::*;` does not itself bring sibling-file types into Rust scope. Direct per-type imports/re-exports would be needed for those bare names to resolve in `rustc`.
- **Static-member imports (`E0117`):** ~305 `import static T.m;` lines print `use <module>::T::m;`, whereas D-CONST places non-constant `static`s at module level (`<module>::m`) rather than inside `impl T`. Changing `use` vs. nesting statics inside a sub-module must stay aligned with `tests/Coverage.md` static-member rows.
- **Wildcard nested-class imports:** `import picocli.CommandLine.Model.*;` stays commented out (`no package picocli.command_line.model in this run`) because `belowType()` returns `-1` for on-demand nested-class imports.
- **Enum variant casing in `use` lines:** ~71 `use` lines still spell the final variant segment in raw Java casing (`use …::Overflow::SPAN;`) beside PascalCase enum declarations (`pub enum Overflow { Span }`).
- **Solver-only `--maven` jars:** Dependencies without `-sources.jar` (`javassist`, `org.jspecify.annotations`, `com.google.common.*`, `org.apache.commons.io`, `org.checkerframework…`) emit 94 `no package … in this run` diagnostics and commented `use` lines; open design choice whether to assume external crates (like `java`) or keep commented out.

### Array & slice edges
- **Named array variables at slice sites:** Passing a local array variable (`[T; _]`) to a `&[T]` parameter prints bare instead of `&a` (`ArrayTest.cannotConvertAnArrayVariableAtASliceSite`).
- **Missing lifetimes on `&[T]` fields/returns:** Struct fields and non-borrowed returns printed as `&[T]` fail `rustc` (`E0106: missing lifetime specifier`).
- **Multi-dimensional repeat syntax:** `new int[2][3]` at a slice site prints `&[[0; 3]; 2]`; `rustc` expects `&[&[0; 3], &[0; 3]]` (noted at `src/java2rust/RustVisitor.java:115`).
- **Non-constant repeat lengths & `Option<…>` mismatch:** Runtime array sizes (`[None; buffer_size]`) fail `rustc` (`E0435`), and only local declarations (`let s: [Option<String>; 1]`) wrap reference elements in `Option<…>` while field/argument slice types do not.

### Initializer blocks (`static { … }` / `{ … }`)
- Unresolvable statements inside commented `// init { … }` blocks still print raw Java inside the comment.
- A `static` field written only inside a `static { … }` block prints an uninitialized `static F: &[i32];` (invalid Rust).
- Instance initializer block writes belong in constructors' struct literals and land nowhere today when a class declares no constructor.

### Unresolvable types & bounds
- An unresolvable superclass (`class A extends Foo {}`) throws `UnsolvedSymbolException` and aborts instead of printing a fallback marker.
- Local variables with unresolvable types print bare (`let x: Foo = null;`) with neither the `/* Java */` marker nor a `TypeMapper` diagnostic (reported instead via `Cannot resolve this type`).
- Arrays of unresolvable types keep raw Java spelling (`/* Java */ Foo[]`) instead of the slice mapping (`&[/* Java */ Foo]`).

### Records, annotations, statics, and flattened nested types
- **Record compact constructors:** `CompactConstructorDeclaration` (`public P { }`) has no `JavaPreanalyzer` visitor — prints nothing and reports nothing (`tests/Coverage.md`).
- **Annotation member calls:** `ResolvedAnnotationMemberDeclaration` has no `getQualifiedSignature()`, so annotation members are absent from `NameRegistry`'s method map and account for 237 `JavaParserAnnotationDeclaration` solver diagnostics on calls.
- **Interface/enum `static final` constants:** Dropped by `RustRender` (prints nothing, reports nothing), leaving bodies that read them dangling.
- **Keyword-named statics:** `StaticInfo.toString()` does not apply `escapeKeyword`, so names like `fn` print unescaped on both declaration and call sites (`static fn: …`).
- **JDK nested-type chains:** ~16 two-hop `Pascal::Pascal::Pascal` chains (`Character::UnicodeBlock::…`, `Normalizer::Form::NFKD`) keep Java nesting because they are unregistered JDK types.
- **Flattened nested name collisions:** Two nested types with the same simple name in one file (`A.Box` and `B.Box`) emit duplicate `struct Box;` / `impl Box` items after D-T12 flattening, and calls bind ambiguously.

## Tooling & Workflow Notes
- **JavaParser API checks:** Inspect `~/.m2/repository/com/github/javaparser/javaparser-core/3.28.2/javaparser-core-3.28.2-sources.jar` (and `javaparser-symbol-solver-core`) before guessing AST/resolver methods (`ClassOrInterfaceType` has `getName()`/`getNameWithScope()`, not `getSimpleName()`/`getQualifiedName()`; multi-catch uses `UnionType`, not `MultiCatchType`; `ExplicitConstructorInvocationStmt` has `isThis()`, `getExpression()`, `getTypeArguments()`, `resolve()`).
- **`tests` subcommand scope:** `cli.Main tests` validates `rustfmt --edition 2024` syntax only; semantics that depend on types, lifetimes, `E0594`/`E0308`/`E0106`, or unreachable `match` arms require checking with `rustc`.
