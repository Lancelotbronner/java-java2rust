# REVIEW — java2rust codebase

Read-only review. Nothing has been changed; every item is a suggestion with a file:line and a confidence.
Verified against the worktree at HEAD cc49935 ("Updated generated Rust").

Legend: **[dead]** removable now · **[stale]** a claim that is now false · **[dup]** consolidate · **[smell]** anti-pattern to merge into an existing mechanism. "confirmed" = checked with a repo-wide grep/read.

---

## 1. Dead code (confirmed unused)

| Finding | Where | Evidence / action |
|---|---|---|
| D1 | `pascalCaseToSnakeCase` | `src/java2rust/Java2Rust.java:43` | Only hit in the whole repo is its own declaration (grep over `src` + `tests`). Its sibling `camelCaseToSnakeCase` is the live one (RustParam:17, FieldInfo:19, MethodInfo:35, RustPackage). **[dead]** delete. |
| D2 | `Import.java` | `src/java2rust/Import.java` (whole 32-line file) | Zero `new Import(` and zero type references; `RustImport.java` is the live import type. **[dead]** delete the file. |
| D3 | commented-out `convert()` | `src/java2rust/Java2Rust.java:8-24` | Body calls `IdTrackerVisitor`, `IdTracker`, `TypeTrackerVisitor`, `RustModule`, `dumper.getSource()` — no such type exists in `src/` any more, so this comment is not only dead but uncompilable. **[dead]** delete. |
| D4 | commented-out `idTracker` branches | `src/java2rust/RustVisitor.java:1148`, `:1152`, `:1297` | `if (idTracker.hasThrows())` / `isOutsideConstructor()`; there is no `idTracker` field. Leftover from the 2026-11 sweep. **[dead]** delete (needs-check: confirm the throws logic they gated is now elsewhere). |

## 2. Stale documentation / claims contradicted by the tree

| Finding | Where | Detail / action |
|---|---|---|
| S1 | AGENTS.md architecture list | Says `src/java2rust/IdTracker.java` / `IdTrackerVisitor.java` "track Java element ids for import/name resolution". `find src -iname "*IdTracker*"` returns nothing. **[stale]** drop the bullet. |
| S2 | PLAN.md "Deleted" + "Status" | Asserts `Import` and the IdTracker pair were deleted — they were not (see D2/D4). Status also reads "Complete (finished 2026-11-08)", five days after today (2026-11-03). **[stale]** finish the sweep or mark the status as of-writing. |
| S3 | PLAN.md phase gates | "each ends with `mvn -q test` -> 124/124" (repeated in "Behaviour pins" and "Final verification"), while README.md and AGENTS.md both report the live suite as 132 tests, 109 pass / 23 fail. The 124 is an older suite size and now contradicts the kept-current docs. **[stale]** update or drop the number. |
| S4 | AGENTS.md tests paragraph | "32 JUnit test classes … plus `TestParserTest.java` … plus `DiagnosticsTest.java`" reads as 34; the tree has exactly 32 test classes and those two are inside the 32 (README.md gets this right). **[stale]** reword. |
| S5 | AGENTS.md JavaTranspiler/harness bullet | Credits `tests/Java2Rust.java` with "the snake_case helpers used for naming"; those helpers live in `src/java2rust/Java2Rust.java`. Two classes with the same simple name in two source roots — the doc blurs them. **[stale]** split the sentence. |
| S6 | AGENTS.md vs README.md failure taxonomy | README decomposes the 23 failures as 19 JDK-alias pins + 2 keyword-escape pins + 2 mapped-generic pins; AGENTS.md mentions only the first two. **[stale]** keep one taxonomy (Coverage.md is described as canonical). |

## 3. Tracked artifacts that are not build inputs

`.gitignore` covers only `.idea/`, `target/`, `out/`. `git ls-files` shows these committed:

| Artifact | Evidence | Action |
|---|---|---|
| `stderr.log` at repo root | AGENTS.md says: "The `stderr.log` at the repo root is a stale captured log, not a build artifact." The live one is `generated/stderr.log`, written by `Diagnostics`. | **[dead]** remove + ignore; two same-named logs with different meanings is a trap. |
| `tests/Test Results.xml` | AGENTS.md: "a stale captured IntelliJ run (not a live artifact)". | **[dead]** remove + ignore. |
| `.qwen/handoffs/*.md` (14 tracked, including a second `PLAN.md`) | Per-task scratch notes for the T2…T12 workstream; duplicates the root PLAN.md. | **[stale]** keep-as-history vs gitignore is a judgement call, but the duplicate PLAN copy must not drift. |

## 4. `generated/` is not pruned on regeneration — it still contains the deleted shadow IR

`README.md:38-40` tells the reader "You can see the current state of things in the `generated` folder which is the transpiled project itself", but that snapshot has never been pruned:

- `generated/java_java2rust/src/java2rust/` holds **15 `.rs` files whose Java source no longer exists** in `src/java2rust/`:
  `i_rust_code.rs`, `i_rust_function.rs`, `name_visitor.rs`, `rust_context.rs`, `rust_class.rs`, `rust_enum.rs`, `rust_record.rs`, `rust_interface.rs`, `rust_anon_class.rs`, `rust_field.rs`, `rust_static.rs`, `rust_method.rs`, `rust_constructor.rs`, `rust_initializer.rs`, `rust_impls.rs`
- those are exactly the classes PLAN.md lists under "### Deleted" (deleted in `171e33e` / `e625c9b`, which are *newer* than `2c929a5`, the last commit that regenerated this crate directory). `git log -1 -- generated/…/rust_method.rs` → `2c929a5 Final pass: … regenerate output`.
- `cc49935` ("Updated generated Rust", 2026-11-03) rewrote thousands of `.rs` lines but deleted none, so the orphans survived into HEAD.

**Action:** `git rm` the 15 orphans, and treat regeneration as "clean then generate" (delete `generated/java_java2rust/src/**` before `exec:java`) — otherwise the corpus silently accumulates one architecture's worth of files forever, which also makes generated-diff reviews (the stated way to "compare output between changes") noisy.

## 5. Documentation set: 8 docs, 3 orphans, 1 self-contradiction, one drift ledger

