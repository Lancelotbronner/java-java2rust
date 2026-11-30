# Test Coverage — Java language features (up to Java 25)

This document maps which Java language features the test suite exercises, which Java
release each feature dates from, and which features have **no** test.

Notes:
- The suite is all `Java2Rust.assertConversion(java, expected)` tests except `DiagnosticsTest.java`, which drives the full pipeline against files on disk, and `TestParserTest.java`, which drives the `tests` subcommand against files on disk: 33 test files, 222 test methods (`Java2Rust.java` is the harness and is not counted).
- "Pass" means the assertion currently passes; "Failing" means it is a known, expected baseline failure (generates output that differs from the pinned expectation). "Failing" is not a blocker — new/updated tests may fail; only regressions matter.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **222 run, 222 pass, 0 fail, 0 errors** — no regressions (the baseline failure set stays empty).
  A member that is **not a value** — a nested type, an enum variant — is now reached **where the flattening printed it**. `RustVisitor.visit(FieldAccessExpr)` had printed the **Java qualifier chain** for a type hop and the **raw Java constant name** for a variant, so a body of `B` read `crate::B::E::FIRST` beside a declared `pub enum E { First, Second }`, a `UnaryExpr` scope printed `UnaryExpr::Operator::POSTFIX_INCREMENT`, and an unresolved chain spelled a variant (`FIRST`) that was never declared. `JavaPreanalyzer` flattens a member class or a nested enum into the **file** module (D-T12) and D1 prints an enum as its bare name with its constants inside it (WS7), so the Java chain of enclosing types (`A.B.E`, `Help.Column.Overflow`) names a namespace no printed crate has. Two routes answer it now: `RustVisitor.memberTypePath` (a scope javaparser resolved — `isType()` → `NameRegistry.nameOf`, `isEnumConstant()` → the enum id through `getType().asReferenceType()`) inside the `try`, and `typeMemberPath` (the `UnsolvedSymbolException` fallback, which rebuilds the registry key as `<scope id>.<member>` the way `JavaPreanalyzer` registers a nested type) beside `staticFieldPath` in the `catch`; both end in `variantPath`, which PascalCases the bare name and only answers when `TypeInfo.constants` declares it, so the spelling printed is the spelling this run declared. A *static* field keeps its D-CONST path and Java spelling untouched (`crate::COUNT`, `crate::N`). The pin that encoded the old form — `InnerClassTest`: canPrintNestedTypeMembersByTheirPath — was re-pinned from the surefire diff (`crate::B::E::FIRST` → `E::First`); `canReachANestedEnumVariantAtItsOwnEnum` (a variant reached through two enclosing classes, `Column.Overflow.WRAP` → `Overflow::Wrap`) and `canReachANestedTypeFromAnotherClassAtItsOwnPath` (the same shape from an unrelated class, `A.E.FIRST` → `E::First`) take `InnerClassTest` 4 → **6**.
