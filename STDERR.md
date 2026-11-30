# STDERR — where the transpiler's diagnostics come from

The pipeline never aborts on an unresolvable construct: each printing site catches and reports through
`Diagnostics` (`src/java2rust/Diagnostics.java`). Messages go to stderr as they are raised, and
`JavaTranspiler.generate` writes the collected set to `stderr.log` beside the generated crates
(`src/java2rust/JavaTranspiler.java:198`). This file maps what those messages are, which are already
handled, and which are open.

## Measuring it

Run the corpus the `pom.xml` `exec` configuration runs, keeping the log out of the repo:

```bash
mvn -q compile dependency:build-classpath -Dmdep.outputFile=/tmp/cp.txt
java -cp "target/classes:$(cat /tmp/cp.txt)" cli.Main transpile /tmp/j2r_out \
	--sources . --maven com.github.javaparser:javaparser-core:3.28.2 \
	--maven org.apache.commons:commons-lang3:3.20.0 \
	--maven com.github.javaparser:javaparser-symbol-solver-core:3.28.2 \
	--maven info.picocli:picocli:4.7.7
wc -l /tmp/j2r_out/stderr.log
```

Corpus = this project + the four Maven crates whose `-sources.jar`s the README command passes: `javaparser-core`, `commons-lang3`, `javaparser-symbol-solver-core`, `picocli`. The transpiler transpiles itself, so its own sources are part of the input — relevant below. (The tracked `generated/` snapshot is re-generated on every task that touches `src/` by the command the pom itself configures — `mvn -q compile exec:java`, the same four `-sources.jar`s — so `generated/stderr.log` is current with `src/`; that route is not byte-identical to the recipe above, though, so compare route to route.)


`wc -l` only counts diagnostics while each line still names a construct once. Since 2026-11-05 a line also names
the node it came from, so dedup no longer collapses a category to one line and the log lists every occurrence —
which is what makes the counts below real. To count *categories*, strip the position prefix first:

```bash
sed -E 's#^[^ ]+\.java:[0-9]+:[0-9]+ in [^:]+: ##' /tmp/j2r_out/stderr.log \
	| sed -E "s/'[^']*'/X/g" | sed -E 's#[0-9]+#N#g' | cut -c1-66 | sort | uniq -c | sort -rn
```

| | messages | log lines |
|---|---|---|
| before this task (2026-11-04) | 529 | 9532 |
| after one-line messages | 297 | 297 |
| after positions (2026-11-05, 3 sources) | 1208 | 1208 |
| corpus with all 4 sources, before the noise fixes | 2751 | 2751 |
| after the noise fixes (2026-11-05, 4 sources) | 1335 | 1335 |
| after relative paths (2026-11-05, 4 sources) | 1333 | 1333 |
| after a member's path printed whole (2026-11-05, 4 sources) | 1332 | 1332 |
| after Java `instanceof` printed as a java-crate call (2026-11-05, 4 sources) | 1343 | 1343 |
| after the slice-site array value (2026-11-05, 4 sources) | 1433 | 1433 |
| after the initializer-block print (2026-11-05, 4 sources) | 1463 | 1463 |
| after an unresolvable type keeps the unknown-type marker (2026-11-05, 4 sources) | 1464 | 1464 |
| after a record registers its item (2026-11-05, 4 sources) | 1462 | 1462 |
| after a partly parsed unit keeps its solver (2026-11-05, 4 sources) | 1456 | 1456 |
| after a record body renders its members (2026-11-05, 4 sources) | 1453 | 1453 |
| after a record prints its components as fields (2026-11-05, 4 sources) | 1459 | 1459 |
| after a record prints its interface impl-for blocks (2026-11-05, 4 sources) | 1458 | 1458 |
| after an annotation prints as a trait with its members (2026-11-05, 4 sources) | 1558 | 1558 |
| after an ambiguous call propagates from this run's candidates (2026-11-05, 4 sources) | 1085 | 1085 |
| after a static member reached where D-CONST declared it (2026-11-05, 4 sources) | 1085 | 1085 |
| after a nested member prints where the flattening declared it (2026-11-05, 4 sources) | 957 | 957 |

Passing the two extra `-sources.jar`s roughly doubles the corpus line count before anything else is fixed — the
symbol-solver-core and picocli sources are analysed like any other crate — and quick wins 6-10 bring it down to
1,335 and quick win 11 to 1,333 (see the table under "What the current corpus log is"). Better *wording* does not
shrink the log: with positions on every line, `Diagnostics.error`'s dedup is per occurrence, so a category keeps one line
per node. Shortening that line's prefix (11) changes the dedup key rather than the set of reports, so category counts
shift by a few lines while the total barely moves.

9033 of those 9532 lines were not messages at all: javaparser's resolution exceptions embed whole node
dumps, so one diagnostic ran to hundreds of lines (`}`, `*`, `typeSolver=…`, `if (array == null) {` were the
most frequent "lines" in the old log.

## Quick wins applied

1. **One line per diagnostic.** `Diagnostics.oneLine` collapses every whitespace run (a dumped node's newlines
   included) to a single space and cuts past `Diagnostics.MESSAGE_LIMIT` (400) with an ellipsis; both stderr and
   `stderr.log` print that form, and dedup keys on it — two dumps differing only past the cut are stored once.
   `log()` never contains a message spanning lines again. Covered by
   `DiagnosticsTest.diagnosticsCollapseEachMessageToOneLine`, `diagnosticsCutMessagesAtTheLimit`,
   `diagnosticsCollapseDumpVariants`.
2. **`error` instead of `errorEveryTime` where the message names the construct.** The catch sites keyed by a
   construct or symbol (`JavaPreanalyzer` 140/212/224/228/241/342/385, `RustVisitor` 295/551/554/558/560/798/876/886/895/897/937/1442,
   `TypeInfo` 222/254, `MethodInfo` 111, `TypeMapper` 25/91) now dedup: the same unresolvable construct repeats
   across the corpus, so 529 printed messages became 297 distinct ones. `errorEveryTime` stays for per-file
   events, where each occurrence is a different file and the count matters: `cli/Main.java` 52/62/86 (source
   resolution, per-file analysis, writing), `RustPackage.java:283`, `JavaTranspiler.java:264`.
3. **`JavaPreanalyzer.visit(ThrowStmt)` null frame.** `functions` holds a `null` frame for lambdas
   (`DeclVisitor.java:447`), so `functions.peek()` was null and `method.thrown()` threw
   `Cannot invoke "java2rust.FunctionInfo.thrown()" because "method" is null` (2 log lines). The frame is now
   checked: a throw outside any frame simply has no `thrown(…)...` list to record.
4. **`RustVisitor.visit(NameExpr)` parameter branch.** `this.method` is null when an expression prints outside a
   method body (`JavaTranspiler.describe(Expression)`, line 230) — `params()` then threw
   `Cannot invoke "java2rust.FunctionInfo.params()" because "this.method" is null`. The branch is guarded, and the
   mismatch message lost its node dumps (the trailing `method: %s` arguments printed the parameter node *and* the
   whole `FunctionInfo`): the mismatch message is now `'x' is a parameter of another declaration: this body sits
   in a nested one the printed signature does not cover`, prefixed with the node position (item 5 below).
5. **Positions, and the failure kind named.** A diagnostic about a node now leads with
   `<file>:<line>:<column> in <Type>#<member>: ` — the unit's file comes from the `RustData.UNIT_PATH` key that
   `RustUnit` puts on the parsed `CompilationUnit` (so it survives analysis), the position from the node's own
   `getRange()`, and the member by walking up to the innermost method/constructor/initializer and then to the
   enclosing type. Positions are stored by default — there is no `setStorePositions` in javaparser 3.28.2, and
   `Node.getRange()` already returns a `Range` (`begin.line`/`begin.column`, 1-based, a tab counting as one
   column). `Diagnostics.reason(Throwable)` names the kind of failure instead of forwarding javaparser's text:
   a `StackOverflowError`, a `MethodAmbiguityException`, and an `UnsolvedSymbolException` each get a sentence,
   the decisive symbol leading when it is a bare name (`'foo' is unknown to the symbol solver: …`) and javaparser
   keeping its own wording when it wrote a whole sentence itself (`the symbol solver gave up: We are unable to
   find the method declaration corresponding to foo()`). Covered by
   `DiagnosticsTest.diagnosticsPointAtTheOffendingNode`, `diagnosticsLeadWithTheUnsolvedSymbol`,
   `diagnosticsCallAnAmbiguityAnAmbiguity`, `diagnosticsLabelAThrowableWithoutAMessage`,
   `diagnosticsKeepTheKindOfASolverNameDump`.
6. **An unresolvable static field type is reported, not fatal.** `StaticInfo.analyze` asks
   `JavaParserFieldDeclaration.getType()`, and javaparser converts a field's type *recursively* —
   `JavaParserFacade.convert` overflows on a self-referential static type, and nothing between there and `main`
   caught it: the run exited 1 with a JVM stack trace and **no `stderr.log` at all**, which is what blocked adding
   the two extra `-sources.jar`s. The lookup now sits in a `try` (`StaticInfo.describeType`): one diagnostic
   (`Cannot resolve the declared type of this static field: …`) and the field prints with the type read off the
   AST. Covered by `DiagnosticsTest.anUnresolvableStaticFieldTypeIsReportedNotFatal`.
7. **One line per unresolvable call.** The call graph (`JavaPreanalyzer.visit(MethodCallExpr)`) and the printer
   (`RustVisitor.visit(MethodCallExpr)`) reported the same failure in different words, so the set kept both. They
   now share one message — `Cannot resolve this call of '<name>' (<N> argument(s)): <reason>` — and the set's dedup
   folds the pair. Covered by `anUnresolvableCallIsReportedOnce`.
8. **A `catch` arm binds the Java parameter's own name.** `visit(TryStmt)` printed `Err(e @ <Type>)` whatever the
   source called it, and `FunctionInfo.params()` — which lists lambda parameters, not `catch` ones — then reported
   every use as "a parameter of another declaration": 286 of the corpus's 1,585 lines were `catch (Exception <name>)`
   in the generated crates. The arm keeps that name (its `@ <Type>` "filter" parses under rustfmt while rustc treats
   `@ <Type>` as a second pattern binding — the filter is the arm's
   `if java::lang::instance_of::<Type>(<name>)` guard now, see the section at the end of this file), and the report
   is skipped when the name's
   parent is a `CatchClause` or a `LambdaExpr` — both are bound by their own printed form. Covered by
   `ExceptionTest.canConvertCatchParameterNameToRust`; the 70 lines that remain are the real gap (anonymous-class
   bodies, see the table).
9. **Silence where the printer already falls back.** Two families reported a type lookup the printing site recovers
   from anyway: javaparser stores a method reference's left-hand side as a `ClassOrInterfaceType` **under a
   `TypeExpr`**, so `r::addOrphanComment` asks the solver to resolve the *variable* `r` as a type (102 corpus lines
   for that one qualifier), and an `instanceof` pattern binding resolves to `JavaParserTypePatternDeclaration`,
   which has nowhere to be bound by the printed `instanceof` — its uses printed fine while each one reported "a kind
   of declaration the printer does not handle" (92 corpus lines, and the message showed `resolved.getType()`, a
   `ReferenceType{…}` dump, rather than the kind). Both now print without a diagnostic; the remaining `NameExpr`
   fallback names the declaration class instead. Covered by `aMethodReferenceQualifierIsNotReportedAsAType`,
   `anInstanceOfPatternBindingPrintsWithoutADiagnostic`.
