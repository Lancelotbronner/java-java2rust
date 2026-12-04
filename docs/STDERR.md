# STDERR — where the transpiler's diagnostics come from

The pipeline never aborts on an unresolvable construct: each printing site catches and reports through
`Diagnostics` (`src/java2rust/Diagnostics.java`). Messages go to stderr as they are raised, and
`JavaTranspiler.generate` stages the collected set to `stderr.log` beside the generated crates
(`src/java2rust/JavaTranspiler.java:259`, added to `Bundle` at `:267`). This file maps what those messages are, which are already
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
   construct or symbol (`JavaPreanalyzer` 96/168/215/322/420, `RustVisitor` 372/698/704/949/1121/1648/2134,
   `TypeInfo` 83/106/147/211, `MethodInfo` 120, `TypeMapper` 25/94) now dedup: the same unresolvable construct repeats
   across the corpus, so 529 printed messages became 297 distinct ones. `errorEveryTime` stays for per-file
   events, where each occurrence is a different file and the count matters: `cli/Main.java` 48/58/82 (source
   resolution, maven dependencies, writing), `JavaTranspiler.java:314`.
3. **`JavaPreanalyzer.visit(ThrowStmt)` null frame.** `functions` holds a `null` frame for lambdas
   (`JavaPreanalyzer`), so `functions.peek()` was null and `method.thrown()` threw
   `Cannot invoke "java2rust.FunctionInfo.thrown()" because "method" is null` (2 log lines). The frame is now
   checked: a throw outside any frame simply has no `thrown(…)...` list to record.
4. **`RustVisitor.visit(NameExpr)` parameter branch.** `this.method` is null when an expression prints outside a
   method body (`JavaTranspiler.describe(Expression)`, line 271) — `params()` then threw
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
   `if java::lang::instance_of::<Type>(<name>)` guard now), and the report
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
> **Launch-to-launch drift is closed:** the HEAD pair above differs in 5 `.rs`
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
| 0 | `Unknown identifier (not related to type solving) '<id>'` | the 4 picocli nested annotations were the last ids in this family: they are `AnnotationDeclaration`s, now registered as trait items; the other 6 were records | resolved 2026-11-05 |
| 100 | `An annotation member's default value: Rust traits have no default, so it is dropped` | `JavaPreanalyzer.visit(AnnotationDeclaration)` → `AnnotationMemberInfo.render`: 100 members of picocli's nested `CommandLine.*` annotations declare `default …`, which Rust has no place for | by design |
| 0 | `<file>: parse problem: (line L,col C) <message>` | a unit javaparser could not fully parse; every file of the 4-source corpus parses cleanly, so the family is a guard rather than a corpus cost | resolved 2026-11-05 |
| 25 | `Cannot resolve this call …: UnsupportedOperationException: Unknown node type: ObjectCreationExpr` (18) / `IllegalArgumentException …` (7) | javaparser's facade rejects node kinds it does not model in that position | open |
| 9 | `Cannot resolve this scoped name '<a.b>' …` (6 gave up + 3 unknown) | a qualified name the solver cannot bind | open |
| 5 | `No param with index N. Number of params: N` (3) + `Unable to resolve method reference …` (1) + `The type of a method reference expr depends on the position and its return value` (1) | method-reference arity and inference in the solver | open |
| 1 | `Cannot resolve the declared type of this static field: the resolution recursed until the stack ran out` | quick win 6's guard: what used to be a fatal crash is now one line | open |
| 1 | `Cannot analyze this initializer: ClassCastException: class …ObjectCreationExpr cannot be cast to …BodyDeclaration` | see below | open |
| 19 | `A static initializer block: Rust has no equivalent, so its body is commented out` | an initializer block prints its body transpiled inside a comment; one report per block, on the block's own node (`in <Type>#init`) | reported by design |

A few lines end in `…`: that is the 400-char cut from quick win 1, not a formatting bug.

## Open investigations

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
`catch (RuntimeException | StackOverflowError)` sites keep the run alive and the caught `Error` leaves the visitor mid-expression. Not root-caused.

That recursion also exists at *analysis* time, where it used to be fatal: with
`--maven com.github.javaparser:javaparser-symbol-solver-core:3.28.2` in the corpus, `StaticInfo.analyze` →
`JavaParserFieldDeclaration.getType` → `JavaParserFacade.convert` overflows on a static field whose type refers back
to itself, and nothing between there and `main` caught it — exit 1, JVM stack trace, **no `stderr.log` at all**.
Quick win 6 puts the lookup in a `try`: the run now finishes, the crate is written, and exactly one line is logged
(`Cannot resolve the declared type of this static field: …`) with the field's type taken from the AST. The recursion
itself is still open; the crash is not.

### An initializer block inside an anonymous class

One line: `in VisitorList#init: Cannot analyze this initializer: ClassCastException: class …ObjectCreationExpr cannot
be cast to …BodyDeclaration`. `JavaPreanalyzer.visit(InitializerDeclaration)` (catch at 166) analyzes an initializer block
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

### Cross-crate sensitivity & the diagnostic noise band

Because `java2rust` transpiles itself alongside the corpus and shares one `CombinedTypeSolver` + `TranspilerTypeSolver`
across all crates, unrelated changes under `src/` can shift call resolution and `Diagnostics.error` deduplication:
an inert comment alone has been measured to move `stderr.log` by ±11 lines and flip a few `ArrayUtils::clone` / `ArrayUtils.clone`
call sites.

After D-DET (`RustItem.candidates` + sorted `FunctionInfo.thrown` `LinkedHashSet`s), two launches of an unchanged tree
write byte-identical crates (`stderr.log` included), closing the earlier launch-to-launch drift in the
`several overloads match` family. When evaluating a `src/` change, compare `stderr.log` deltas by **diagnostic family**
and treat only a newly appearing family or movement well outside the ~±11-line cross-crate band as a regression.