| Finding | Evidence | Action |
|---|---|---|
| **Self-contradiction** — `README.md:11` states "Rust keywords are escaped with a trailing underscore (`loop` → `loop_`)", while `README.md:57-58` says the generator prints `r#loop`/`r#in` and 2 failing pins expect the trailing-underscore form. `src/java2rust/Java2Rust.java:109 escapeKeyword` returns `"r#" + name` — the Features section documents behaviour the code never had. | **[stale]** fix line 11 to the `r#` form; if the trailing-underscore form is the *goal*, it belongs in NEXT.md as a task, not in Features. |
| **Orphan docs** — `grep -rl` over all `.md` shows nothing references `NEXT.md`, `polymorphism-via-enums.md` or `polymorphism-via-traits.md`. They are reachable only by directory listing. | **[stale]** either link them from README/AGENTS (with one line saying what each is) or drop them; 1,628 lines of unlinked design prose is effectively invisible. |
| **Roadmap duplication** — `README.md:64-77` (6 roadmap bullets) overlaps `NEXT.md` (4 titled "Bug:" tasks). The "Ensure all printed types use the full path" bullet and NEXT.md's first bug ("Full type paths need a crate reference") are the same item stated twice, in two files that nothing links together. | **[dup]** one home: README = stable overview + link; NEXT.md = the live task list. |
| **Drift ledger inside the coverage map** — `tests/Coverage.md` carries a `## DISCREPANCIES (docs out of sync — do not edit AGENTS.md without review)` section (line 309) recording counts from 2026-09-16 (125/109/16), 2026-10-24 (124/75/49), 2026-11-02 (130/107/23), 2026-11-03 (131/108/23 and 132/109/23), plus `## Re-baselined 2026-10-24` (line 179, the full 49-failure list) and `## Added 2026-09-16` (line 329). `ORCHESTRATION_NOTES.md` narrates the same history again, task by task. | **[dup]** keep one current status line + the Pass/Failing map in Coverage.md; the run-by-run narrative is git history's job (or a single dated `docs/history/` note). Three overlapping logs is why they already disagree. |
| **Dangling code references in docs** — ORCHESTRATION_NOTES.md gives "revert paths" naming classes that no longer exist: `RustMethod.analyze`, `RustConstructor`, `RustClass` body reindentation, `RustImpls`, `RustInterface`, `visit(EnumDeclaration)`, `RustVisitor.isFloatInHistory`, `printResource`. Several are labelled "follow-up, deferred" and point a reader at deleted code. PLAN.md likewise says "The dead `RustPrinter.PRINTER_KEY` is a prior attempt at exactly this pattern" — `PRINTER_KEY` is not in `src/`. | **[stale]** mark the whole file as a dated 2026-10-24/25 log (it currently ends with "Nothing further remains on the plan", which is false as of 2026-11-03), or archive it under a `.md` header that says the class names are historical. |
| **Contradicted environment gotcha** — `ORCHESTRATION_NOTES.md` "Issues / Environment gotchas" says "`~/.cargo/bin/rustfmt` is stable 1.9.0 … no nightly … the `tests` subcommand **cannot run**". Live check today: `rustfmt --version` = `1.10.0-stable`, `rustfmt +nightly --version` = `1.11.0-nightly` → it *does* run, matching Coverage.md's 2026-11-02 re-verification. | **[stale]** delete the gotcha; note that AGENTS.md still tells developers the `tests` subcommand needs nightly rustfmt, which is now satisfiable. |

## 6. Verification I actually ran (so the next reviewer need not re-run it)

```
$ /opt/homebrew/bin/mvn -q test      -> [ERROR] Tests run: 132, Failures: 23, Errors: 0, Skipped: 0
$ ~/.cargo/bin/rustfmt +nightly --version -> rustfmt 1.11.0-nightly (1c3a650696 2026-11-02)
```

- The headline claim in `README.md:55` / `AGENTS.md` / `tests/Coverage.md:11` ("132 run, 109 pass, 23 fail") is **confirmed current** at HEAD, and the per-class distribution in Coverage.md line 11 matches surefire exactly: CollectionsFactory 1, Enum 1, Exception 1, Expression 1, For 1, Generics 2, ImportPackage 1, InnerClass 1, Lambda 3, Name 1, PatternSwitch 4, Stream 1, String 2, Switch 3 (= 23).
- **But one in-table annotation is stale:** Coverage.md's "Switch **expression** (arrow)" row says "the `WithDefault`/`NoDefault` sibling pins still fail on an arm-indentation conflict". The live failing SwitchTest set is `canConvertSwitchOnStringToRust`, `canConvertSwitchToMatch`, `canConvertYieldToRust` — the two `WithDefault`/`NoDefault` pins are green (D21 re-pinned them). The row's parenthetical was never updated when the map was re-synced.
- Failure taxonomy note: the 23 are described as "19 stale pins that expect the JDK aliases `185b885` cleared + 2 keyword-escape + 2 mapped-generic-args". Spot-checking the surefire diff for `SwitchTest.canConvertYieldToRust`: expected `s: String`, printed `s: &java::lang::String` — consistent with the JDK-path bucket. (Not individually audited for all 23.)

## 7. TODO markers are scattered rather than tracked

`grep -rn "TODO" src` → 22 hits, e.g. `RustPackage.java:163` and `:181` carry the identical `//TODO: Ensure struct name is PascalCase`, and `:194`/`:205` the identical `//TODO: Ensure trait name is PascalCase` (copy-pasted factory variants). `FieldInfo.java:23-24`, `StaticInfo.java:40`, `ConstructorInfo.java:51`, `JavaTranspiler.java:105/145/155`, `RustVisitor.java:530/874/875/883/891/1114/1325/1600`.
**[dup]/[smell]** the repo already has a task home (`NEXT.md` + `tests/Coverage.md` "Remaining suggested gaps"); duplicated markers inside near-identical methods should collapse into one note at the shared point, and the rest be either promoted to NEXT.md or left as a single non-duplicated comment.

## 8. Module identifiers: a doc comment promises an escaping mechanism the print site does not have

- `src/java2rust/Java2Rust.java:92-96` — the `moduleName` doc asserts: "Keyword collisions are handled by {@link escapeKeyword} at the print sites, because the module's file on disk keeps the unescaped name (`mod r#type;` reads `type.rs`)".
- The only module-declaration print site is `src/java2rust/RustPackage.java:282`: `sb.append("%smod %s;%n".formatted(submodule.visibility, submodule.name))` (verbatim: `"%smod %s;\n"`) — **no** `escapeKeyword`. The two module factories (`RustPackage.java:129`, `:148`) call `Java2Rust.moduleName`, which snake_cases and sanitizes illegal characters but deliberately does not escape keywords.
- Corpus check: `grep -rn "mod r#" generated` matches only the doc comment text carried into `generated/java_java2rust/src/java2rust/java2_rust.rs:83`; no generated crate currently has a keyword-named module, so the defect is **latent**, not observed.
- Meanwhile `NEXT.md:44-49` still lists "Escape keywords in module names" as an open bug and points at `Java2Rust.escapeKeyword` as the ready-made helper.
**Action:** apply `escapeKeyword` at the one `mod` print site (single place — the mechanism the comment already describes), otherwise the comment misleads the next reader into thinking it is done.

## 9. Three parallel channels for "I could not handle this", and one of them is a test oracle

| Channel | Where | Note |
|---|---|---|
| `/* Java */ …` inline comment in generated output | `RustVisitor` fallbacks (AGENTS.md calls this the "emit rather than abort" rule) | Also asserted as expected output by 4 test files — `GenericsTest` (1), `ImportPackageTest` (1), `JdkTypeTest` (1), `LambdaTest` (4) occurrences of `/* Java */`. |
| `// FIXME: <verbose message>` at the end of a generated module | `src/java2rust/RustUnit.java:63` `problems.add("// FIXME: %s".formatted(problem.getVerboseMessage()))` | Parse problems get a *different* marker than unresolvable constructs. |
| stderr + `stderr.log` beside the crates | `src/java2rust/Diagnostics.java` (`error`, `errorEveryTime`, `log`, `LOG_FILE`) | Dedup in one method, no dedup in the other — the only difference between them. |

The consequence is visible in the baseline: Coverage.md's `GenericsTest` row explains its failure as "the `/* Java */ java::lang::Number /**/` bound fallback is now printed clean by D-JDK" — i.e. the generator got **better** and a pin went red. Pinning the escape hatch as the oracle converts every future improvement into re-pin work. **[smell]** one status-quo representation for unhandled constructs, and pins that assert "this is unsupported" in one obvious form (e.g. a `/* unsupported: … */` marker) rather than the incidental comment text the current fallback happens to produce.

