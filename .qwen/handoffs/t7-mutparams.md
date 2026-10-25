# T7 — `mut` parameters (WS3)

Status: complete

## Task
A method parameter targeted by `++`/`--` (or an assignment) must be printed `mut name: T` in generated Rust.
Failing tests to fix:
- `tests/ExpressionTest.java` → `canConvertUnaryOperatorsToRust`
- `tests/ForTest.java` → `canConvertDoWhileWithBreakToRust`

Baseline: 124 run, 85 pass, 39 fail, 0 error.
Target: 124 run, 87 pass, 37 fail, 0 error. **Achieved.**

## What changed
- `src/java2rust/DeclVisitor.java` — added `visit(UnaryExpr)` after `visit(AssignExpr)`. For `POSTFIX_INCREMENT`/`PREFIX_INCREMENT`/`POSTFIX_DECREMENT`/`PREFIX_DECREMENT` it visits the operand with `isMutableScope = true` (mirroring the existing `AssignExpr` pattern), so the existing `visit(NameExpr)` marks the matching `RustParam.isMutable`; any other unary operator delegates to `super.visit`. ~12 lines, no IR change (`RustParam.isMutable` already existed and already prints `mut`).
- `tests/Coverage.md` — flipped `Unary ++ / --` row Failing→Pass, do-while+break note → Pass (2026-10-25, T7), appended the T7 note to the known-failures changelog ("remaining failures: 37"), updated the header count to 124 run / 87 pass / 37 fail as of 2026-10-25.

## Key decision: how param mutability is detected
Root cause: the existing `isMutableScope` mechanism only fired in `visit(AssignExpr)`; `x++`/`x--` are `UnaryExpr`s, so their operand was never visited in mutable scope. The fix reuses that mechanism for increment/decrement `UnaryExpr`s. Plain `=`, `+=`, `-=`, … are `AssignExpr`s in JavaParser, so assignment to params was already covered — no change needed there (spec is the two tests; did not over-generalize).

## Pitfalls hit (for future agents)
- `x++` does NOT parse to `Token.PLUS_PLUS`. `UnaryExpr.getOperator()` returns the nested enum `com.github.javaparser.ast.expr.UnaryExpr.Operator` with constants `POSTFIX_INCREMENT`, `PREFIX_INCREMENT`, `POSTFIX_DECREMENT`, `PREFIX_DECREMENT`, `PLUS`, `MINUS`, `LOGICAL_COMPLEMENT`, `BITWISE_COMPLEMENT`.
- `java -cp ... Foo.java` on a source file enters the single-file launcher and silently ignores `-d`; use `javac` then `java`.
- `mvn -q test` after a *compile failure* leaves **stale** `target/surefire-reports/` from the previous run — always confirm the run actually compiled (grep the log for `COMPILATION ERROR`) before trusting the report totals.
- `glob` tool skips gitignored `target/`; use `run_shell_command` ls/grep for surefire reports.
- `/opt/homebrew/bin/java` does not exist; the JDK is `/opt/homebrew/Cellar/openjdk/27.0.1.0.3/libexec/openjdk.jdk/Contents/Home` (via mvn's JAVA_HOME). `/opt/homebrew/bin/mvn` works.

## Verification
- Final `mvn -q test`: **124 run, 87 pass, 37 fail, 0 errors** (from `target/surefire-reports/*.txt` totals).
- `ExpressionTest`: 8 run, 0 failures. `ForTest`: 12 run, 0 failures. Both target tests green.
- Per-class diff vs baseline: only ExpressionTest (1→0) and ForTest (1→0) changed state. Failing classes now: Annotation(2), Array(3), Class(1), Comment(2), Enum(4), Exception(7), Generics(1), IfElse(1), Inheritance(8), InnerClass(3), SealedClass(1), Switch(4) = 37 — identical to baseline minus the two fixes. No regressions.

## Caveats / contradictions
- None. Both test diffs were purely `mut x: i32` vs `x: i32`; no pin-vs-design contradictions found.
- No test files edited. No `git add`/`commit` performed (orchestrator commits).