10. **`reason` names the throwable, and reduces javaparser's name-only dumps.** `ContextHelper:52` throws
    `typeDeclaration.toString()` (an identity dump such as `…JavaParserAnnotationDeclaration@76ba9e72`) and
    `MethodCallExprContext:646` a `getClass().getCanonicalName()`: such a message states no failure beyond the kind
    the solver could not use, so `reason` prints `the solver reached <Kind>, which it cannot use here` and drops the
    per-object hash (238 corpus lines, 237 of them the same `JavaParserAnnotationDeclaration` — one root cause, not
    238). Any other message is prefixed with its class — `IllegalArgumentException with no message`,
    `UnsupportedOperationException: Unknown node type: ObjectCreationExpr` — so a reader can tell a solver refusal
    from an unbound name. Covered by `diagnosticsLabelAThrowableWithoutAMessage` (now expects `IllegalStateException:
    bad state`), `diagnosticsKeepTheKindOfASolverNameDump`.
11. **A diagnostic's path is relative to where its unit was read from.** The position prefix led with the absolute
    file — `/Users/…/java-java2rust/src/java2rust/RustCalls.java:21:3`, and for a jar entry the whole `~/.m2`
    chain (`/Users/…/.m2/repository/info/picocli/picocli/4.7.7/picocli-4.7.7-sources.jar/picocli/CommandLine.java:14934:100`):
    175 characters of path per line on average, in a log whose messages are cut at 400. `JavaTranspiler.addSourceDirectory`
    and `addSourceZip` now register the root that read the unit (`Diagnostics.sourceRoot`) and `Diagnostics.display`
    prints the path relative to the longest matching root, keeping a jar's own name in front of its entry: `src/java2rust/RustCalls.java:21:3`, `picocli-4.7.7-sources.jar/picocli/CommandLine.java:14934:100` — 100 characters on average.
    Nothing stops being reported: the corpus went 1,335 → 1,333 lines, and because ~75 more message characters survive the cut the dedup key changes, so the unresolvable-call category measures 395 → 406 and the ambiguity one 237 → 233. Covered by
    `DiagnosticsTest.diagnosticsNameAJarEntryRelativeToItsSourcesJar`, and the relative-path assertions in `diagnosticsPointAtTheOffendingNode` and `anUnresolvableStaticFieldTypeIsReportedNotFatal`.

> Better *wording* does not shorten the log: with positions on every line, `Diagnostics.error`'s dedup is per
> occurrence. Quick wins 6-9 removed lines because they stopped *reporting* failures that were already handled or
> were not failures at all; 10 made them readable and 11 shorter — 11 moved two lines and re-keyed the dedup without
> adding or removing a report.

## What the current corpus log is