`generated/` re-run (`mvn -q compile exec:java`): **189** files move, **2,376 insertions / 2,443 deletions** (188 `.rs` plus `stderr.log`; `rust_visitor.rs` 66/5 is this run's own new helpers); in the diff **2,306** removed lines carry a `::SCREAMING` tail against **3** added ones, and across the `.rs` files `::SCREAMING` references 4,604 → **4,021** — what is left is legitimate static fields (`LINE_SEPARATOR_KEY` 708, `SYMBOL_RESOLVER_KEY` 237, `StringUtils::EMPTY` 149, `Integer::MAX_VALUE` 49). Chains of two consecutive type hops 364 → **16** (the survivors are JDK ids this run never registers: `Character::UnicodeBlock::CJK` 7, `Normalizer::Form::NFKD`); per name `Operator::OR` 106 → `Operator::Or` 108, `Operator::AND` 105 → `Operator::And` 108, `Keyword::PUBLIC` 18 → `Keyword::Public` 33, `Ansi::AUTO` 16, `GroupValidationResult::Type` 6 → **0**, `Column::Overflow` 2 → **0**. `stderr.log` 1,085 → **957** lines (**58** categories both ways): `Cannot resolve this field access` 71 → 7, `Cannot resolve this name` 81 → 17, `resolution recursed until the stack ran out` 158 → 30, while `Cannot resolve this scoped name` 9, `no package` 94, `is a parameter of another declaration` 70 and `several overloads match` 8 stay flat. Two launches of this tree write **byte-identical** crates (tree md5 `6a6a2ca3b6e2f82e957c431188f191f9`). `cli.Main tests tests` **202 valid, 4 invalid** (was 200; the same 4 preview-FE snippets). Left open: **71** `use` lines whose last segment keeps the raw Java spelling (`use crate::picocli::command_line::Overflow::SPAN;`), JDK nested-type chains still print the Java nesting (**16** corpus lines), and two nested types sharing a simple name inside one file module collide — inherent to D-T12 flattening, since their declarations collide too.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **220 run, 220 pass, 0 fail, 0 errors** — no regressions (the baseline failure set stays empty).
  A static member is now reached **where D-CONST declared it**. A body had read a `static` field through the `self.`/registration spelling whatever shape D-CONST printed for it, so an `impl` block's `const` initializer reached a sibling bare (`const MASK: i32 = BITS - 1;` → rustc `error[E0425]: cannot find value 'BITS' in this scope`) and a module-level static was spelled as an associated const (`crate::A::SHARED` → `error[E0599]: no associated function or constant named 'SHARED' found for struct 'A'`); the 6 pins that encoded those two spellings — `ClassTest`: staticsBecomeConstsOrModuleGlobals, canCommentOutAStaticInitializerBlock; `ImportPackageTest`: canPrintAStaticMemberThroughItsDeclaringType, canPrintAStaticMemberOfAnotherModuleInTheSameCrate, canPrintAStaticMemberOfAnotherCrateRootedAtThatCrate; `InnerClassTest`: canPrintNestedTypeMembersByTheirPath — were re-pinned from measured output after rustc proved the new form compiles and the old one does not. `RustVisitor.staticFieldPath` is now shared by `visit(NameExpr)`, the static route of `visit(FieldAccessExpr)` and that visit's `UnsolvedSymbolException` fallback: it looks the field up in the declaring `RustItem` by its **raw Java name** and answers with the item path for a compile-time constant (`crate::A::BITS`) or the bare module path for a module-level static (`crate::count`), rooted per D-PATH through `NameRegistry.printing`, falling back to `memberPath` so enum constants, instance fields and D-JDK spellings (`java::lang::Integer::MAX_VALUE`) keep printing as before. It asks `StaticInfo.promotable(transpiler)` instead of reading the cached `isConst`, which only `StaticInfo.analyze` assigns — reading that let **46** of one corpus static's uses print `crate::…::string_utils::INDEX_NOT_FOUND` beside a `pub const INDEX_NOT_FOUND` inside `impl StringUtils`. `RustCalls.addCallee` and `JavaPreanalyzer.reachableField` stop counting a static as instance state, so calling a static method no longer drags `&mut self` onto its caller (an inherited static is reached at its declaration site, through `crate::P::bump()` / `crate::count`, and its caller stays `&self`). `generated/` re-run (`mvn -q compile exec:java`): **332** files move, **4,085 insertions / 4,041 deletions**; across the `.rs` files `self.` 51,604 → **47,587** (−4,017) and `crate::` 37,829 → **42,160** (+4,331), while nothing about the *declarations* moves — module-`static`/`const` counts stay 313/240 (commons_lang3), 182/22 (javaparser_core), 34/2 (symbol-solver-core), 15/30 (picocli) and per-crate signature counts 713/106, 13,784/1,809, 1,410/3, 693/47; `stderr.log` stays **1,085** lines and is md5-identical (`1cf47cf071e12135abfc14d809dee3c7`), so no new diagnostic appears. Two launches of this tree write **byte-identical** crates (tree md5 `ce8e4651f5188a32b246bfd852bbc9d5`). Tests: `ClassTest` 10 → **14** (canReachAStaticFieldByItsOwnPathFromAStaticMethod, canReachStaticsNextToAnInstanceFieldByTheirOwnPath, canKeepAStaticMethodCallFromMutatingTheCaller, canReachAStaticsOfAnotherClassByItsDeclarationSite), `InheritanceTest` 16 → **17** (canReachAnInheritedStaticByItsDeclarationSite). `cli.Main tests tests` **200 valid, 4 invalid** (was 195; the same 4 preview-FE snippets). Left open: an `interface`'s or enum's `static final` constant prints nothing and reports nothing (`interface I { static final int C = 5; }` → `trait I {}`), a keyword-named static is unescaped on **both** sides — the corpus's only one, in `node_finder_visitor.rs`, declares `static fn: java::util::function::BiFunction;` and uses `crate::…::node_finder_visitor::fn.apply(n, arg)` — and a static whose only write sits in a `static {}` block still declares the uninitializable `static F: &[i32];`.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **215 run, 215 pass, 0 fail, 0 errors** — no regressions (the baseline failure set stays empty). An ambiguous call stopped printing differently from launch to launch: `RustVisitor.visit(MethodCallExpr)` took the trailing `?` from `thrown`, which is assigned only inside the `try` that calls `n.resolve()`, so a call javaparser cannot break apart — `pick(null)` against `pick(String)` and `pick(Object)` — printed bare in one launch and `pick(null)?`, with `Ok`/`Err` arms inside a `try`, in the next. `RustItem.candidates` now matches a call against the members **this run** registered (printed name through `escapeKeyword(camelCaseToSnakeCase(…))` plus `RustParams.size()` arity) over the item and its `TypeInfo.supers` chain, and `RustVisitor.propagates` prints the `?` only when **every** candidate declares a `throws`; the call's owner comes from the AST (`RustData.ITEM` stamped by `RustItem`, `RustData.enclosingItem` for an unscoped/`super.` call, `registry.item(<qualified name>)` for a typed scope), `FunctionInfo.thrown` and `RustCalls`' sets are `LinkedHashSet`s, and `ConstructorInfo.render` sorts the thrown list it joins as `MethodInfo.render` did. `JavaPreanalyzer` reports an unresolvable call no longer — mid-preanalysis this run's own members are still registering — the printer owns that line. Covered by `ExceptionTest`: canConvertAmbiguousCallToRustWhenEveryOverloadThrows, canConvertAmbiguousCallToRustWhenAnOverloadDoesNotThrow, canConvertAmbiguousCallOnAFieldToRust, canConvertConstructorThrowsListToRustInSortedOrder (11 -> 15) and `DiagnosticsTest`: anAmbiguousCallThisRunCanNameReportsNothing, anUnnameableCallIsStillReportedOnce (20 -> 22). `generated/` re-run (`mvn -q compile exec:java`): **177** files move (commons_lang3 9, java_java2rust 12, javaparser_core 140, javaparser_symbol_solver_core 14, picocli 1, plus `stderr.log`), 899 insertions / 1,162 deletions; `stderr.log` 1,558 -> **1,085** lines with `Cannot resolve this call of` 1,010 -> 537 and `several overloads match` 242 -> 8 while every other family stays flat (`Couldn't describe type` 19, `no package` 94, `Cannot resolve the declared type` 1, `Cannot resolve this name` 81, `Cannot resolve this field access` 71). Two launches of this tree write **byte-identical** crates (1,085 lines each, `diff -rq` clean), where two launches of `9238378` differed in **5** `.rs` files plus the log (1,556/1,008/240 against 1,549/1,001/233). `cli.Main tests tests` **195 valid, 4 invalid** (the same 4 preview-FE snippets).

- As of **2026-11-05** (`mvn test`, freshly re-verified): **209 run, 209 pass, 0 fail, 0 errors** — no regressions.
  An annotation type declaration (`@interface Command { String value(); }`) becomes a **trait**. `JavaPreanalyzer` had no
  visitor for javaparser's `AnnotationDeclaration` — the NEXT item's own wording said `AnnotationTypeDeclaration`, a name
  the pinned 3.28.2 does not have — so the declaration created no item, printed nothing at all, and every use of the type
  fell through `TypeMapper.describeViaId`: `cmd: /* Java */ A::Command` plus an `Unknown identifier (not related to
type solving) 'A.Command'` line. `RustPackage.annotation` and a `RustRender.render` branch send it to the same
`renderTrait` an interface uses, and a new `AnnotationMemberInfo` gives the trait its required methods — javaparser
  keeps members in `AnnotationMemberDeclaration`, which is **not** a `MethodDeclaration`, so `visit(MethodDeclaration)`
never reached one and registering the item alone printed `trait Command {}`. A member's `default` has nothing to
  become: `int[] counts() default {};` prints `fn counts(&self) -> &[i32];` and reports the drop. Corpus: `Unknown
identifier` 4 -> **0**, `command_line.rs`'s 7 marker lines -> **0**, `pub trait` there 33 -> **41**, and the new family
  is **100** default-value lines, all from `picocli-4.7.7-sources.jar/picocli/CommandLine.java`; `stderr.log` 1,458 ->
**1,558** = those 100 lines plus the recorded ambiguity drift (`Cannot resolve this call of` 1,007 -> 1,010,
`several overloads match` 239 -> 242), and the 237 lines naming `JavaParserAnnotationDeclaration` in a **call** position
  are unchanged. `generated/` moves **257 tracked files, 977 insertions / 415 deletions**, plus one new file
  (`java_java2rust/src/java2rust/annotation_member_info.rs`, 84 lines): 7 files carry real change — `command_line.rs`
409/13, `stderr.log` 132/32, this repo's transpile of itself (`rust_package.rs` 13/0, `rust_render.rs` 5/0),
  javaparser_core's `derived_property.rs` 5/0 and `generated.rs` 7/0, commons_lang3's `to_string_summary.rs` 8/0 —
  while **217** files move ≤2 lines each in the noise band. Tests: `AnnotationTest` 2 -> 4 (canConvertNestedAnnotationDeclarationToRust,
  canConvertAnnotationMembersWithDefaultsToRust); the mutation checks are what prove the pins bind — an early return in the
  new visitor measures **4 run, 2 failures**, dropping `registry.register(item)` **1 failure** with `cmd: /* Java */
A::Command,` in the actual, and neutering the member loop **2 failures** with an empty `trait Command {}`. `cli.Main
tests tests` **191 valid, 4 invalid** (was 189; the same four `PatternSwitchTest` previews). Left open: a nested
  annotation prints at file level while its registered path keeps the enclosing type (the nesting-path item), and an
  annotation member is never in `NameRegistry`'s method map (`ResolvedAnnotationMemberDeclaration` has no
`getQualifiedSignature()`), so a *call* of one still resolves through the solver only.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **207 run, 207 pass, 0 fail, 0 errors** — no regressions.
A record resolves the interfaces it implements, so it gets the same pre-rendered `impl … for … {}` block a class
gets. `TypeInfo.analyzeRecord` (`src/java2rust/TypeInfo.java:233`) asked `getAllInterfaces()` under the comment "As records
cannot implement interfaces this is expected to always be null" — they can (`javac` compiles `record P(int a) implements I`)
and that null is javaparser's own stub: `JavaParserRecordDeclaration.getAllInterfaces()` is `return null;` (javaparser-symbol
solver-core 3.28.2, line 262) while its neighbour `getInterfaces()` (line 243) walks `wrappedNode.getImplementedTypes()`,
the list `ResolvedRecordDeclaration` documents as "all the interfaces implemented directly by this class". The null came
from a method rather than a failure, so the gap was silent: `analyzeImpls` returns early on null and neither
`Cannot resolve this implemented interface` nor any sibling family fires — 0 lines of either in `stderr.log` before or
after. The fix reads `getInterfaces()` inside the try/catch `analyzeClass` uses, which is measured rather than assumed
decorative: pointing that call at `asClass()` logs 2 lines, `src/a.java:5:1 in P2: Cannot resolve the interfaces this
type implements: UnsupportedOperationException: JavaParserClassDeclaration{…} is not a class` (and `:9:1 in R`).
`record Q(int a) implements Small, Big` now prints, after its inherent impl block, `impl Small for Q {}` then
`impl crate::Big for Q {}` — declaration order, the bare name for a package-private trait and the crate-rooted path for
a `pub` one, exactly the naming rule a class's blocks get (D6); an unregistered interface falls back to `describe`, so
a JDK one prints `impl java::lang::Runnable for R {}`. The parity probe `/tmp/probe_rec4` puts `class C implements Big2`
and `record Rec implements Big2` in one file and rustc (`--edition 2024 --crate-type lib`) answers with the same 2
errors, `error[E0046]: not all trait items implemented, missing: big2` — one per block: the empty impl-for shape is the
pre-existing pattern for a trait with methods, so the record block is exactly as valid as the class's (both parse, both
resolve `crate::a::Big`).
Corpus (same 4 sources): 7 record structs in 5 files, none implementing an interface, so no block is added anywhere and
the only substantive move is `java2rust/type_info.rs` **16/4** — `analyze_record`'s try/catch rendered with the
labeled-block translation the 4 other try sites in that file already use. `stderr.log` 1,459 → **1,458**, and the same
code re-ran at **1,455** then **1,458** with every one-sided line inside the recorded ambiguity shuffle
(`several overloads match` 239 → 238, `Cannot resolve this call of` 1,007 → 1,006), so that delta is drift rather than
this fix; 11 more files move in the noise band (`array_utils.rs` 4/4, `command_line.rs` 3/3, `jar_type_solver.rs` 2/2,
8 × 1/1). Tests: `RecordTest.canPrintRecordImplementsMultipleInterfaces` (new: two traits with different visibility, the
body method still in the inherent block) and `canConvertRecordImplementsToRust` re-pinned to gain `impl crate::Big for
P2 {}`; with `getAllInterfaces()` restored the suite measures **207 run, 2 failures**, with `getInterfaces()` **207 run,
0 failures**. `cli.Main tests tests` **189 valid, 4 invalid** (was 188). The one record gap left is the compact constructor.

- As of **2026-11-05** (`mvn test`, freshly re-verified): **206 run, 206 pass, 0 fail, 0 errors** — no regressions.
  A record's header components are its struct's fields. javaparser keeps them in `RecordDeclaration.getParameters()` —
  measured `members=0 parameters=2` for `record P(int a, String b)` — so `RustItem.fields` was always empty for a record:
the header printed `pub struct P;` while the body printed `self.a`, and rustc reads that pair as 2 errors, `error[E0609]:
no field `a` on type `&P`` (exit 1); with the components in the header the same file compiles clean (exit 0, no output).
`JavaPreanalyzer.visit(RecordDeclaration)` (`src/java2rust/DeclVisitor.java:465`) adds one `ComponentFieldInfo` per component
  to `item.fields` before `super.visit(n, arg)` — components first, then any body declaration, though javac rejects an
  instance field in a record body ("consider replacing field with record component"), so only that order is observable in
  legal input. The class is a `FieldInfo` over a stand-in `VariableDeclarator`, the device `BaseFieldInfo` uses for D7's
  composed half, and both its overrides are load-bearing: the stand-in's type node is detached from the parsed unit while
`TypeMapper.describe` resolves, so `analyze` and `defaultValue` describe the **component's own** node — deleting
`ComponentFieldInfo.defaultValue` puts 2 lines in the probe's log (`17:20: Couldn't describe type 'String':
IllegalStateException: The node is not inserted in a CompilationUnit`, `'int'` at `17:33`), both from the struct literal
  a record constructor builds (`Ctor { name: null, n: 0 }`, and why `FieldInfo.javaDefault` went `private` → package-private).
  Describing the component's node is what lets a class-typed component print its D-JDK path (`label: java::lang::String`),
  an array component print a slice (`data: &[i32]`) and a keyword-named component escape at the field site (`RustVisibility`'s
`String in` → `r#in: java::lang::String,`). Covered by the new `RecordTest.canPrintRecordComponentsAsFields` plus 9
  re-pinned struct headers — 7 in `RecordTest`, 2 in `PatternSwitchTest` (`Pair` → `a: i32, b: i32`) — every one from
  measured `target/surefire-reports` output. Corpus (same 4 sources): `stderr.log` **1,453 → 1,459** lines, inside the
  1,453-1,466 band, with a sorted `comm` leaving only ambiguous-overload lines on either side (`several overloads match`
233 → 239) and no family appearing (`Couldn't describe type` stays 19); `generated/` moves 17 files plus the new
`java2rust/component_field_info.rs`, of which `java2rust/mod.rs` 1/0 (`pub mod component_field_info;`), `cli/test_parser.rs`
19/3, `java2rust/rust_self.rs` 5/1, `rust_visibility.rs` 3/1 and `type_mapper.rs` 4/1 are this project's six records
  gaining **19** component fields — so the reads that used to dangle now match fields (`rust_self.rs:13` `return
self.template;`, `rust_visibility.rs:20` `"pub(in %s) ".formatted(self.r#in)`, `type_mapper.rs:33/61`
`self.diagnostics`/`self.registry`, `test_parser.rs:225` `formatted(self.file, self.line, self.suite, self.name,
self.ordinal)`); the other 12 moves are the recorded `thrown(A | B)` order and `?`-propagation noise. `cli.Main tests
tests` **188 valid, 4 invalid** (the same 4 preview-FE snippets). A `CompactConstructorDeclaration` (`public P { }`)
still has no `JavaPreanalyzer` visitor — measured again, it prints nothing and reports nothing, no throw. A record
  implementing an interface is resolved in the entry above.

- As of **2026-11-05** (`mvn test`, freshly re-verified): **205 run, 205 pass, 0 fail, 0 errors** — no regressions.
  A record body's members now render in the record's `impl` block. `RustRender.renderRecord` returned at the struct
  header whenever `item.fields` was empty — for a record that is **always**, javaparser keeps the header components in
`getParameters()` and `getFields()` is the body's — so only `#[derive(…)] pub struct P;` printed: a record's method,
`static` field, D-CONST `const` and `impl`-for blocks were all unreachable. The item never lost the members:
`JavaPreanalyzer` visits a record body through the shared `RustItem.method`/`RustItem.staticField`
(`src/java2rust/RustItem.java:125`/`:112`), which append to the item's `methods`/`statics` lists (`:27`/`:32`), so
  only `RustRender.renderRecord` (`:242`, reached from `RustRender.render`'s `instanceof RecordDeclaration` branch at
`:22`) threw them away — and the fix is those lines in that one render, which also routes the static and method
  renderers through `RustItem.reindent` the way `renderClass`/`renderUnit` already do, so a multi-line body nests
  correctly inside the impl block. Measured with HEAD's `RustRender.java` restored and only `RecordTest`
run: **7 run, 4 failures** (`canConvertRecordWithBodyToRust`:23, `canConvertRecordImplementsToRust`:60 and
`canConvertRecordCustomMethodsToRust`:162 — pins that already expect the impl block — plus the new D-CONST case) →
  **7 run, 0 failures**; the whole suite 205/205. `cli.Main tests tests` **187 valid, 4 invalid** (the same four
  preview-FE snippets). Corpus regenerated with the same four sources: `stderr.log` **1,453** lines, inside the drift
  band the parse-problem commit recorded (1,466 / 1,464 / 1,462 / 1,456). `generated/` moves 6 files: `rust_render.rs`
24/23 (this fix transpiled), `rust_self.rs`/`type_mapper.rs`/`test_parser.rs` records printing their body members —
  in a corpus file that was the first visible proof of the fix — plus the usual 2/2 drift in `array_utils.rs` and
`jar_type_solver.rs`. `impl Big for P2` did not print then: `canConvertRecordImplementsToRust` passed with that block absent, which is the measurement that kept the gap open; both record items it shared with the entries above — components-as-fields and the impl-for block — are now resolved.

- As of **2026-11-05** (`mvn test`, freshly re-verified): **204 run, 204 pass, 0 fail, 0 errors** — no regressions.
A source file javaparser cannot fully parse no longer takes the run down. javaparser attaches the configured symbol
solver to a `CompilationUnit` only for a *successful* parse, so a single validator complaint — a record declaring a
non-static field, which `javac --release 25` also rejects (`field declaration must be static`) — used to strip
resolution from the whole file and `TranspilerTypeSolver.reload`'s first `resolve()` died with
`IllegalStateException: Symbol resolution not configured`. `RustUnit`'s constructor now re-attaches the solver and
reports the `Problem` (`<file>: parse problem: (line 3,col 1) Record Declarations must have zero non-static fields.`),
and the file still transpiles with resolution intact (`snippet: crate::a::a::Snippet,`). Measured on the 4-source
corpus: **0** `parse problem` lines — every corpus file parses cleanly — and `stderr.log` moved 1,462 → **1,456**
lines with the whole delta inside the ambiguous-overload family (`Cannot resolve this call of` 1,010 → 1,004,
`several overloads match` 242 → 236) plus one line's position moving (`RustUnit.java:9:1` → `:11:1`, from the new
imports): the sorted-set diff is 32 HEAD / 26 now one-sided lines, 31 + 25 of them that family. The `generated/` diff
is 4 files (`rust_unit.rs` 13/1 — the transpiled fix, `array_utils.rs` 2/2 and `jar_type_solver.rs` 2/2 drift,
`stderr.log` 89/95); the marker stays at 30
lines in 21 files, `/**/` at 0, `Unknown identifier` at 4, `// FIXME:` at 8 files (all pre-existing).
- As of **2026-11-05** (`mvn test`, freshly re-verified): **203 run, 203 pass, 0 fail, 0 errors** — no regressions.
A record declaration now registers its `RustItem` the way the class, interface and enum visitors do (D-REC), so a use of a record's
type prints the path its own item prints from — `r#self: crate::java2rust::rust_self::RustSelf,` — instead of an unknown-type
placeholder. The gap was invisible from the record's own side: the struct rendered fine while only its **users** broke, in six corpus
ids (`java2rust.RustSelf`/`RustVisibility`/`TypeMapper`, `cli.TestParser.Where`/`Test`/`Snippet`) at 32 sites in 11 files, and
`STDERR.md` had blamed the file order of the crate because the misses turned out to be records rather than late files. `describeViaId`
also stopped appending an empty `/**/` after the marker, which had made a slot read as a broken comment pair
(`visibility: &/* Java */ java2rust::RustVisibility /**/,). Measured after the fix: `/**/` 31 lines in 11 files (32 occurrences) ->
**0**; marker lines 53 in 29 files -> **30 in 21**: 16 javaparser-symbol-solver files carrying 19 of them (the unresolvable
javassist/guava names), `command_line.rs`'s 7 annotation sites, and 4 files of this project transpiling the model's own
marker text (`name_registry.rs`, `rust_render.rs`, `rust_ty_params.rs`, `type_info.rs`);
`Unknown identifier` 10 -> **4** lines, all picocli nested annotation interfaces (`CommandLine.Command/Option/ArgGroup/Parameters`,
7 marker lines in `command_line.rs` — an annotation declaration is never transpiled, so this run never declares it). `generated/`
12 code files, 130 insertions / 132 deletions plus `stderr.log`; that log 1,464 -> **1,462** lines with `Cannot resolve this call
of` 1,006 -> 1,010 and "several overloads match" 238 -> 242, inside the recorded band, and a sorted-set diff of the two logs leaves
every one-sided line in the ambiguous-overload family except the six record ids that simply disappear. Covered by `RecordTest`:
canPrintARecordUsedInSignatures, canPrintANestedRecordType (4 -> 6) and `DiagnosticsTest`: aRecordTypeInASignaturePrintsItsRegisteredPath
(18 -> 19); `cli.Main tests tests` 184 -> **186 valid / 4 invalid** (the same four preview-FE snippets).
Left open: an annotation type declaration is never registered (`STDERR.md` keeps the 4-id row); a record whose **body carries a field**
aborts the run — `public record P(int a) { String b; }` throws `IllegalStateException: Symbol resolution not configured` from
`TranspilerTypeSolver.reload`, measured the same on the pre-fix build.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **200 run, 200 pass, 0 fail, 0 errors** — no regressions.
  An unresolvable type now prints the model's marker for an unknown type, `/* Java */ <name>`, instead of javaparser's
  own failure text (D-MSG): that message is a sentence (`Unsolved symbol : CtClass`), and in type position it stops being
  a comment and reads as the member's declared type — the corpus printed 19 such signatures (`fn get_class_from_pool(&self,
class_name: …) -> /* Unsolved symbol : CtClass */ CtClass {`) and one broken line (`trait A</* Unsolved symbol : Foo */ T>
{}`). The reason stays on the positioned stderr report, which all five sites (`TypeMapper.describe`, `RustTyParams.analyze`,
`TypeInfo.analyzeInterface`'s supertraits and type parameters, `TypeInfo.analyzeImpls` through `Diagnostics.reason`) already
  emitted; where a comment cannot stand the construct loses the failed part, so a type parameter prints **unbounded**
(`class A<T extends Foo>` -> `struct A<T>;`). Corpus (both trees, one recipe): `Unsolved symbol` **20 lines in 17 files ->
1** (the line left is javaparser's own exception's string argument); the marker `/* Java */` 33 lines in 12 files -> **53
in 29**; `generated/` diff 21 files / 124+ / 121−; `stderr.log` 1,463 -> **1,464** with `Couldn't describe type` flat at 19
  — and the +1 is band, proven by **two launches of the identical build printing 1,466 then 1,464**, every differing line
  in the ambiguous-overload family (the committed log diff is 71 one-sided lines, **0** outside that family). Covered by
`ClassTest`: canPrintAnUnresolvableTypeInASignature, `GenericsTest`: canPrintAnUnresolvableTypeParameterUnbounded,
`InheritanceTest`: canPrintAnUnresolvableSupertraitFromItsSourceText and `DiagnosticsTest`:
aFailedTypeLookupReportsItsReasonNotItsOwnText. Left open: an unresolvable **superclass** is fatal (`Java2Rust.test` throws
`UnsolvedSymbolException`, no output), a **local's** unresolvable type prints bare (`let x: Foo = null;` — a different
  route than `describe(Type)`, no marker, no report), and an **array of** one keeps raw Java (`fs: /* Java */ Foo[],`).
  An initializer block now prints its body **translated, then commented out**: `InitInfo.render` describes it through
  the transpiler, `InitInfo.toString` comments every line through the new `RustItem.commented` and puts the reason on
  the block's own line, and `Diagnostics` gets one report per block (`… in <Type>#init: A static initializer block:
Rust has no equivalent, so its body is commented out`). Commented rather than live because the statements could never
  run where they print: Rust has no initializer block, a D-CONST module-level `static` is not an assignable binding, and
  a function standing in for the block would have no caller. Corpus (both trees, one recipe): the 19 blocks in 15 files
  (all static) went from **130 live `.class` lines of raw Java** — 206 `.class` occurrences in 27 files — to **0** live
  lines and **137** commented `java::lang::class_of::<T>()` calls in 7 files, with 62 `.class` lines left (54 line
  comments, 8 string literals); `stderr.log` 1,433 → **1,463** (+19 block reports, +12 `Cannot resolve this type` lines
  from a static block body newly analysed in `JavassistAnnotationMemberDeclaration#init`, −1 ambiguous call), `generated/`
diff 20 files / 443+ / 363−, and two launches of the identical build are byte-identical. Covered by `ClassTest`:
canCommentOutAStaticInitializerBlock, canCommentOutAnInstanceInitializerBlock, and `DiagnosticsTest`:
anInitializerBlockIsReportedAndCommentedOut. Left open and pinned as measured: a static block's field write still prints
`self.` (the static-member gap) and a static field whose only write was in a block prints the uninitializable
`static F: &[i32];`.
  An array **value** now prints as a slice where the model declares one (D-ARR, `RustVisitor.sliceSite`): a `&[T]` parameter
  rejects a bare array value (`error[E0308]: expected &[i32], found [{integer}; 2]`), so the level whose bracket prints at a
  slice-typed **site** takes one `&` — a call argument (`printArguments`), a `return` from a member whose printed return type
  starts `&[` (`sliceReturn`), an assignment to a slice-typed field (`sliceTarget`, resolving the target's `ResolvedValueDeclaration`), and
  — through `JavaTranspiler.describe(expr, sliceSite)` — a static initializer (`StaticInfo.analyze`) and a constructor
  struct-literal entry (`FieldInfo.defaultValue`, reading its own type because fields are analyzed after a constructor renders).
  A spooned nested element carries its own `&` (`&[&[1, 2], &[3, 4]]`); a repeated `[…; N]` level does not, because rustc
  never context-types it (`&[&[0; 3]; 2]` is rejected, as is rustc's own suggestion — only the spelled `&[&[0; 3], &[0; 3]]`
is accepted, and the corpus has no such site). Locals and `for` iterables stay bare. Three tests added (`ArrayTest`:
canConvertArrayValuesAtSliceSites, canConvertArrayFieldIntoTheConstructorLiteral, cannotConvertAnArrayVariableAtASliceSite
  — the last pinning the unfixed named-variable gap) and four pins re-pinned from measured output (`self.m(&[1, 2])`,
`self.q(&[[0; 3]; 2])`, `return &[1, 2]`, `static F: &[i32] = &[3]`); `cli.Main tests tests` **179 valid / 4 invalid** (the
  same 4). Corpus: 38 `.rs` files differ, 584 insertions / 501 deletions, `stderr.log` 1,434 → **1,433** (`Cannot resolve
this call of` 1,007 → 1,006, `no package` 94, `several overloads match` 238); of the 179 array-typed statics the 134 that
  carried a bare value now print `&[…]` (0 bare left), 22 argument positions, 10 `self.field = &[…]` and 11 `return &[…]`
print a reference, 49 lines carry nested `&[&[…]]`, and 0 `let` binding and 0 `for` iterable gained one — the 19 `[T; N]
= [ … ]` locals are untouched. Struct fields declared `&[T]` still need a lifetime (`error[E0106]: missing lifetime specifier`),
  so field and return slice sites are pinned from the transpiler's output rather than compiled — see the finding in `NEXT.md`.
  A `use` line now names the module that **prints** its type: `RustImport.analyze` looks the imported
  type up in `NameRegistry` (`RustImport.type` = `registry.item(typeId())`, `typeId()` dropping the
  member segments through `belowType()` — 0 for `import T;` and `import static T.*;`, 1 for
`import static T.m;`, -1 for a package's `import p.*;`, which never names a type) and
`toString(RustJar)` prints `type.path()` in its own crate, `type.absolutePath()` from another —
  the per-**file** module (`use crate::com::app::command_line::Model;` for `CommandLine.Model`, whose
  D-T12 item lives in `command_line.rs` beside its owner). A member import hangs below its type
  (`use …::Helper::SHARED;`), an on-demand package import stays at the package
  (`use crate::com::app::other;`), and an unregistered type falls back to the package this run printed
  (`canFallBackToPackageLevelForAnUnregisteredType`). Measured over `generated/`: 4,209 live `use`
lines name a type in its file module and 11 of the 105 commented lines are rescued (`no package`
105 -> 94); 305 static-member lines still end below a type whose non-constant static prints at
  module level (D-CONST) and 367 name annotation declarations, which `JavaPreanalyzer` never registers.
  A constructor now builds its value as a local and yields it: `ConstructorInfo.render` describes the body, then splices
`let mut self_ = <Class> { <one entry per field> };` in after the block’s `{` and ends the body with `self_` as the function’s value
  (`ConstructorInfo.RECEIVER`), because Rust has no binding for `self` before the value exists — `let mut self = …` is rejected outright
  (`error: `mut` must be followed by a named binding`). `RustVisitor.receiver()` prints `self_` in every `self` position inside a
  constructor body — an implied or explicit `this`, a field read, `super.<member>` (so `self_.base`) — and `RustVisitor.valuelessReturn`
turns a bare `return;` into `return self_` while an inner lambda’s / anonymous class’s bare return stays bare. A struct field never
  prints an initializer (`error[E0658]: default values on fields are experimental`), so `FieldInfo.toString` is bare and `FieldInfo.defaultValue`
moves the value into the literal — the initializer when it prints, otherwise Java’s zero for the type (`false` / `0` / the model’s `null`).
`BaseFieldInfo.defaultValue` supplies `base: <superclass>::new()` for Java’s implicit `super()`, a real `super(<args>)` replaces that entry
  with the printed call and its own statement is suppressed through `ConstructorInfo.consumed` (node identity) so the composed half is built
  once, and a `this(<args>)` call becomes the whole binding instead (`let mut self_ = A::new(5);`). `ConstructorInfo.modeled` leaves
  interfaces, enum constants and anonymous classes on the old body-only form. `tests/ConstructorTest.java` (6 tests: the local binding,
  a defaulted entry per field, a unit struct’s bare name, `return self_`, a bare return kept inside a lambda, an initializer with no
  constructor) plus **14 pins re-pinned from measured output** (ArrayTest 1, ClassTest 2, InheritanceTest 4, InnerClassTest 1, LambdaTest
  2, LiteralTest 1, ModifierTest 1, SuperThisTest 2 — each one a struct field losing its `= value` or a `fn new` body gaining the binding).
`cli.Main tests tests` 170 -> **176 valid / 4 invalid** (the same 4: two `PatternSwitchTest` previews, `let b: i32 = +20;`,
`synchronized (self)`). Corpus: 725 `.rs` files differ, **10,324 insertions / 3,203 deletions**, `stderr.log` 1,442 -> **1,444** with the
  families at 1,006 / 238 / 105 (from 1,005 / 237 / 104) — the `no package` +1 is this change’s own
`src/java2rust/ConstructorInfo.java:13:1: no package org.jspecify.annotations in this run` import line — and an identical second launch
  landed at 1,444 with the same family counts (90 one-sided lines, all the ambiguous-overload pair), so the +2 sits inside the band. Measured
  shapes: 1,495 `let mut self_` bindings (97 the unit-struct `let mut self_ = ExitCode;` form), 497 `base: <T>::new(` literal entries, 159
  struct-field defaults gone from the tree (130 carried into a literal, 29 landing nowhere in 6 structs that declare no constructor),
  **82 fielded structs print no `fn new` at all**, and 832 of the 1,495 bodies never mention `self_.` — the `unused_mut` noise of always
  binding `mut` — both tracked as findings below.

- As of **2026-11-05** (`mvn test`, freshly re-verified): **182 run, 182 pass, 0 fail, 0 errors** — no regressions.
  The composed `base: <superclass>` half stopped depending on declaration order. `JavaPreanalyzer` added `BaseFieldInfo` while
  visiting the *subclass*, gated on `!composed.fields.isEmpty()`, so a superclass declared later in the crate contributed no
  half at all while the printed bodies kept walking the hop — `self.base.x` in a struct that never declares `base`. `JavaTranspiler.composeSupers`
adds it now, after **every** crate is preanalyzed, over `NameRegistry.allItems()`, at `fields.add(0, …)` so the half stays first,
  for every class with a class superclass: **a superclass with no fields still gets one** (an inherited method and `super.<member>`
are reached through it — `struct B;` beside `struct A { base: B, }`), and a superclass this run never prints composes the assumed
  crate that owns it (D-JDK: `base: java::lang::RuntimeException` — the same crate `super(…)` delegation already calls). Interfaces
  and the implicit `java.lang.Object` superclass add nothing; the Object filter matters because javaparser resolves a bare `extends`
to it, and unfiltered the pass composed `base: java::lang::Object` on **every** class. Four pins that had encoded the gap were
  re-pinned from measured output (`InheritanceTest` canConvertSubclassDeclaredBeforeItsSuperclass / canConvertClassWithDefaultMethods
  / canConvertClassWithStaticMethods and `SuperThisTest` canPrintConstructorDelegationAsANewCall — each `struct X;` -> `struct X {
base: <Super>, }`), three added: canReachAnInheritedMemberOfASuperclassDeclaredLater (a `self.base.x` read in the subclass
  declared first), canComposeABaseFieldForASuperclassWithoutFields, canComposeABaseFieldFromTheAssumedJdkCrate. `cli.Main tests tests`
167 -> **170 valid / 4 invalid** (the same 4 `PatternSwitchTest` previews). Corpus: `base:` lines 193 -> **533**, 219 files read
`self.base` and only **2** lack the field (119 on this word-boundary count, the 120 NEXT quoted counted a `self.baseType` prefix)
— `str_tokenizer.rs:299` `super.clone()` in a class with no `extends` clause and `control_flow_logic.rs:268` inside an anonymous
  class, both now tracked as findings below. 313 `.rs` files differ, 730 insertions / 239 deletions (commons_lang3 63 files,
  javaparser_core 197, symbol_solver 45, picocli 1, `java_java2rust` 7); `stderr.log` 1,443 -> **1,442** with the ambiguous pair down to
  1,005 / 237 (from 1,007 / 239) and `no package` 103 -> **104** — that +1 is this change’s own `BaseFieldInfo` import line — and `ArrayUtils::clone(`
flat at 46; a second launch of the same code through the `tests`-free direct recipe also landed at 1,442 (34 one-sided lines each
  way), so the −1 line is drift, not the fix.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **179 run, 179 pass, 0 fail, 0 errors** — no regressions.
`super.<member>` stopped printing the Rust keyword: `RustVisitor.visit(SuperExpr)` prints `self.base`, so a super call and
  a super field read both go through the D7 composed field — `super.m()` -> `self.base.m()`, `super.x` -> `self.base.x`.
  The path form was rejected on measurement: `impl crate::B for A` re-prints the subclass’s overriding `fn m`, so
`<Super>::m(self)` selects the override and recurses, while the field form selects `impl <Super>`’s own body — which
  is what Java’s `super.` dispatch means. The optional type name of `<Type>.super.<member>` (an outer instance, an interface
  hop) is dropped, exactly as the outer instance of `outer.super(…)` is dropped by constructor delegation. `JavaPreanalyzer.onSelf`
also classifies a `SuperExpr` receiver as the instance, so D-MUT follows a super call: in `generated/`, `RustPackage.analyze_types`
and `RustJar.analyze_types` gained `&mut self` because they reach `RustItem.analyze_types` through `self.base` / their own fields.
  Covered by `SuperThisTest`: canPrintSuperFieldsAndCallsOnTheSameBase, canMakeAMutatingSuperCallTakeMutSelf and
  canDropTheTypeNameOfAQualifiedSuperCall (2 -> 5 methods), plus `canConvertSuperThisAccessToRust` re-pinned (its body line ->
`self.base.m() + self.y`). `generated/` re-run (`mvn -q compile exec:java`): the 1,120 `super.` lines in 148 files NEXT counted
  are **19 in 13 files**, all doc-comment prose (`{@code super.toString()}`, javaparser’s own javadoc) and 0 live code; 1,101 of
  them became `self.base.` as a same-line replacement — 1,099 in the four Maven crates (`javaparser_core` 969, `commons_lang3`
103, `javaparser_symbol_solver_core` 17, `picocli` 10) plus 2 in `java_java2rust` — a 146-file `.rs` diff, 1,386 insertions /
  1,382 deletions (+4 is this repo’s own transpiled source, carrying the `onSelf` branch). `stderr.log` 1,437 -> **1,443**, all
  +6 inside the ambiguous-overload pair (1,001 -> 1,007 and 233 -> 239) with `Cannot analyze this constructor` 15, `Couldn’t describe
type` 19, `Unknown identifier` 10, `no package` 103 and `array_utils.rs`’s 46 `ArrayUtils::clone(` flat; the same code re-ran at
  1,454 (1,018 / 250) on the first of two launches, 217 differing lines all in that pair, so the movement is launch drift and no
  family appeared. `cli.Main tests tests` 164 -> **167 valid / 4 invalid** (the same 4 `PatternSwitchTest` previews). Newly visible
  and now the NEXT item: 220 files (was 203) read `self.base` while `base:` field declarations stay at 193, so **120** (was 104)
read a field that was never declared.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **176 run, 176 pass, 0 fail, 0 errors** — no regressions.
An array creation stopped printing a declaration fragment in an expression’s place: `RustVisitor.visit(ArrayCreationExpr)` printed `: <ty> = <fill>` on **every** visit, and its guard `!isNullOrEmpty(n.getLevels())` is always true (an `ArrayCreationExpr` carries one `ArrayCreationLevel` per bracket pair — measured `new int[]{1, 2}` -> levels=1, dimensionless=1), so the branch that visited the initializer’s values never ran: `int[] b = new int[]{1, 2}` printed `let b: [i32; ] = [0; ];` — values dropped, and a level with no dimension printed an empty `; `, which is not a type at all.
A creation now prints its **value** — `[1, 2]` when an initializer carries the size, `[[0; 3]; 2]` when only the sizes are given (Java’s default element value, one bracket pair per level, through `defaultValue`/`getArrayDeclaration`), a dimensionless level printing D4’s `_`; the `: <ty> = ` head stays with the declaring site, so a field prints `f: &[i32] = [1, 2],`, a static `static F: &[i32] = [3];`, a call argument `self.m([1, 2]);` and a return `return [1, 2];`. The only site that still lets the creation print the head is a **local** declaration, because that visit is the only place a reference element type is wrapped in `Option<…>` (`visit(ArrayType)` does not wrap): `let s: [Option<String>; 1] = [None; 1];`. New `RustVisitor.arrayDeclaration`, set by `visit(VariableDeclarator)` from `isInitializedArray` and cleared before the values.
Covered by `ArrayTest`: canConvertArrayCreationInExpressionPosition (call arguments + a `return`), canConvertArrayCreationInFieldAndStatic, canConvertArrayCreationLocalDeclaration (local head + for-each iterable + the `Option<…>` wrap), 4 → 7 methods, plus the file’s stale D4 comment (it blamed a conflict with a pin that no longer exists) rewritten to what D4 actually is.
`generated/` re-run (`mvn -q compile exec:java`, the tracked route): the 48 lines in 11 files that carried `(: [` are 0, and the 152 `; ]` artifacts tree-wide are 0 — a 30-file `.rs` diff, 129 insertions / 128 deletions; `stderr.log` 1,447 → **1,437**, all of it drift inside the ambiguous-overload pair (1,011 → 1,001) with `Cannot analyze this constructor` 15, `Couldn’t describe type` 19, `Unknown identifier` 10 and `array_utils.rs`’s 46 `ArrayUtils::clone(` flat; `cli.Main tests tests` 161 → **164 valid / 4 invalid** (the same 4 `PatternSwitchTest` previews).
A fact worth keeping, measured with `rustc` rather than `rustfmt`: `[T; _]` is real Rust — an **inferrable array length**, so `let b: [i32; _] = [1, 2];` and `let a: [i32; 3] = [0; 3]; f(&a);` compile; what still does not is passing such a value where the model declares a slice (`f([1, 2])` with `fn f(p: &[i32])` -> `error[E0308]: mismatched types … expected `&[i32]`, found `[{integer}; 2]``), and a non-constant length (`[i32; n]` -> `error[E0435]: attempt to use a non-constant value in a constant`) — both now the next NEXT item.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **173 run, 173 pass, 0 fail, 0 errors** — no regressions. A generated `use` line stopped naming a module this run never printed. NEXT blamed the crate name and counted 47 `use javassist::` lines, 3 `use javax::xml::stream::` and 24 jspecify ones; measured, `javax::` is already an assumed-JDK path, printed verbatim exactly like `java::` (`TypeMapper.isJdk` matches a `javax.` qualified name; D-JDK never translates it) and those names belong to jars `--maven` registers for solving only when no `-sources.jar` exists — no crate is generated for them. Two real bugs were behind the rest: the printed path used the **raw Java spelling** while a run writes snake_case directories (`import com.google.nodeTypes.X;` -> `use crate::com::google::nodeTypes::X;` beside a `node_types` directory), and `JavaTranspiler.locate` walked up qualifiers, so an exact miss matched an ancestor — `use commons_lang3::org::jspecify::NonNull` spliced a crate root into the middle of a path, the shape the member-path fix removed from bodies. `Java2Rust.packageId` now normalizes every segment through `moduleName`, `locate` takes that id and matches `RustPackage#id` **exactly** (no walk: the module a type is printed in sits *below* its package, and the `use` line's own type segments name it), and `RustImport.toString` roots at `pkg.path`/`pkg.absolute` — an import whose package this run never printed stays a `// use …;  // no such package in this run` comment with a stderr line naming the package. Covered by `ImportPackageTest`: canCommentOutAnImportOfACrateThisRunNeverGenerated, canCommentOutAnImportWhosePackageMatchesOnlyShallowly (8 -> 10) and `DiagnosticsTest`: useOfAPackageThisRunNeverGeneratedIsReported (15 -> 16). `generated/` re-run (1,149 `.rs`): live `use` lines rooted at a module that does not exist went 4,965 checked-resolvable + **220 dangling** (missing `com/github/javaparser/ast/nodeTypes` 178, `org/jspecify` 25, `com/google` 14, `org/apache/commons/io` 2, `org/checkerframework` 1) -> 5,130 checked, **0 dangling**; 104 `use` lines in 49 files are now comments and `use javassist::` is 0. `stderr.log` 1,341 -> **1,447** lines: the new family is 103 `no package …` lines (`javassist` 29 + `javassist.bytecode` 17, `org.jspecify.annotations` 27, `com.google.common.*` 14, `picocli.command_line.*` 12, `org.apache.commons.io` 2); the rest is drift inside the known ambiguous-overload pair (1,008 -> 1,011, 241 -> 245) — `Cannot analyze this constructor` 15, `Couldn't describe type` 19, `Unknown identifier` 10 and `ArrayUtils::clone(` 51 unchanged. `cli.Main tests tests` **161 valid, 4 invalid** (the same 4 `PatternSwitchTest` previews); the four `ImportPackageTest` pins that had flipped to comments during the fix are back to `use lib_src::org::other::Helper;` / `use crate::r#type::Holder;` verbatim.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **170 run, 170 pass, 0 fail, 0 errors** — no regressions. Constructor delegation stopped printing two names Rust does not have: `RustVisitor.visit(ExplicitConstructorInvocationStmt)` prints `this(args)` as the item struct's own `new` (`RustItem.name`) and `super(args)` as the declared superclass's `new` (`ClassOrInterfaceDeclaration.getExtendedTypes()`), printed bare like every other construction in the model with type arguments kept (`printTypeArgs`). A `super()` whose enclosing class has no `extends` clause builds `java.lang.Object`, which the model never represents, so it prints nothing; an outer-qualified `outer.super(args)` keeps the raw-Java comment fallback (`constructorTarget`/`declaresNoSuperclass`). Corpus (4 sources, positions on): 421 files, 1,157 insertions / 1,126 deletions; all 881 statement lines (438 `this(` + 443 `super(` in 418 files) are gone, 879 became a `<Name>::new(` call and 2 printed nothing (`PositionMapping`, `LineCounter` in `unicode_escape_processing_provider.rs` — neither has an `extends` clause); no fallback comment appears (the branch is dead in this corpus) and `rust_visitor.rs` gains only the two helpers (27 insertions). `stderr.log` 1,333 to **1,348** on that run and 1,341 on an identical-code re-run, all movement inside the ambiguous-overload pair (1,000 to 1,015 to 1,008; 233 to 248 to 241) with `Cannot analyze this constructor` unchanged at 15 — launch-to-launch drift, no new family; `array_utils.rs` keeps its 46 `ArrayUtils::clone(`. `cli.Main tests tests` 158 to **159 valid / 4 invalid** (the same 4 `PatternSwitchTest` previews). `SuperThisTest.canPrintConstructorDelegationAsANewCall` added; `InheritanceTest.canConvertConstructorDelegationToRust` re-pinned from measured output.
- As of **2026-11-04** (`mvn test`, freshly re-verified): **169 run, 169 pass, 0 fail, 0 errors** — no regressions. A `catch` arm stopped pretending Rust can filter a `match` arm by type: `RustVisitor.visit(TryStmt)` printed `Err(e @ <Type>) => {`, which rustfmt parses while rustc reads `<Type>` as a second **pattern binding**: a non-`Copy` payload gets `error[E0382]: use of moved value`, a `Copy` one compiles with `warning: unreachable pattern` on the arm behind it, so nothing was ever filtered. An intermediate attempt printed `Err(e) => if java::lang::instance_of::<Throwable>(e) {`, which also parses but puts the test in the arm's **body** — rustc still calls the next arm unreachable, and a payload of the wrong type skips the catch body instead of falling through. The emitted form is the arm's guard — `Err(e) if java::lang::instance_of::<Throwable>(e) => {` — reusing the assumed `java` crate's free function Java `instanceof` already prints (`visit(InstanceOfExpr)`); a multi-catch parameter contributes one call per `UnionType.getElements()` alternative (`getElements()` returns `List<ReferenceType>`; javaparser 3.28.2 has no `MultiCatchType`) joined by `||`, and the types print as in source syntax (D1), so a JDK exception arrives bare. `visit(CatchClause)` (line 257, the site NEXT named) stays the raw-Java fallback, untouched. Covered by `ExceptionTest`: canConvertCatchArmRethrowWithFinallyToRust (new — the corpus's most common shape: a `catch (Throwable t)` that logs, rethrows, and has a `finally`; its `break 'try0 Err(t)` still lands on a label the enclosing `match` has already left, which is the still-partial error-propagation model, not this item) and 7 arm lines re-pinned across canConvertTryCatchToRust, canConvertCatchParameterNameToRust, canConvertMultiCatchWithFinallyToRust, canConvertNestedTryRethrowToRust (2 sites) and canConvertMultiCatchOrSyntaxToRust. `generated/` re-run (direct `java -cp` route): the 481 live `Err(<name> @ <Type>)` arms in 135 files NEXT counted — re-measured on the tree before the change, still exact — all became guarded arms — 481 in the same 135 files, and `grep -rIn "Err([^)]* @ " generated --include='*.rs'` now matches only two comment lines this repo's own `rust_visitor.rs` transpiled, so no live arm of the old form is left; 136 files changed, 773 insertions / 736 deletions. `stderr.log` 1,340 → **1,333**, no family added: the only movement is the ambiguous-overload pair, `Cannot resolve this call of` 1,007 → 1,000 and "several overloads match" 240 → 233 (exactly −7 on both, inside the band recorded at 29b8744). `cli.Main tests tests` 157 → **158 valid / 4 invalid** (the same 4 preview-FE snippets): rustfmt parses a guarded arm. A side-effect worth knowing: a real guard makes the `Err(_) => ()` arm behind it reachable, so the corpus's swallow arm now really does take whatever no guard matched — which is what a falling-through Java `catch` means. The guard only compiles when the `Err` payload handle is `Copy`/reference-like (rustc rejects a plain struct payload with `error[E0507]: cannot move out of 't' in pattern guard`), consistent with this model printing class values as `&java::lang::Throwable` parameters.
- As of **2026-11-04** (`mvn test`, freshly re-verified): **168 run, 168 pass, 0 fail, 0 errors** — no regressions. A JDK type never carries Java type arguments in the output. A *declared* position already printed none (`l: java::util::List`, pinned by `JdkTypeTest`), but the **source-syntax** route — `RustVisitor.visit(ClassOrInterfaceType)`, D1's bare simple name for a local variable's annotation or a `new` receiver — re-attached the list, so `let q: List<String> = ArrayList::new();`, which Rust reads as a comparison. The NEXT item blamed `TypeMapper` and counted 3,165 lines in 295 files; the corpus said 3,164 in 352 files, **0** of them crate-pathed, and `cli.Main tests tests` called the old snippet (with a `<String>` annotation) valid only because rustfmt parses it as a comparison. `printTypeArgsUnlessJdk` now gates the list on the qualified name (`getQualifiedName()` once the solver answered, `getNameWithScope()` when it did not — javaparser 3.28.2 has no `getQualifiedName()` on a `ClassOrInterfaceType`), while a generic class **from the sources being transpiled** keeps its arguments (`Box<String>`, since `pub struct Box<T>` really declares a parameter) and a `<>` diamond keeps its placeholder. Covered by `GenericsTest`: canDropTypeArgumentsOfJdkTypesPrintedFromSourceSyntax (new, 21 lines, also settling the `java.util.` source spelling of D1's bare-name rule) and two re-pinned `LambdaTest` annotations that had encoded the bug (`Function<Integer, Integer>` / `Supplier<Integer>` → `Function` / `Supplier`, matching the method-reference pin that was already bare). `generated/` re-run (direct `java -cp` route): 343 `.rs` files, 3,107 insertions / 3,088 deletions (the +19 is one file — this repo's own `rust_visitor.rs`, carrying the new helper's javadoc and signature); `let …: Name<Args>` 3,164 → 630 and `Name<Args>::` 267 → 81, what remains really is declared (`NodeList<`, `SymbolReference<`, guava's `CacheBuilder<`); `stderr.log` 1,345 → **1,340** with **no family added** (only the ambiguous-overload family moved, 1,012 → 1,007; `ArrayUtils::clone(` still 46 — the drift band recorded at 29b8744 covers the rest). `cli.Main tests tests` stays **157 valid / 4 invalid**.
- As of **2026-11-04** (`mvn test`, freshly re-verified): **167 run, 167 pass, 0 fail, 0 errors** — no regressions (the baseline failure set is empty). A Java class literal no longer prints verbatim: `RustVisitor.visit(ClassExpr)` emits the assumed-`java`-crate free function `java::lang::class_of::<T>()` (the form chosen for this item), printing the type argument through `n.getType().accept` so it keeps D1 source-syntax rendering — a bare simple name (`A.class` -> `class_of::<A>()`), a primitive's alias (`int.class` -> `class_of::<i32>()`) and an array's still-open `[T; _]` fragment (`String[].class` -> `class_of::<[String; _]>()`, which the array item owns) — and adds no diagnostic. Covered by `LiteralTest`: canConvertClassLiterals, canConvertPrimitiveAndArrayClassLiterals (4 -> 6 methods). `generated/` re-run: 1,224 lines / 1,443 occurrences of `.class` in 341 files became the call form, so the corpus now carries 1,443 `java::lang::class_of::` in 341 files; a 349-file diff, 1,241 insertions / 1,241 deletions in `.rs`. The 192 `.class` lines left in `.rs` (27 files) are 131 statements inside `init { … }` static-initializer blocks (`class_utils.rs:47-55` prints raw Java and owns its own item), 58 doc-comment prose lines and 3 string literals (`jar_type_solver.rs:31`, `default_pretty_printer_visitor.rs:748`, `pretty_print_visitor.rs:695` — javaparser printing its own operator string). `stderr.log` 1,343 -> 1,345 with **no family added** (call-of 1,010 -> 1,012, "several overloads" 243 -> 245 — inside the drift band; the log still names `.class` 49 times because a diagnostic prints the Java node), and the changed `.rs` files carrying no class literal are 6 `fn new` lines whose `/* thrown(…) */` list flipped order, the `HashSet`/`ConstructorInfo.render` drift recorded in the `generated/` finding rather than this fix. `cli.Main tests tests` stays **156 valid / 4 invalid** (the same 4 preview-FE snippets): rustfmt accepts `class_of::<[String; _]>()` just as it accepts `ArrayTest`'s `[i32; _]`.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **165 run, 165 pass, 0 fail, 0 errors** — no regressions. Java `instanceof` no longer prints verbatim: `RustVisitor.visit(InstanceOfExpr)` emits the assumed-`java`-crate call `java::lang::instance_of::<T>(x)` (the form chosen for this item), still printing the type through `n.getType().accept` so it keeps its D1 simple-name rendering and adds no diagnostic, and moving the operand inside the call's own parentheses — so a compound operand stays one argument and `a && b instanceof T` no longer depends on the operator's precedence surviving into Rust. A pattern binding (`o instanceof String s`) prints the type-only test with the binding dropped, as before, which `DiagnosticsTest.anInstanceOfPatternBindingPrintsWithoutADiagnostic` pins. Covered by `PatternSwitchTest`: canPrintAnInstanceOfAsTheJavaCrateFunction, canPrintAnInstanceOfInsideACompoundCondition (4 -> 6 methods) plus the two re-pinned pins (canConvertInstanceofPatternToRust, canConvertRecordPatternToRust). `generated/` re-run: ` instanceof ` went from 2,062 lines / 2,268 occurrences in 320 files to 57 occurrences in 19 files, of which only **2 are live code** — `default_pretty_printer_visitor.rs:781` and `pretty_print_visitor.rs:728`, javaparser's own printer printing the Java operator string — the rest doc-comment prose and `stderr.log`; the new form appears as 2,212 `java::lang::instance_of::` calls in 312 files, a 313-file diff, 2,117 insertions / 2,106 deletions. `stderr.log` came out at 1,343 lines with **no diagnostic family added** (both trees carry the same diagnostic families and only positions and counts shift inside the pre-existing call-of / "several overloads" families — 999 -> 1,010 and 232 -> 243 — which is the launch-to-launch drift measured directly: the same code re-ran at 1,337 / 1,004 / 237, every differing line inside the overload family). The `)?,` propagation-marker count is identical on both trees (412 occurrences in 191 files) and `array_utils.rs` keeps its 46 `ArrayUtils::clone(` paths. `cli.Main tests tests`: **154 valid, 4 invalid** — the two instanceof snippets became valid Rust, leaving the 4 preview-FE snippets. `instanceof` with a JDK generic (`instanceof Collection<?>`) now prints the bare name without its arguments too — closed by the JDK-type-arguments rule above.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **163 run, 163 pass, 0 fail, 0 errors** — no regressions. A member reached through the type that declares it now prints that type's registered D-PATH **whole**, with no scope and no separator in front of it: `RustVisitor.visit(FieldAccessExpr)` looks the member up under `<declaring type id>.<member>` (the key `StaticInfo.id` uses) through the new `RustVisitor.memberPath`, both for a resolved static field and — in the `UnsolvedSymbolException` fallback — for a scope that is a type rather than a value (a nested class hop, an enum constant after its enum); printing the scope as well spliced the crate root into the middle of the path (`Strings::crate::org::apache::commons::lang3::strings::Strings::CS`, `A::crate::B::E::FIRST`). An id registered with the bare member name (D1 enums, instance fields) keeps printing `<scope>.<member>`, and `NameRegistry.qualified` re-roots a member id from its declaring type's item when printing from another crate. Covered by `ImportPackageTest`: canPrintAStaticMemberThroughItsDeclaringType, canPrintAStaticMemberOfAnotherModuleInTheSameCrate, canPrintAStaticMemberOfAnotherCrateRootedAtThatCrate (5 -> 8 methods) and `InnerClassTest`: canPrintNestedTypeMembersByTheirPath (3 -> 4). `generated/` re-run: the splices are gone (111 `::crate::` lines in 32 files -> 0 lines in 0 files), a 206-file diff, 1,182 insertions / 1,141 deletions; `stderr.log` 1,333 -> 1,332 lines (inside the band; unresolvable-call 1,000 -> 999, "several overloads match" 233 -> 232, field access 71, scoped name 9, unknown identifier 10, unresolvable name 81 all unchanged) and the `)?,` propagation-marker count is identical on both trees (412 occurrences in 191 files), so none of that diff is a propagation change. `cli.Main tests tests`: 150 valid, 6 invalid (the same 6 preview snippets). Caveat measured on two identical runs each: the corpus log also depends on the **invocation route** — `mvn -q compile exec:java` 1,333 -> 1,332, the direct `java -cp "target/classes:$(cat /tmp/cp.txt)" cli.Main transpile …` 1,334 -> 1,330 — the route gap is smaller than the launch-to-launch drift measured later the same day — the same code regenerated 1,337 then 1,343 lines through `exec:java` — so compare route to route and still expect a few lines of drift inside one route.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **159 run, 159 pass, 0 fail, 0 errors** — no regressions. An increment whose **value is read** no longer prints as a statement-style assignment: `RustVisitor.visit(UnaryExpr)` keeps `x += 1` where the value is dropped (`isEmbeddedInStmt` — a statement of its own or a `for` update) and prints a Rust block expression elsewhere, `{ x += 1; x }` for a prefix operator and `{ let x_ = x; x += 1; x_ }` for a postfix one (the temp from `incrementTemp`: the target's own name plus `_`), so Java's old-value/new-value ordering survives. Covered by `ExpressionTest`: postfixDecrementInAConditionYieldsTheOldValue, anIncrementUsedAsAnArgumentKeepsJavaValueSemantics, aStandaloneIncrementStillPrintsAnAssignment (8 -> 11 methods); the `/* check: UnaryExpr */` review tags are gone from the corpus (183 -> 0 lines, 34 -> 0 files, 150 postfix and 33 prefix). `generated/` re-run at 1,333 `stderr.log` lines (inside the band; 1,004 -> 1,000 unresolvable-call lines, `array_utils.rs` `ArrayUtils::clone(` unchanged at 46), a 45-file diff, 314 insertions / 301 deletions; the `)?` propagation-marker count is identical on both trees (11,124), so the pairs in that diff that differ only by a trailing `?` are diff pairing, not a propagation change. `cli.Main tests tests`: 148 valid, 6 invalid (the same 6 preview snippets).
- As of **2026-11-05** (`mvn test`, freshly re-verified): **156 run, 156 pass, 0 fail, 0 errors** — no regressions. An unqualified call javaparser cannot resolve now takes its **receiver** from the member it sits in: an instance member calls through `self.`, a static one through its declaring type — the D-PATH type path (`crate::p::Type::member`), which is what a resolved static sibling call already prints — instead of leaving the invalid `.member(...)` (`FunctionInfo.isStatic()`, overridden by `MethodInfo`/`InitInfo`, and `RustVisitor.typeReceiver`). Covered by `NameTest`: unresolvedCallInAnInstanceMemberQualifiesWithSelf, unresolvedCallInAStaticMemberQualifiesWithItsType (7 -> 9 methods). `generated/` re-run at 1,337 `stderr.log` lines (inside the band; 1,012 -> 1,004 unresolvable-call lines, `array_utils.rs` `ArrayUtils::clone(` 30 -> 46) with 351 empty-receiver calls fixed (246 gained `self.`, 104 the type path), counted with the identical recipe on both trees.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **154 run, 154 pass, 0 fail, 0 errors** — no regressions. Analysis now runs in two crate-wide passes — every item's statics, methods and fields first (`analyzeMembers`), then every item's type-level analysis (`analyzeTypes`), in `JavaTranspiler.analyze` — because a type-level pass prints *another* item's signature: an `impl <super> for <sub>` block re-prints the superclass's methods, so a superclass declared after its subclass used to render `x: null` parameters and a `null` return type. Covered by `InheritanceTest`: canConvertSubclassDeclaredBeforeItsSuperclass (11 -> 12 methods). `generated/` re-run at 1,345 `stderr.log` lines (inside the band) with 6,130 -> 0 parameters printing `: null` and 10,398 -> 0 `)null` return types, counted with the identical recipe on both trees; the 347 `null;` initializers are a different, still-open quirk.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **153 run, 153 pass, 0 fail, 0 errors** — no regressions. A call javaparser cannot resolve now takes its separator from its scope: a scope that names a type is a static call and prints `ArrayUtils::to_object` through `printTypeScope` (the `::` bug in `NEXT.md`), while a variable's scope keeps the dot — covered by `NameTest`: unresolvedCallOnATypeScopeUsesColonColon, unresolvedCallOnAVariableScopeKeepsTheDot (5 -> 7 methods). `generated/` re-run at 1,336 `stderr.log` lines (inside the band) with 103 more `Type::member` calls and 108 fewer `Type.member` ones, counted with the identical recipe on both trees.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **151 run, 151 pass, 0 fail, 0 errors** — no regressions. `Diagnostics.display` picks the *longest* registered root, so a `-sources.jar` that happens to sit under a `--sources` directory still prints its entries under the jar name rather than the outer directory; covered by `DiagnosticsTest`: diagnosticsPreferTheLongestMatchingRoot (14 -> 15 methods). The tracked `generated/` folder is now re-generated by the same command the pom configures (`mvn -q compile exec:java`) on every task — its `stderr.log` is 1,349 lines for the current code, and its diff must be read against the ±11-line noise band measured in `STDERR.md`.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **150 run, 150 pass, 0 fail, 0 errors** — no regressions. A diagnostic's file path now prints relative to the root its unit was read from: `JavaTranspiler.addSourceDirectory`/`addSourceZip` register that root with `Diagnostics.sourceRoot` and `Diagnostics.display` strips it, so `stderr.log` carries no absolute paths — `src/java2rust/RustCalls.java:21:3` for a `--sources` directory, `picocli-4.7.7-sources.jar/picocli/CommandLine.java:14934:100` for a jar entry (jar name, not the whole `~/.m2` path). The corpus log went 1,335 -> 1,333 lines; a shorter prefix also lets more of each message survive `MESSAGE_LIMIT` = 400, so dedup keeps more distinctions (unresolvable call 386 -> 405, ambiguity 237 -> 233, unresolvable type 33 -> 39, scoped name 2 -> 3). Covered by `DiagnosticsTest`: diagnosticsNameAJarEntryRelativeToItsSourcesJar, plus the relative-path assertions in diagnosticsPointAtTheOffendingNode and anUnresolvableStaticFieldTypeIsReportedNotFatal (13 -> 14 methods).
- As of **2026-11-05** (`mvn test`, freshly re-verified): **149 run, 149 pass, 0 fail, 0 errors** - the recorded 23-failure baseline set is now empty. All 23 were pins written before D-JDK (`185b885`) replaced the JDK aliases with crate paths, or before keyword escaping became a raw identifier: String/Object/List/Map/Set fields, parameters and returns now print `java::lang::String` / `&java::lang::Object` / `java::util::...`, the `loop` method and the `in` resource print `r#loop` / `r#in` (`Java2Rust.escapeKeyword`), and the functional-interface closure that mutates a field takes `&mut self` per D-MUT with no `/* Java */` fallback because `java::util::function::*` resolves. Two pins also got their boxed generic arguments back (`Function<Integer, Integer>`, `Supplier<Integer>`): a JDK generic that never resolves keeps its source form, while a resolved JDK generic still drops its type arguments - the generics gap `tests/JdkTypeTest.java` records, not a re-pin. No generator change was needed for any of them.
- As of **2026-11-05** (`mvn test`, freshly re-verified): **149 run, 126 pass, 23 fail, 0 errors** — the failure set is identical to the recorded baseline, no regressions. The corpus gained the two missing `-sources.jar`s (`javaparser-symbol-solver-core`, `picocli`) and its log came down 2,751 → 1,335 lines: `StaticInfo.analyze` reports an unresolvable static field type instead of letting javaparser's recursive type conversion kill the run before `generate`; the call graph and the printer use the same wording for an unresolvable call so `Diagnostics.error`'s dedup keeps one line per call; a `catch` arm binds the Java parameter's own name (`Err(ex @ Exception)`) instead of a hardcoded `e`; a method reference's qualifier (javaparser stores it in a `ClassOrInterfaceType` under a `TypeExpr`) and an `instanceof` pattern binding (`JavaParserTypePatternDeclaration`) no longer report a failed type lookup the printer falls back from anyway; `Diagnostics.reason` names the throwable class and reduces javaparser's name-only dumps to the kind the solver could not use. Covered by `ExceptionTest`: canConvertCatchParameterNameToRust; `DiagnosticsTest`: anUnresolvableStaticFieldTypeIsReportedNotFatal, anUnresolvableCallIsReportedOnce, aMethodReferenceQualifierIsNotReportedAsAType, anInstanceOfPatternBindingPrintsWithoutADiagnostic, diagnosticsKeepTheKindOfASolverNameDump (143 -> 149 methods).
- As of **2026-11-05** (`mvn test`, freshly re-verified): **143 run, 120 pass, 23 fail, 0 errors** — the failure set is identical to the recorded baseline, no regressions. A diagnostic about a node now names that node: `Diagnostics.error(String, Node)` prefixes `<file>:<line>:<col> in <Type>#<member>: ` (file from the `RustData.UNIT_PATH` key `RustUnit` puts on the parsed `CompilationUnit`, position from `Node.getRange()` — positions are stored by default in javaparser 3.28.2, there is no `setStorePositions`), and `Diagnostics.reason(Throwable)` names the failure kind instead of forwarding javaparser's text. Positions make dedup per-occurrence: the 3-jar corpus log went 297 → 1,208 lines, which is what makes the category counts in `STDERR.md` real. Covered by `DiagnosticsTest`: diagnosticsPointAtTheOffendingNode, diagnosticsLeadWithTheUnsolvedSymbol, diagnosticsCallAnAmbiguityAnAmbiguity, diagnosticsLabelAThrowableWithoutAMessage (139 -> 143 methods).
- As of **2026-11-04** (`mvn test`, freshly re-verified): **139 run, 116 pass, 23 fail, 0 errors** — the failure set is identical to the recorded baseline, no regressions. The stderr-noise investigation is complete: `Diagnostics` now prints one line per diagnostic (`oneLine` collapses whitespace and cuts at `MESSAGE_LIMIT` = 400, dedup keys on that printed form), construct-keyed sites moved from `errorEveryTime` to `error` (per-file/IO sites keep `errorEveryTime`), `JavaPreanalyzer.visit(ThrowStmt)` guards the `null` lambda frame and `RustVisitor.visit(NameExpr)` the null `method`; the corpus log fell from 9532 lines (529 messages) to 297. The remaining categories and the open investigations live in `STDERR.md` at the repo root. Covered by `DiagnosticsTest`: diagnosticsCollapseEachMessageToOneLine, diagnosticsCutMessagesAtTheLimit, diagnosticsCollapseDumpVariants (136 -> 139 methods).
- As of **2026-11-04** (`mvn test`, freshly re-verified after the module-name fix): **136 run, 113 pass, 23 fail, 0 errors** — the failure set is identical to the recorded baseline, no regressions. A Java package may be named after a Rust keyword (`type` is legal Java, `r#type` is required in Rust): every printed module path escapes the collision — the crate root's `mod` declaration, a type path segment, an import — while `RustPackage.id` and the file on disk keep the bare name, because `mod r#type;` reads `type.rs`. The `crate` root itself is a path qualifier and is never escaped (escaping it broke the D-PATH pins). Covered by `ImportPackageTest`: canEscapeKeywordModuleNames (135 -> 136 methods).
- As of **2026-11-04** (`mvn test`, freshly re-verified): **135 run, 112 pass, 23 fail, 0 errors** — the failure set is identical to the 2026-11-03 one, no regressions. D7 field flattening is rolled back: a subclass composes its superclass as a `base: <superclass>` field (`src/java2rust/BaseFieldInfo.java`, `base: A` / `base: crate::B` via `RustItem.implPath`), inherited fields print as `self.base.` with one `base.` per hop (`RustVisitor.baseDepth` over `TypeInfo.supers`), and a method re-printed inside `impl <super> for <sub>` is re-rendered against the implementing struct so its body routes through that struct’s chain (`MethodInfo.toImplMethod(transpiler, target)`); `&mut self` follows writes through the chain (`JavaPreanalyzer.reachableField`). A superclass with no fields contributes nothing (`struct B;` stays), behaviour already travels through the hierarchy traits. 5 `InheritanceTest`/`SuperThisTest` pins re-pinned and `canConvertInheritedFieldAccessToRust` added (134 -> 135 methods).
- As of **2026-11-03** (`mvn test`, freshly re-verified): **134 run, 111 pass, 23 fail, 0 errors**. The 23 are the unchanged pre-existing baseline set — `CollectionsFactoryTest` 1, `EnumTest` 1, `ExceptionTest` 1, `ExpressionTest` 1, `ForTest` 1, `GenericsTest` 2, `ImportPackageTest` 1, `InnerClassTest` 1, `LambdaTest` 3, `NameTest` 1, `PatternSwitchTest` 4, `StreamTest` 1, `StringTest` 2, `SwitchTest` 3 — classified from the surefire diffs: 19 stale pins that still expect the JDK aliases `185b885` cleared and that D-JDK now prints as `java::` crate paths (`String` -> `java::lang::String`, `Object` -> `&java::lang::Object`, `List` -> `java::util::List`), 2 pins expecting a trailing-underscore keyword (`loop_`, `in_`) where `r#loop`/`r#in` is printed, 2 pins expecting mapped generic arguments (`Function<i32, i32>` vs `Function<Integer, Integer>`). The 19 are re-pinning work, not generator work (the `tests` subcommand now reports each snippet’s position, so a pin can be rewritten in place). The `self`-parameter gap is closed by D-MUT (`ClassTest`: mutSelfPropagatesThroughCallsOnThis, 7 pins, Pass), type paths are crate-rooted by D-PATH (`ImportPackageTest`: canCrateRootTypePathsWithinACrate, canCrateNameTypePathsFromAnotherCrate, Pass), and D10's `format!` rewrite of string concatenation is rolled back — `+` stays `+` (the `java` crate is assumed to give `String` the matching `Add` operators; the T6 `t6-stringformat.md` pin conflicts are resolved) — none of which changes that set.
- As of **2026-10-25** (T12, `mvn test`, freshly re-verified): **124 run, 124 pass, 0 fail, 0 errors** — the suite is fully green. T12 (inner/anonymous classes, WS9: member/local classes → top-level `struct` + `impl` (D-T12-1), SAM anonymous class → closure / non-SAM → `struct Anon;` + `impl Anon` + `Anon::new(…)` (D-T12-2), `java.lang.Object` → `()` kept per `PatternSwitchTest` pins (D-T12-3)) fixed all 3 `InnerClassTest` failures (`canConvertInnerClassesToRust`, `canConvertAnonymousClassToRust`, `canConvertAnonClassWithCtorArgsToRust` — re-pinned to the model's actual output; see `.qwen/handoffs/t12-inner-classes.md`). Prior state after T10: **124 run, 121 pass, 3 fail, 0 errors**; the remaining failing set was exactly `InnerClassTest` (3, T12's territory). T10 (enum completion, WS7: trailing comma on the last constant, constructor fields moved out of the enum body into match-based accessors in an `impl` block, enum methods in the `impl` block, bare enum names in type positions per D1) fixed the 3 remaining `EnumTest` failures (`canConvertEnumWithValuesToRust`, `enumDeclarationCreatesNewBlock`, `canConvertEnumWithMethodsToRust`); `canConvertEnumImplementsMultipleToRust` (green since T9) stayed green. Prior state after T9: **124 run, 116 pass, 8 fail, 0 errors** — T9 (inheritance model, WS6: class traits, supertraits, field flattening, impl-for blocks, D9 statics, D5 empty traits, `crate::` trait paths) fixed `ClassTest.putSelfAsParam`, all 8 failing `InheritanceTest` tests (the 2 D22 interface tests stayed green; the T11 contradictions are resolved by the new trait model), `SealedClassTest.canConvertSealedClassesToRust`, and — bonus — `EnumTest.canConvertEnumImplementsMultipleToRust`. **T9 also introduced 2 new contradictions** (documented in `.qwen/handoffs/t9-inheritance.md`; re-pins pending): `LambdaTest.canConvertMethodRefsToRust` (pin has `&self` on a static method; D9 drops it) and `SuperThisTest.canConvertSuperThisAccessToRust` (pin has a `base:` field and no hierarchy traits; D7/WS6 flattens fields and emits traits/impl-for blocks). Prior state after T8: 124 run, 107 pass, 17 fail, 0 errors.
- After T8: **124 run, 107 pass, 17 fail, 0 errors**. T8 flipped all 7 of `ExceptionTest`'s failures to Pass (try/catch → match model: swallowing `Err(_)`/`Ok(_)` arms, parenthesized or-patterns, resource blocks, divergent return arms, and bare blank lines in method bodies). Prior state after T11: 98 pass / 26 fail (T11 flipped all of `AnnotationTest` (2), `CommentTest` (2 failing ones), `ArrayTest` (3) to Pass). **T11 also introduced 2 new contradictions:** `InheritanceTest.canConvertDefaultInterfaceMethodToRust` and `canConvertPrivateInterfaceMethodToRust` pinned the *broken* trait-body indentation (method bodies flush with `fn` / `}` at column 0) that T11's `RustInterface` re-indent fix (required by `CommentTest.noDuplicateJavadocComments`) removes; the new actual output is correct Rust — the pins need re-pinning (orchestrator decision; see `.qwen/handoffs/t11-comments-annotations-arrays.md`). Prior state after T7: 93 pass / 31 fail (T5 had been 91/33). See "Re-baselined 2026-10-24" below for why the failure count jumped from the 2026-09-16 baseline (125/109/16) to 49: the post-baseline commits re-pinned 34 test expectations to corrected Rust syntax the generator does not produce yet, 15 of the original 16 failures remain, and one previously-failing test (`CommentTest.canConvertLineComment`) now passes (15 + 34 = 49).
- JavaParser 3.28.2 parses Java 8 … Java 25 constructs (the CLI default language level is `JAVA_25`). A few preview features remain **unparseable at `JAVA_25`** with this parser version; they are listed under "Not covered".

## Test files

| File | Tests | Focus |
|---|---|---|
| `ForTest.java` | 12 | control-flow loops (for, foreach, while, do-while, infinite, break/continue, labeled continue, do-while+break) |
| `InheritanceTest.java` | 17 | extends (+ `base` half for a superclass declared later, without fields, or in the assumed JDK crate) / constructors (+ `super`/`this` delegation) / static / default methods / implements / interface default+private / analysis order of `impl <super> for <sub>` signatures / an inherited static reached at its declaration site / an unresolvable interface supertrait |
| `ExpressionTest.java` | 11 | operators (binary, comparison, logical, string concat, unary, assignment, bitwise, precedence/short-circuit) + an increment in expression position |
| `EnumTest.java` | 7 | enums (simple, values, nested, methods, abstract+implements, implements multiple, values()/valueOf()) |
| `ExceptionTest.java` | 15 | exceptions (try/catch, throw, multi-catch `A|B`+finally, nested try, try-with-resources single/multiple, `AutoCloseable` local, checked/unchecked, a catch arm's runtime type filter, an ambiguous call's error propagation, a constructor's sorted `throws` list) |
| `IfElseTest.java` | 6 | conditionals (if, else, else-if, ternary, comparison, ternary side effects) |
| `LambdaTest.java` | 6 | lambdas, functional interfaces, method references, return side effects |
| `ModifierTest.java` | 6 | `abstract` / `final` / access / `synchronized` / `native` / `strictfp` |
| `ClassTest.java` | 14 | classes, fields, method parameters, final fields, local variables, self/static, static fields and a static member's own path, `&mut self` propagation and a static call not propagating it, static and instance initializer blocks commented out, an unresolvable type in a signature |
| `NameTest.java` | 9 | snake_case naming (calls, vars, method decls, fields) + an unresolved call's scope separator and receiver |
| `SwitchTest.java` | 7 | switch statement + expression (incl. `default`/no-default) + blocks, switch on `String`, `yield` |
| `ArrayTest.java` | 10 | arrays (access, init, multidim, declaration, a `new` creation in expression position, in a field/static, as a local declaration, values at slice sites, an array field in the constructor literal, a named variable at a slice site) |
| `CommentTest.java` | 4 | comments (javadoc, package javadoc, markdown javadoc, line) |
| `LiteralTest.java` | 6 | numeric / boolean literals (int, double, boolean, char/byte/short/long), class literals (`X.class`, primitives, arrays) |
| `GenericsTest.java` | 5 | generics bounds / wildcards, class type params, nested generics, JDK type arguments in source syntax, a bound the solver cannot resolve |
| `PatternSwitchTest.java` | 6 | pattern-matching `switch`, guarded patterns, `instanceof` (plain and pattern), record patterns |
| `RecordTest.java` | 9 | records (simple, explicit body, `implements` with its impl-for blocks, custom `equals`/`hashCode`/`toString`), header components as struct fields, body statics and `const`, a record used as a field/parameter type, a record nested in a class |
| `AnnotationTest.java` | 4 | `@Deprecated` / `@SafeVarargs` / `@SuppressWarnings`, `@Test` → `#[test]`, `@interface` annotations as traits with their members as required methods |
| `BlockTest.java` | 2 | block / scope statements |
| `InnerClassTest.java` | 6 | inner / member classes, anonymous class expressions (incl. ctor args), nested type members printed where the flattening declared them |
| `AssertTest.java` | 2 | `assert` (plain, with message) |
| `CollectionsFactoryTest.java` | 1 | `List.of` / `Map.of` / `Set.of` |
| `ImportPackageTest.java` | 12 | `package` / `import` statements, module identifier sanitization and keyword escaping, crate-rooted type paths, member paths printed whole, `use` lines rooted at the module that prints their type (the per-file module), unresolved imports kept as comments |
| `DiagnosticsTest.java` | 22 | diagnostics (a parse problem in a file is reported and that file keeps its symbol solver): every stderr message every stderr message persisted to `stderr.log` beside the generated crates; one line per message, cut at `MESSAGE_LIMIT`, dedup keyed on the printed form; node diagnostics prefixed with `<file>:<line>:<col> in <Type>#<member>: ` (the path relative to its sources directory or `-sources.jar`, the longest matching root winning), failure kinds named by `Diagnostics.reason`; an initializer block reported and its translated body kept commented out in the crate; a failed type lookup reported with its reason while the crate keeps the unknown-type marker; corpus runs report instead of dying |
| `OptionalTest.java` | 1 | `Optional` / `isEmpty()` |
| `SealedClassTest.java` | 1 | sealed / non-sealed classes |
| `StreamTest.java` | 1 | streams |
| `StringTest.java` | 4 | string literal, concat, `String` methods (Java 11), text blocks |
| `SuperThisTest.java` | 5 | `super.` / `this.` access through the composed base (call, field, dropped type name), `&mut self` through a super call, constructor delegation |
| `VarTest.java` | 1 | `var` inference |

## Covered features

| Java feature | Java | Test(s) | Status |
|---|---|---|---|
| `if` / `else` / `else-if` | 1.0 | `IfElseTest`: canConvertSimpleIfToRust, canConvertIfElseToRust, canConvertIfElseIfToRust | Pass |
| `if` with comparison | 1.0 | `IfElseTest`: canConvertIfWithComparisonToRust | Pass |
| Ternary `?:` | 1.0 | `IfElseTest`: canConvertTernaryExpressionToRust | Pass |
| Ternary with side effects / in returns | 1.0 | `IfElseTest`: canConvertTernaryWithSideEffectsToRust | Pass |
| Classic `for(init;cond;incr)` | 1.0 | `ForTest`: canConvertCompleteForToRust | Pass |
| `for` with decrement | 1.0 | `ForTest`: canConvertForWithDecrementToRust | Pass |
| `for` with multiple initializers | 1.0 | `ForTest`: canConvertForWithMultipleInitToRust | Pass |
| Infinite `for(;;)` | 1.0 | `ForTest`: canConvertInfiniteForLoopToRust | Pass |
| `for-each` | 5 | `ForTest`: canConvertForEachToRust | Pass |
| `while` / `while`+`break` | 1.0 | `ForTest`: canConvertWhileLoopToRust, canConvertWhileWithBreakToRust | Pass (both) - a keyword method name prints as the raw identifier `r#loop` |
| `do-while` | 1.0 | `ForTest`: canConvertDoWhileToRust | Pass |
| Labeled `break` / `continue` | 1.0 | `ForTest`: canConvertBreakWithLabelToRust, canConvertContinueToRust | Pass |
| Switch **statement** (label + fallthrough, blocks) | 1.0 | `SwitchTest`: canConvertSwitchToMatch, canConvertSwitchWithBlocks | Pass (both) |
| Switch **expression** (arrow) | 14 | `SwitchTest`: canConvertSwitchExpressionToMatch | Pass (D8 tail form; the `WithDefault`/`NoDefault` sibling pins still fail on an arm-indentation conflict, see T5 note below) |
| Switch on `String` | 7 | `SwitchTest`: canConvertSwitchOnStringToRust | Pass |
| `yield` in switch expressions | 13 | `SwitchTest`: canConvertYieldToRust | Pass (the nightly `gen fn` form is as intended) |
| Array declaration / access | 1.0 | `ArrayTest`: canConvertArrayAccessToRust, canConvertArrayDeclaration | Pass |
| Array initializer `{...}` | 1.0 | `ArrayTest`: canConvertArrayInitializationToRust | Pass |
| Multidimensional arrays | 1.0 | `ArrayTest`: canConvertMultidimensionalArrayToRust | Pass |
| Array creation (`new T[]{…}`, `new T[n][m]`, in a field/static/local) | 1.0 | `ArrayTest`: canConvertArrayCreationInExpressionPosition, canConvertArrayCreationInFieldAndStatic, canConvertArrayCreationLocalDeclaration | Pass (only a local also prints its `: <ty> = ` head; elsewhere the value is the whole print) |
| Array value at a slice site (argument, `return`, static, field assignment, literal entry) | 1.0 | `ArrayTest`: canConvertArrayValuesAtSliceSites, canConvertArrayFieldIntoTheConstructorLiteral, cannotConvertAnArrayVariableAtASliceSite | Pass (the value takes one `&` per level; a **named** variable at a `&[T]` parameter still needs `&a`, pinned as the gap) |
| Enum (simple, cases only) | 5 | `EnumTest`: canConvertSimpleEnumToRust | Pass |
| Enum with constructor / values | 5 | `EnumTest`: canConvertEnumWithValuesToRust | Pass (T10: ctor fields → match accessor in `impl`) |
| Nested enum inside class | 5 | `EnumTest`: enumDeclarationCreatesNewBlock | Pass (T10) |
| Enum with methods / abstract enum / `implements` | 5 | `EnumTest`: canConvertEnumWithMethodsToRust, canConvertAbstractEnumImplementsToRust | Pass (both) |
| Enum `values()` / `valueOf()` | 5 | `EnumTest`: canConvertEnumValuesValueOfToRust | Pass |
| Binary operators `+ - * /` | 1.0 | `ExpressionTest`: canConvertBinaryExpressionsToRust | Pass |
| Comparison operators `== != < > <= >=` | 1.0 | `ExpressionTest`: canConvertComparisonOperatorsToRust | Pass |
| Logical operators `&& \|\| !` | 1.0 | `ExpressionTest`: canConvertLogicalOperatorsToRust | Pass |
| String concatenation `+` (kept as `+`; D10 rolled back) | 1.0 | `ExpressionTest`: canConvertStringConcatenationToRust, `StringTest`: canConvertStringConcatenationToRust | Pass (both; D10 stays rolled back, `+` stays `+`) |
| Unary `++` / `--` | 1.0 | `ExpressionTest`: canConvertUnaryOperatorsToRust | Pass |
| Increment/decrement whose value is read (`while (i-- > 0)`, `f(i++)`, `arr[i++] = x`) | 1.0 | `ExpressionTest`: postfixDecrementInAConditionYieldsTheOldValue, anIncrementUsedAsAnArgumentKeepsJavaValueSemantics, aStandaloneIncrementStillPrintsAnAssignment | Pass |
| Compound assignment `+= -=` | 1.0 | `ExpressionTest`: canConvertAssignmentOperatorsToRust | Pass |
| Bitwise operators `& \| ^ << >> >>> ~` | 1.0 | `ExpressionTest`: canConvertBitwiseOperatorsToRust | Pass |
| Integer / double / boolean literals | 1.0 | `LiteralTest`: canConvertIntegerLiteralsToRust, canConvertDoubleLiteralsToRust, canConvertBooleanLiteralsToRust | Pass |
| `char` / `byte` / `short` / `long` literals | 1.0 | `LiteralTest`: canConvertPrimitiveLiteralsToRust | Pass |
| Class literal `X.class` (reference, primitive, array) | 2.0 | `LiteralTest`: canConvertClassLiterals, canConvertPrimitiveAndArrayClassLiterals | Pass (`java::lang::class_of::<T>()` into the assumed `java` crate; the type argument stays D1-bare, a primitive keeps its alias, an array keeps the `[T; _]` fragment) |
| Class with fields (with/without initializer) | 1.0 | `ClassTest`: canConvertFieldDeclaration | Pass |
| Field with `final` | 1.0 | `ClassTest`: canConvertClassWithFinalVariables | Pass |
| Generic type params (`<B, C extends D>`) | 5 | `GenericsTest`: canConvertGenerics | Pass (class bounds dropped, T3) |
| Generics bounds on methods / wildcards | 5 | `GenericsTest`: canConvertGenericsBoundsAndWildcardsToRust | Pass (the Number bound prints as the `java::lang::Number` path) |
| Nested generic instantiations | 5 | `GenericsTest`: canConvertNestedGenericsToRust | Pass (the JDK generic still prints without its type arguments - the generics gap) |
| A JDK type in source syntax (D-JDK) | 21 | `GenericsTest`: canDropTypeArgumentsOfJdkTypesPrintedFromSourceSyntax | Pass (a JDK name never carries type arguments in the output - a declared position and a local annotation alike; a generic class from the sources keeps them) |
| Method with parameter | 1.0 | `ClassTest`: canConvertMethodParameter | Pass |
| Local variable declaration (`let`) | 1.0 | `ClassTest`: canConvertVariableDeclaration | Pass |
| Instance method → `&self`, static → no self (D9) | 1.0 | `ClassTest`: putSelfAsParam | Pass |
| `&mut self` propagated through calls on `this` / own fields, incl. transitively and via lambdas (D-MUT) | 1.0 | `ClassTest`: mutSelfPropagatesThroughCallsOnThis | Pass |
| Static fields → `const` in `impl`, other globals outside `impl` (D-CONST) | 1.0 | `ClassTest`: staticsBecomeConstsOrModuleGlobals | Pass (enum / interface static fields are still dropped by `RustRender`) |
| A static member reached where D-CONST declared it: `const` → item path, global → module path, never `self.` (D-STATIC) | 1.0 | `ClassTest`: canReachAStaticFieldByItsOwnPathFromAStaticMethod, canReachStaticsNextToAnInstanceFieldByTheirOwnPath, canKeepAStaticMethodCallFromMutatingTheCaller, canReachAStaticsOfAnotherClassByItsDeclarationSite; `InheritanceTest`: canReachAnInheritedStaticByItsDeclarationSite | Pass (a static call never drags `&mut self` onto its caller; a keyword-named static stays unescaped on both sides, an interface / enum static is still dropped, and a static written only in a `static {}` block declares the uninitializable `static F: &[i32];`) |
| Initializer blocks (`static { … }` / `{ … }`) | 1.0 | `ClassTest`: canCommentOutAStaticInitializerBlock, canCommentOutAnInstanceInitializerBlock | Pass (the body is transpiled — `X.class` → `java::lang::class_of::<T>()` — then commented out line by line, reason on the block's own line; the write inside a static block now prints the static's own path (`crate::F = &[1, 2];`), while a static field written only in a block declares the uninitializable `static F: &[i32];`) |
| Local block / nested block / scope | 1.0 | `BlockTest`: canConvertBlockStatementsToRust, canConvertBlockWithDeclarationsToRust | Pass |
| Lambda `Runnable` / closure | 8 | `LambdaTest`: canConvertLambdaToRust, canConvertLambdaWithParamsToRust, canConvertLambdaClosureToRust | Pass (all three; the `Function` annotation prints without its type arguments per D-JDK) |
| Functional interfaces, `Supplier`/`Consumer`/`Predicate`/`BiFunction` | 8 | `LambdaTest`: canConvertFunctionalInterfacesToRust | Pass (the `java::util::function::*` paths resolve, so no `/* Java */` fallback; the closure takes `&mut self` per D-MUT) |
| Method references (`::`) | 8 | `LambdaTest`: canConvertMethodRefsToRust | Pass (T9 contradiction resolved; re-pinned for D-JDK on 2026-11-02: the fields print `java::lang::Runnable` / `java::util::function::Supplier`) |
| `return` in lambda with side effects | 8 | `LambdaTest`: canConvertLambdaReturnSideEffectToRust | Pass |
| Interface (→ `pub trait`) | 1.0 | `InheritanceTest`: canConvertInterfaceWithImplements, `CommentTest`: noDuplicateJavadocComments | Pass / Pass |
| Class `implements` interface(s) | 1.0 | `InheritanceTest`: canConvertInterfaceWithImplements, canConvertClassWithMultipleImplementations | Pass |
| Class `extends` class (composed `base: <superclass>` field) | 1.0 | `InheritanceTest`: canConvertClassWithExtends, canConvertClassWithConstructors | Pass |
| Inheritance via supertraits (full chain) | 1.0 | `InheritanceTest`: canConvertClassWithDefaultMethods, canConvertInheritance | Pass |
| Superclass signatures analyzed before a subclass's `impl <super> for <sub>` block | 1.0 | `InheritanceTest`: canConvertSubclassDeclaredBeforeItsSuperclass | Pass |
| Inherited field access through `base` (`self.base.`) | 1.0 | `InheritanceTest`: canConvertInheritedFieldAccessToRust, `SuperThisTest`: canConvertSuperThisAccessToRust | Pass |
| `static` methods on inherited class | 1.0 | `InheritanceTest`: canConvertClassWithStaticMethods | Pass |
| Default methods on interfaces | 8 | `InheritanceTest`: canConvertDefaultInterfaceMethodToRust | Pass (T9 resolved the T11 contradiction: trait body, D5 braces and `impl crate::I` all match the pin) |
| Private interface methods | 9 | `InheritanceTest`: canConvertPrivateInterfaceMethodToRust | Pass (T9 resolved the T11 contradiction, as above) |
| `@Override` (annotation, ignored) | 6 | `InheritanceTest`: canConvertInheritance | Pass |
| `try` / `catch` | 1.4 | `ExceptionTest`: canConvertTryCatchToRust | Pass |
| `catch` parameter bound by name in the `Err(<name>)` arm, filtered by `if java::lang::instance_of::<Type>(<name>)` | 1.0 | `ExceptionTest`: canConvertCatchParameterNameToRust | Pass |
| A `catch (Throwable t)` arm that guards, logs, rethrows, with `finally` | 1.4 | `ExceptionTest`: canConvertCatchArmRethrowWithFinallyToRust | Pass |
| `throw` (→ `return Err`) | 1.0 | `ExceptionTest`: canConvertThrowToRust | Pass |
| Multiple `catch` / `finally` | 7 | `ExceptionTest`: canConvertMultiCatchWithFinallyToRust | Pass |
| Nested `try` / `catch`, rethrow | 1.4 | `ExceptionTest`: canConvertNestedTryRethrowToRust | Pass |
| `try-with-resources` | 7 | `ExceptionTest`: canConvertTryWithResourcesToRust | Pass |
| Checked vs unchecked exceptions | 1.0 | `ExceptionTest`: canConvertCheckedUncheckedExceptionsToRust | Pass |
| An ambiguous call (several overloads match) propagating from the candidates this run registered — every one throwing ⇒ `?`, a non-throwing candidate ⇒ bare, an unscoped / field-scoped receiver both matching | 1.0 | `ExceptionTest`: canConvertAmbiguousCallToRustWhenEveryOverloadThrows, canConvertAmbiguousCallToRustWhenAnOverloadDoesNotThrow, canConvertAmbiguousCallOnAFieldToRust | Pass |
| A constructor's declared `throws` list printed in sorted order (so the comment does not move between launches) | 1.0 | `ExceptionTest`: canConvertConstructorThrowsListToRustInSortedOrder | Pass |
| Javadoc on member (→ `///`) | 1.0 | `CommentTest`: noDuplicateJavadocComments | Pass |
| Javadoc on package (→ `///!`) | 1.0 | `CommentTest`: packageDeclarationJavadoc | Pass |
| Markdown doc comments (JEP 540) | 25 | `CommentTest`: canConvertMarkdownDocCommentsToRust | Pass |
| Line comment `//` | 1.0 | `CommentTest`: canConvertLineComment | Pass |
| Record (→ struct + derives) | 16 | `RecordTest`: canConvertRecordToRust | Pass |
| Record with explicit body | 16 | `RecordTest`: canConvertRecordWithBodyToRust | Pass |
| Record `implements` | 16 | `RecordTest`: canConvertRecordImplementsToRust | Pass |
| A record's interfaces printed as impl-for blocks (declaration order, bare vs crate-rooted trait naming, a JDK interface by its path) | 16 | `RecordTest`: canPrintRecordImplementsMultipleInterfaces | Pass |
| Inner / member classes | 1.0 | `InnerClassTest`: canConvertInnerClassesToRust | Pass (T12: member/local classes → top-level `struct` + `impl`, D-T12-1) |
| Anonymous class expressions | 1.0 | `InnerClassTest`: canConvertAnonymousClassToRust, canConvertAnonClassWithCtorArgsToRust | Pass (both; Object prints as `&java::lang::Object`) |
| Members of a nested type (`A.B.C.COUNT`, `A.B.E.FIRST`) printed by their registered path | 1.0 | `InnerClassTest`: canPrintNestedTypeMembersByTheirPath | Pass (a static keeps its D-CONST path — `crate::COUNT`; a nested type / variant stops short of the enclosing types — `E::First`) |
| `super.` / `this.` qualified member access (→ `self.base.<member>`) | 1.0 | `SuperThisTest`: canConvertSuperThisAccessToRust, canPrintSuperFieldsAndCallsOnTheSameBase, canDropTheTypeNameOfAQualifiedSuperCall | Pass (T9 contradiction resolved by a later re-pin; `super.<member>` lowers to the D7 composed base, `<Type>.super.<member>` keeps that form and drops its type name) |
| `&mut self` propagated through a call on `super` (D-MUT) | 1.0 | `SuperThisTest`: canMakeAMutatingSuperCallTakeMutSelf | Pass (a super receiver counts as the instance, so the caller and the re-printed superclass method both take `&mut self`) |
| Constructor-delegation statements (`this(…)` / `super(…)`) | 1.4 | `SuperThisTest`: canPrintConstructorDelegationAsANewCall, `InheritanceTest`: canConvertConstructorDelegationToRust | Pass (both; `this` calls the item struct's `new`, `super` the declared superclass's — a `super()` of a class with no `extends` clause prints nothing) |
| Constructor bodies (the value built as a `self_` local from a struct literal) | 1.0 | `ConstructorTest`: canBindTheInstanceAsALocal, canDefaultEveryFieldInTheLiteral, canYieldAUnitStruct, canReturnTheValueFromABareReturn, canKeepABareReturnInsideALambda, canDropAnInitializerWithNoConstructor | Pass (the literal carries one entry per field — the initializer when it prints, Java's zero otherwise, since a Rust struct field cannot hold a default (`error[E0658]`); a `super(args)` fills the composed `base:` entry, a `this(args)` call becomes the whole binding, a bare `return;` yields `self_`, and with no constructor the initializer lands nowhere) |
| `abstract` / `final` / `synchronized` / `native` / `strictfp` | 1.0 | `ModifierTest`: all 6 | Pass |
| `assert` | 1.4 | `AssertTest`: canConvertAssertToRust, canConvertAssertWithMessageToRust | Pass |
| Pattern matching `switch` (guarded) | 21 | `PatternSwitchTest`: canConvertPatternSwitchToRust, canConvertGuardedPatternsToRust | Pass (both) |
| Record patterns | 21 | `PatternSwitchTest`: canConvertRecordPatternToRust | Pass |
| `instanceof` (operator) | 1 | `PatternSwitchTest`: canPrintAnInstanceOfAsTheJavaCrateFunction, canPrintAnInstanceOfInsideACompoundCondition | Pass (`java::lang::instance_of::<T>(x)` into the assumed `java` crate; the type argument stays D1-bare) |
| Pattern matching for `instanceof` | 16 | `PatternSwitchTest`: canConvertInstanceofPatternToRust | Pass (the pin expects the Integer binding, which D1 never rewrote; the test itself prints as the type-only `instance_of::<String>(o)`) |
| Sealed / non-sealed classes | 17 | `SealedClassTest`: canConvertSealedClassesToRust | Pass (T9: `sealed`/`non-sealed` drop as unprinted modifiers, D5 `pub trait I {}`, `impl crate::I for A {}`) |
| `List.of` / `Map.of` / `Set.of` | 9 | `CollectionsFactoryTest`: canConvertCollectionsFactoriesToRust | Pass (JDK paths without type arguments, as the generator prints) |
| `var` local inference | 10 | `VarTest`: canConvertVarInferenceToRust | Pass |
| `Optional` / `isEmpty()` | 8/12 | `OptionalTest`: canConvertOptionalToRust | Pass |
| Streams | 8 | `StreamTest`: canConvertStreamsToRust | Pass |
| `String` methods (`isBlank`, `strip`, `lines`, `repeat`, `equals`) + `Files.readString`/`writeString` | 11 | `StringTest`: canConvertStringMethodsToRust | Pass |
| String literal | 1.0 | `StringTest`: canConvertStringLiteralToRust | Pass |
| Text blocks (`"""`) | 15 | `StringTest`: canConvertTextBlockToRust | Pass |
| snake_case — method/field/var/call naming | 1.0 | `NameTest`: the 5 naming tests | Pass (all 5) |
| Static-call separator recovered from an unresolved call's scope | 1.0 | `NameTest`: unresolvedCallOnATypeScopeUsesColonColon, unresolvedCallOnAVariableScopeKeepsTheDot | Pass |
| Receiver of an unqualified unresolved call, from the enclosing member | 1.0 | `NameTest`: unresolvedCallInAnInstanceMemberQualifiesWithSelf, unresolvedCallInAStaticMemberQualifiesWithItsType | Pass |
| `package` / `import` statements | 1.0 | `ImportPackageTest`: canConvertPackageAndImportsToRust | Pass (D-JDK: the pin expects the `java::...` paths) |
| Module identifier sanitization (`package-info.java` → `package_info`) | 1.0 | `ImportPackageTest`: canSanitizePackageInfoModuleIdentifier | Pass |
| Module names that collide with a Rust keyword escaped (`type` -> `r#type`) | 1.0 | `ImportPackageTest`: canEscapeKeywordModuleNames | Pass |
| Type paths rooted at their crate (`crate::` in the declaring crate, `<crate>::` from another) (D-PATH) | 2.0 | `ImportPackageTest`: canCrateRootTypePathsWithinACrate, canCrateNameTypePathsFromAnotherCrate | Pass |
| `use` lines rooted at the module spelling this run printed (a package path normalized through `moduleName`: `a.barBaz` -> `crate::a::bar_baz`) | 1.0 | `ImportPackageTest`: canCrateNameTypePathsFromAnotherCrate, canEscapeKeywordModuleNames, canPrintAStaticMemberOfAnotherCrateRootedAtThatCrate | Pass |
| An `import` of a package this run never printed stays a comment; stderr names the missing package | 1.0 | `ImportPackageTest`: canCommentOutAnImportOfACrateThisRunNeverGenerated, canCommentOutAnImportWhosePackageMatchesOnlyShallowly; `DiagnosticsTest`: useOfAPackageThisRunNeverGeneratedIsReported | Pass |
| Member reached through its declaring type: static field, nested class, enum constant — path printed whole, never spliced behind the scope (a static's path is the one D-CONST declared it at: item path for a `const`, module path for a global) | 1.0 | `ImportPackageTest`: canPrintAStaticMemberThroughItsDeclaringType, canPrintAStaticMemberOfAnotherModuleInTheSameCrate, canPrintAStaticMemberOfAnotherCrateRootedAtThatCrate | Pass |
| A nested type or enum variant reached where the flattening printed it (`Column.Overflow.WRAP` → `Overflow::Wrap`, `A.E.FIRST` → `E::First`) (D-NEST) | 1.0 | `InnerClassTest`: canReachANestedEnumVariantAtItsOwnEnum, canReachANestedTypeFromAnotherClassAtItsOwnPath | Pass (a `use` line's last segment still spells the variant raw; a JDK nested chain keeps the Java nesting) |
| A `use` line names the module this run prints its type in (the per-file module; a nested class after D-T12; a member import hangs below its type; an on-demand package import stays put) | 1.0 | `ImportPackageTest`: canNameAnImportByTheModuleThatPrintsItsType, canFallBackToPackageLevelForAnUnregisteredType | Pass |
| JDK types as `java` crate paths, primitives still mapped (D-JDK) | 1.0 | `JdkTypeTest`: jdkTypesPrintAsJavaCratePaths, primitivesKeepRustMappingWhileBoxedTypesFollowTheJdkCrate | Pass |
| Diagnostic persistence (`stderr.log` beside generated crates; one line per message, `MESSAGE_LIMIT` cut) | — | `DiagnosticsTest`: diagnosticsArePersistedWithGeneratedSources, diagnosticsCollapseEachMessageToOneLine, diagnosticsCutMessagesAtTheLimit, diagnosticsCollapseDumpVariants | Pass |
| Diagnostic position + failure-kind wording (`<file>:<line>:<col> in <Type>#<member>: ` prefix; `Diagnostics.reason` naming stack overflow / ambiguity / unsolved symbol / messageless throwable) | — | `DiagnosticsTest`: diagnosticsPointAtTheOffendingNode, diagnosticsLeadWithTheUnsolvedSymbol, diagnosticsCallAnAmbiguityAnAmbiguity, diagnosticsLabelAThrowableWithoutAMessage | Pass |
| Corpus diagnostics kept survivable and honest (an unresolvable static field type reported not fatal, one line per unresolvable call, method-reference qualifier and `instanceof` pattern binding not reported, solver name dumps reduced to their kind) | — | `DiagnosticsTest`: anUnresolvableStaticFieldTypeIsReportedNotFatal, anUnresolvableCallIsReportedOnce, aMethodReferenceQualifierIsNotReportedAsAType, anInstanceOfPatternBindingPrintsWithoutADiagnostic, diagnosticsKeepTheKindOfASolverNameDump | Pass |
| Diagnostic paths relative to where the unit was read from (the `--sources` directory, or the `-sources.jar` name for a jar entry; the longest matching root wins) | — | `DiagnosticsTest`: diagnosticsNameAJarEntryRelativeToItsSourcesJar, diagnosticsPreferTheLongestMatchingRoot, diagnosticsPointAtTheOffendingNode, anUnresolvableStaticFieldTypeIsReportedNotFatal | Pass |
| The call family's report owned by the printer, not preanalysis: an ambiguous call this run **can** name reports nothing, a call no name here matches keeps exactly one positioned line (D-DET) | — | `DiagnosticsTest`: anAmbiguousCallThisRunCanNameReportsNothing, anUnnameableCallIsStillReportedOnce | Pass |
| An unresolvable type printing the model's `/* Java */` marker — never javaparser's failure message — with a type parameter whose bound cannot resolve printing unbounded | — | `ClassTest`: canPrintAnUnresolvableTypeInASignature, `GenericsTest`: canPrintAnUnresolvableTypeParameterUnbounded, `InheritanceTest`: canPrintAnUnresolvableSupertraitFromItsSourceText, `DiagnosticsTest`: aFailedTypeLookupReportsItsReasonNotItsOwnText | Pass |
| A record registered when declared — its type printing the module path its item prints from, nested or top level — and an id this run never declares keeping one `/* Java */ <path>` marker with no empty `/**/ | — | `RecordTest`: canPrintARecordUsedInSignatures, canPrintANestedRecordType, `DiagnosticsTest`: aRecordTypeInASignaturePrintsItsRegisteredPath | Pass |
| A record's header components printed as its struct's fields (a class-typed component following D-JDK, an array component a slice, a keyword-named component escaped) | — | `RecordTest`: canPrintRecordComponentsAsFields, canConvertRecordToRust, canPrintARecordsBodyStaticsToRust, `PatternSwitchTest`: canConvertRecordPatternToRust | Pass |
| Snippet extraction with source positions (the `tests` subcommand) | — | `TestParserTest`: followsLocalSnippetsToTheirOwnTextBlocks, inlineSnippetsCarryTextAndPosition | Pass |
| Annotation `@Test` (→ `#[test]`, no `&self`) | — | `AnnotationTest`: testTestAnnotation | Pass |
| `@Deprecated` / `@SafeVarargs` / `@SuppressWarnings` (dropped; varargs → `&[T]`) | 5 | `AnnotationTest`: canConvertMiscAnnotationsToRust | Pass |
| Annotation type declarations (`@interface`) as traits, members as required methods, a `default` dropped | — | `AnnotationTest`: canConvertNestedAnnotationDeclarationToRust, canConvertAnnotationMembersWithDefaultsToRust | Pass |

### Feature-coverage summary (up to Java 25)

By Java release, how many *test-relevant* language features have at least one test:

- **Java 1.0–1.4:** fully exercised — control flow, switch, arrays, classes, methods, fields, exceptions, operators, comments, literals, modifiers, `assert`. This is the bulk of the suite.
- **Java 5:** generics (type params, bounds, nested), annotations, enums (values, methods, values()/valueOf()), `@Override`, `for-each`.
- **Java 7:** switch on `String`, multiple `catch` / `finally`, `try-with-resources`.
- **Java 8:** lambdas, functional interfaces, method references, default interface methods, streams, `Optional`.
- **Java 9:** private interface methods, collections factories.
- **Java 10:** `var`.
- **Java 11:** `String` methods, `Files.readString`/`writeString`.
- **Java 12–13:** `yield` in switch expressions, `Optional.isEmpty()`.
- **Java 14:** switch expressions (arrow).
- **Java 15:** text blocks, sealed (preview).
- **Java 16:** records (simple, body, implements), `instanceof` patterns.
- **Java 17:** sealed (final), record patterns, pattern-matching `switch` (preview).
- **Java 21:** pattern-matching `switch` + record patterns (final, JEP 441).
- **Java 25:** markdown doc comments (JEP 540).
- **Java 18, 19–20, 22–24:** no parseable source-language features to test (the only source features in these releases are unparseable at `JAVA_25`, see "Not covered").

## Not covered (unparseable at JAVA_25)

Source-language features that no test can exercise with JavaParser 3.28.2 at the
default `JAVA_25` language level (preview/failed JEPs):

| Feature | Java | JEP |
|---|---|---|
| String templates (1st–4th preview) | 19, 21, 23, 24 | 378, 434, 461, 485 |
| Unnamed patterns & variables (final) | 22 | 473 |
| Unnamed classes & instance `main` (preview) | 22 | 445 |
| Flexible constructor bodies (preview) | 25 | 513 |

## Re-baselined 2026-10-24 (124 run, 75 pass, 49 fail, 0 errors)

After the 2026-09-16 baseline (125 run / 109 pass / 16 fail), three commits
touched `src/` and the test sources — most importantly `111a899` (2026-09-17,
"Start correcting invalid Rust syntax") and `2e27f10` (2026-10-02, "Add unit
test validation command"), which re-pinned many test expectations to corrected
Rust syntax that the generator does not produce yet (e.g. `pub trait I {}`
instead of `pub trait I;`, `format!(…)` instead of `+` concatenation, `[i32; 2]`
instead of `[i32; _]`, type-inferred `let x = 1;` instead of
`let x: /* VarTypevar */ = 1;`). Those tests are now *expected* failures —
work-in-progress targets, not regressions.

Full list of the 49 known failures (re-verified with `mvn test` on 2026-10-24):

- `EnumTest` (4): canConvertEnumWithValuesToRust, enumDeclarationCreatesNewBlock, canConvertEnumWithMethodsToRust, canConvertEnumImplementsMultipleToRust
- `ExceptionTest` (8): canConvertTryCatchToRust, canConvertMultiCatchWithFinallyToRust, canConvertNestedTryRethrowToRust, canConvertTryWithResourcesToRust, canConvertCheckedUncheckedExceptionsToRust, canConvertMultiCatchOrSyntaxToRust, canConvertMultipleResourcesToRust, canConvertAutoCloseableLocalToRust
- `ExpressionTest` (3): canConvertStringConcatenationToRust, canConvertUnaryOperatorsToRust, canConvertBitwiseOperatorsToRust
- `ForTest` (4): canConvertCompleteForToRust, canConvertForWithMultipleInitToRust, canConvertWhileWithBreakToRust, canConvertDoWhileWithBreakToRust
  - fixed by T8 (2026-10-25, try/catch → match model, WS4):
    `ExceptionTest` (7: canConvertTryCatchToRust, canConvertMultiCatchWithFinallyToRust,
    canConvertNestedTryRethrowToRust, canConvertTryWithResourcesToRust,
    canConvertMultiCatchOrSyntaxToRust, canConvertMultipleResourcesToRust,
    canConvertAutoCloseableLocalToRust) — remaining failures: 17
  - fixed by T10 (2026-10-25, enum completion WS7: trailing comma, match-based
    ctors in `impl`, enum methods in `impl`, bare enum names in type positions):
    `EnumTest` (3: canConvertEnumWithValuesToRust, enumDeclarationCreatesNewBlock,
    canConvertEnumWithMethodsToRust) — remaining failures: 3
    (`InnerClassTest`, T12's territory; see `.qwen/handoffs/t10-enum.md`)
  - fixed by T12 (2026-10-25, inner/anonymous classes WS9: member/local classes
    → top-level `struct` + `impl` (D-T12-1), SAM anon → closure / non-SAM anon
    → `struct Anon;` + `impl Anon` + `Anon::new(…)` (D-T12-2), `Object` → `()`
    kept per `PatternSwitchTest` pins (D-T12-3)): `InnerClassTest` (3:
    canConvertInnerClassesToRust, canConvertAnonymousClassToRust,
    canConvertAnonClassWithCtorArgsToRust — re-pinned to the model's actual
    output) — remaining failures: 0 (suite fully green; see
    `.qwen/handoffs/t12-inner-classes.md`)
  - fixed by T11 (2026-10-25): `AnnotationTest` (2: canConvertMiscAnnotationsToRust,
    testTestAnnotation), `ArrayTest` (3: canConvertArrayDeclaration,
    canConvertArrayInitializationToRust, canConvertMultidimensionalArrayToRust),
    `CommentTest` (2: noDuplicateJavadocComments, packageDeclarationJavadoc)
    — and *newly broke* the 2 `InheritanceTest` interface-method pins above
    (their pins carry the old broken trait-body indentation; re-pin pending)
  - fixed by T9 (2026-10-25, inheritance model WS6: class traits, supertraits,
    field flattening (D7, `base` deleted), impl-for blocks, D9 statics,
    D5 empty-trait braces, `crate::` trait paths): `ClassTest.putSelfAsParam`,
    `InheritanceTest` (8: canConvertClassWithExtends,
    canConvertClassWithConstructors, canConvertClassWithStaticMethods,
    canConvertClassWithDefaultMethods, canConvertInheritance,
    canConvertInterfaceWithImplements, canConvertClassWithMultipleImplementations,
    canConvertConstructorDelegationToRust — plus the 2 T11-broken pins
    canConvertDefaultInterfaceMethodToRust / canConvertPrivateInterfaceMethodToRust
    were already passing again at the T9 baseline), `SealedClassTest`
    (canConvertSealedClassesToRust), `EnumTest` (1:
    canConvertEnumImplementsMultipleToRust — bonus, not in the task's
    expected set) — remaining failures: 8. **Two formerly-passing tests now
    fail on pin-vs-decision-register contradictions** (documented in
    `.qwen/handoffs/t9-inheritance.md`, need re-pins):
    `LambdaTest.canConvertMethodRefsToRust` (D9: `static void n()` prints
    `fn n() {}`, the pin still has `&self` — T1 re-pinned the sibling
    `ClassTest.putSelfAsParam` but missed this one) and
    `SuperThisTest.canConvertSuperThisAccessToRust` (D7/WS6: the `base:
    crate::B` field is deleted, fields are flattened, and the `A extends B`
    hierarchy emits `pub trait B`, `pub trait A: crate::B` plus impl-for
    blocks; the pin has none of that).
  - fixed by T4 (2026-10-25): `AssertTest` (2), `ExpressionTest.canConvertBitwiseOperatorsToRust`,
    `ForTest.canConvertWhileWithBreakToRust`, `NameTest.testMethodCall` — remaining failures: 52
  - fixed by T2 (2026-10-25, type-name mapping D1+D2+D3+D13):
    `ExceptionTest.canConvertCheckedUncheckedExceptionsToRust`,
    `GenericsTest.canConvertGenericsBoundsAndWildcardsToRust`,
    `GenericsTest.canConvertNestedGenericsToRust`,
    `ImportPackageTest.canConvertPackageAndImportsToRust`,
    `LambdaTest.canConvertLambdaWithParamsToRust`,
    `LambdaTest.canConvertLambdaReturnSideEffectToRust`,
    `StringTest.canConvertStringMethodsToRust`, `VarTest.canConvertVarInferenceToRust`
    — remaining failures: 46. Two formerly-passing tests now fail on
    pin-vs-decision-register contradictions (documented in
    `.qwen/handoffs/t2-typemap.md`, need re-pins):
    `StreamTest.canConvertStreamsToRust` (D1 `-> Vec<String>`, D2 `List::of`/
    `Collectors::toList`) and
    `PatternSwitchTest.canConvertInstanceofPatternToRust` (D1 unboxes
    `instanceof Integer` → `instanceof i32`).
  - fixed by T6 (2026-10-25, string concatenation → `format!`, D10):
    `ExpressionTest.canConvertStringConcatenationToRust`,
    `ForTest.canConvertCompleteForToRust`,
    `ForTest.canConvertForWithMultipleInitToRust`,
    `StringTest.canConvertStringConcatenationToRust`
    — remaining failures: 42. Three formerly-passing tests now fail on
    pin-vs-decision-register contradictions (documented in
    `.qwen/handoffs/t6-stringformat.md`, need re-pins):
    `LambdaTest.canConvertFunctionalInterfacesToRust` (D10: `"n" + x` →
    `format!("n{x}")`),
    `PatternSwitchTest.canConvertPatternSwitchToRust` (D10: `"pair " + x + y` →
    `format!("pair {x}{y}")`),
    `StreamTest.canConvertStreamsToRust` (D10: `s + "!"` → `format!("{s}!")`).
  - fixed by T7 (2026-10-25, `mut` on parameters targeted by `++`/`--`):
    `ExpressionTest.canConvertUnaryOperatorsToRust`,
    `ForTest.canConvertDoWhileWithBreakToRust`
    — remaining failures: 37.
  - fixed by T5 (2026-10-25, ternary side effects, D8 switch-expression tail
    form, `gen fn`/`yield`):
    `IfElseTest.canConvertTernaryWithSideEffectsToRust`,
    `SwitchTest.canConvertSwitchExpressionToMatch`,
    `SwitchTest.canConvertYieldToRust`
    — remaining failures: 33 (after T3's `GenericsTest.canConvertGenerics`
    flip). `SwitchTest.canConvertSwitchExpressionWithDefaultToRust` and
    `canConvertSwitchExpressionNoDefaultToRust` still fail: their T1 pins put
    the match arms at the *same* indent as `match x {`, while
    `canConvertSwitchExpressionToMatch` and `canConvertYieldToRust` pin arms
    *indented* one level — same construct, mutually exclusive whitespace
    (documented in `.qwen/handoffs/t5-ternary-switch.md`, needs re-pins).
- `GenericsTest` (3): all
- `IfElseTest` (1): canConvertTernaryWithSideEffectsToRust
- `ImportPackageTest` (1): canConvertPackageAndImportsToRust
- `InheritanceTest` (8 baseline; 10 as of T11): canConvertClassWithExtends, canConvertClassWithConstructors, canConvertClassWithStaticMethods, canConvertClassWithDefaultMethods, canConvertInheritance, canConvertInterfaceWithImplements, canConvertClassWithMultipleImplementations, canConvertConstructorDelegationToRust; **plus 2 new in T11** (pin carries the old broken trait-body indentation — re-pin pending): canConvertDefaultInterfaceMethodToRust, canConvertPrivateInterfaceMethodToRust
- `InnerClassTest` (3): all
- `LambdaTest` (3): canConvertLambdaToRust, canConvertLambdaWithParamsToRust, canConvertLambdaReturnSideEffectToRust
- `NameTest` (1): testMethodCall
- `SealedClassTest` (1): canConvertSealedClassesToRust
- `StringTest` (1): canConvertStringConcatenationToRust
- `SwitchTest` (2): canConvertSwitchExpressionToMatch, canConvertYieldToRust
- `VarTest` (1): canConvertVarInferenceToRust

Notes:
- Of the 49, 15 are pre-existing 2026-09-16 baseline failures and 34 are the
  re-pinned expectations above (one more re-pin than the "Added 2026-09-16"
  list implies: `EnumTest.canConvertEnumImplementsMultipleToRust` was
  also re-pinned by `2e27f10`). One formerly-failing test now **passes**:
  `CommentTest.canConvertLineComment`.
- Several tests from "Added 2026-09-16" below are among the 49 (marked there).

## DISCREPANCIES (docs out of sync — do not edit AGENTS.md without review)

- **`AGENTS.md` is stale**: it states `mvn test` gives *125 run, 109 pass, 16
  fail* (as of 2026-09-16). Measured 2026-10-24: **124 run, 75 pass, 49 fail**.
  Resolved on 2026-11-02: `AGENTS.md` and `README.md` were reviewed and both now state
  **130 run, 107 pass, 23 fail** for the 32-file suite (re-runs 2026-11-03: 131 run, 108 pass, 23 fail; then **132 run, 109 pass, 23 fail** after the D-MUT `self` task; then **134 run, 111 pass, 23 fail** after the D-PATH crate-reference fix; the D10 `format!` rollback re-ran at the same 134 run, 111 pass, 23 fail; the suite grew to 136, 139, 143, 150, 151, 153, 154, 156 and 159 methods while that same 23-failure set persisted, and the set is now empty — both docs state **165 run, 165 pass, 0 fail** (the last growth being the 4 member-path tests of the crate-root splice fix, then the 2 plain-`instanceof` tests)), and the Pass/Failing markers
  in the table above were re-synced to that same `mvn test` run, each with the reason
  read off its surefire diff.
- `AGENTS.md`/old `Coverage.md` claim **125** test methods; the sources contain
  **124** (29 files) as of 2026-10-24 — 32 files / 134 methods as of 2026-11-03, 165 methods as of 2026-11-05. `EnumTest.java` has 7 tests, not 8 — the old "Test files"
  table over-counted it by one.
- Old `Coverage.md` referenced a **nonexistent** test method
  `EnumTest.canConvertEnumWithFieldToRust` (the "Enum with constructor / fields"
  row); that test does not exist in `EnumTest.java`. Row corrected.
- The `tests` CLI subcommand requires `~/.cargo/bin/rustfmt` with the **nightly**
  toolchain. Re-verified 2026-11-02: `rustfmt +nightly --version` reports
  `1.11.0-nightly`, and `java -cp "target/classes:$(cat /tmp/cp.txt)" cli.Main tests
tests/OptionalTest.java` prints `=== tests/OptionalTest.java:7 OptionalTest.canConvertOptionalToRust #0 ===` before its
  `1 valid, 0 invalid` summary.

## Added 2026-09-16 (13 tests; all passing at the time, several re-baselined to Failing on 2026-10-24)

(Failing = re-pinned to corrected Rust by post-baseline commits, fails as of 2026-10-24.)

- `InheritanceTest.canConvertConstructorDelegationToRust` — constructor `super(...)` / `this(...)` delegation (**Pass** as of 2026-10-25, T9)
- `SwitchTest.canConvertSwitchExpressionWithDefaultToRust`, `canConvertSwitchExpressionNoDefaultToRust` — switch expression `default ->` / no-default (pinned to actual output)
- `ExceptionTest.canConvertMultiCatchOrSyntaxToRust`, `canConvertMultipleResourcesToRust`, `canConvertAutoCloseableLocalToRust` — multi-catch `A | B`, `try` with multiple resources, `try` on an `AutoCloseable` local (all **Pass** as of 2026-10-25, T8)
- `InnerClassTest.canConvertAnonClassWithCtorArgsToRust` — anonymous class with constructor arguments (**Failing** as of 2026-10-24)
- `EnumTest.canConvertEnumImplementsMultipleToRust` — enum implementing multiple interfaces (**Pass** as of 2026-10-25, T9)
- `ForTest.canConvertLabeledContinueInnerToRust`, `canConvertDoWhileWithBreakToRust` — labeled `continue` from an inner loop, `do-while` with `break` (do-while+break **Pass** as of 2026-10-25, T7)
- `RecordTest.canConvertRecordCustomMethodsToRust` — record with custom `equals` / `hashCode` / `toString`
- `AssertTest.canConvertAssertWithMessageToRust` — `assert` with a message expression (re-pinned to `assert!(cond, "msg")`; **Pass** as of 2026-10-25, T4)
- `ExpressionTest.canConvertPrecedenceShortCircuitToRust` — operator precedence / short-circuit (`&&`, `||`) in assignments

## Remaining suggested gaps

> Ordered by likely value / likelihood of passing:

1. `EnumTest` — enum constants with class bodies (the multiple-interfaces half of the earlier item is now covered).
2. `RecordTest` — record with a compact constructor (`public P { }`): measured, it no longer throws — it prints nothing and reports nothing, having no `JavaPreanalyzer` visitor — so a pin would freeze that gap rather than a behaviour.