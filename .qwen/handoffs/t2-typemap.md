# T2 — type-name mapping core (D1 + D2 + D3 + D13)

## Status: complete

**Final numbers (full `mvn test`, verified): 124 run, 78 pass, 46 fail, 0 errors.**
Baseline before T2: 124 run, 72 pass, 52 fail, 0 errors (`/tmp/t2_before_names.txt`).
After list: `/tmp/t2_after_names.txt` (46 entries).

## red→green (8)

| Test | Why it turned green |
|---|---|
| `GenericsTest.canConvertNestedGenericsToRust` | D1: `HashMap<String, Vec<i32>>` — JDK aliases with rendered type args (target ✅) |
| `GenericsTest.canConvertGenericsBoundsAndWildcardsToRust` | D1 (`Optional<i32>` local, `Vec<T>` wildcard→bound) + D2 (`Optional::of`) |
| `ImportPackageTest.canConvertPackageAndImportsToRust` | D1: `l: Vec<String>` field with type args (target ✅) |
| `LambdaTest.canConvertLambdaWithParamsToRust` | D1 visitor path: lambda param types bare (`i32`) (target ✅) |
| `LambdaTest.canConvertLambdaReturnSideEffectToRust` | D1/D13 (target ✅) |
| `VarTest.canConvertVarInferenceToRust` | D2 (`List::of`) + T4-leftover VarType colon fix (target ✅) |
| `StringTest.canConvertStringMethodsToRust` | D2: `Files::readString(&Path::of("f"))` (target ✅) |
| `ExceptionTest.canConvertCheckedUncheckedExceptionsToRust` | D2 on `ObjectCreationExpr` scopes: `new java.io.IOException("io")` → `IOException::new("io")` |

All brief acceptance targets green **except CollectionsFactoryTest** (see
contradictions — it is a T1 re-pin, so the hard rule does not protect it).
`LambdaTest.canConvertFunctionalInterfacesToRust` and
`canConvertMethodRefsToRust` (comment-form pins) **stay green**, as required.

## green→red (2) — both genuine pin-vs-register contradictions, NOT T2 bugs

Verified: in each case the ONLY output diff is the documented contradiction
(surefire diffs checked); everything else in both tests already matches.

1. **`StreamTest.canConvertStreamsToRust`** (was green after T4, not a T1 re-pin).
   Pins `-> Vec` (bare, no args) + dotted scopes `java.util.List::of` /
   `&java.util.stream.Collectors::toList()`. D1 mandates `List`→`Vec<String>`
   for the same resolved type; D2's own register example is `List::of`.
   Actual now: `-> Vec<String>` … `List::of(…).collect(&Collectors::toList())`.
2. **`PatternSwitchTest.canConvertInstanceofPatternToRust`** (was green after
   T4, not a T1 re-pin). Pins `if !(o instanceof Integer)`; D1 (type
   positions: boxed wrappers→primitives) prints `instanceof i32`. That is the
   test's ONLY diff (`instanceof String` unchanged — String maps to String).

Per task rules these were **not** re-pinned (specs are fixed; re-pinning is
forbidden) and the code was **not** contorted to preserve the greens — both
contradictions need orchestrator re-pins (same class of fix as the T1 re-pins).
If the register is instead intended to exempt `instanceof`/return-type
positions from D1, that is a register clarification, not a T2 bug.

## Stays red (expected, not T2 bugs)

- `CollectionsFactoryTest.canConvertCollectionsFactoriesToRust` — T1 re-pin,
  incompatible with ImportPackageTest for the identical resolved type
  (`l: Vec` vs `l: Vec<String>`). D3 part now works (initializers dropped);
  the only remaining diff is the type args.
- `GenericsTest.canConvertGenerics` — needs T3 (class type-param bounds print
  as `C: crate::D`; T3 drops class bounds).
- All other 44 remaining failures are unchanged baseline failures (T3–T9 scope).

## Design chosen (from the pins, which are the spec)

- **describe path** (`JavaTranspiler.describe(ResolvedType)`, used by
  RustField/RustParam/RustMethod return types):
  - registered (`names`) ids → registered path (unchanged, no args)
  - `JDK_TYPES` ids → mapped name **rendered with their type arguments**
    (`java.util.List<String>` → `Vec<String>`, `List<? extends T>` → `Vec<T>`)
  - other resolvable ids → existing `/* Java */ id:: /**/` fallback (unchanged —
    keeps `LambdaTest.canConvertFunctionalInterfacesToRust` +
    `canConvertMethodRefsToRust` + `OptionalTest` green, which pin
    `/* Java */ java::util::function::Supplier /**/`,
    `/* Java */ java::util::Optional /**/` etc. in param/field type positions)