> Re-measured on the 1,333-line corpus (4 sources, positions on, quick wins 6-11 applied). Each count below is a
> `grep -c` of the category's message shape with the position prefix stripped first — as in the recipe under
> "Measuring it" — rather than a row of that recipe's 66-character window: since quick win 11 a category can span
> several window rows, because more of each message survives `MESSAGE_LIMIT`. Measuring the old 1,335-line log the same
> way gives the pair of figures quick win 11 quotes. The 2026-11-04 shape (297 categories, `In <node class>:` prefixes)
> is recorded in the counts table above; the categories below are what the log holds now.
> **Re-measured on the 1,085-line log this build writes (2026-11-05, same 4 sources),** with whole-line `grep -c`
> on the `stderr.log` two launches of the tree now write identically. Counts are given for the committed
> `9238378` log (1,558 lines) beside two launches of HEAD's code (1,556 / 1,549) and two of this build (1,085 / 1,085):
> `Cannot resolve this call of` **1,010 / 1,008 / 1,001 → 537**, of which `several overloads match` **242 / 240 / 233 → 8**,
> `the solver reached <Kind>` **238 → 43** (42 still `JavaParserAnnotationDeclaration`, 1 a `com.github.javaparser.resolution…`
> type), `the symbol solver gave up` **98 → 82**, `is unknown to the symbol solver` **510 → 495**,
> `UnsupportedOperationException` **18 → 13** and the two `method reference` lines **2 → 0**. Every non-call family is
> identical across all five logs: recursion **158** (81 name + 71 field access + 6), `Cannot resolve this type` **56**,
> `no package` **94**, `Cannot analyze this` **28**, `Couldn't describe type` **19**, annotation defaults **100**,
> initializer blocks **19**, `Cannot resolve the declared type` **1**, `scoped name` **9**. **The drop is entirely the call
> family, and it is not better resolution:** `JavaPreanalyzer`'s `addCallee` catch is silent (the members of this run are still
> registering mid-preanalysis) and the printer reports a site only when `RustItem.candidates(n)` is empty, so a call whose
> printed name and arity match a member of the receiver's own chain never reaches the report — `Failable.tryWithResources(…)`
> at `Functions.java:632`, which HEAD reported as `UnsupportedOperationException: The type of a method reference expr
> depends on the position and its return value`, now prints `Failable::try_with_resources(…)?` and says nothing. Fewer
> lines therefore means fewer *reports* (and a `?` this run can justify), not a call the solver can suddenly bind.
> **The launch-to-launch drift band the rows below keep re-measuring is closed:** the HEAD pair above differs in 5 `.rs`
> files plus the log, while two launches of this build write byte-identical crates (`diff -rq` clean).
| lines | message | shape / root cause | status |
|---|---|---|---|
| 404 | `Cannot resolve this call of '<name>' (N argument(s)): '<name>' is unknown to the symbol solver: nothing of that name is in scope here` | an unqualified method name the solver cannot bind — javaparser's own sources and its adapters' helpers | open |
| 238 | `Cannot resolve this call of …: the solver reached <Kind>, which it cannot use here` | javaparser's context classes throw with only a class/declaration name in the message slot (quick win 10); 237 of the 238 are the same `JavaParserAnnotationDeclaration` (a **call** reaching an annotation declaration through the solver — the 237 are unchanged by the annotation-trait task, which only declares those types) | open, one root cause |
| 238 | `Cannot resolve this call of …: several overloads match — <candidates>` | `MethodAmbiguityException`: no most-applicable overload (lambdas, `.class` arguments, diamond calls) | open — and now **8** where the HEAD pair read 240 / 233 (see the 1,085-line note above): `RustItem.candidates` matches the call against the members this run registered, so a call of an overloaded member this file can name is decided and reported by the printer, not by the solver's ambiguity throw |
| 92 | `Cannot resolve this call of …: the symbol solver gave up: We are unable to find the method declaration corresponding to …` | the same overload gap, with `.class` literals: `findAncestor(ClassOrInterfaceDeclaration.class)` | open |
| 30 | `Cannot resolve this name / field access / call …: the resolution recursed until the stack ran out` (17 + 7 + 6) — was 158 (81 + 71 + 6) until a nested type / enum variant started answering at its own path | the `StackOverflowError` family — see the Recursion section | open |
| 70 | `'<name>' is a parameter of another declaration: this body sits in a nested one the printed signature does not cover` | anonymous-class bodies (`picocli`'s `render(Help help)`): `FunctionInfo.params()` is one stack, not a per-nested-declaration stack — the TODO in `RustVisitor.visit(NameExpr)` | open |
| 44 | `Cannot resolve this type '<name>'…` (39 unknown + 5 `which looks like a variable or a type parameter rather than a type`) | see the lowercase section; the 102 method-reference qualifiers are gone (quick win 9). The current 1,463-line log measures 56: the 12 new lines are one static block's body in `JavassistAnnotationMemberDeclaration#init`, whose `BooleanMemberValue`/`CharMemberValue`/… names are resolved for the first time now that the block's statements are analysed | open |
| 28 | `Cannot analyze this method/constructor/initializer: '<X>' is unknown to the symbol solver` | `CtClass`, `CtMethod`, `CtBehavior`, `CtField`, `ClassPool`, `SignatureAttribute.*`, `com.google.common.cache.Cache` — javassist/guava types that symbol-solver-core's sources reference and that have no sources in the corpus | corpus gap |
| 19 | `Couldn't describe type '<X>': '<X>' is unknown to the symbol solver` | the same javassist/guava names, reached through `TypeMapper`; since the solver-message fix their type position prints the model's `/* Java */ <name>` marker instead of the message | corpus gap |
| 0 | `Unknown identifier (not related to type solving) '<id>'` | the 4 picocli nested annotations were the last ids in this family: they are `AnnotationDeclaration`s, now registered as trait items (resolved 2026-11-05, see the section); the other 6 were records (resolved 2026-11-05) | resolved 2026-11-05 |
| 100 | `An annotation member's default value: Rust traits have no default, so it is dropped` | `JavaPreanalyzer.visit(AnnotationDeclaration)` → `AnnotationMemberInfo.render`: 100 members of picocli's nested `CommandLine.*` annotations declare `default …`, which Rust has no place for | by design, see the section |
| 0 | `<file>: parse problem: (line L,col C) <message>` | a unit javaparser could not fully parse; every file of the 4-source corpus parses cleanly, so the family is a guard rather than a corpus cost (see the parse-problem section) | resolved 2026-11-05 |
| 25 | `Cannot resolve this call …: UnsupportedOperationException: Unknown node type: ObjectCreationExpr` (18) / `IllegalArgumentException …` (7) | javaparser's facade rejects node kinds it does not model in that position | open |
| 9 | `Cannot resolve this scoped name '<a.b>' …` (6 gave up + 3 unknown) | a qualified name the solver cannot bind | open |
| 5 | `No param with index N. Number of params: N` (3) + `Unable to resolve method reference …` (1) + `The type of a method reference expr depends on the position and its return value` (1) | method-reference arity and inference in the solver | open |
| 1 | `Cannot resolve the declared type of this static field: the resolution recursed until the stack ran out` | quick win 6's guard: what used to be a fatal crash is now one line | open |
| 1 | `Cannot analyze this initializer: ClassCastException: class …ObjectCreationExpr cannot be cast to …BodyDeclaration` | see below | open |
| 19 | `A static initializer block: Rust has no equivalent, so its body is commented out` | an initializer block prints its body transpiled inside a comment; one report per block, on the block's own node (`in <Type>#init`) | reported by design (see the Initializer blocks section) |

A few lines end in `…`: that is the 400-char cut from quick win 1, not a formatting bug.

## Open investigations

### Unresolvable type names inside live signatures — resolved 2026-11-05

`TypeMapper.describeViaId` prints the unknown-type marker for a type id `NameRegistry` has no entry for, and
it used to trail an empty `/**/`. The 10 `Unknown identifier (not related to type solving)` lines on the
corpus split into two causes, and only one of them was ever an ordering problem — none:

```
src/java2rust/rust_item.rs:26:  pub fn new(name: &java::lang::String, module: &crate::java2rust::rust_package::RustPackage,
               visibility: &/* Java */ java2rust::RustVisibility /**/) -> …
src/cli/main.rs:129:      fn rustfmt(&self, input: &java::lang::String, test: &/* Java */ cli::TestParser::Test /**/) -> java::lang::String {
```

The six non-picocli ids were **records**: `RustSelf`, `RustVisibility`, `TypeMapper` are records declared at
package level, `Where`/`Test`/`Snippet` are records nested in `cli.TestParser`. `JavaPreanalyzer.visit(RecordDeclaration)`
built the item (so the record's own `struct` rendered) but never called `registry.register`, so `nameOf` returned
null for every use of the type — a field, parameter or return of `RustSelf` fell to `describeViaId`. The
file-order correlation was coincidence: the misses were records, the hits (e.g. `module: &crate::java2rust::rust_package::RustPackage`)
were classes. `JavaPreanalyzer` now registers every declaration kind it creates — records included (D-REC in `AGENTS.md`),
and `describeViaId` prints the bare D-MSG marker instead of the comment pair. The four fixed corpus signatures:

```
visibility: &crate::java2rust::rust_visibility::RustVisibility
r#self: crate::java2rust::rust_self::RustSelf
type_mapper: crate::java2rust::type_mapper::TypeMapper
r#where: &crate::cli::test_parser::Where … -> crate::cli::test_parser::Snippet
```

Measured over one corpus build with the same four sources: `/**/` 31 lines in 11 files → **0**; `/* Java */` 53
lines in 29 files → **30 lines in 21 files** (16 files / 19 lines in `javaparser_symbol_solver_core`, 4 in
`java_java2rust`); `Unknown identifier` 10 → **4**; `stderr.log` 1,464 → **1,462** lines, with `Cannot resolve this call
of` at 1,010 and `several overloads match` 238 → 242 inside that family's launch-to-launch drift band.

Two follow-ups stay open:

- **Annotation type declarations are never transpiled or registered** — picocli's nested
  `@interface Command { … }` types, 4 ids across 7 marker lines in `command_line.rs`; they now print
  `cmd: &/* Java */ picocli::CommandLine::Command,` with the marker standing but no comment pair.
- **A record body's members are dropped — resolved 2026-11-05**: `RustRender.renderRecord` returned at the
  struct header whenever `item.fields` was empty, which for a record is **always** (javaparser keeps the header components
  in `getParameters()`; `getFields()` is the body's), so the members were collected all along — `JavaPreanalyzer` reaches
  them through the shared `RustItem.method`/`RustItem.staticField` (`src/java2rust/RustItem.java:125`/`:112`, appending
  to the item's `methods`/`statics`) — while only `#[derive(Debug, Hash, Eq, PartialEq)] pub struct P;` printed, leaving
  static, the D-CONST `const`, the method and the `impl`-for block were all unreachable. The fix is in that one render
  (an empty field list now closes the header with `;` and rendering continues). Measured with HEAD's renderer restored:
  `RecordTest` **7 run, 4 failures → 0**; the suite 205/205; `stderr.log` **1,453** lines (in the 1,453-1,466 band);
  `generated/` 6 files, with `rust_self.rs`/`type_mapper.rs`/`test_parser.rs` — records of this project — printing their
  body members for the first time. The header **components** now print as fields too (resolved 2026-11-05):
  `JavaPreanalyzer.visit(RecordDeclaration)` adds one `ComponentFieldInfo` per `getParameters()` entry to `RustItem.fields`,
  so those `self.a` reads match a printed field (`RustVisibility`'s `String in` → `r#in: java::lang::String,`) and
  `stderr.log` moves 1,453 → 1,459 — every one-sided line in the ambiguous-overload drift family, no new site. One gap
  A record's **interfaces** now print the impl-for blocks a class gets (resolved 2026-11-05): `TypeInfo.analyzeRecord`
  reads `getInterfaces()` — `getAllInterfaces()` is javaparser's stub for a record declaration, `return null;` — inside
  `analyzeClass`'s try/catch, so `record Q(int a) implements Small, Big` prints `impl Small for Q {}` and `impl crate::Big
  for Q {}`, an unregistered JDK interface its path (`impl java::lang::Runnable for R {}`), and an unresolvable interface
  reports `Cannot resolve the interfaces this type implements: …` (2 lines, measured by pointing that call at `asClass()`
  — the family stays 0 on the corpus, where no record implements one: 7 record structs in 5 files). `stderr.log` only drifts
  here: 1,459 → **1,458** with the same code re-running at 1,455, all of it the ambiguous-overload shuffle (238 / 1,006
  now). An **annotation type declaration** is registered the same way now (resolved 2026-11-05): `JavaPreanalyzer.visit(AnnotationDeclaration)` + `RustPackage.annotation` + a `renderTrait` branch in `RustRender.render`, with a new
  `AnnotationMemberInfo` for the members javaparser keeps in `AnnotationMemberDeclaration` — never a `MethodDeclaration`, so
  `visit(MethodDeclaration)` never reaches them and registering the item alone printed `trait Command {}`. The 4 lines above
  and `command_line.rs`'s 7 marker lines are gone (**0**); a member's `default` adds a new family — 100 lines, all
  `picocli-4.7.7-sources.jar/picocli/CommandLine.java` — because Rust traits have no default a method can carry. `stderr.log`
  1,458 -> **1,558** = those 100 plus the ambiguous-overload drift (1,007 -> 1,010 / 239 -> 242), while the 237
  `JavaParserAnnotationDeclaration` **call** lines are untouched; an annotation member still has no `NameRegistry` entry
  (`ResolvedAnnotationMemberDeclaration` has no `getQualifiedSignature()`). The last record gap is a `CompactConstructorDeclaration` (`public P { }`): no `JavaPreanalyzer` visitor, so it prints
  nothing and reports nothing.

### A file javaparser cannot fully parse — 0 on the current corpus (resolved 2026-11-05)

`RustUnit` decides whether a file's nodes can resolve anything at all. javaparser stores the configured
`SymbolResolver` in the `CompilationUnit` inside a `result.ifSuccessful(…)` post-processor
(`ParserConfiguration.java:381`), so **one** validator complaint or recoverable syntax error strips resolution
from the whole file; the first `Node.resolve` of any type in it — `TranspilerTypeSolver.reload`, the first
statement of `preanalyze` — then throws `IllegalStateException: Symbol resolution not configured` and the run
dies. It was never records-specific: every partly parsed file did this, which is why the abort read as a record bug
rather than a parse-handling one.

The reproducer's construct is invalid Java too — `javac --release 25` answers `error: field declaration must be
static (consider replacing field with record component)` — so the fix is tolerance, not acceptance: re-attach the
configured solver to a partly parsed unit and report every `Problem`, as `<file>: parse problem: (line L,col C)
<message>` on stderr and `// FIXME: <message>` in the printed program (only the single-snippet harness renders
that). The snippet then prints the record with its body field and its use:

```
#[derive(Debug, Hash, Eq, PartialEq)]
pub struct Where {
	method: java::lang::String,
}

struct TestParser {
	r#where: crate::Where,
}
```

while a disk file declaring `package a;` prints `snippet: crate::a::a::Snippet,` beside that field and a
`stderr.log` holding only the parse-problem line.

Measured on the corpus with the same four sources: **0** `parse problem` lines — every corpus file parses fully —
and the 8 `// FIXME:` files are the pre-existing ones, unchanged. The log went 1,462 → **1,456** lines with
`Cannot resolve this call of` 1,010 → 1,004 and `several overloads match` 242 → 236, both inside that family's
drift band (earlier launches printed 1,466 / 1,464 / 1,462 / 1,453). A sorted-set diff of the two logs is 32 HEAD /
26 now one-sided lines, 31 + 25 of them that family and 1 line each side the `RustUnit.java` import shift (`:9:1` →
`:11:1`), so tolerating a partly parsed file costs nothing on real input: `git diff --numstat generated/` is four
files — `rust_unit.rs` 13/1 (this fix, transpiled), `array_utils.rs` 2/2 and `jar_type_solver.rs` 2/2 (that drift),
`stderr.log` 89/95 — and `array_utils.rs` keeps its 46 `ArrayUtils::clone(` (51 tree-wide), flat on both trees.

### Lowercase names in a type position — 38 on the current corpus

The names are variables, not types: `sw`, `thread`, `printer`, `printWriter`, `printStream`, `stampedLock`,
`readWriteLock`, `predicate`, `parser`, `parseResult`, `r`, `r1`, `typeParametersMap`, `transpiler`, `comments`,
`found`, `matcher`, `obj`, `nodeText`, `node`, `methods`. `UnsolvedSymbolException(name)` carries only that name,
so the old log could not say which construct held it — quick win 5 now prefixes every occurrence with file, line,
column and the enclosing member, and the site (`RustVisitor.visit(ClassOrInterfaceType)`) additionally says when the
name starts lowercase (`which looks like a variable or a type parameter rather than a type`). The site falls back
to printing the node's source form, so output is affected but readable. The 'r' family is gone: 102 of those
occurrences were a method reference's qualifier — javaparser stores it in a `ClassOrInterfaceType` under a `TypeExpr`,
so `r::addOrphanComment` asked the solver to resolve the *variable* `r` as a type — and quick win 9 stopped reporting
them. 38 lowercase lookups remain (`sw`, `thread`, `printer`, `printWriter`, `printStream`, `stampedLock`, `readWriteLock`,
`predicate`, `parser`, `parseResult`, `matcher`, `obj`, `node`, `methods`), and each now carries its file, line and column
for a reproducer.

### Recursion: the stack ran out (30 lines, was 158)

`reason` names the family: 17 `Cannot resolve this name …`, 7 `Cannot resolve this field access …` and 6 (was 81 + 71 + 6 = 158: an enum variant or nested type reached through its enclosing classes used to recurse through `FieldAccessExpr` and `NameExpr` until the stack gave up; they now resolve at their own flattened path)
`Cannot resolve this call …` all read *the resolution recursed until the stack ran out*. Printing a `NameExpr` recurses
into printing a `FieldAccessExpr` (and the solver recurses inside those calls) until the JVM stack gives up; the
`catch (Throwable)` sites keep the run alive and the caught `Error` leaves the visitor mid-expression. Not root-caused.

That recursion also exists at *analysis* time, where it used to be fatal: with
`--maven com.github.javaparser:javaparser-symbol-solver-core:3.28.2` in the corpus, `StaticInfo.analyze` →
`JavaParserFieldDeclaration.getType` → `JavaParserFacade.convert` overflows on a static field whose type refers back
to itself, and nothing between there and `main` caught it — exit 1, JVM stack trace, **no `stderr.log` at all**.
Quick win 6 puts the lookup in a `try`: the run now finishes, the crate is written, and exactly one line is logged
(`Cannot resolve the declared type of this static field: …`) with the field's type taken from the AST. The recursion
itself is still open; the crash is not.

### An initializer block inside an anonymous class

One line: `in VisitorList#init: Cannot analyze this initializer: ClassCastException: class …ObjectCreationExpr cannot
be cast to …BodyDeclaration`. `JavaPreanalyzer.visit(InitializerDeclaration)` (catch at 212) analyzes an initializer block
whose enclosing item context is an anonymous `ObjectCreationExpr` rather than a `BodyDeclaration`. A minimal anonymous
class with an instance initializer block does *not* reproduce it — the block and its methods print cleanly — so the
trigger is a deeper shape (here: javaparser's `VisitorList.init`).

### Corpus gaps, not transpiler bugs (closed, one layer deeper)

The old gap — `Couldn't describe type: Unsolved symbol : JavaSymbolSolver / CombinedTypeSolver`, `Unsolved symbol in
CombinedTypeSolver`/`ExceptionHandlers`, `In ThrowStmt: Unsolved symbol : CommandLine.ParameterException` — is closed:
the recipe now passes `--maven com.github.javaparser:javaparser-symbol-solver-core:3.28.2` and `--maven info.picocli:picocli:4.7.7`
(possible since quick win 6 made the static-field recursion survivable), and those messages are gone from the log.
The next layer is the same kind of gap: 47 lines name **javassist** (`CtClass`, `CtMethod`, `CtBehavior`, `CtField`,
`ClassPool`) and **guava** (`com.google.common.cache.Cache`, plus `SignatureAttribute.*` and `Multimap` inside javassist)
— symbol-solver-core's sources use them, they are registered for solving through plain jars, and both have a `-sources.jar`
in `~/.m2` (`org/javassist/javassist/3.31.0-GA/`, `com/google/guava/guava/33.6.0-jre/`) that the recipe still does not
pass. Try it as the next corpus change; expect more crates, not fewer diagnostics.

### Which node a diagnostic came from (resolved 2026-11-05)

The premise of this section was wrong: javaparser 3.28.2 stores positions by default — there is no
`setStorePositions` on `ParserConfiguration`, and `Node.getRange()` returned a `Range` for corpus nodes all along
(1-based `begin.line`/`begin.column`, a tab counting as one column). The gap was that no call site looked at it.
Quick win 5 closes it: every node-bearing site passes the node to `Diagnostics.error(String, Node)`, which prefixes
`<file>:<line>:<column> in <Type>#<member>: `. The prefixes in the tables above are the pre-change shape; after the
change the same failure reads, for instance,
`src/a/A.java:5:13 in A#m: Cannot resolve this call of 'missingCall' (0 argument(s)): the symbol solver gave up: …` — quick win 11 then leaves the path relative to the root that read the unit (`picocli-4.7.7-sources.jar/picocli/CommandLine.java:14934:100` for a jar entry).
Residual: when javaparser writes a whole sentence as the unsolved symbol, `reason` can only quote that sentence —
it is the solver's wording, not ours, and it still stops short of the reason (see the ambiguity section). That wording
now stays **inside the log**: the solver-message fix moved the five print sites that used `e.getMessage()` in their
fallback string onto the model's own vocabulary (`/* Java */ <name>` for a type, `Diagnostics.reason(e)` for a
standalone block comment), so a whole-sentence message can no longer land in a Rust signature — which is where it used
to read as the member's declared type (`f: /* Unsolved symbol : Foo */ Foo,`, 19 corpus sites).

### Generated output depends on what was analysed earlier in the run

Two runs of the same build are near-byte-identical — measured later the same day, two launches of one
unchanged HEAD through the direct recipe differ in 3 `.rs` files: `array_utils.rs` moves a trailing
`?` and two `fn new` lines reverse their `/* thrown(…) */` order (the thrown-list order comes from `FunctionInfo.thrown`'s `HashSet` printed unsorted by
`ConstructorInfo.render` — full numbers and the rest of the drift analysis in `NEXT.md`) — but changing an unrelated file
of *this* project — itself in the
corpus — moved 12 `commons_lang3` files between `ArrayUtils::clone(input)` and `ArrayUtils.clone(input)` (the
`::`/`.` choice comes from `resolved.isStatic()` in `RustVisitor.visit(MethodCallExpr)`; the dot form is the unresolved
fallback). The shared `CombinedTypeSolver` + `TranspilerTypeSolver` state spans crates, so a crate's output is not a
function of its own sources alone.

Measured on 2026-11-05 across four code states of this project, always the same four sources jars and the same command:

| code state | log lines | unresolvable-call lines | `ArrayUtils::clone(` in `array_utils.rs` |
|---|---:|---:|---:|
| the committed `generated/` snapshot | 1,330 | not counted | 33 |
| `d04cebb` re-run in a clean worktree | 1,334 | 1,001 | 33 |
| that code plus one inert comment at the top of `Diagnostics.java` | 1,341 | 1,008 | 33 |
| that code plus one inert field and method on `Diagnostics` | 1,333 | 1,000 | 36 |
| this task's code (`sourceRoot`/`display`) | 1,349 | 1,016 | 33 |
| the `::` fix (an unresolved call's type scope) | 1,336 | 1,003 | 32 |
| the analyze-order fix (`analyzeMembers`/`analyzeTypes`) | 1,345 | 1,012 | 30 |
| the enclosing-member receiver fix (unqualified unresolved calls) | 1,337 | 1,004 | 46 |
| the increment-in-expression fix (`++`/`--` block expressions) | 1,333 | 1,000 | 46 |
| the member-path fix (a member reached through its type prints its whole path) | 1,332 | 999 | 46 |
| the instanceof fix (`x instanceof T` -> `java::lang::instance_of::<T>(x)`) | 1,343 | 1,010 | 46 |
| the class-literal fix (`X.class` -> `java::lang::class_of::<T>()`) | 1,345 | 1,012 | 46 |
| the JDK type-argument fix (a JDK type printed from source syntax drops its `<…>`) | 1,340 | 1,007 | 46 |
| the use-rooting fix (a `use` line rooted at a module this run printed) | 1,447 | 1,011 | 51 |
| the array-creation fix (an `ArrayCreationExpr` prints its value, not a declaration head) | 1,437 | 1,001 | 46 |
| the catch-arm guard (`Err(e @ T)` -> `Err(e) if java::lang::instance_of::<T>(e) =>`) | 1,333 | 1,000 | 46 |
| the use-roots fix (a `use` line names the module that prints its type, not its package) | 1,434 | 1,007 | 51 |
| the constructor-delegation fix (a `this(args)`/`super(args)` statement -> `<class>::new(args)`) | 1,348 | 1,015 | 46 |
| the super-receiver fix (`super.<member>` -> `self.base.<member>`) | 1,443 | 1,007 | 46 |
| the base-composition fix (a `base: <superclass>` half for every class superclass, in any declaration order) | 1,442 | 1,005 | 46 |
| the constructor-literal fix (a constructor body building its value as a `self_` local from a struct literal) | 1,444 | 1,006 | 51 |
| the slice-site array-value fix (an array value prints `&[…]` where the model declares a slice) | 1,433 | 1,006 | 51 |
| the initializer-block fix (a block's body transpiled, then commented out) | 1,463 | 1,005 | 46 |
| the solver-message fix (an unresolvable type prints its own text, never javaparser's message) | 1,464 | 1,006 | 46 |
| the record-registration fix (a declared record keeps its registered path, its uses printing it) | 1,462 | 1,010 | 51 |
| the parse-problem fix (a partly parsed unit keeps its symbol solver and reports its problems) | 1,456 | 1,004 | 46 |

The `::` row is the one change that *should* move the call-site split: 103 calls gained `::` and 108 lost a `.`, counted with the same recipe on both trees, while the missing-receiver (`.member(`) count moved by only +3 — inside the band.

The analyze-order row is different in kind: it moves `array_utils.rs` by 2 (32 -> 30 there, 37 -> 35 tree-wide) and adds nine unresolvable calls, because a crate's method bodies are now analyzed while no crate has done its type-level pass, so a few resolutions that used an earlier crate's type data fall back. Its `generated/` diff is large (192 files) but is mostly signature rewriting — 6,130 parameters printing `: null` and 10,398 `)null` return types became real types, counted on both trees with the same recipe — so read that diff as output, not noise.

The receiver row is the opposite sign: `array_utils.rs` gains 16 `ArrayUtils::clone(` call paths (30 -> 46) because static sibling
	calls now print through their declaring type, and the call-ambiguity family loses eight lines (1,012 -> 1,004) - inside the band's
	own churn, with no family appearing that was previously empty. Its `generated/` diff is 151 files, 474 insertions / 449 deletions,
	and no added line still carries an empty-receiver call.

The increment row is print-only: an increment whose value is read prints as a Rust block expression instead of a compound assignment, so all 183 `/* check: UnaryExpr */` review tags disappear (34 files -> 0; 150 of the sites postfix, 33 prefix). The log drops four lines (1,004 -> 1,000) - the band's own churn, with no family appearing that was previously empty - and `array_utils.rs` keeps its 46 `ArrayUtils::clone(` paths. Its `generated/` diff is 45 files, 314 insertions / 301 deletions; the `)?` error-propagation marker count is the same on both trees (11,124), so the pairs inside it that differ only by a trailing `?` are the diff algorithm aligning similar lines, not a change in error propagation.

The constructor-delegation row is print-only, and it is the first row that needs two runs before it can be read at all: replacing 881 `this(…)`/`super(…` statements with 879 `<Name>::new(…` calls adds no report, yet the log measured 1,333 -> **1,348** on that run. The same code re-ran at **1,341**, the whole difference inside the ambiguous-overload pair (`Cannot resolve this call of` 1,000 -> 1,015 -> 1,008, "several overloads match" 233 -> 248 -> 241) with `Cannot analyze this constructor` flat at 15 - the band, not the fix. Two sites printed nothing rather than a call: `PositionMapping` (source line 312) and `LineCounter` (source line 507) in `unicode_escape_processing_provider.rs`, whose classes carry no `extends` clause, so their `super()` builds `java.lang.Object`. The fallback comment is dead in this corpus: 0 lines are the bare node name, while the 158 lines spelling `ExplicitConstructorInvocationStmt` are javaparser's own signatures, `use` lines and this repo's two new helpers. `array_utils.rs` keeps its 46 `ArrayUtils::clone(`, and `super.` stays exactly where it was - 1,120 lines in 148 files, unchanged on both trees, because that family is a qualified receiver, not a delegation statement.

The array-creation row is print-only and its whole effect is invisible in the log: 48 lines in 11 files carried the fragment `(: [` and 152 `; ]` artifacts sat tree-wide in `.rs`, and both are **0** on the new tree (a 30-file `.rs` diff, 129 insertions / 128 deletions), while `stderr.log` moved 1,447 -> 1,437 with `Cannot resolve this call of` 1,011 -> 1,001, `Couldn’t describe type` 19, `Unknown identifier` 10, `Cannot analyze this constructor` 15 and `array_utils.rs`’s 46 `ArrayUtils::clone(` all flat. Measured on the fixed log: 0 lines name `ArrayCreation`, `ArrayInitializer` or the words — a declaration fragment that rustc rejects was never a diagnostic, so this class of bug reads only through the sources.

The initializer-block row is the first row here in a long run where a **family that was previously empty appears**, the
signal this file says to chase: `A static initializer block: Rust has no equivalent, so its body is commented out`,
19 lines, one per block, each on the block's own node (`in <Type>#init`). The +30 total is exactly that 19, plus 12
`Cannot resolve this type '<X>MemberValue'` lines in `JavassistAnnotationMemberDeclaration#init` — a static block's
body resolved for the first time now that its statements are analysed — minus one `Cannot resolve this call of` line;
that family also swapped 20 of its own lines between `ArrayUtils`/`ToStringStyle` positions, and since two launches of
the identical build are byte-identical (1,463 / 1,463, empty diff) the movement belongs to this change's new
resolution work rather than to launch noise. `no package` 94, `Couldn't describe type` 19, `Cannot analyze this
constructor` 15, `Unknown identifier` 10, the lone `Cannot analyze this initializer` and `array_utils.rs`'s 46
`ArrayUtils::clone(` all flat. What the log reports *about* got sharply better: the 19 blocks stopped printing 130
live `.class` lines of raw Java (one recipe, both trees: 206 `.class` occurrences in 27 files -> 70 in 22, 192 lines
-> 62, 0 live among them) and now hold 137 commented `java::lang::class_of::<T>()` calls in 7 files — `concrete_syntax_model.rs` alone turned ~100 lines of raw Java into 100 commented calls — across 20 files, 443 insertions / 363 deletions.

The solver-message row is print-only, and what it removed was **text sitting in the program**, not a report: `Unsolved symbol`
goes **20 lines in 17 files -> 1** in the corpus's `.rs` (the survivor is javaparser's own
`unsolved_symbol_exception.rs:28` string argument, counted with the same grep on both trees), while the model's marker
`/* Java */` climbs **33 lines in 12 files -> 53 in 29** because those 19 sites now print the marker every other unknown
type already uses. `stderr.log` 1,463 -> **1,464** with `Couldn't describe type` flat at **19** — the fix adds no report and
removes none — and the single line is band: `Cannot resolve this call of` 1,005 -> 1,006, `several overloads match` 237 ->
238, `Cannot resolve this type` 56, `no package` 94, `Unknown identifier` 10 and `array_utils.rs`'s 46 `ArrayUtils::clone(`
flat. Read it with the sorted-set diff rather than a count:
`diff <(git show HEAD:generated/stderr.log | sort) <(sort generated/stderr.log)` is **71 one-sided lines, 0 of them outside
the ambiguous-overload family**. Its `generated/` diff is 21 files, 124 insertions / 121 deletions — the 19 sites in 16
`javaparser_symbol_solver_core` files (14 javassist/cache files, `least_upper_bound_logic.rs`, `jar_type_solver.rs`),
this repo's own transpiled analysis code (`rust_ty_params.rs` 3/1, `type_info.rs` 3/3, the latter now carrying the model's
own unknown-type marker as a string literal) and two drift files (`array_utils.rs` 5/5 `)?` markers, `command_line.rs` 3/3
`thrown(… | …)` order).

The launch band in this pair is measured, not assumed: **two launches of the identical build printed 1,466 then 1,464
lines**, all of the movement in the ambiguous-overload family, and the same pair flips those two files. Since `generated/`
is tracked, an unchanged build already produces a non-empty diff — so a print-only change needs that family-scoped diff
to be attributable at all.

The constructor row is the first one whose `no package` count moves: +1 (`104` -> `105`) is this repo's own new `import org.jspecify.annotations.Nullable;` on `ConstructorInfo`, reported as `src/java2rust/ConstructorInfo.java:13:1: no package org.jspecify.annotations in this run` — the corpus's sources are compiled against a dependency the transpiler never parses, so the line is noise rather than a regression, and the rest of the movement (`1,442` -> `1,444`, `1,005` -> `1,006`) is band: the identical build re-ran at `1,444` with identical family counts and 90 one-sided diff lines, all ambiguous-overload. The fix itself adds no report: the 15 `Cannot analyze this constructor` lines are unchanged.

A comment — a semantics-free change to the corpus’s own sources — moves the log by eleven lines and adds seven
unresolvable calls; an inert member on `Diagnostics` flips three more `ArrayUtils` calls between `::` and `.`. Expect a band that wide from any change under `src/`: only a difference outside it, or in a
family that was previously empty, is worth chasing. The band measured at the head of this file is wider still — two
launches of **one unchanged build** printed 1,466 and 1,464 lines, and that pair alone moves 2 tracked `.rs` files
(`array_utils.rs`'s `)?` markers, `command_line.rs`'s `thrown(… | …)` order). Attribute a delta to a family, never to a
count. Investigate before trusting `generated/` diffs that cross
crate boundaries: the per-crate totals in this file come from one run over this project's sources plus the `--maven` jars, never an isolated per-crate run.

The member-path row is the first fix whose whole effect is invisible in the log: the paths it repairs were never reported
as diagnostics, so `stderr.log` moved by one line (-1 overall, -1 unresolvable call) and
`array_utils.rs` keeps its 46 `ArrayUtils::clone(` paths. Measured with the same recipe on
both trees: the direct route went 1,334 -> 1,330 lines / 1,001 -> 997 call lines and the
`mvn -q compile exec:java` route that writes the tracked snapshot went 1,333 -> 1,332 /
1,000 -> 999. **The route itself moves the count** — two launches of the direct recipe at one HEAD both
printed 1,334 that afternoon (a later pair at an unchanged HEAD gave 1,347 then 1,339 — the drift below),
while that same HEAD measured 1,333 through `exec:java`, and
the gap is not a fixed offset (HEAD: direct 1 higher; after the fix: direct 2 lower). It is
the same phase-interaction effect as the analyze-order row: the call graph and the printer
share one message wording (quick win 7), so whether a node is reported at analysis time or
at print time — and therefore which `<Type>#<member>` prefix and which duplicate survives
`Diagnostics`' dedup — depends on what the run printed around it. Always compare a change
route to route — and expect drift *inside* one route: two launches of the same code, with
no edit between them, regenerated 1,337 then 1,343 lines through `exec:java` (call-of
1,004 then 1,010, "several overloads" 237 then 243) and 1,347 then 1,339 through the direct
recipe at one unchanged `43a65da`, so the drift belongs to the run, not to the route. Measured
over whole lines (`sort -u` + `comm -23`/`comm -13`), **every** one-sided line is in the
"several overloads match these arguments" family — 28 + 34 one-sided lines on the tracked route,
36 + 28 on the direct one — while all other lines are identical between launches (2,149 of the `exec:java` capture, maven noise
among them, and 1,100 of the direct route's `stderr.log`). Everything the log says outside that family is stable and the
family's own count is not usable: only a family that was previously empty, or a movement outside
the rest of that band and never a count of ambiguous calls, is signal.

The corpus itself, not the log, is where that fix shows: 111 lines in 32 files carried a
`::crate::` root spliced behind a scope, and 0 lines in 0 files do now; the `generated/`
diff is 206 files, 1,182 insertions / 1,141 deletions. The `)?,` error-propagation marker
count is identical on both trees (412 occurrences in 191 files), so none of that large
diff is a propagation change.

The instanceof row is the second fix whose effect the log cannot see: the operator it
repairs was never reported, so `stderr.log` shows only the launch drift named above
(1,332 -> 1,343, no family added, call-of 999 -> 1,010 and overloads 232 -> 243 inside
the pre-existing families) while 2,062 corpus lines of invalid Rust became valid.

### Initializer blocks print translated Rust inside a comment (resolved 2026-11-05)

```
$ Java2Rust.test("class A {\n\t{\n\t\tthrow new RuntimeException("x");\n\t}\n}\n")
test.java:2:2 in A#init: An instance initializer block: Rust has no equivalent, so its body is commented out
struct A;

impl A {
        // init {  // Rust has no instance initializer, so its writes belong in the constructor
        //      return Err(RuntimeException::new("x"));
        // }
}
```

`InitInfo.render` describes the body through the transpiler and `InitInfo.toString` comments every line of it
(`RustItem.commented`), the block's own line carrying the reason, with one `Diagnostics` report per block — the
stderr line above is that report. Commented rather than live because the statements could never run where they print:
Rust has no initializer block, a D-CONST module-level `static` is not an assignable binding, and a function standing
in for the block would have no caller. Translating *before* commenting is the point, so an expression fix now does
reach a block body: the throw prints `return Err(RuntimeException::new("x"))` (the `JavaPreanalyzer.visit(ThrowStmt)` guard
above still keeps it from an NPE) rather than raw Java.

This is also where the `X.class` item's left-over `.class` work landed: the corpus's 19 blocks in 15 files went from
130 live `.class` lines — `class_utils.rs:47-55` `PRIMITIVE_WRAPPER_MAP.put(Boolean.TYPE, Boolean.class);` and its
neighbours — to **0** live lines, 137 commented `class_of` calls in 7 files, and one report per block instead of
silence (the old log had no line naming `ClassUtils.java`). Still open and visible in the pins: a static block's field
write prints `self.F` because `RustVisitor.receiver()` answers `self` for an init body, and a static field whose only
write lived in a block prints the uninitializable `static F: &[i32];`.

### A crate root spliced into the middle of a path (resolved 2026-11-05)

`Name::crate::…` — a generated path whose crate root sat *after* the scope that already
named the type:

```
generated/java_java2rust/src/java2rust/rust_visitor.rs:904: if Strings::crate::org::apache::commons::lang3::strings::Strings::CS.ends_with_any(value, search_strings) {
generated/java_java2rust/src/java2rust/rust_item.rs:75:  return if self.visibility == RustVisibility::crate::java2rust::rust_visibility::RustVisibility::PUB { self.path() } else { self.name };
```

111 live lines in 32 files, and not one of them reported a diagnostic: the printed form is
syntactically valid Rust that names nothing, which is why the whole family sat outside `stderr.log`
and why `NEXT.md` — not this file — was carrying it. The site is `RustVisitor.visit(FieldAccessExpr)`,
reached two ways:

1. The scope resolves to a static field (`Strings.CS`, `RustVisibility.PUB`). The member
lookup was keyed by the member's **own** type, which only matches a static whose type *is* its
declaring type — exactly the spliced cases — and it returned the declaring type's D-PATH while the
scope printed in front of it.
2. The scope is a type rather than a value, so resolution throws first and the `UnsolvedSymbolException`
fallback looks `<scope.describe()>.<member>` up: a nested class hop, or the enum constant that follows
its enum (`ParseResult.GroupValidationResult.Type.FAILURE_PRESENT`, `Help.Column.Overflow.WRAP`,
`A.B.C.COUNT`). The first hop already printed that nested type's registered path, scope still included.

Both branches now look the member up under its **declaring** type — `<declaring type id>.<member>`,
the key `StaticInfo.id` uses (`RustVisitor.declaringType`) — and when the registered name is a path rather
than the bare member name (`RustVisitor.memberPath`) that path prints **alone**: no scope, no separator.
An id registered with the bare member name (a D1 enum, an instance field) keeps its `<scope>.<member>`
form, and `NameRegistry.qualified` re-roots a member id from its declaring type's item so another crate
gets `<crate>::…::Type::member`. `RustVisitor.printTypeScope` (D2), which `NEXT.md` first suspected,
was not the site: it already strips a type scope to its simple name and cannot splice.

Covered by `ImportPackageTest`: canPrintAStaticMemberThroughItsDeclaringType,
canPrintAStaticMemberOfAnotherModuleInTheSameCrate, canPrintAStaticMemberOfAnotherCrateRootedAtThatCrate;
`InnerClassTest`: canPrintNestedTypeMembersByTheirPath.

Open *behind* the fix, out of this item's scope: a repaired path still may not resolve, because a
nested type **flattens to module level** — `struct GroupValidationResult` prints at
`generated/picocli/src/picocli/command_line.rs:14613` while its nested `enum Type` lands at 14659, so
`crate::picocli::command_line::GroupValidationResult::Type::FAILURE_PRESENT` (line 11665) names an
intermediate that does not exist; the same constant prints bare as `Type::FAILURE_PRESENT` (line 14638),
where its declared constants are `FailurePresent`, not `FAILURE_PRESENT`. Recorded at the end of `NEXT.md`.

### Java `instanceof` printed the operator verbatim (resolved 2026-11-05)

```
$ Java2Rust.test("public class A {\n\tpublic static boolean m(Object o) {\n\t\tif (o instanceof String s) { return s.isEmpty(); }\n\t\tif (o instanceof Integer) { return true; }\n\t\treturn !(o instanceof Runnable r);\n\t}\n}\n")
pub struct A;

impl A {
        pub fn m(o: &java::lang::Object) -> bool {
                if o instanceof String {
                        return s.isEmpty();
                }
                if o instanceof Integer {
                        return true;
                }
                return !(o instanceof Runnable);
        }
}
```

`RustVisitor.visit(InstanceOfExpr)` printed `<expression> instanceof <type>`: the Java
operator, which Rust reads as a comparison against an undefined name `instanceof`. 2,062
lines / 2,268 occurrences in 320 files of the corpus were invalid and **no diagnostic
mentioned any of them** — an item invisible in `stderr.log`, which is why the corpus,
not the log, is the measurement here.

The same expression now prints `java::lang::instance_of::<String>(o)`. Rust has no
`instanceof`, so the assumed `java` crate is assumed to declare that free function —
the same style of contract as the `Add` operators on `String` (README, AGENTS) and D-JDK's
"a JDK binary name already is the path into that crate". The item's three example sites
read `if java::lang::instance_of::<StackOverflowError>(e) {` (`diagnostics.rs:97`),
`if java::lang::instance_of::<Cloneable>(obj) {` (`object_utils.rs:121`) and
`if java::lang::instance_of::<IHelpCommandInitializable2>((parsed.get_command() as Object)) {`
(`command_line.rs:1526`).

Scope choices worth keeping in mind when the neighbouring items are worked:

- The type argument still prints through `n.getType().accept(this, arg)`, so it keeps D1
  source-syntax rendering — a bare simple name, and `instanceof Collection<?>` still carries
  Java type arguments (the separate JDK-type-arguments item). Printing it via `TypeMapper.describe`
  would crate-root the name *and* add an "Unknown identifier" line per JDK type, i.e. ~2,200 renderings
  turned into log noise for no gain in resolvability.
- The operand moved inside the call's own parentheses, which settles precedence for free:
  `a && b instanceof T` no longer depends on the operator surviving into Rust text.
- A **pattern binding** (`o instanceof String s`) still prints the type-only test with the binding
  dropped, so a use of `s` prints bare and stays undefined. That is the pattern print, not the
  operator: the existing decision not to report it once per use stays pinned by
  `DiagnosticsTest.anInstanceOfPatternBindingPrintsWithoutADiagnostic`, and the two pins that carry
  a pattern (`canConvertInstanceofPatternToRust`, `canConvertRecordPatternToRust`) re-pinned to the
  call form.

Measured on both trees with the `mvn -q compile exec:java` route: 313 files, 2,117
insertions / 2,106 deletions; 2,212 `java::lang::instance_of::` calls in 312 files; ` instanceof `
down to 57 occurrences in 19 files of which only **2 are live code** — `default_pretty_printer_visitor.rs:781`
and `pretty_print_visitor.rs:728`, javaparser's own printer printing the operator string, which is
correct output for that corpus — the rest being doc-comment prose carried from Java sources and
`stderr.log` lines. The `)?,` propagation markers are unchanged (412 occurrences in 191 files) and
`array_utils.rs` keeps its 46 `ArrayUtils::clone(` paths. `stderr.log` 1,332 -> 1,343 with **no
family added**: both trees carry the same diagnostic families, only positions and counts moved
inside the call-of (999 -> 1,010) and "several overloads" (232 -> 243) families — and that spread is the
launch-to-launch drift measured directly (the same code, no edit between runs, gave 1,337 / 1,004 / 237
first). Covered by `PatternSwitchTest`: canPrintAnInstanceOfAsTheJavaCrateFunction,
canPrintAnInstanceOfInsideACompoundCondition, plus the two re-pinned pattern pins; `cli.Main tests
tests` went 150 valid / 6 invalid -> **154 valid / 4 invalid**, the first change in that 6 the
documented history has ever seen, because the two re-pinned snippets became parseable Rust.

### A Java class literal printed `.class` verbatim (resolved 2026-11-04)

```
generated/commons_lang3/src/org/apache/commons/lang3/array_utils.rs:8251:  return crate::org::apache::commons::lang3::array_utils::ArrayUtils::map(array, String.class, |e| Objects::toString(e, value_for_null_elements))?;
generated/javaparser_symbol_solver_core/src/com/github/javaparser/symbolsolver/javaparsermodel/java_parser_facade.rs:154:  let cu: Optional<CompilationUnit> = node.find_ancestor(CompilationUnit.class);
```

`RustVisitor.visit(ClassExpr)` printed `<type>.class` — the Java token itself, not Rust: **1,224 lines /
1,443 occurrences in 341 files**, and **no diagnostic named any of them** (`stderr.log` mentions `.class`
49 times, always inside another family's message text), so the corpus — not the log — measures this item.

The same sites now read

```
generated/commons_lang3/src/org/apache/commons/lang3/array_utils.rs:8251:  return crate::org::apache::commons::lang3::array_utils::ArrayUtils::map(array, java::lang::class_of::<String>(), |e| Objects::toString(e, value_for_null_elements))?;
generated/javaparser_symbol_solver_core/src/com/github/javaparser/symbolsolver/javaparsermodel/java_parser_facade.rs:154:  let cu: Optional<CompilationUnit> = node.find_ancestor(java::lang::class_of::<CompilationUnit>());
```

Rust has no class literal, so the assumed `java` crate is assumed to declare that free function — D-JDK's
contract, the same style as `instance_of` and the `Add` operators on `String`.

Scope choices worth keeping in mind for the neighbouring items:

- The type argument still prints through `n.getType().accept(this, arg)`, so it keeps D1 source-syntax
  rendering: `A.class` -> `class_of::<A>()`, `Object.class` -> `class_of::<Object>()`, and no diagnostic
  appears for the JDK types among them.
- A primitive's class literal rides `visit(PrimitiveType)` and keeps the alias table's name — `int.class` ->
  `class_of::<i32>()`, `boolean.class` -> `class_of::<bool>()` — which is what the pin
  `LiteralTest.canConvertPrimitiveAndArrayClassLiterals` records.
- An array's class literal keeps the array-creation fragment inside the brackets (`String[].class` ->
  `class_of::<[String; _]>()`); that fragment is the array item's own business. rustfmt accepts both it
  and the call, as it already accepts `ArrayTest`'s `[i32; _]`, so `cli.Main tests tests` stayed at
  **156 valid / 4 invalid**.
- The `Class` value a class literal *produces* is never printed: a local declared `Class<String>` is the
  JDK-type-arguments item, and a statement inside `init { … }` still carries Java `.class` — 131 of the 192
  lines that remain, the other 61 being javadoc prose (58) and string literals that are data, not code (3).

Measured with the direct `java -cp "target/classes:$(cat /tmp/cp.txt)" cli.Main transpile …` route: 349
files, **1,241 insertions / 1,241 deletions** in `.rs`; 1,443 `java::lang::class_of::` calls in 341 files;
`stderr.log` 1,343 -> **1,345** with **no family added** (call-of 1,010 -> 1,012 and "several overloads"
243 -> 245, both inside the drift band measured on an unchanged tree); `array_utils.rs` keeps its 46
`ArrayUtils::clone(` paths; the 7 changed `.rs` files that carry no class literal are all `fn new` lines
whose `/* thrown(…) */` list reversed — `FunctionInfo.thrown` is a `HashSet` and `ConstructorInfo.render`
has no `.sorted()`, while `MethodInfo.render` does.

### A JDK type printed from source syntax carried its Java type arguments (resolved 2026-11-04)

A JDK name in a *declared* position already printed without type arguments — `TypeMapper.describe(ResolvedType)`,
pinned by `JdkTypeTest` as `l: java::util::List` — but the other printing route did not: `RustVisitor.visit(ClassOrInterfaceType)`
prints a source-syntax type as its **bare simple name** (D1), then re-attached the Java list, so `java.util.List<String> q`
became `let q: List<String> = ArrayList::new();`. In Rust that is not a type at all — it parses as
`(List < String) > (ArrayList::new())` — so every one of those lines was output Rust cannot compile.

- The rule: a JDK type never carries type arguments in the output, because the assumed `java` crate mirrors JDK
  classes without Rust generic parameters (the same contract as `instance_of` / `class_of` / `Add` on `String`). A
  generic class **from the sources being transpiled** keeps them — `Box<String>`, since `pub struct Box<T>` really
  declares a parameter — and the `<>` diamond keeps its own placeholder.
- The gate is `RustVisitor.printTypeArgsUnlessJdk(n, qualified, arg)`, called from both branches of the visitor: the
  resolved one passes `ResolvedReferenceType.getQualifiedName()`, the unresolvable fallback
  `ClassOrInterfaceType.getNameWithScope()` (javaparser 3.28.2 has no `getQualifiedName()` on that node).
- Coverage: `GenericsTest.canDropTypeArgumentsOfJdkTypesPrintedFromSourceSyntax` — `List`/`Map` locals with a
  `new ArrayList<String>()` receiver, plus `Box<String> b = new Box<>();` proving the non-JDK side keeps its
  arguments — and two `LambdaTest` annotations that had pinned the bug (`Function<Integer, Integer>` → `Function`).
- Measured with the direct `java -cp "target/classes:$(cat /tmp/cp.txt)" cli.Main transpile …` route: 343 files
  changed in `.rs`, 3,107 insertions / 3,088 deletions (the +19 is one file, this repo's own
  `rust_visitor.rs`: the new helper's javadoc and signature); `let …: Name<Args>` lines 3,164 → 630 and
  parameterised receivers `Name<Args>::` 267 → 81 — what remains are generics of crates that really declare them
  (`NodeList<`, `SymbolReference<`, guava's `CacheBuilder<`); `stderr.log` 1,345 → **1,340** with **no family
  added** (only the ambiguous-overload family moved, 1,012 → 1,007, and `ArrayUtils::clone(` stays 46 — the
  log's own 5-line drop is the drift band recorded at 29b8744); `cli.Main tests tests` stays **157 valid / 4
  invalid**.
- A side-effect of D1 worth remembering: a JDK name printed from source syntax loses even its package, so `List` is
  read from the emitted `use java::util::List;` (which `JavaPreanalyzer` collects from the resolved type) — the same
  reason a single-file run with no imports prints `let list: ArrayList = …` unresolved. Nothing here fixes the
  missing import when the solver did *not* answer; that is the unresolved-name gap, unchanged.

### A `catch` arm bound a payload Rust could not filter by type (resolved 2026-11-04)

`RustVisitor.visit(TryStmt)` printed every catch arm as `Err(<name> @ <Type>) => {` (NEXT's quote of the
arm in `object_utils.rs:141` lost the `@` to markdown — the file's own line has it). `rustfmt` parses that form, which
is why `cli.Main tests tests` never flagged it; rustc reads `<Type>` as a second *pattern binding*, not a type test:
with a non-`Copy` payload it reports `error[E0382]: use of moved value` (the payload is bound twice), with a `Copy`
payload it compiles and warns `unreachable pattern` on the `Err(_)` arm behind it. Either way the arm filtered nothing.
The `match` cannot filter by type at all: the `Err` payload of the labelled block
has one type, so every arm matches everything the try body threw. NEXT named `visit(CatchClause)` (line 257) as the
suspect, but that override is only the raw-Java fallback for a clause reached outside a `TryStmt` — the printing site
is the arm loop in `visit(TryStmt)`.

- The rule: the arm binds the payload under the Java catch parameter's own name and tests it **in the arm's guard**
  with the assumed `java` crate's free function that Java `instanceof` already prints (D-JDK): `printCatchFilter` emits
  `if java::lang::instance_of::<T>(e)` between the pattern and `=>`, so the arm reads
  `Err(e) if java::lang::instance_of::<T>(e) => {` and a payload failing the test falls to the next arm the way Java
  tries the next `catch`. Printing the test as the arm's *body* instead — `Err(e) => if <test> {` — compiles but is
  not a filter: rustc still calls the following arm `unreachable pattern`, so a wrongly-typed payload takes the arm and
  skips its body. One call per alternative of a multi-catch parameter joined by `||`. javaparser 3.28.2 stores a multi-catch parameter's types as a **`UnionType`** — `getElements()` →
  `List<ReferenceType>`; there is no `MultiCatchType` node — and `CatchClause.getParameter()` is a plain `Parameter`,
  so its `getType()` is the `UnionType`.
- The printed type follows D1 source syntax (a bare simple name), so a JDK exception arrives as `Throwable`,
  `IOException`, … — resolved JDK types print through the same route, and the assumed crate is what makes
  `java::lang::instance_of::<IOException>` meaningful.
- Coverage: `ExceptionTest.canConvertCatchArmRethrowWithFinallyToRust` — the corpus's most common shape, a
  `catch (Throwable t)` that logs, rethrows and has a `finally` — plus 7 re-pinned arm lines in
  `canConvertTryCatchToRust`, `canConvertCatchParameterNameToRust`, `canConvertMultiCatchWithFinallyToRust`,
  `canConvertNestedTryRethrowToRust` (2 sites) and `canConvertMultiCatchOrSyntaxToRust`, which cover the single-type,
  multi-catch and rethrow forms.
- Measured with the direct `java -cp "target/classes:$(cat /tmp/cp.txt)" cli.Main transpile …` route: the 481 live
  `Err(<name> @ <Type>)` arms in 135 files (NEXT's figures, re-measured on the tree before the change) all became
  guarded arms — 481 in the same 135 files, and `grep -rIn "Err([^)]* @ " generated --include='*.rs'` returns only
  the two lines of this section's own text that `rust_visitor.rs` transpiled, so no live arm of the old form is left;
  136 files changed, 773 insertions / 736 deletions (`rust_visitor.rs` carries the new helper's javadoc). `stderr.log`
  1,340 → **1,333** with **no family added**: the only movement is the ambiguous-overload pair, `Cannot resolve this
  call of` 1,007 → 1,000 and "several overloads match" 240 → 233 — exactly −7 on both, inside the band recorded at
  29b8744, as expected for a change that adds no report. `cli.Main tests tests` 157 → **158 valid / 4 invalid**: rustfmt
  parses a guarded arm (it parses the two non-filtering shapes just as well, which is why the corpus's arms went
  unnoticed — see the finding at the end of `NEXT.md`).
- Two caveats the pins accept. A guarded arm makes the `Err(_) => ()` arm behind it *reachable*, so the corpus's
  swallow-anything arm now really takes whatever no guard matched — which is what a falling-through Java `catch`
  means. And a `return`/rethrow inside a guarded body only diverges when its guard matches, so an arm that Java
  would have taken can still fall through to that arm while the error-propagation model stays partial: the new
  pin's `break 'try0 Err(t)` targets the label the enclosing `match` has already left.
- A guard can only *read* the payload: measured against a plain `struct Throwable {}` payload, rustc rejects
  `Err(t) if instance_of::<Throwable>(t) =>` with `error[E0507]: cannot move out of 't' in pattern guard`, while the
  same arm compiles with a `Copy` payload handle (only `unused variable` warnings). The model already prints class
  values as references (`fn log(&self, t: &java::lang::Throwable)`), so the assumed `java` crate is taken to hand out
  `Copy`/reference-like exception handles; nothing here works that assumption around.

### A constructor-delegation statement printed `this(…)` or `super(…)` (resolved 2026-11-05)

- NEXT pointed at `RustVisitor.visit(ExplicitConstructorInvocationStmt)` "line 486"; the visit was at **517**, and it printed the Java node verbatim inside a block comment only when the printer had no name to use - both delegation forms reached it through a different route and printed `this(args);` / `super(args);` straight out.
- Neither name exists in Rust: `super` is a keyword (measured: `super(3);` -> `error[E0433]: too many leading 'super' keywords within 'crate'`) and `this` is never declared - the model's `fn new` takes no `self`, per the constructor rule. So the callee is the class being constructed, named bare exactly as every other construction in the model (`ArrayList::new()`): `this(args)` -> `<RustItem.name>::new(args)`, `super(args)` -> the declared superclass from `ClassOrInterfaceDeclaration.getExtendedTypes().get(0)` (3.28.2 has no `getSuperClass`/`getFirstSuperclass`, and `ClassOrInterfaceType` has no `getSimpleName()` - `getName().asString()`), type arguments kept through `printTypeArgs`.
- Corpus: all 881 statement lines (438 `this(…`, 443 `super(…`, 418 files) became calls or disappeared - 879 `<Name>::new(` lines, 2 Object-supers dropped; `grep -rInE '^[[:space:]]*(this|super)\(' generated --include='*.rs'` returns nothing. The example NEXT gave, `rust_package.rs:325`, now reads `RustItem::new(name, module, visibility, null, null, null);`.
- The 7 stderr lines NEXT quoted, `Cannot analyze this constructor: 'CtClass' …`, are a different family and stayed at 15 lines before and after: that report comes from `ConstructorInfo.render` needing a resolved declaring type, and delegation printing is downstream of it. Constructor *bodies* still assemble their value through `self` (`ConstructorInfo.render`'s TODO) and `super.<method>(…)` still prints the literal `super` (`RustVisitor.visit(SuperExpr)`, 1,120 lines / 148 files) - both open work, now NEXT items.
- Tests: `SuperThisTest.canPrintConstructorDelegationAsANewCall` (new; pins `RuntimeException::new(message)` from a `super(message)` in a class extending a JDK exception, next to the `self.hashCode()` line the model still prints) and `InheritanceTest.canConvertConstructorDelegationToRust` (re-pinned: `A::new(5)`, a dropped `super()`, `A::new(3)`); `cli.Main tests tests` 158 -> **159 valid / 4 invalid**, the 4 unchanged `PatternSwitchTest` previews.
### A `use` line rooted at a module this run never printed (resolved 2026-11-05)

- NEXT counted 47 `use javassist::` lines (18 files), 3 `use javax::xml::stream::` and 24 `use commons_lang3::org::jspecify::annotations::…` ones and blamed the crate name. Measured: `javax.*` was never a bug — `TypeMapper.isJdk` matches a `javax.` qualified name too and D-JDK prints such a path **verbatim** (`javax::xml::stream::XMLStreamWriter` in `xml_printer.rs` bodies as well as in its imports), so no crate is expected for it, exactly as for `java::`. The other names belong to jars `--maven` registers for solving only when no `-sources.jar` exists (`javassist`, `org.checkerframework.checker.{nullness,forwardelection}.qualifiers`, `com.google.common.*`, `org.apache.commons.io`, `org.jspecify.annotations`): the jar is put in the type solver, no crate is generated, so no crate name is ever right.
- Two real bugs were underneath. (1) The printed path used the **raw Java spelling** while a run writes snake_case directories: `import com.google.nodeTypes.X;` printed `use crate::com::google::nodeTypes::X;` beside a `node_types` directory — 178 corpus lines. `Java2Rust.packageId` now maps each segment through `moduleName`, the same normalization `JavaPreanalyzer` uses for module names, keyword collisions still escaped at print time. (2) `JavaTranspiler.locate` walked up qualifiers, so an exact miss matched an ancestor and printed the ancestor plus the leftover segments: `use commons_lang3::org::jspecify::NonNull` — a crate root spliced into the middle of a path, the shape the member-path fix removed from bodies. `locate` now takes a module id and matches `RustPackage#id` **exactly**, with no walk and no equality gate: an ancestor is not enough, and the per-**file** module a type was printed in sits *below* its package (`src/org/other/Helper.java` makes `org.other` **and** `org.other.helper` — `JavaTranspiler.addSubItem` and `RustJar.sources` add every directory level *and* each `.java` file as a `RustPackage`), which is exactly what the use line's own type segments then name.
- Unresolvable imports stay comments: `// use javassist::CtClass;  // no such package in this run`, plus one stderr line naming the package (`no package javassist in this run`). `use` and `import` are Rust keywords, and `RustPackage.generate` only ever writes `pub mod` lines, so a bad import line can never be rescued by a wildcard module import — the earlier "leave it live, the crate may exist in another workspace" option is the one that breaks compilation.
- Corpus: 220 live `use` lines rooted at a module that does not exist (5,150 counted) -> **0** (5,130 live + 104 commented in 49 files); the dangling prefixes were `com/github/javaparser/ast/nodeTypes` 178, `org/jspecify` 25, `com/google` 14, `org/apache/commons/io` 2, `org/checkerframework` 1. `stderr.log` 1,341 -> **1,447** lines, of which 103 are the new `no package …` family; everything else is drift inside the ambiguous-overload pair (1,008 -> 1,011 and 241 -> 245) while `Cannot analyze this constructor` 15, `Couldn't describe type` 19, `Unknown identifier` 10 stay, and the `ArrayUtils::clone(` marker moved 46 -> 51 on **both** trees.
- Still open, now a NEXT item: a live `use` line names its **type** at package level while the type is printed in the per-file module beneath — 3,616 of the 5,130 live lines are of that shape (`use javaparser_core::com::github::javaparser::ast::body::VariableDeclarator;` while `VariableDeclarator` is declared in `ast/body/variable_declarator.rs`). `RustImport.analyze` also treats a nested-class import's class segment as part of the package (`import picocli.CommandLine.Model.CommandPoint;` asks for package `picocli.command_line.model` and is commented out), which is why 12 of the 103 `no package` lines name a `picocli.command_line.*` package that really is printed.
- **Resolved by the use-roots task.** `RustImport.analyze` now resolves the import to its `RustItem` (`type = transpiler.registry.item(typeId())`, `typeId()` dropping the member segments through `belowType()`) and `toString(RustJar)` prints that item's own path — `type.path()` in its own crate, `type.absolutePath()` from another — so the line ends in the module that *prints* the type: `use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;`. A nested-class import resolves too (picocli's `CommandLine.Model.Spec` is registered under `picocli.CommandLine.Model.Spec`, flattened into `command_line.rs` by D-T12), the package lookup remains only as the fallback for an unregistered type, and a member import hangs below its type (`use …::Helper::SHARED;`). Measured: 4,209 of the 7,412 live `use` lines name a type in its file module, 11 of the 104 commented lines are rescued (picocli's 13 nested-class reports down to 1, `no package` 105 -> 94 — every rescued line is one of those), 2,264 are rooted at an assumed crate this run never prints (D-JDK's `java::` and `javax::`), 267 are on-demand module imports; 305 static-member lines end below a type whose non-constant static prints at **module** level (D-CONST) and 367 name one of 8 **annotation declarations** (`Generated` 217, `AllFieldsConstructor` 97, `OptionalProperty` 28, `NonEmptyProperty` 9, `DerivedProperty` 6, `NotNull` 4, `InternalProperty` 4, `Nullable` 2) that `JavaPreanalyzer` never registers — both now NEXT findings. The 94 reports that remain name packages this run prints no crate for at all: `javassist` 29, `javassist.bytecode` 17, `javassist.bytecode.annotation` 1, `org.jspecify.annotations` 29, `com.google.common.{collect,math,base,cache}` 14, `org.apache.commons.io` 2, `org.checkerframework.checker.nullness.qual` 1 — plus the single `picocli.command_line.model`, which is `import picocli.CommandLine.Model.*;'s (`CommandLine.java:47): an on-demand import of a **nested class** names no type, so `belowType()` returns -1 and `typeId()` reports no item, and the line stays a comment until an on-demand nested-class import (`use …::command_line::Model::*;`) gets designed.
- Tests: `ImportPackageTest.canCommentOutAnImportOfACrateThisRunNeverGenerated` and `canCommentOutAnImportWhosePackageMatchesOnlyShallowly` (the corpus's own shape: `import org.jspecify.annotations.NonNull;` inside a `commons_lang3` source), `DiagnosticsTest.useOfAPackageThisRunNeverGeneratedIsReported`; the four pins that had flipped to comments mid-fix are back to `use lib_src::org::other::Helper;` / `use crate::r#type::Holder;`. `cli.Main tests tests` **161 valid, 4 invalid** — the same 4 `PatternSwitchTest` previews. The use-roots task adds `ImportPackageTest.canNameAnImportByTheModuleThatPrintsItsType` (a nested `Model`/`Spec` import pair plus `import static …::SHARED;` and `import static …Helper.*;`, asserting the generated `stderr.log` carries no `no package` line) and `canFallBackToPackageLevelForAnUnregisteredType`; four pins moved to the item-rooted form (`use crate::r#type::holder::Holder;`, `use lib_src::org::other::helper::Helper;` ×2, `use crate::org::other::helper::Helper;`).

### An array creation printed a declaration fragment in expression position (resolved 2026-11-05)

- NEXT counted 47 lines in 11 files; measured 48 in 11 files. `RustVisitor.visit(ArrayCreationExpr)` printed `: <ty> = <default fill>` on **every** visit, which is legal only in the head of a `let` statement, so a field became `f: &[i32] = : [i32; ] = [0; ],`, an argument `self.m(: [i32; ] = [0; ])`, a return `return : [[i32; ]; ] = [[0; ]; ];`, a for-each iterable `for x in : [i32; ] = [0; ] {}`.
- Two defects in one visit. (1) The guard `!isNullOrEmpty(n.getLevels())` is always true — an `ArrayCreationExpr` carries one `ArrayCreationLevel` per bracket pair (measured through `StaticJavaParser.parseExpression`: `new int[]{1, 2}` levels=1 dimensionless=1 initializer=true; `new int[2][3]` levels=2 dimensionless=0 initializer=false; `new int[2][]` levels=2 dimensionless=1) — so the `else` branch, the only place the initializer’s **values** were visited, never ran: the values of `new int[]{1, 2}` were dropped in favour of the default fill.
- (2) A level with no dimension contributed an empty `; `, so the type came out `[i32; ]`, which is not a type at all; that `; ]` family measured 152 occurrences tree-wide (worst offenders `picocli/command_line.rs` 27, `javaparser/generated_java_parser.rs` 6, `utils/string_escape_utils.rs` 6).
- The rule now: an array creation is an **expression** and prints its value — `[1, 2]` when an initializer carries the size, `[[0; 3]; 2]` when only the sizes are given (Java’s default element value, one bracket pair per level, through `defaultValue`/`getArrayDeclaration`), an unsized level printing D4’s `_`. The `<name>: <ty> = ` head belongs to the declaring site, which already printed it: a field `f: &[i32] = [1, 2],`, a static `static F: &[i32] = [3];`, a call `self.m([1, 2]);`, a `return [1, 2];`. Fields and statics never reach `visit(VariableDeclarator)` at all — `FieldInfo`/`StaticInfo` print `name: <ty> = ` themselves — which is why they doubled the head.
- The one site that still lets the creation print the head is a **local** declaration, and that is not an accident: only `visit(ArrayCreationExpr)` wraps a reference element type in `Option<…>` (`visit(ArrayType)` and `TypeMapper` never do), so `String[] s = new String[1]` has to print its own type to get `let s: [Option<String>; 1] = [None; 1];`. Gated by the new `RustVisitor.arrayDeclaration`, set from `isInitializedArray` in `visit(VariableDeclarator)` and cleared before the values so a creation nested inside an initializer prints its value only. The same inconsistency, still open in `NEXT.md`: `String[] s = {"a"}` prints `[String; _] = ["a"]` beside it.
- Coverage: `ArrayTest`: canConvertArrayCreationInExpressionPosition, canConvertArrayCreationInFieldAndStatic, canConvertArrayCreationLocalDeclaration (4 -> 7 methods); `cli.Main tests tests` 161 -> **164 valid / 4 invalid** (the same 4 `PatternSwitchTest` previews) — rustfmt parsed the broken `[i32; ]` too, so that validator was never a witness for arrays; `rustc` is, and the new pins are the model’s measured output.
- Corpus (`mvn -q compile exec:java`, the route that writes the tracked snapshot): 0 `(: [` lines (was 48 in 11 files) and 0 `; ]` (was 152), a 30-file `.rs` diff of 129 insertions / 128 deletions, `stderr.log` 1,447 -> **1,437** — movement entirely inside the ambiguous-overload pair (1,011 -> 1,001) while `Cannot analyze this constructor` 15, `Couldn’t describe type` 19, `Unknown identifier` 10 and `array_utils.rs`’s 46 `ArrayUtils::clone(` stay flat. Two shapes that appeared are deliberately **not** pinned because they still cannot compile: `self._data = [None; buffer_size]` (a runtime length; rustc `error[E0435]: attempt to use a non-constant value in a constant`; 708 such occurrences in 5 files) and `return result.toArray([[None; _]; result.size()])`.

### A qualified `super.` receiver printed the Rust keyword `super` (resolved 2026-11-05)

- `RustVisitor.visit(SuperExpr)` printed the literal `super` (plus the optional type name of `<Type>.super.m()`), so 1,120 lines in 148 files carried a receiver Rust has no name for: 662 at statement start in 15 files (`rust_package.rs:72` `super.analyze_members(transpiler);`, `threshold_circuit_breaker.rs:59` `super.close();`) and the rest in expression position (`double_range.rs:81` `fn fit(&self, element: f64) -> f64 { super.fit(element).doubleValue() }`). rustc rejects that keyword in an expression (the delegation fix measured `error[E0433]: too many leading 'super' keywords within 'crate'`) while rustfmt parses it, so `cli.Main tests tests` was never a witness.
- The lowering is the composed half D7 already created: `self.base`, so `super.m()` -> `self.base.m()` and `super.x` -> `self.base.x`. The field form also picks the right implementation: a call on the `base: <Super>` field runs `impl <Super>`'s own body, whereas the path form `<Super>::m(self)` resolves to the `impl <Super> for <Sub>` block, which re-prints the **subclass's** override and would recurse - Java `super.m()` bypasses the override, so only the field form means that. `<Type>.super.m()`'s type name is dropped (0 such sites in this corpus), as constructor delegation already drops the outer instance there.
- D-MUT follows the same receiver: `JavaPreanalyzer.onSelf` counts a `SuperExpr` as the instance, so a mutating super call gives the caller `&mut self` and the superclass method re-printed inside the subclass takes it too. Visible in this repo's own crate: `rust_package.rs:84` `fn analyze_types(&mut self…)` calling `self.base.analyze_types(transpiler);`, and the same in `rust_jar.rs:80`.
- Corpus: 1,101 of the 1,120 lines became `self.base.` (commons_lang3 103, javaparser_core 969, javaparser_symbol_solver_core 17, picocli 10, java_java2rust 2); the 19 that stay spell `super.` inside javadoc prose only, so **0** live uses remain. 146 `.rs` files differ, 1,386 insertions / 1,382 deletions - `rust_visitor.rs` itself is unchanged (a method-body comment never reaches the printer), and `java_java2rust`'s 13 / 9 split is those two `&mut self` signatures plus `self.base.` bodies. `stderr.log` 1,437 -> **1,443**, all of it inside the ambiguous-overload pair (`Cannot resolve this call of` 1,001 -> 1,007, "several overloads match" 233 -> 239); the identical build re-ran at 1,454 (1,018 / 250) and its 217 one-sided diff lines were **entirely** that pair, so the 1,443 tree is what is committed.
- What the fix exposes: `self.base` readers went 203 -> 220 while `base:` field declarations stayed flat at 193, so **120** files (was 104) read a field their struct never declares - the `!composed.fields.isEmpty()` gate in `JavaPreanalyzer` is declaration-order dependent, and a JDK superclass never composes at all. rustfmt parses `self.base` as a plain expression, so only `rustc --edition 2021` would report it; the gap is the next NEXT item.
- Tests: `SuperThisTest` 2 -> 5 methods - canPrintSuperFieldsAndCallsOnTheSameBase (a field read and a call on one base), canMakeAMutatingSuperCallTakeMutSelf, canDropTheTypeNameOfAQualifiedSuperCall - and `canConvertSuperThisAccessToRust` re-pinned, its D24 comment having recorded the literal keyword as intended output. `mvn test` 176 -> **179 run, 179 pass, 0 fail, 0 errors**; `cli.Main tests tests` 164 -> **167 valid / 4 invalid**, the same 4 `PatternSwitchTest` previews.

### The composed `base: <superclass>` half depended on declaration order (resolved 2026-11-05)

- `JavaPreanalyzer` added the synthetic `BaseFieldInfo` while visiting the **subclass**, gated on `!composed.fields.isEmpty()`: a superclass declared later in the crate had no `RustItem` — let alone fields — at that moment, so the subclass got no half, while `RustVisitor.baseDepth` walked the hop at print time anyway and printed `self.base.x` in a struct that never declares `base`. rustfmt parses that as a plain field access (`cli.Main tests tests` is only a parse check), so nothing warned; `~/.cargo/bin/rustc --edition 2021` reports `error[E0609]: no field `base` on type `&B``, and a `&self` method that assigns through it reports `error[E0594]`.
- Counted with a word-boundary pass over `generated/**/*.rs` (`self\.base(?![\w])` against `(?m)^[ \t]*base: `): **219** files read `self.base`, **119** of them declared no field. The **120** NEXT quoted is one file high — the naive `self.base` prefix also matches `resolved_array_type.rs`, whose Java field is `baseType` (`self.baseType = base_type;`), which has always been correct.
- The fix is a pass, not a branch: `JavaTranspiler.composeSupers` runs at the end of `preanalyze`, over `NameRegistry.allItems()`, and inserts with `item.fields.add(0, …)` so the half stays the first field. Every class with a class superclass composes one — **a superclass with no fields still does** (`struct B;` beside `struct A { base: B, }`), because an inherited method and `super.<member>` are called through that half. A superclass this run never prints composes the assumed crate that owns it: `BaseFieldInfo(String)` prints `base: java::lang::RuntimeException` for `extends RuntimeException`, the same crate the constructor-delegation fix already calls (`RuntimeException::new(…)`).
- Filter `java.lang.Object` out of that JDK branch: javaparser resolves an implicit `extends` to it, so an unfiltered check gave **every** class a `base: java::lang::Object` — including an interface-only `class C implements I`, which printed `pub struct C { base: java::lang::Object, }`. Interfaces add nothing.
- Corpus: `base:` lines **193 -> 533**; 313 `.rs` files differ, **730 insertions / 239 deletions** (commons_lang3 63 files 174/48, javaparser_core 197 295/50, javaparser_symbol_solver_core 45 72/16, picocli 1 36/15, java_java2rust 7 52/8), and only **2** reader files still lack the half — `str_tokenizer.rs:299` (`super.clone()` in a class with no `extends` clause) and `control_flow_logic.rs:268`/`:272` (an anonymous class), both tracked in `NEXT.md`. This is 4x the file churn of the super-receiver fix, which is why the drift band matters: `stderr.log` 1,443 -> **1,442**, with the ambiguous pair at 1,005 / 237 (from 1,007 / 239) and `no package` 103 -> **104** — the +1 is this change’s own import line, `BaseFieldInfo.java:5:1: no package org.jspecify.annotations in this run`, while `JavaTranspiler.java`’s three such lines shifted from 14/15/16 to 16/17/18 as the imports moved. `ArrayUtils::clone(` stayed at 46. Re-launching the identical code through the direct recipe (no `tests` subcommand) also landed at 1,442, 34 one-sided lines each way.
- Tests: 4 pins that had encoded the gap re-pinned from measured output (`struct X;` -> `struct X { base: <Super>, }`) — `InheritanceTest` canConvertSubclassDeclaredBeforeItsSuperclass (the probe case NEXT described, subclass declared first), canConvertClassWithDefaultMethods, canConvertClassWithStaticMethods and `SuperThisTest` canPrintConstructorDelegationAsANewCall (its `extends RuntimeException` struct gained the JDK half) — plus 3 new: canReachAnInheritedMemberOfASuperclassDeclaredLater, canComposeABaseFieldForASuperclassWithoutFields, canComposeABaseFieldFromTheAssumedJdkCrate. `mvn test` 179 -> **182 run, 182 pass, 0 fail, 0 errors**; `cli.Main tests tests` 167 -> **170 valid / 4 invalid**, the same 4 `PatternSwitchTest` previews.
- Still order-dependent, and the same trap one pass later: `JavaPreanalyzer.reachableField` also resolves inherited fields during preanalysis, so `class B extends A { void n() { x = 1; } }` declared before `class A { int x; }` prints `fn n(&self) { self.base.x = 1 }` — rustc E0594 — where the reverse order prints `&mut self`. An assignment through `super.` (`super.x = 1`) never mutates either, since `onSelf` classifies call receivers only. See the matching `## Finding:` in `NEXT.md`.