## 10. `polymorphism-via-*.md`: 1,628 lines of design exploration, unlinked and unlabelled

- `polymorphism-via-enums.md` (769) and `polymorphism-via-traits.md` (859) are referenced by **no** other file in the repo (grep over all `*.md`), carry no date, no status, and no "we chose X" conclusion. The traits file even opens "This is a much better shape than the first one", relying on the reader knowing which doc is "the first one".
- Their concrete proposals are not what shipped: the traits doc's shape (`Box<&dyn A::Interface>`, `ref_A()`, `m1_A()` method suffixes) and the enums doc's closed-enum discriminant both fail to match the implemented model. Live check: `grep -rn "dyn " generated --include=*.rs` → **0 hits**; `grep -rn "fn .*_[A-Z](" generated/java_java2rust/src/java2rust/*.rs` → **0 hits**; while the shipped model is visible at `generated/java_java2rust/src/java2rust/constructor_info.rs:8` `pub trait ConstructorInfo: java2rust::function_info::FunctionInfo {` — supertraits + per-trait `impl … for …` (D-T9-1..6).
- **Action:** keep the traits doc as design rationale but add a 3-line header stating what the code actually does today and where (`RustRender` / `TypeInfo`); mark the enums doc as the rejected alternative or delete it. Unlinked design prose will be re-read as spec by the next contributor.

Also confirmed open against the corpus (evidence for `NEXT.md:1-9`): generated type paths still omit the crate reference — `generated/java_java2rust/src/java2rust/*.rs` prints `java2rust::function_info::FunctionInfo`, and `crate::` appears only inside `use` lines (`java_transpiler.rs:12`, `main.rs:6`). So NEXT.md bug #1 is live, while `README.md:73` keeps it as a roadmap bullet ("Ensure all printed types use the full path") — the same item in two places with different framings.

## 11. NEXT.md vs README/AGENTS: features that NEXT.md wants *undone*

`NEXT.md:12-14` "Bug: Roll back `format!` … currently it breaks more expressions than it fixes" while `tests/Coverage.md` treats D10 string-`+`→`format!` as intended behaviour and its pins (D18-D20, D21 re-pins) enshrine it; `NEXT.md:16-38` "Roll back flattened subclass fields" (`base:` field instead of flattening) against PLAN.md's D7 pin ("superclass field flattening … farthest ancestor first, deduped") and `ORCHESTRATION_NOTES.md` D-T9-5 ("`RustClass.base` deleted (breaking, welcome)").
**[stale]/[smell]** these are decisions reversing decisions, recorded in a file nothing links to, with no marker that they contradict the design register. Promote them to the decision register (or Coverage.md/PLAN.md) so the next reader knows which side is authoritative.

## 12. Pointers to things that are not in the repository

| Finding | Evidence | Action |
|---|---|---|
| `AGENTS.md:9` — "dependencies and the non-standard layout mirror `java2rust.iml` (`.idea/libraries/*.xml`)". `.gitignore:1` is `.idea/`, `git ls-files .idea` returns 0 files, and neither `.idea/` nor any `*.iml` exists in this checkout (`find . -maxdepth 2 -name "*.iml"` → nothing). The instruction is unresolvable from a clone. | **[stale]** the same sentence already states the layout in words ("single `src/` folder with tests in `tests/` (both configured in the pom)") — drop the `.iml` pointer, or track the file. |
| `ORCHESTRATION_NOTES.md:296` "Per-agent handoffs: `.qwen/handoffs/t1.md` … `t12.md`" — no such filenames; they are `t1-repin.md`, `t2-typemap.md`, … `t12-inner-classes.md`. 9 of the 14 handoff docs reference the deleted IR classes (`RustMethod`, `RustClass`, `IRustCode`, `RustAnonClass`, `RustImpls`) as if live. | **[stale]** a one-line header in each ("as of 2026-10-2x; class names are pre-sweep") or archive the folder out of the tracked tree. |

## 13. The "only new failures matter" rule has no gate

README.md:60-62, AGENTS.md and Coverage.md:10 all instruct contributors to ignore the 23 documented failures and watch for regressions — but nothing computes that difference: there is no CI config (no `.github/`, no `LICENSE`, nothing tracked at the repo root besides the docs/pom), and the expected-failure set exists only as prose inside `tests/Coverage.md:11`.
**[smell]/gap** the same information is available in machine-checkable form (surefire XML → the per-class list I re-derived above). A checked-in baseline (e.g. `tests/known-failures.txt` with the 23 names, compared after `mvn -q test`) would let the "stale pin" backlog be *measured* instead of narrated, and would catch the drift those docs keep recording by hand.

## 14. The `tests` subcommand runs today and reports **6 invalid snippets** — a number no doc carries

```
$ java -cp "target/classes:$(cat /tmp/j2r_cp.txt)" cli.Main tests tests
... 138 valid, 6 invalid
```

