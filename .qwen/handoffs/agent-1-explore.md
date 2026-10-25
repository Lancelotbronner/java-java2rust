# Agent 1 handoff: exploration + documentation

## Status: started

Mission: measure real `mvn test` results, reconcile docs (Coverage.md, README.md, AGENTS.md), update docs only.

## Log

- Started. Read AGENTS.md, README.md, tests/Coverage.md.
- `git status`: only README.md modified (uncommitted: "Features (and Caveats)" heading, nightly note expanded, "+ Complete transpilation from Java to idiomatic Rust." roadmap item). `.qwen/` untracked.
- `~/.cargo/bin/rustfmt` exists but is **1.9.0-stable**, no `rustup`, no nightly toolchain → `tests` validation subcommand CANNOT run (needs nightly). Skipped, noted in docs.
- First background `mvn -q test` failed instantly: `mvn: command not found` (background shell PATH). Re-running with `/opt/homebrew/bin/mvn` (pid 352, log /tmp/mvn_test.log).
- Raw `grep -c @Test` per file (⚠️ unreliable: Java snippets in test sources contain `@Test` literals, e.g. AnnotationTest/EnumTest). Total 126 vs Coverage.md's claimed 125 — needs surefire report to disambiguate.
  - Reliable count (lines that are exactly `\t@Test`): **TOTAL 124**, not 125. Only diff vs Coverage.md table: `EnumTest` has **7** tests, doc says 8. All other 28 files match doc exactly.
  - EnumTest actual methods: canConvertSimpleEnumToRust, canConvertEnumWithValuesToRust, enumDeclarationCreatesNewBlock, canConvertEnumWithMethodsToRust, canConvertAbstractEnumImplementsToRust, canConvertEnumValuesValueOfToRust, canConvertEnumImplementsMultipleToRust. Coverage.md references a **nonexistent** method `canConvertEnumWithFieldToRust` (in "Covered features" table and "Enum with constructor / fields" row).
- Coverage.md current claims (2026-09-16): 125 run / 109 pass / 16 fail / 0 errors; 16 known failures listed.

## PATH gotchas (from parent agent + verified)

- Background shells have minimal PATH (`/usr/bin:/bin:/usr/sbin:/sbin`) — NO Homebrew. Use full paths:
  - `mvn` → `/opt/homebrew/bin/mvn` (run as `PATH=/opt/homebrew/bin:$PATH mvn ...` or absolute path)
  - `java` → `/opt/homebrew/bin/java`
  - `rustfmt` → `/Users/lancelot/.cargo/bin/rustfmt` (1.9.0-**stable**; no rustup, no nightly → validation subcommand unusable)

## ACTUAL MEASURED RESULTS (mvn -q test, run 2026-10-24, log /tmp/mvn_test.log)

**`Tests run: 124, Failures: 49, Errors: 0, Skipped: 0`** (75 pass) — vs documented 125 run / 16 fail.

49 failing tests (full list):
- AnnotationTest (2/2): canConvertMiscAnnotationsToRust, testTestAnnotation
- ArrayTest (2/4): canConvertArrayDeclaration, canConvertMultidimensionalArrayToRust
- AssertTest (2/2): canConvertAssertToRust, canConvertAssertWithMessageToRust
- CommentTest (2/4): noDuplicateJavadocComments, packageDeclarationJavadoc
- EnumTest (4/7): canConvertEnumImplementsMultipleToRust, canConvertEnumWithMethodsToRust, canConvertEnumWithValuesToRust, enumDeclarationCreatesNewBlock
- ExceptionTest (8/9): all except canConvertThrowToRust
- ExpressionTest (3/8): canConvertBitwiseOperatorsToRust, canConvertStringConcatenationToRust, canConvertUnaryOperatorsToRust
- ForTest (4/12): canConvertCompleteForToRust, canConvertDoWhileWithBreakToRust, canConvertForWithMultipleInitToRust, canConvertWhileWithBreakToRust
- GenericsTest (3/3): all
- IfElseTest (1/6): canConvertTernaryWithSideEffectsToRust
- ImportPackageTest (1/1): canConvertPackageAndImportsToRust
- InheritanceTest (5/10): canConvertClassWithConstructors, canConvertClassWithDefaultMethods, canConvertClassWithExtends, canConvertClassWithStaticMethods, canConvertInheritance
- InnerClassTest (3/3): all
- LambdaTest (3/6): canConvertLambdaReturnSideEffectToRust, canConvertLambdaToRust, canConvertLambdaWithParamsToRust
- NameTest (1/5): testMethodCall
- SealedClassTest (1/1): canConvertSealedClassesToRust
- StringTest (1/4): canConvertStringConcatenationToRust
- SwitchTest (2/7): canConvertSwitchExpressionToMatch, canConvertYieldToRust
- VarTest (1/1): canConvertVarInferenceToRust

Fully passing classes: BlockTest, ClassTest, CollectionsFactoryTest, IfElseTest(partial), LiteralTest, ModifierTest, NameTest(partial), OptionalTest, PatternSwitchTest, RecordTest, StreamTest, SuperThisTest.

Documented 16 known failures are a SUBSET of the 49: 15 of the original 16 still fail + 34 are **re-pinned expectations** — post-baseline commits `111a899` (2026-09-17 "Start correcting invalid Rust syntax") and `2e27f10` (2026-10-02 "Add unit test validation command") rewrote test expected values to corrected Rust (e.g. `pub trait I {}`, `format!(…)` vs `+`, `[i32; 2]` vs `[i32; _]`, `let x = 1;` vs `let x: /* VarTypevar */`) that the generator does NOT yet produce. Intentional work-in-progress, not regressions. 1 improvement: `CommentTest.canConvertLineComment` now passes.

## Docs edited

- `tests/Coverage.md`:
  - Header: 124 methods; "as of 2026-10-24: 124 run, 75 pass, 49 fail" with pointer to new section.
  - Test-files table: EnumTest 8 → 7 (also removed "fields" from focus).
  - Covered-features table: ~25 status cells updated to match the 49-failure list (ForTest ×4, Generics ×3, Exception ×5, Assert, Array ×2, Expression ×3, IfElse ternary side-effects, InnerClass anon ×2, Lambda return side-effect, Sealed, Var, Switch yield, ImportPackage, Annotation ×2, Enum rows; removed nonexistent `canConvertEnumWithFieldToRust`; line-comment now Pass).
  - New section "Re-baselined 2026-10-24" with the full 49-test failure list + cause analysis.
  - New section "DISCREPANCIES" flagging stale AGENTS.md (125/109/16 vs measured 124/75/49; AGENTS.md NOT edited), the 125-vs-124 count, the phantom EnumTest method, and nightly-rustfmt availability.
  - "Added 2026-09-16" section: marked which of the 13 are now Failing.
- `README.md`:
  - Added "## Test status" section (29 classes / 124 tests / 124 run, 75 pass, 49 fail as of 2026-10-24; pointer to tests/Coverage.md).
  - Fixed javaparser version in the generated-folder command: 3.28.0 → 3.28.2 (matches pom pin).
  - Kept the pre-existing uncommitted changes intact.

## Open questions / handoff for next agent

1. AGENTS.md still says 125/109/16 — needs updating (I was forbidden from editing it).
2. The 34 re-pinned tests are the actual TODO queue for the generator; `2e27f10` also touched `src/cli/Main.java` + `JavaTranspiler.java` (validation command) — generator itself otherwise unchanged since 2026-09-17.
3. Nothing committed; orchestrator commits README.md + tests/Coverage.md (`.qwen/` untracked — decide whether to gitignore).

## Status: complete
