# T3 — Generics bounds / wildcards / `unimplemented!()`

Status: complete

## What changed
- `src/java2rust/RustTyParams.java` — in `analyze(ResolvedTypeParameterDeclaration, …)`,
  each bound is now classified before printing: if the bound type is a resolved
  reference type that is **not** an interface
  (`ResolvedReferenceTypeDeclaration.isInterface()` via
  `ref.getTypeDeclaration()`) AND its id **is** registered in the transpiler's
  name registry (`transpiler.nameOf(ref.getId()) != null`), it is a class bound
  and is dropped (`continue`). Everything else is kept and printed via
  `transpiler.describe(bound.getType())` — unregistered bounds print in the
  established `/* Java */ java::lang::Number /**/>` comment form. Added imports
  for `ResolvedReferenceTypeDeclaration`, `ResolvedReferenceType`, `ResolvedType`.
- `tests/Coverage.md` — flipped the `canConvertGenerics` row to
  `Pass (class bounds dropped, T3)` and updated the header status line to
  **124 run, 88 pass, 36 fail, 0 errors**.
- No test files were edited.

## Key decisions
- **Class vs trait classification:** trait = the bound's resolved declaration
  `isInterface()` (Java interfaces map to Rust traits). Class/enum bound →
  dropped only if the bound type is a *registered* transpiled type (resolves to
  a Rust name like `crate::D`, which would produce E0404 as a bound).
  Unregistered bound types (e.g. `java.lang.Number`) are kept in comment form.
  Note: `java.lang.Number` is technically a class in the JDK, but it is
  unregistered, so it takes the keep-in-comment branch — exactly what the
  `canConvertGenericsBoundsAndWildcardsToRust` pin requires. This is the
  only reading under which both pins hold simultaneously.
- **Wildcards** (`? extends T` / `? super T` → `T`): already implemented at
  baseline in `JavaTranspiler.describeTypeArg` (decision D1) — no change needed.
- **`return null` → `unimplemented!();`**: already implemented at baseline in
  `RustVisitor.visit(ReturnStmt)` (decision D13, explicit null-literal check) —
  no change needed.
- The legacy visitor path `RustVisitor.visit(TypeParameter)` (prints
  `extends …`) was left untouched: the pipeline's `struct A<…>` / `impl<…>`
  signatures go through `RustTyParams` only (verified by the failing-test diff
  matching `toRustBounds` output).

## Verification
- `mvn -q test -Dtest=GenericsTest` → GenericsTest 3/3 green.
- Full `mvn -q test` (no COMPILATION ERROR in build log):
  **124 run, 88 pass, 36 fail, 0 errors** — exactly the T3 acceptance.
- Per-class failure list is byte-identical to the T2 baseline minus
  GenericsTest: Annotation(2), Array(3), Class(1), Comment(2), Enum(4),
  Exception(7), IfElse(1), Inheritance(8), InnerClass(3), SealedClass(1),
  Switch(4). No previously-passing test regressed.

## Caveats / contradictions
- None found; no pin-vs-design contradictions.
- Minor: `RustInterface.analyze` has its own inline type-parameter bound loop
  (no class-bound dropping). No pin covers interface type-param bounds, so it
  was left unchanged per "don't over-generalize"; worth aligning in a future
  task if interface generics get pinned.
- The `T7` label in the prior Coverage.md header (same date) was replaced with
  the T3 status; the historical "Re-baselined 2026-10-24" snapshot section was
  left untouched.
