# T1 — re-pin the losing expectations (test-only)

## Status: started → complete (see end)

Baseline (verified with `mvn test` before any edit): **124 run, 75 pass, 49 fail, 0 errors.**

## Re-pin checklist (file + test + D# + old→new short form)

All 16 items applied, each with a `// D#: …` comment directly above the edited
expectation (or above the `@Test`/assert call for multi-line pins).

- [x] `tests/LambdaTest.java` — `canConvertLambdaToRust` — D1 — `java::lang::Runnable` → `Runnable` (was failing)
- [x] `tests/LambdaTest.java` — `canConvertLambdaWithParamsToRust` — D1 — `java::util::function::Function<java::lang::Integer, java::lang::Integer>` → `Function<i32, i32>` (failing)
- [x] `tests/LambdaTest.java` — `canConvertLambdaReturnSideEffectToRust` — D1 — `java::util::function::Supplier<Integer>` → `Supplier<i32>` (failing)
- [x] `tests/EnumTest.java` — `canConvertEnumWithMethodsToRust` — D1 — `java::lang::String` → `String` in impl block, ×2 (failing)
- [x] `tests/VarTest.java` — `canConvertVarInferenceToRust` — D2 — `java::util::List::of` → `List::of` (failing)
- [x] `tests/StringTest.java` — `canConvertStringMethodsToRust` — D2 — `java.nio.file.Files::{read,write}String(&java.nio.file.Path::of(…))` → `Files::{read,write}String(&Path::of(…))` (**passing → red**)
- [x] `tests/StringTest.java` — `canConvertStringConcatenationToRust` — D10 — `"5 choose " + i + "gdgahdgs"` (invalid `+`, typo'd literal) → `format!("5 choose {i} gdgahdgs")` (failing)
- [x] `tests/CollectionsFactoryTest.java` — `canConvertCollectionsFactoriesToRust` — D2+D3 — drop `= java.util.List/Map/Set::of(…)` field initializers (**passing → red**)
- [x] `tests/ArrayTest.java` — `canConvertArrayInitializationToRust` — D4 — `[i32; 3]` → `[i32; _]` (**passing → red**)
- [x] `tests/InheritanceTest.java` — `canConvertInterfaceWithImplements` — D5+D6 — `trait B;` → `trait B {}`; `impl crate::B for A` → `impl B for A` (**passing → red**)
- [x] `tests/InheritanceTest.java` — `canConvertClassWithMultipleImplementations` — D5+D6 — `trait B;`/`trait C;` → `{}`; `impl crate::B/C for A` → bare names (**passing → red**)
- [x] `tests/InheritanceTest.java` — `canConvertConstructorDelegationToRust` — D7 — `struct B { base: crate::A, }` → `struct B { x: i32, }` (flatten) (**passing → red**)
- [x] `tests/SwitchTest.java` — `canConvertSwitchExpressionWithDefaultToRust` — D8 — `return match x { … };` → tail `match x { … }` (**passing → red**)
- [x] `tests/SwitchTest.java` — `canConvertSwitchExpressionNoDefaultToRust` — D8 — `return match x { … };` → tail `match x { … }` (**passing → red**; confirmed it pins the `return` form)
- [x] `tests/ClassTest.java` — `putSelfAsParam` — D9 — `fn static_method(&self) {}` → `fn static_method() {}` (**passing → red**)
- [x] `tests/CommentTest.java` — `packageDeclarationJavadoc` — D11 — `///! License` → `///! Licence` (failing; stays failing — no generator change can fix it, WS8 handles `///!` emission)

## Skipped / not applicable

- D12 (`AnnotationTest`): register says "none" to re-pin — the pin already matches. No edit.
- D13 (`return null` → `unimplemented!()`): register says "none known". No edit.
- **D14 (`InnerClassTest` ×3) — UNRESOLVED, left untouched.** The register says re-pin "to the
  chosen model's *actual output*", but the model doesn't exist yet: its real output is only
  knowable after T12 (WS9) implements it, and WS9 itself states "This task ends with
  re-pinning all 3 tests to the model's actual output." The register names no concrete
  target string (unlike D10/D11), so re-pinning in T1 would be a guess on a contradiction.
  All 3 tests are currently failing; leaving them untouched changes no test state.
  **Hand off to T12.**
- `tests/InheritanceTest.canConvertDefaultInterfaceMethodToRust` pins `impl crate::I for C {}`
  (contradicts D6) but is passing and NOT on the re-pin list — left untouched per the
  acceptance bar. Flagged for a later task.

## Notes on judgment calls

- D10: the register's "e.g." shows `format!("5 choose {i}gdgahdgs")` (no space before
  `gdgahdgs`), but the Java source literal is `" gdgahdgs"` (leading space) and the
  decision itself calls the dropped space a typo. Re-pinned to the source-faithful
  `format!("5 choose {i} gdgahdgs")`, consistent with the `{ident}` named-arg style
  used by the passing re-pins in ExpressionTest/ForTest. Test stays failing either way
  (T6's WS2 will flip it); recorded here for the T6 agent.
- D3: the re-pin only drops the field initializers; type args on `Vec`/`HashMap`/`HashSet`
  are a T2 (D1) concern and not listed under D3's loser column, so they are left as the
  currently-failing pin has them (`l: Vec,`).

## Final numbers (full `mvn test` after all edits, re-verified twice)

**124 run, 67 pass, 57 fail, 0 errors** (baseline: 75 pass / 49 fail).

Math check: 75 − 9 (green→red flips below) + 1 (red→green, see note) = 67 pass;
49 − 1 + 9 = 57 fail.

## green→red flip list (exactly the 9 currently-passing re-pins — matches the list)

1. `ArrayTest.canConvertArrayInitializationToRust` (D4)
2. `ClassTest.putSelfAsParam` (D9)
3. `CollectionsFactoryTest.canConvertCollectionsFactoriesToRust` (D2+D3)
4. `InheritanceTest.canConvertClassWithMultipleImplementations` (D5+D6)
5. `InheritanceTest.canConvertConstructorDelegationToRust` (D7)
6. `InheritanceTest.canConvertInterfaceWithImplements` (D5+D6)
7. `StringTest.canConvertStringMethodsToRust` (D2)
8. `SwitchTest.canConvertSwitchExpressionNoDefaultToRust` (D8)
9. `SwitchTest.canConvertSwitchExpressionWithDefaultToRust` (D8)

## red→green (unplanned but legitimate)

- `LambdaTest.canConvertLambdaToRust` (D1): was failing at baseline because its FQN
  pin (`java::lang::Runnable`) didn't match what the generator already emits in that
  import context (`Runnable` — the identical sibling test
  `canConvertLambdaClosureToRust` pinned `Runnable` and passed at baseline). The D1
  re-pin makes the pin consistent with the generator's actual output, so it now
  passes. It IS on the re-pin list, so the flip is in-scope. No action needed for T2.

## Verification

- `git diff --stat`: only the 10 test files listed in the checklist changed; no
  `src/`, `pom.xml`, or docs touched.
- Failure diffs in `target/surefire-reports/` spot-checked: the new expectation
  forms (`trait B {}`, `///! Licence`, `List::of`, `format!`, bare `Files::`, …)
  appear as the `expected:` side of each re-pinned failure.
- No test outside the re-pin list changed state in either direction (comm-diff of
  the before/after failing-test lists shows only the 9 flips + the 1 red→green above).

## Status: complete

One item left unresolved by design (see "Skipped" above): **D14 / InnerClassTest ×3**
— hand to T12 (WS9), which ends by re-pinning those 3 to its implemented model's
actual output. All 3 remain failing, unchanged.
