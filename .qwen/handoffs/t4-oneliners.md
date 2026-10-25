# T4 — one-liner expression/statement fixes (WS1 subset)

## Status: complete

Scope (from PLAN.md WS1 / T4 row). All 5 fixes implemented, no test re-pins needed.

- [x] `RustVisitor.visit(UnaryExpr)`: `BITWISE_COMPLEMENT` prints `~` → `!` (src/java2rust/RustVisitor.java)
- [x] `RustVisitor.visit(AssertStmt)`: `assert!( ` → `assert!(`, ` : ` → `, ` → `assert!(cond);` / `assert!(cond, "msg");` (src/java2rust/RustVisitor.java)
- [x] `RustVisitor.visit(NameExpr)`: on `UnsolvedSymbolException`, print the already-snake_cased `name` instead of the raw `n.getNameAsString()` (src/java2rust/RustVisitor.java)
- [x] Keyword escape: new `Java2Rust.escapeKeyword` (RUST_KEYWORDS set, appends `_`: `loop`→`loop_`, `match`→`match_`, `type`→`type_`, …) in src/java2rust/Java2Rust.java; applied at
  - `RustVisitor.toSnakeIfNecessary` fallback (covers RustVisitor printing of method/field/local/param names, incl. `fn loop_`)
  - `RustMethod` ctor, `RustField` ctors (×2), `RustParam` ctor (IR naming paths)
- [x] `RustVisitor.visit(VarType)`: emit nothing (dropped the `/* VarType … */` comment) — `var x = …;`
- (supporting, in-scope) `RustVisitor.visit(MethodCallExpr)` catch: unresolved call names now go through `toSnakeIfNecessary` so `xAAB()` → `x_a_a_b()` — required by `NameTest.testMethodCall`; the scope NameExpr was covered by the NameExpr fix

## Acceptance results

- `AssertTest.canConvertAssertToRust` — PASS
- `AssertTest.canConvertAssertWithMessageToRust` — PASS
- `NameTest.testMethodCall` — PASS
- `ForTest.canConvertWhileWithBreakToRust` — PASS (`fn loop_`; the `let mut i: i32` part already worked — locals were already handled, only the keyword escape was missing)

## Full-suite numbers (verified against a T1-baseline worktree run)

- T1 baseline (worktree at 2cc506b): **124 run, 67 pass, 57 fail, 0 errors**
- After T4 (main, uncommitted): **124 run, 72 pass, 52 fail, 0 errors**

Committed failing-test lists diffed (`/tmp/t1_fails.txt` vs post-T4): exactly 5 red→green, **0 green→red**:
1. AssertTest.canConvertAssertToRust
2. AssertTest.canConvertAssertWithMessageToRust
3. ExpressionTest.canConvertBitwiseOperatorsToRust  ← bonus, 5th flip
4. ForTest.canConvertWhileWithBreakToRust
5. NameTest.testMethodCall

### Note on the 5th flip (ExpressionTest.canConvertBitwiseOperatorsToRust)

Not in the 4-test acceptance bar but it flipped green: the `~`→`!` fix was the only
mismatch left — the pin's `a /* signed */ >> 2` / `a /* unsigned */ >> 2` markers were
already emitted by the generator (the pre-edit assumption that `/* signed */` was
missing is wrong; surefire diff before the fix showed only the `~a` line differing).
This test is in WS1 scope (`bitwise !` is listed in T4's file list), so the flip is
legitimate, not collateral. Expect ~71 in the task brief; actual is 72.

## Files changed

- `src/java2rust/Java2Rust.java` — `escapeKeyword` + `RUST_KEYWORDS` (+ `java.util.Set` import)
- `src/java2rust/RustMethod.java`, `RustField.java` (×2), `RustParam.java` — `escapeKeyword` around `camelCaseToSnakeCase`
- `src/java2rust/RustVisitor.java` — `visit(UnaryExpr)`, `visit(AssertStmt)`, `visit(NameExpr)`, `visit(MethodCallExpr)` catch, `visit(VarType)`, `toSnakeIfNecessary`
- `tests/Coverage.md` — flipped the 5 rows/list entries (assert, bitwise, while+break; failure list note)
- Test pins: **none touched** (no pin was found to be typo'd — all 4 acceptance pins are satisfiable as written)

## Remaining known items (out of T4 scope, for later tasks)

- `VarTest.canConvertVarInferenceToRust` still failing: VarType now emits nothing, but
  the pin still needs T2's scope stripping (`java::util::List::of` → `List::of`).
- `ExceptionTest` still 8/9 failing (T8/WS4); the `var`-in-exception pin comment at
  `tests/ExceptionTest.java:302` ("emits `/* VarTypevar */`") is now stale — the marker
  is gone; T8 may want to refresh that comment.
- `ExpressionTest.canConvertUnaryOperatorsToRust`, `ForTest.canConvertDoWhileWithBreakToRust`
  (T7/WS3 `mut` params), `ForTest` ×2 complete-for (T6/WS2 `format!`) — all still failing as expected.

## Status: complete