- **visitor path** (`RustVisitor.visit(ClassOrInterfaceType)` — locals, casts,
  lambdas, `instanceof`, `new X` types): resolvable → JDK alias name or bare
  simple name + source type args (each arg rendered recursively →
  `Integer`→`i32`); unresolvable → existing source-form print.
- **D2** — call scopes: a **static call with an explicit scope** (the scope is
  then the declaring type) strips to the simple name —
  `java.util.List::of` → `List::of`, `Files::readString`, `IOException::new`.
  Receiver scopes (instance calls, `System.out`, `this.x`, simple names) go
  through the normal visitor path unchanged (simple names still snake_cased —
  `x_a_a.x_a_a_b()` in NameTest).
  *Implementation note:* JavaParser 3.28 parses dotted scopes as
  `FieldAccessExpr` (not `NameExpr`), and `FieldAccessExpr.resolve()` fails on
  package-qualified names ("Unsolved symbol in java.util.List : java.util"),
  so "this scope is a type" is decided from the resolved call
  (`resolved.isStatic()` + explicit scope) via `printTypeScope`/`fullDottedName`.
- **D3** — `RustField`: **call initializers** (`MethodCallExpr` /
  `ObjectCreationExpr`, e.g. `java.util.List.of("a")`, `new ArrayList<>()`)
  are dropped — Rust struct fields have no default values. The register's
  blanket wording ("initializers: dropped") contradicts GREEN pins that keep
  non-call initializers: `LiteralTest`/`SuperThisTest`/`InheritanceTest`
  (`i: i32 = 1`), `LambdaTest.canConvertFunctionalInterfacesToRust`
  (`s: Supplier = || "x"`) and `.canConvertMethodRefsToRust`
  (`r1: Runnable = self::m`). Narrowed to call-initializers only; this is the
  reading consistent with every pin and with the register's stated loser
  (CollectionsFactory, whose initializers are exactly factory calls).
- **D13** — `visit(ReturnStmt)`: `return null` → `unimplemented!();`.
- **T4 leftover fix (in service of VarTest):** `visit(VariableDeclarator)`
  skips the `: ` colon for `VarType` (was `let x:  = 1;`).
- **T3 pull-forward:** wildcard→bound in type-arg rendering
  (`? extends T`/`? super T` → `T`) — required by the `Vec<T>` pins; only
  GenericsTest uses wildcards (was red, protected nothing).

## Files/functions changed

- `src/java2rust/JavaTranspiler.java` — `describe(ResolvedType)` (JDK branch +
  args), new `typeName(ResolvedReferenceType)`, `withTypeArgs`,
  `describeTypeArg`; import `ResolvedWildcard`. `JDK_TYPES`/`describeViaId`/
  `needsRef` unchanged.
- `src/java2rust/RustVisitor.java` — `visit(ClassOrInterfaceType)` (D1 visitor
  path), `visit(MethodCallExpr)` (D2: `staticCall` flag + `printTypeScope`
  for type scopes, receivers via `printScope`→normal visitor path),
  `visit(ObjectCreationExpr)` (D2 scope strip), `visit(ReturnStmt)` (D13),
  `visit(VariableDeclarator)` (VarType colon); new helpers `printScope`,
  `printTypeScope`, `fullDottedName`; import `com.github.javaparser.quality.NotNull`.
- `src/java2rust/RustField.java` — D3: `isCallInitializer` gate on
  `rustInitializer` computation and `toString` (call initializers dropped,
  others printed as before).
- `tests/Coverage.md` — flipped rows + T2 bullet in the re-baseline list.

## Notes for the orchestrator

- Two re-pins needed to recover the full green target (both listed above):
  StreamTest (re-pin to `-> Vec<String>` + stripped scopes) and
  PatternSwitchTest.canConvertInstanceofPatternToRust (re-pin
  `instanceof i32`).
- `tests/Coverage.md` header still reads "75 pass, 49 fail" (2026-10-24);
  T4 already left it that way with bullet updates; current truth is
  78/46 per the T2 bullet.
- No worktree was used; nothing committed.

## Status: complete