(144 snippets checked; nightly rustfmt is present, so AGENTS.md's documented `tests` workflow is usable — see §5 where that contradicts ORCHESTRATION_NOTES.md.)

| Invalid snippet | Position | What makes it invalid |
|---|---|---|
| `PatternSwitchTest` ×4 — `:8/:21`, `:45/:55`, `:74/:85`, `:103/:114` | every pattern-`switch` test | The arm patterns fall back to comment form, producing `match o { /* RecordPatternExprPair(int x, int y)\n*/  => format!("pair {x}{y}"), … }` — an arm with no pattern before `=>`. Same shape for `/* TypePatternExprString s */` and `/* TypePatternExprInteger i */`. |
| `LiteralTest.java:7/:16` | `int b = +20;` | prints `let b: i32 = +20;` — Rust has no unary-plus literal. |
| `ModifierTest.java:76/:83` | `synchronized (this) { return 1; }` | prints **verbatim** Rust-invalid `synchronized (self) { return 1; }` — no `/* Java */` wrapper, so it also breaks the "unhandled constructs print as comments" convention (§9). |

**Actions:** (a) this 6-invalid count is a better, machine-readable health signal than the prose in `tests/Coverage.md`; it belongs next to the 132/109/23 line in README/AGENTS, ideally as a CI step (§13). (b) `RustVisitor`'s type-pattern/record-pattern fallback should emit a *parseable* arm (e.g. `_ => /* unsupported pattern */`), and `synchronized` should follow the comment convention rather than printing Java syntax into a `.rs` file.

## 15. Test-suite shape (checked, mostly healthy)

- No pin is brace-unbalanced (`python3` scan over all `String expected = """…"""` blocks: 0 mismatches), so the pins are not "sketches" — the earlier worry recorded in ORCHESTRATION_NOTES ("Old pins were TODO comments / unbalanced braces") has been cleaned up.
- Java snippets are near-unique: 73 inline `String java = """…"""` blocks, 72 distinct. The one duplicate is `LambdaTest.java:7` vs `LambdaTest.java:51` (both `class A { void process() { Runnable r = () -> System.out.println("hello"); } }`) — a small copy-paste inside one file, worth collapsing only if the two expectations differ for an interesting reason.
- The harness `tests/Java2Rust.java` hardcodes `ParserConfiguration.LanguageLevel.JAVA_25` (line 13) — the same default `cli/Main.java` advertises via `--language`. Two homes for the default; if `--language` ever changes, every pin silently keeps transpiling at JAVA_25.

## Summary of recommended cleanups (roughly in order of value)

1. Prune the 15 orphan `.rs` files under `generated/java_java2rust/` and make regeneration clean-first (§4).
2. `git rm stderr.log` (root, 12,003 lines, last touched `77dcfa4`, 2026-08-08) and `tests/Test Results.xml` (IntelliJ capture "125 total / 109 passed / 16 failed", 2026-09-16) + add both to `.gitignore`. **These two files are the physical source of the numbers that keep drifting across README/AGENTS/Coverage** (§2, §12).
3. Fix `README.md:11` (keyword escaping) and the stale Coverage.md tail-form annotation (§6, §8).
4. Delete `pascalCaseToSnakeCase`, `Import.java`, and the commented-out `idTracker`/`convert()` residue (§1).
5. Collapse the run-log sections of `tests/Coverage.md` and `ORCHESTRATION_NOTES.md` into one dated history note; keep one current status line (§5).
6. Label or drop the three orphan docs (`NEXT.md`, `polymorphism-via-*.md`) and reconcile their reversals with the decision register (§10, §11).
7. Make the escape hatch parseable (`/* unsupported: … */` arms, `synchronized`), then measure: `mvn -q test` + `cli.Main tests tests` + a checked-in known-failures list (§9, §13, §14).

## 16. Measured: the `generated/` corpus cannot build, and no doc says so in those terms

| Measurement | Result |
|---|---|
| Crates present | `generated/{java_java2rust (52 .rs), commons_lang3 (299), javaparser_core (627)}` = 978 `.rs`; each with its own `Cargo.toml` + `Cargo.lock`; **no workspace manifest** at `generated/` (README's own roadmap item). |
| Declared dependencies | `grep -A3 "\[dependencies\]" generated/javaparser_core/Cargo.toml` → empty for **all three** crates. |
| Cross-crate references | `generated/java_java2rust/src/java2rust/decl_visitor.rs:27` — `pub trait DeclVisitor: com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter {`, i.e. the Java package path, while the crate that defines it is named `javaparser_core`. Neither `crate::` nor the crate name. |
| JDK references | `java::lang::` ×475, `java::util::` ×176, `java::nio::` ×27, `java::io::` ×19 across 661 files — but there is **no `java` crate** in `generated/` (AGENTS.md/README: "a `java` crate mirroring it is **assumed**"). |
| Unhandled-construct markers in the corpus | `/* Java */` ×46 in 23 files; `// FIXME:` ×22; `/* <error>` ×0. |

So `README.md:38` ("You can see the current state of things in the `generated` folder") is true as a *diff corpus* (AGENTS.md even says regeneration is used "to compare output between changes") but false as a *build target*. Three independent reasons — missing `java` crate, package-path-not-crate-name references with empty `[dependencies]`, and no workspace — are the same item recorded three ways: `NEXT.md:1-9`, `README.md:73-75` roadmap, and Coverage.md's silence.
**[stale]/[dup]** one sentence in README stating what `generated/` is and is not, plus one task entry for the crate-reference fix; keep the 978-file corpus as the diff baseline it actually is (it is also the reason §4's orphan files matter — reviewers diff it).

## 17. Build/reproducibility notes (`pom.xml`)

| Finding | Where | Detail |
|---|---|---|
| **A patched dependency with an unpatched-looking version.** | `PLAN.md:26-30` + `pom.xml:15-17` | PLAN.md states: "This repo's `javaparser-core-3.28.2` jar is a **custom build**; it has **no** `com.github.javaparser.storage.StorageHandler`." `pom.xml` pins the ordinary coordinate `com.github.javaparser:javaparser-core:3.28.2` with no `<repositories>` entry and no vendored jar, and `AGENTS.md` instead explains the lookup as if `~/.m2` were incidental. On a clean machine Maven resolves the public artifact of the same version — a different binary. **[stale]/[smell]** pin it honestly: a `<repository>`/`<systemPath>` (or a `vendor/` jar + a doc line saying which patch it carries). |
| Heavy deps used for one helper each. | `pom.xml:26,29` | `commons-io:commons-io` — used only for `FilenameUtils.removeExtension`/`getName` (`JavaTranspiler.java:242`, `RustJar` imports). `commons-lang3` — `StringUtils.join` (`RustPackage.java:124`) plus `ArrayUtils.toObject`/`ArrayUtils.get` boxing in `Java2Rust.pascalCaseToSnakeCase`/`camelCaseToSnakeCase`, one of which is dead (§1). Note the transpiler *also* depends on javaparser's own guava/`ArrayUtils`-style utilities transitively. **[dup]** candidate: keep the two live helpers, drop the boxing helper, and the commons-io dependency may go away entirely. |
| Command duplicated in two places. | `pom.xml:47-56` vs `README.md:44-48` | The `transpile generated --sources . --maven …` argument list is written out twice (pom `<arguments>` and README), and ORCHESTRATION_NOTES' final pass records that they were once **out of sync** ("missing the `transpile` subcommand word … pinned `javaparser-core` to `3.28.0`"). **[dup]** README should say "run `mvn -q compile exec:java`" and let the pom be the single source of truth — it already adds that one line. |

## 18. `AGENTS.md` audited line by line (the most-maintained doc — 3 claims are now false)

`AGENTS.md` is tracked and survived the 2026-11 sweep largely intact. What it gets right, and the three things it now asserts falsely.

**Confirmed current** (checked, no action): the dependency table matches `pom.xml` exactly (`javaparser-core`/`javaparser-symbol-solver-core` via `<javaparser.version>3.28.2</javaparser.version>`, `commons-lang3 3.20.0`, `commons-io 2.21.0`, `picocli 4.7.7`, `junit-jupiter 6.0.0` test-scope); `maven.compiler.release=25`; the `--sources`/`--maven`/`--language` CLI contract; "`~1980 lines`" for `RustVisitor.java` (measured **1977**); the D-JDK / D-CONST / D-MUT behaviour descriptions; and the test headline — re-running `mvn -q test` in this worktree gives **132 run, 23 fail, 0 errors**, matching the doc and `tests/Coverage.md:9`. It already labels root `stderr.log` and `tests/Test Results.xml` stale, which makes §3's removal advice safe rather than a judgement call.

| Stale claim | Where | Reality | Action |
|---|---|---|---|
| "`TypeMapper` (**primitive + JDK-alias tables**…)" | `AGENTS.md:76` | No tables and no JDK aliases anywhere in `src/`: `grep -rn "alias" src/java2rust/*.java` -> **one hit, a comment** (`RustVisitor.java:290`); `NameRegistry.java` -> **0 hits**. `TypeMapper` is 128 lines: primitives via an inline `switch` (`TypeMapper.java:33-45`), JDK purely through `isJdk(String id)` (`TypeMapper.java:125`) -> crate paths. The alias mechanism it describes is exactly what `185b885`/D-JDK deleted. | **[stale]** -> "primitive `switch` + `NameRegistry` lookup + `isJdk` crate paths". `AGENTS.md:91` already states this correctly ("rather than being translated to `Vec`/`String` aliases"), so the file contradicts itself. |
| A live code comment still describing the deleted alias design | `src/java2rust/RustVisitor.java:290-291` — "// D1: resolvable types print as their JDK alias or bare simple name, with their type arguments rendered (Integer -> i32, List -> Vec, …)" | Those mappings are the opposite of current behaviour (`Integer` -> `java::lang::Integer`, `List` -> `java::util::List`) and are the direct cause of the 19 "stale pin" failures. Whoever reads the live `visit(ClassOrInterfaceType)` below it is handed a spec the code does not implement. | **[stale]** rewrite to the D-JDK rule. The bare-number id `D1` is also the only unlabelled decision id left — elsewhere they are `D-JDK`, `D-MUT`, `D-T9-5`. |
| The harness bullet names the wrong file | `AGENTS.md` — "**`src/java2rust/Java2Rust.java`** — test harness: `test(String java)` … plus the snake_case helpers" | Both simple names exist in two roots: `src/java2rust/Java2Rust.java` (5,883 B — naming helpers + `escapeKeyword`) and `tests/Java2Rust.java` (420 B — `assertConversion`/`test`, delegating at `tests/Java2Rust.java:13` to `JavaTranspiler.transpile(java, LanguageLevel.JAVA_25)`). `test(String)` is **not** in the src file. | **[stale]** name both paths (this is §5/S5's finding, now measured). |

**New from this pass:**

- **Two tracked files named `PLAN.md`, one of them the superseded plan.** `git ls-files` -> `PLAN.md` (root: architecture plan, "Status: Complete") and `.qwen/handoffs/PLAN.md` (404 lines: "## Status: started", "Baseline (2026-10-24, `mvn test`): 124 run, 75 pass, 49 fail", "9 workstreams / 12 tasks"). The handoffs copy is the **49-failures->0 mission** that `ORCHESTRATION_NOTES.md` narrates as finished; nothing records that it landed at 23 rather than 0, and `AGENTS.md`'s "`PLAN.md` … see its status section" is ambiguous about which file it means. **[stale]** rename the handoffs copy (e.g. `t0-49-failures-plan.md`) and add one status line: 49 -> 26 fixed -> 23 remaining (the 23 are enumerated at `tests/Coverage.md:9`). That turns the stale-pin backlog into a countable target instead of a narrative.
- **`.gitignore` (3 lines: `.idea/`, `target/`, `out/`) is not where the scratch exclusions actually live.** `.qwen-session` is excluded only by `$(git rev-parse --git-common-dir)/info/exclude` (`/.qwen-session`, `/.qwen-session.*.tmp`) — a per-clone setting that does not travel with the repo — while `.qwen/handoffs/*.md` (**14 files, 1,666 lines**) are tracked. A fresh clone therefore shows session scratch as noise and ships per-session handoff notes as documentation. Extends §3: move session exclusions into `.gitignore`, and decide **once** whether handoff notes belong in the tracked tree.
- **`grep -c "@Test" tests/*.java` = 136 vs 132 executed — false alarm, checked and cleared.** The extra 4 are `@Test` **inside Java fixture snippets** (`AnnotationTest.java:32` — `String java = "class A { @Test void testMethod() …"`; `:29-30` is prose plus a nested annotation fixture). No disabled or annotation-less tests. Also confirms §5/S4's class count: 33 files in `tests/` = 32 test classes + the `Java2Rust` harness.

## 19. Merged: the delegated `RustVisitor.java` pass (all rows re-verified by me before merging)

The subagent report was long and partly wrong about line numbers; every row below was re-checked directly against `src/java2rust/RustVisitor.java` (1,977 l). Unverified rows from that report are listed separately at the end and are **not** asserted here.

### New dead code / dead API

| Finding | Where | Evidence | Action |
|---|---|---|---|
| `RustVisitor.getSource()` is a dead public accessor | `RustVisitor.java:52-53` | Only caller is `src/java2rust/Java2Rust.java:24`, inside the commented-out `convert()` block (§1/D3). `RustPrinter.getSource()` (`RustPrinter.java:99`) is the live one, reached via `RustPrinter.java:96`. | **[dead]** delete (corrects §1/D3 range: the commented block spans `Java2Rust.java:13-26`, not `8-24`). |
| Commented-out code spliced **into a live expression** | `RustVisitor.java:1637` and `:1641` — `// .getTypeArguments()` sitting between `n.getTypeArguments()` and `.isPresent()` / `.iterator()` | Not a commented statement: a commented method call in the middle of a compiling expression, so the live call is the *inner* `getTypeArguments()` and the residue reads as an unfinished refactor. Also `:1629-1631` binds `Expression scope` / `String identifier`, then re-calls `n.getScope()` (1632) or ignores the local. | **[dead]** strip the two comment lines, use the bound locals. |
| Exception path replaced by a silent catch-all | `RustVisitor.java:529-538` | `else isStatic = false;` (532-533) with `// this is an array `.length` access` above it, and the original `throw new UnsupportedOperationException("Unsupported FieldAccessExpr: Unknown value %s…")` commented out at 534-538. The branch is the fall-through for *every* unresolved `ResolvedValueDeclaration`, so an unrelated field access is silently treated as `.length`. | **[smell]** either restore the throw or make the fallback explicit — the comment promises a detection that does not exist. |
| Debug marker printed **into generated Rust**, absorbed by a test | `RustVisitor.java:1503` (`printer.print(" /* check: UnaryExpr */")`) and `:1509` (same, minus the leading space) | `tests/IfElseTest.java:141` has to explain them: "the `/* check: UnaryExpr */` markers are generator artifacts". A `check:` marker has become part of the pinned output. | **[dead]** remove both; `IfElseTest` has one fewer artifact to explain. |

### Naming: three camel→snake helpers, two live, disagreeing

- `src/java2rust/Java2Rust.java:28 identifier(String)` — hand-rolled loop inserting `_` before each uppercase char, applied only when the first char is lowercase.
- `src/java2rust/Java2Rust.java:60 camelCaseToSnakeCase(String)` — the documented one (AGENTS.md).
- `src/java2rust/Java2Rust.java:43 pascalCaseToSnakeCase(String)` — dead (§1/D1).
- The live print path is `RustVisitor.java:1791 toSnakeIfNecessary` → `Java2Rust.escapeKeyword(Java2Rust.identifier(n))` (i.e. `identifier`, **not** `camelCaseToSnakeCase`) at 805, 851, 986, 1059.
**[dup]** Two live, subtly different snake_case implementations (plus `RustPackage.java:129/:148` calling `moduleName`). Pick one and keep the other as an alias, otherwise a name printed through `toSnakeIfNecessary` can differ from one printed through the registry path — which is exactly the class of mismatch the 23 stale pins encode.

### Unhandled constructs still emitted as raw Java syntax (extends §9 / §14)

`printer.print` of Java text at **six** sites: `.class` (:283), `<>` (:314), `?` (:829 and :1587), `synchronized (` (:1284), `void` (:1572). Two of these are confirmed live in test output — `tests/ModifierTest.java:83` prints `synchronized (self) { return 1; }` and `LiteralTest` prints `+20` (§14) — so `RustVisitor` violates AGENTS.md's own "emit `/* Java */ …` rather than abort" rule in more than one place.

### Stateful rendering fields without save/restore (impact: needs-check, mechanism: confirmed)

| Field | Set/reset sites | Note |
|---|---|---|
| `isMutating` (field `:38`) | `:134`/`:136`, `:634`/`:639`, `:797` (set from `method.params().isMutSelf()`), `:817` (reset to false) — read at `:868`, `:1548` | A nested `MethodCallExpr` resets to `false` at 817 while an enclosing context had set `true`; there is no push/pop of the prior value. |
| `isVarDeclStmt` (field `:37`) | `:574` false / `:576` true — read at `:1542` | Same shape. |
| `lastSwitchEntry` (field `:39`) | written only at `:1172` and `:1273`; read at `:1224` | `visit(SwitchExpr)` (≈`:1731-1737`) iterates entries (`p.accept(this, arg)`) without ever setting it, so a switch expression outside `printTailMatch` gets trailing-comma decisions from a stale value. |
| `tryBlock` stack | `push` at `:1320` only; `pop` at `:1308` (a different method); `peek` at `:839`; `isEmpty` at `:784`/`:839`/`:1308` | Push and pop are in different methods and the labels are built from `tryBlock.size()` (`:1318`/`:1319`), so nesting depth — not block scope — determines labels, and a `try` that never reaches the pop leaves the label in place. |
| `item` shadowing | public field `:35` `public @Nullable RustItem item;` vs local `RustItem item = transpiler.registry.item(id);` at `:912` (inside `printEnumConstant`) | A local shadows the field the same method consults nearby — silent trap for the next edit. |

### One inverted name, one stale spec comment inside the visitor

- `isEmbeddedInStmt` (`:1786-1788`) returns `!(parent instanceof ExpressionStmt) && !(parent instanceof ForStmt)` — true exactly when the node is **not** statement-level. The guard at `:1502-1503` (`printer.print(" += 1"); if (isEmbeddedInStmt(n)) …`) reads as the opposite of what runs. **[smell]** rename to `isEmbeddedExpression`.
- `:1116` — "// The final expression is either `Ok(EXPR)`, `EXPR`, or `EXPR.into()`". `visit(ReturnStmt)` prints `unimplemented!()` (`:1120`) or `return` (`:1140`); the `Ok(` printing only exists in the commented-out `idTracker` block at 1148-1153 (§1/D4), and `.into()` appears nowhere. **[stale]**
- Two array renderers, one comment implying one rule: `visit(ArrayType)` (`:1063-1072`) emits `[T; _]` per level under a `// D4` comment, while `getArrayDeclaration` (`:1912-1922`) emits `[T; <size expr>]` from caller-supplied `dims` — and it calls `reverse(dims)` **twice on the caller's list** (`:1915` and `:1921`), a side-effecting helper whose callers (`:80`, `:83`) keep using that same list. **[smell]** make it pure (`List.of(dims).reverse()`) and align the two renderers.

### Fourth `AGENTS.md` inaccuracy (adds to §18)

- `AGENTS.md` — "The only `RustVisitor` entry points are `describe(Expression)` and `describe(Statement, FunctionInfo)`". `grep -rn "new RustVisitor" src/` → **three live sites**: `JavaTranspiler.java:225`, `JavaTranspiler.java:233`, and **`MethodInfo.java:102`** (inline body rendering). The fourth hit, `Java2Rust.java:22`, is the commented-out block. **[stale]** name the third entry point — a reader auditing "what can call the visitor" would stop too early.

### From the delegated report, NOT merged (needs-check)

- `printer.deleteLast(1)` after `println()` (`:232-233` region) being platform-dependent because `RustPrinter.println()` writes `System.lineSeparator()` — plausible, not verified; relevant only on Windows checkouts.
- `printScope` (`:335-337` doc) vs `printTypeScope` (`:344-348` doc) overstating an invariant across the four other scope-print sites; and the `O(n²)` block rescan in `isLocalMutated` (`:677-689`) duplicating the `D-MUT` analysis — both are design critiques rather than defects, and the second one (`D-MUT` already computes mutation) is worth a follow-up look before proposing it.
- Two rows of that report cited line numbers that do not match this file (a `// D4` array comment "at 99-100" — the actual `// D4` array comment is at `:1066-1067`; a `//TODO` list whose positions I re-derived above). Treated as noise; the substance of each was re-verified at the corrected line.

## 20. Merged: the delegated IR/analysis pass

Same discipline as §19: every row was re-checked against the file, and the two ranked defects (B1, B3) were **run**.

### Bugs, ranked by how badly they mislead

| # | Defect | Where | Evidence | Action |
|---|---|---|---|---|
| B1 | **The documented `--maven` fallback cannot run.** `toRealPath()` throws on a missing path, so everything below it is dead. | `JavaTranspiler.java:71-72` | After the `.toRealPath()` on the `…-sources.jar` path, `:74 if (Files.exists(sources))`, `:78 println("Could not locate sources jar")`, `:80 …-jar).toRealPath()`, `:82 if (!Files.exists(jar)) throw`, `:85 Registered jar` + `JarTypeSolver` are all unreachable. **Ran it:** `--maven org.doesnotexist:absent-artifact:9.9.9` printed `=> org.doesnotexist:absent-artifact:9.9.9` then `java.nio.file.NoSuchFileException: ~/.m2/…/absent-artifact-9.9.9-sources.jar`. `AGENTS.md:22` promises the plain jar is registered when no sources jar exists. | **[bug]** test `Files.exists` *before* `toRealPath()`; the second call at `:80` has the same shape. |
| B2 | **Records silently lose their `impl … for …` blocks.** | `TypeInfo.java:227-228` → `RustRender.java:53` | `analyzeRecord` calls `analyzeImpls`, which fills `info.traitImpls` (field `:33`, written at `:170-172`), but grep shows the only consumer of `traitImpls` is `RustRender.java:53`, inside `renderClass`. `renderRecord` (`:242`+) reads only `globals`. Today exercised by `tests/RecordTest.java:40 public record P2(int a) implements Big {`. The comment at `:222` claims records cannot implement interfaces, contradicted by the next two lines, and `if (interfaces != null)` is always true since `getAllInterfaces()` is never null. | **[bug]** share one render tail (see the duplication row) and delete the comment. |
| B3 | **The CLI crashes instead of erroring when an option is omitted**, while going out of its way for `<output>`. | `Main.java:48` / `:57` | `File[] sources` (`:33`) and `String[] maven` (`:34`) have no `arity`/`defaultValue`, so they are null; `for (int i = 0; i < sources.length; i++)` NPEs. **Ran it:** `java -cp "target/classes:$(cat /tmp/j2r_cp.txt)" cli.Main transpile /tmp/j2r_out` → `java.lang.NullPointerException: Cannot read the array length because "sources" is null at cli.Main.transpile(Main.java:48)`, whereas `Main.java:41-45` produces a clean `Missing required parameter: <output>`. | **[bug]** `defaultValue = {}` or a null guard on both. |
| B4 | **The `tests` subcommand never compares the Rust it formats.** | `Main.java:116` / `:118` | `String expected = rustfmt(test.rust().text(), test);` is used only as a null sentinel in `if (expected == null || …)`; the formatted text is never diffed against the pin nor written back. The comment above it says it is "critical to ensure our tests expect valid Rust". | **[smell]** compare (or write) `expected` and report the delta — the rewrite-in-place workflow in `AGENTS.md` depends on this tool being a trustworthy oracle. |
| B5 | **The `tests` subcommand validates two different versions of the same snippet**, and can drop a pair without counting it. | `TestParser.java:83` / `:86` vs `:129` / `:131` | The local-variable path passes raw `getValue() + "\n"`; the direct-argument path uses `translateEscapes()`. So a snippet bound to a local reaches rustfmt with escapes unresolved. Separately, `:110-115` returns null for an unresolved variable and the caller `:100-102 if (java == null || rust == null) continue;` — an extraction failure never reaches the `N valid, M invalid` summary. | **[bug]** affects how much of §14s 6-invalid is real vs an extraction artifact. |
| B6 | A reflection-resolved import prints a crate-less `use`, indistinguishable from a real one. | `RustImport.java:25-33 toString(RustJar crate)` | When `this.crate == null` it returns `use %s;` under the comment "We-re-assuming-this-was-obtained-via-reflection", i.e. a top-level module named after the Java package, the same shape as a crate-relative path. The `@Override toString()` (`:36-38`) is unreachable — the only render site passes the crate (`RustPackage.java:287`) — and is byte-identical to that null branch. The parameter `crate` shadows the field `crate` (`:12`), which is why `:29` has to read `crate == this.crate`. | **[dup]** one method, one explicit marker. |
| B7 | The third visibility state is dead code, and modifier loss is silent. | `RustVisibility.java:6-19` | Only `INFERRED`("") and `PUB`("crate") exist; `pub(boolean)` (`:9-11`) returns only those, so `return "pub(in %s) ".formatted(in)` (`:19`) can never run and `PUB`s payload `"crate"` is never printed (`:16` maps PUB to `"pub "`). `StaticInfo.java:36` is the only modifier consulted, with `:39 //TODO: Pass other modifiers from FieldDeclaration` — `protected`, package-private, `transient`, `volatile` all collapse to "not pub". | **[stale]/[smell]** model the real states or delete the branch. |
| B8 | **Initializers emit raw Java bodies** — the escape-hatch problem of §9 at its worst, and a direct cause of §16s non-buildable corpus. | `InitInfo.java:23-25` | `InitInfo` overrides *only* `toString()` → `"init %s".formatted(java.getBody())`; there is no `prepare`/`thrown`/`render`, and `FunctionInfo`s three hooks are empty by design (`FunctionInfo.java:47-56`), so `FunctionInfo.analyze` runs three no-ops and the body never reaches `transpiler.describe`. **Corpus proof:** `generated/commons_lang3/src/org/apache/commons/lang3/class_utils.rs:35` prints `init {` then `NAME_PRIMITIVE_MAP.put(Boolean.TYPE.getName(), Boolean.TYPE);` (also `:47`, `:59`, `:67`; `locale_utils.rs:320`; `char_set.rs:20`). | Same family as `RustRender.java:230` (emits `/* Java */` in a *return-type* position) and `StaticInfo.java:43` (raw type kept only so `toString()` can print it pre-analysis) — see consolidation 4. |
| B9 | D-MUT cannot upgrade `self` along a value-receiver path: `RustSelf.OWNED` (`:13`) supplies itself as its own `mut`, and only `RustSelf.REF` is referenced outside the file (`MethodInfo.java:38`). | mechanism confirmed; **[needs-check]** whether any live path reaches it. | |
| B10 | `isJdk` matches `javax.*` (`TypeMapper.java:125-127`) but the print path (`:118 id.replace(".", "::")`) then yields a top-level crate named `javax`, not the `java` crate the doc at `:114-116` describes. | **[stale]** vs doc; **[needs-check]** intended crate layout. | |

### Dead surface (each grep-confirmed; deletions, not redesigns)

- `RustPackage`: `qualifiedName()` (`:123`) is the sole caller of `ancestors()` (`:74`), so a two-member dead chain; `parent()` (`:111`); `submodules()` (`:115`, callers use the field `subpackages`); `mod()` (`:146`, only `submodule()` is called — `JavaTranspiler.java:243`, `RustJar.java:56`); the commented-out `item(T item)` block (`:169-172`); `id()` (`:238`) and `path()` (`:243`) are identical bodies that both shadow the field `path` (`:23`); inside `toString()`, a local `StringJoiner items` (`:292`) shadows the field `items` (`:28`).
- `RustItem.name()` (`:79`) — 0 call sites, every use goes through the field.
- `RustJar`: `main` (`:27`, constructed `:37`) is **never populated** — every add targets `jar.lib` (`JavaTranspiler.java:119` / `:129` / `:136`) — so `main.analyze` (`:95`) and `if (!main.isEmpty()) main.generate(src)` (`:104-105`) are inert; that is also the entire reason `RustPackage.isEmpty()` exists (its only two callers are `RustJar.java:102` and `:104`). Plus `id` (`:17`, write-only) and `addScript` (`:77`, byte-identical to `addSourceCode` `:70`, and never called).
- `JavaTranspiler.addScript` (`:132-136`) — byte-identical to `addSourceCode` (`:124-129`), and it does not even call `RustJar.addScript`. `numberOfTasksToAnalyze()` (`:139-141 return crates.size()`) is one-line indirection whose consumer mislabels: `Main.java:74` "Processing %s Java files" and `:77` "Analyzing %s Java files" print **crate** counts; only `:99` "Generating %s crates" is honest.
- `RustUnit`: `jar` (`:17`, write-only), `isSuccessful()` / `hasProblems()` (`:51-56`) — every live `isSuccessful` call is on a `ParseResult` (`Main.java:105`, `:118`, `TestParser.java:61`).
- `RustCalls.callers` (`:11`) — written at `:31` from `:27 callees.forEach(this::addCaller)`, **never read** (contrast `callees`, read by `FunctionInfo.analyze`, and `selfCalls`, read by `JavaTranspiler.java:170`).
- `TypeInfo.ownTraitMethods` (`:31`) — written at `:159`, never read, while the doc at `:30` presents it as "the methods that form a class-s own trait"; the real carriers are the static method (`:132`) and the locals.
- `SourceZipTypeSolver` caching surface is vestigial: unused imports `Cache` (`:27`), `GuavaCache` (`:30`), `CacheBuilder` (`:33`); `CACHE_SIZE_UNSET` (`:46`) is fed at `:54` into the two-arg ctor (`:57`) whose `cacheSizeLimit` parameter is never read.
- `src/java2rust/Java2Rust.java` unused imports `ParserConfiguration`, `StaticJavaParser`, `BlockComment`, `LineComment` — leftovers of the deleted block at `:13-30`, which refines the line range given in §1/D3.

### Duplication that wants exactly one home

- `superclass()` is a **verbatim** duplicate: `TypeInfo.java:96-101` vs `DeclVisitor.java:132-136`. Ancestor-chain walking exists 3×: `DeclVisitor.java:109-116` (the D7 `chain`), `TypeInfo.java:83-93` (`supers`), `TypeInfo.java:110-124` (`extendedBy`) — and `extendedBy` is called from inside `analyzeTrait`, re-scanning `item.module.items()` and re-walking each chain per class, i.e. quadratic.
- `renderClass` (`:29`) vs `renderRecord` (`:242`): identical sequence (comment prefix → visibility + `struct ` + name + typarams → empty-short vs `{}` field loop → `StringJoiner impl` with the D-CONST `isConst`/`globals` split → `renderImpls` → trailing globals). The **only** divergence is B2.
- Four `RustPackage` item factories — `clazz` (`:157`), `record` (`:175`), `trait` (`:188`), `enumeration` (`:201`) — differ only in the resolved-declaration cast and whether visibility is inline (`:206`) or a parameter; plus `submodule` (`:128`) vs `mod` (`:146`). The five `RustItem` get-or-create methods (`:85`, `:97`, `:107`, `:117`, `:127`) are the same six lines each.
- Two independent line→offset implementations in one build: `DeclVisitor.java:193-200 offset(String, Position)` and `TestParser.java:159 offset(int[], Position)` + `lineOffsets` (`:169`). `JavaPreanalyzer.enumSemicolon` (`:174-200`) recovers a missing `;` by `source.charAt(i)` scanning from that offset — where `getTokenRange()` exists — and returns `false` silently when `source` is `""` (`RustUnit.java:42-44`) or null (`:175`).
- `.`→`::` path translation 3×: `RustImport.java:19`, `TypeMapper.java:118` / `:120`, `RustPackage.java:31-33` (one list joined twice, with `.` and `::`).
- Member-id keys are built three ways, in **two key formats inside one `NameRegistry`**: `DeclVisitor.java:427` (`items.peek().id() + "." + name`) vs `:423` (statics under `items.peek().path() + "::" + field.name`) vs `StaticInfo.java:44` (`declaringType().getId() + "." + name`) vs `InitInfo.java:15-18` (`getFullyQualifiedName().orElse(…)`).
- The naming pipeline `escapeKeyword(camelCaseToSnakeCase(x))` is copy-pasted at `MethodInfo.java:35`, `FieldInfo.java:19`, `RustParam.java:17`, with a fourth variant at `RustJar.java:33` (`camelCaseToSnakeCase(name).replace("-", "_")`). Combined with §19s three snake_case implementations, this is one function: a `Java2Rust.memberName`.
- `SourceZipTypeSolver.tryToSolveTypeInModule` (`:96-102`) ≡ `TranspilerTypeSolver.java:41-47`; the recursive walkers `SourceZipTypeSolver.accept` (`:123-127`) ≡ `TranspilerTypeSolver.visit` (`:61-66`).
- `MethodInfo.java:67-70` ≡ `ConstructorInfo.java:66-69` (`prepare`); `MethodInfo.java:72-77` ≡ `ConstructorInfo.java:57-62` (`thrown`); `ConstructorInfo.java:33-35 toString()` is a fifth variant of the concatenation `MethodInfo` performs in its render path; `FunctionInfo` has three members named `thrown` (`:23` field, `:53` hook, `:73` accessor).
- `RustParams` / `RustParam` repeat the memoise-in-`toString` shape (`:104-107` / `:27` + `:60-63`) and offer two lookups of one list — `java(String name)` (`:50`) vs `java(Parameter)` (`:58`) — with callers picking whichever they happen to have (`DeclVisitor.java:345` by name, `RustVisitor.java:866` by node). `RustParam.java:35-45` then does `type.startsWith("&") ? "&mut " + type.substring(1)`: string surgery on already-rendered type text, the same workaround family as `RustImport:19` / `TypeMapper:120`.
- Two path policies in the IR: `RustItem.implPath()` (`:76-80`: crate-qualified only when `pub`) vs `TypeMapper.typeName` (`:57-60`: always the bare simple name). This is the same item as NEXT.md bug #1 and §16s measurement that generated paths print Java package paths rather than crate names.

### Silent-catch inventory (each loses information; none is a diagnostic)

`DeclVisitor.java:300-302 catch (Throwable _) { return false; }` reports an unresolvable name as "not a field", which suppresses D-MUT propagation at that site; `:351-353 catch (UnsolvedSymbolException _)` whose body is only a TODO comment; three identical failure stubs (`:146-148`, `:218-220`, `:330-332`) that log a one-line message and then **drop the declaration with no placeholder in the output**; `:411-413 if (items.isEmpty()) { assert false; return; }` — assertions are off by default (no `<enableAssertions>` in the pom), so it is a silent bail. `TypeInfo.java:250 implProblems.add("%s".formatted(e.getMessage()))` loses the exception type that the sibling diagnostic prints, and `:211-217` / `:241-246` use the *same* message "In RustImpl analysis" for different scopes, so a class / record / impl failure is indistinguishable. `RustUnit.java:41-44 catch (IOException e) { src = ""; }` is what makes `JavaPreanalyzer.enumSemicolon` return `false` with no diagnostic. `JavaTranspiler.java:104-107 addJar` is a `//TODO: ensure preliminary visits are made?` plus `crates.add(jar)`. Also `JavaTranspiler.java:95-96` prints one stdout line per entry of a sources jar (thousands for javaparser-core) before the aggregate counts at `:97` / `:98` — that is the noise AGENTS.md tells readers to expect.

### Stale comments this pass adds to §2 / §18

`TypeInfo.java:222` (the records-cannot-implement claim, i.e. the excuse for B2); `RustRender.java:246` "parity with the old RustRecord rendering" — no `RustRecord` in `src/`, the name survives only in §4s orphan `generated/…/rust_record.rs`; `RustJar.java:84-86` a TODO describing work the pipeline already performs (`RustUnit.java:36-46 preanalyze` runs DeclVisitor; `JavaTranspiler.java:143` / `:150` / `:182` are the three phases); `RustPackage.java:205 //TODO: Ensure trait name is PascalCase` sitting inside `enumeration(…)` — the §7 copy-paste TODO with the wrong artifact named; `RustPackage.java:73-74` and `:84-85` carry identical docs for `ancestors()` / `ancestorsWithoutTop()`, so the actual difference is undocumented, while `:145` documents the dead `mod()`; fork boilerplate javadoc `Import.java:3-5 @author aschoerk` and `SourceZipTypeSolver.java:36-42 @author Christophe Bronner` with no description; `RustJar.java:23` / `:26` say "if applicable" on two `@NonNull` eagerly-constructed fields.

### Not merged from that pass (unverified or overreach)

- It reported `TypeMapper.java:28 return "/* Java */ %s".formatted(type)` as unreachable. **Wrong** — the `try` returns only when `resolve()` is non-null (`:20-23`), so the trailing return is the defensive null path. Excluded.
- An ordering hazard worth a follow-up, not asserted here: `Main.java:43 StaticJavaParser.setConfiguration(config)` then `:46 config.setSymbolResolver(transpiler.solver)`, while `JavaTranspiler.java:201-203` attaches the resolver *before* `setConfiguration`. `RustUnit.java:26` and `RustJar.java:41` read the config back through `StaticJavaParser.getParserConfiguration()`, so if `setConfiguration` copies rather than stores by reference, one path loses the resolver. Needs a javaparser semantics check.
- `RustPackage.java:107 delete()` unguarded `module` deref (single caller `JavaTranspiler.java:246`); `RustItem.java:30` allocating a `TypeInfo` for packages and anonymous items; `RustParams.java:47-49 self.mut()` reachability. Left as needs-check.

### The four consolidations that would remove the most lines

1. One import model: `Import.java` (dead, §1/D2) + `RustImport` + `RustPackage.use` (`:219`, which never consults `isStatic()` or the wildcard — the exact data `Import` was written to model) + the three `.`→`::` sites.
2. One factory and one renderer each: `RustPackage` ×4, `RustItem` ×5 get-or-create, `renderClass` + `renderRecord` (B2 lives in that divergence).
3. One cached superclass-chain helper replacing `superclass` ×2, `supers`, `extendedBy`, and the D7 chain.
4. One "unanalyzed value" policy emitting the standard `/* Java */ …` form — replacing `InitInfo.toString()` raw bodies (B8), `RustRender:230`, `StaticInfo:43`, and the `+20` / `synchronized` prints behind §14s 6 invalid snippets.
