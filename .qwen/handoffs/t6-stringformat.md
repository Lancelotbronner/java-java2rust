# T6 — String concat → format! (WS2)

## Status: complete

## Files/functions changed

- `src/java2rust/RustVisitor.java`
  - `visit(BinaryExpr)`: new trigger — when the operator is `PLUS` and the
    flattened `+` chain contains a `StringLiteralExpr`, dispatch to
    `printStringExpression(n, arg)` (the previously dead helper) instead of
    printing `left + right`. New helper `isStringConcatenation(BinaryExpr)`
    (reuses `genStringExprSequence` for the flattening).
  - `printStringExpression(BinaryExpr, Object)`: rewrote the emission per D10 —
    string literals stay inline in the format string; each non-literal operand is
    rendered via the existing `acceptAndCut` and emitted as a **named inline**
    argument: a rendered simple identifier becomes `{ident}`; any complex
    expression gets a generated name `{a0 = …}`, `{a1 = …}`, … (valid inline
    named-argument syntax, no positional `{}` anywhere, no separate arg list).
    The old positional `{}` + trailing-arg-list form (with its buggy
    `node != n` skip) is gone. `genStringExprSequence`/`genStringPart` are
    reused unchanged; no parallel implementation.
- `tests/Coverage.md`: flipped the 4 acceptance rows to Pass; flagged the 3
  new D10 pin-contradiction failures; added a "fixed by T6" bullet to the
  known-failures list (remaining failures: 42).

## Test state

- Baseline before edits (verified, `mvn test`): **124 run, 81 pass, 43 fail, 0 errors.**
- Final after edits (verified, full `mvn test`): **124 run, 82 pass, 42 fail, 0 errors.**

### red→green (the 4 acceptance tests — all newly PASS)

1. `ExpressionTest.canConvertStringConcatenationToRust`
2. `ForTest.canConvertCompleteForToRust`
3. `ForTest.canConvertForWithMultipleInitToRust`
4. `StringTest.canConvertStringConcatenationToRust` (matches the T1 source-faithful
   pin `format!("5 choose {i} gdgahdgs")` exactly, space kept)

### green→red (3 — NOT fixable by the generator; re-pins required, see below)

1. `LambdaTest.canConvertFunctionalInterfacesToRust` — pin has
   `conv: crate::Converter = |x| "n" + x,`; generator now emits
   `|x| format!("n{x}")` (semantically identical, valid Rust; the pin is
   `String + i32`, E0369).
2. `PatternSwitchTest.canConvertPatternSwitchToRust` — pin has
   `=> "pair " + x + y,` / `"str " + s` / `"int " + i`; generator now emits
   `=> format!("pair {x}{y}")` / `format!("str {s}")` / `format!("int {i}")`.
3. `StreamTest.canConvertStreamsToRust` — pin has `.map(|s| s + "!")`;
   generator now emits `.map(|s| format!("{s}!"))`.

### Everything else unchanged

Diff of the failing-test sets (43 before → 42 after) shows **exactly** the 4
removals above minus the 3 additions; no other test changed state in either
direction. `LambdaTest` `|x, y| x + y` (int + int) is untouched — the trigger
requires a string literal in the chain. `ForTest.canConvertForWithDecrementToRust`
(`0 + 1`, no literal) also untouched.

## ⚠️ Unresolved: 3 passing pins contradict D10 — orchestrator re-pin needed (D18+)

D10 says *string `+` → `format!` with named inline args, full stop*. The 3
green→red pins above predate D10's applicability: they pin `String + x`
concatenation with `+`, which is invalid Rust (E0369/E0277) and the exact
construct D10 abolishes. There is **no principled generator scoping** that keeps
them green — `"n" + x` (StreamTest/LambdaTest, currently pinned as `+`) is
structurally identical to `"i: " + i` (ForTest, must become `format!`); even
operand types match (`name`/`s` are both `String`). So "fix the generator to
avoid the flip" is impossible without context-dependent special-casing
(lambda body vs statement), which would be wrong.

Per the established pattern (T2 → D15/D16/D17 in ORCHESTRATION_NOTES.md),
recommend re-pinning all 3 to the generator's actual (correct) output:

- **D18?** `LambdaTest.canConvertFunctionalInterfacesToRust`:
  `|x| "n" + x` → `|x| format!("n{x}")` (leave `|x, y| x + y` as-is).
- **D19?** `PatternSwitchTest.canConvertPatternSwitchToRust`:
  `"pair " + x + y` → `format!("pair {x}{y}")`, `"str " + s` →
  `format!("str {s}")`, `"int " + i` → `format!("int {i}")`.
- **D20?** `StreamTest.canConvertStreamsToRust`:
  `.map(|s| s + "!")` → `.map(|s| format!("{s}!"))`.

I did **not** re-pin (per T6 constraints). After the orchestrator re-pins,
suite should read **124 run, 85 pass, 39 fail, 0 errors** — matching the T6
acceptance projection.

## Verification

- `mvn -q test -Dtest=ExpressionTest,StringTest,ForTest`: 24 run, 2 fail
  (only T7's `canConvertUnaryOperatorsToRust` + `canConvertDoWhileWithBreakToRust`,
  diff purely on `mut` — untouched by T6).
- Full `mvn -q test`: 124 run, 42 fail, 0 errors; per-test diff vs baseline
  computed from surefire reports — only the 4+3 flips listed above.
- `git status`: only `src/java2rust/RustVisitor.java` and `tests/Coverage.md`
  modified (plus this handoff). No commits made.

## Notes for later tasks

- `visit(BinaryExpr)` now handles *any* `+` chain containing a string literal,
  including nested/parenthesized forms (a non-simple rendered operand becomes
  `{aN = …}`, which is valid). If a later task (e.g. T5 switch-expression)
  re-exercises string concat in tail position, `format!` output is already
  correct there.
- String literals inside the format string are emitted via
  `StringLiteralExpr.getValue()` with no `{`/`"` escaping (pre-existing helper
  behavior). Fine for all current pins; a literal containing `{` would produce
  invalid Rust — flag for a future task, not T6 scope.
