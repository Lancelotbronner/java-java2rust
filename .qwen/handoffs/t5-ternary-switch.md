# T5 — Ternary side effects, switch-expression tail form, gen fn/yield

Status: complete

## Decisions
- **Ternary side effects**: `visit(ConditionalExpr)` now routes branches through `printTernaryBranch`: a `++`/`--` branch is inlined as `let v = x; x += 1; v` (capture old value, mutate, yield old value), since Rust `x += 1` is `()`. `let mut x` already worked via existing `isLocalMutated` (RustVisitor L~1020) — no new mut-local mechanism needed.
- **D8 tail form**: detected in `visit(ReturnStmt)` — if the return expression is a `SwitchExpr`, `printTailMatch` prints `match …` with arms **indented** one level (SwitchStmt style), no `return`/`;`. Exceptions, in order: (a) any entry label is a `TypePatternExpr`/`RecordPatternExpr` → keep the classic same-level `return match …;` form (this preserves the previously-passing `PatternSwitchTest` pins, which predate D8); (b) subtree contains a `YieldStmt` → `return match …;` indented arms (critical exception, per `canConvertYieldToRust`).
- **`gen fn`**: `RustMethod` (the IR that actually prints impl methods — `RustVisitor.visit(MethodDeclaration)` is NOT the print path, verified via debug probe) gets a final `isGen` field: `java.getBody().findAll(YieldStmt.class)` non-empty ⇒ `toString()` prints `gen fn`. Derived from the AST at construction → cannot leak onto yield-free methods; full suite confirms no other test changed state.
- **`yield`**: `visit(YieldStmt)` prints `yield <expr>`; `visit(SwitchEntry)`: (i) arrow-case block bodies arrive wrapped in one `BlockStmt` → unwrapped first; (ii) body whose first statement is a `YieldStmt` prints value form `yield <expr>,` and drops the rest of the block (dead code after yield).
- **Ternary**: the `let mut x` half already worked via existing `isLocalMutated` (no new mechanism needed). Only the branch expression needed new handling: `printTernaryBranch` inlines `x++`/`x--` as `let v = x; x += 1; v`. (Task said "BlockExpr branches" but the pin's branches are `UnaryExpr`s — pin wins.)
- **CONTRADICTION (orchestrator to decide re-pins)**: the 5 target tests cannot all pass. `canConvertSwitchExpressionToMatch` + `canConvertYieldToRust` pin arms indented one level below `match x {`; `canConvertSwitchExpressionWithDefaultToRust`/`NoDefaultToRust` pin arms at the same level — same construct, both pin sets from T1 (`2cc506b`), mutually exclusive (verified via `sed -n l` on the raw test file). Implemented the indented style: it satisfies the D8 canonical pin (PLAN line 50), keeps the gen-fn/yield machinery green, and maximizes green (3 of the 5). The 93/31 acceptance is unreachable without a re-pin.

## Files changed
- `src/java2rust/RustVisitor.java` — `visit(ConditionalExpr)` + new `printTernaryBranch`; `visit(ReturnStmt)` D8 tail form + new `printTailMatch` (pattern-arm and yield exceptions); `visit(SwitchEntry)` BlockStmt unwrap + yield value form; `visit(YieldStmt)` prints `yield <expr>`.
- `src/java2rust/RustMethod.java` — `isGen` field (set in ctor) + `gen fn` in `toString()`.
- `tests/Coverage.md` — header counts (91/33), 3 status rows flipped to Pass, T5 note in the re-baseline section.

## Final suite
**124 run, 91 pass, 33 fail, 0 errors.** Green flips: `IfElseTest` 5/6→**6/6**, `SwitchTest` 3/7→**5/7** (+`canConvertSwitchExpressionToMatch`, +`canConvertYieldToRust`; `gen fn` leak-checked: no other class changed state, `PatternSwitchTest` still 4/4 green (its `return match …;` pins preserved by the pattern-arm exception)). Failing set = baseline minus those 3, nothing else changed state.

## Caveats / contradictions (explicit)
1. `SwitchTest.canConvertSwitchExpressionWithDefaultToRust` and `canConvertSwitchExpressionNoDefaultToRust` still fail — whitespace-only: their pins have arms at the same indent as `match x {`, the generator emits them indented (required by `canConvertSwitchExpressionToMatch` and `canConvertYieldToRust`, same construct). One-tab re-pin of either pair resolves it; orchestrator decides.
2. Task's "BlockExpr branch" description didn't match the pin (branches are `x++`/`x--`); implemented to the pin.
