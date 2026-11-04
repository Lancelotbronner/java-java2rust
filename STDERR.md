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
	--maven org.apache.commons:commons-lang3:3.20.0
wc -l /tmp/j2r_out/stderr.log
```

Corpus = this project + `javaparser-core` + `commons-lang3`. The transpiler transpiles itself, so its
own sources are part of the input — relevant below.

| | messages | log lines |
|---|---|---|
| before this task (2026-11-04) | 529 | 9532 |
| after | 297 | 297 |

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
   construct or symbol (`DeclVisitor` 140/212/224/228/241/342/385, `RustVisitor` 295/551/554/558/560/798/876/886/895/897/937/1442,
   `TypeInfo` 222/254, `MethodInfo` 111, `TypeMapper` 25/91) now dedup: the same unresolvable construct repeats
   across the corpus, so 529 printed messages became 297 distinct ones. `errorEveryTime` stays for per-file
   events, where each occurrence is a different file and the count matters: `cli/Main.java` 52/62/86 (source
   resolution, per-file analysis, writing), `RustPackage.java:283`, `JavaTranspiler.java:264`.
3. **`DeclVisitor.visit(ThrowStmt)` null frame.** `functions` holds a `null` frame for lambdas
   (`DeclVisitor.java:447`), so `functions.peek()` was null and `method.thrown()` threw
   `Cannot invoke "java2rust.FunctionInfo.thrown()" because "method" is null` (2 log lines). The frame is now
   checked: a throw outside any frame simply has no `thrown(…)...` list to record.
4. **`RustVisitor.visit(NameExpr)` parameter branch.** `this.method` is null when an expression prints outside a
   method body (`JavaTranspiler.describe(Expression)`, line 230) — `params()` then threw
   `Cannot invoke "java2rust.FunctionInfo.params()" because "this.method" is null`. The branch is guarded, and the
   mismatch message lost its node dumps (the trailing `method: %s` arguments printed the parameter node *and* the
   whole `FunctionInfo`): it is now `In NameExpr: parameter 'x' is not one of the printed method's parameters`.

## What the 297 lines are

| count | prefix | shape / root cause | status |
|---|---|---|---|
| 81 | `In MethodCallExpr: Ambiguous method call: cannot find a most applicable method: <usage>` | javaparser cannot pick an overload — generics inferred from lambdas, `.class` arguments, diamond calls in javaparser's own sources | open |
| 76 | `In MethodCallExpr: Unsolved symbol in <chain> : <step>` | the solver walks a fluent chain step by step and fails on a stream/lambda step: `n.findAncestor(Statement.class).map(p -> …) : n.findAncestor(Statement.class)`. The failing part is named inside one message (`in <chain> : <part that failed>`), which is what the 400-char cut keeps readable | open |
| about 30 | `In MethodCallExpr: Unsolved symbol : We are unable to find the method declaration corresponding to <call>` | the same gap, with `.class` literals included: `findAncestor(ClassOrInterfaceDeclaration.class)` | open |
| 3 | `In MethodCallExpr: Unknown node type: ObjectCreationExpr / ExplicitConstructorInvocationStmt / ConditionalExpr` | thrown by javaparser's facade for node kinds it does not model in that position | open |
| 5 | `No param with index N. Number of params: N` (3), `Unable to resolve method reference NodeWithName::getNameAsString with param types [TypeVariable …]` (1), `The type of a method reference expr depends on the position and its return value` (1) | method-reference arity and inference in the solver | open |
| 1 | `In MethodCallExpr: null` | an exception whose `getLocalizedMessage()` is null (`RustVisitor` 798 falls back to the object) | open |
| **196** | **`In MethodCallExpr` total** | — | — |
| 45 | `In ClassOrInterfaceType: Unsolved symbol : <lowercase name>` | see the section below | open |
| 43 | `In NameExpr` — 23 `unknown resolved value: ReferenceType{…}`, 19 `parameter 'x' is not one of the printed method's parameters`, 1 other | see the section below | open |
| 6 | `Unknown identifier (not related to type solving) '<id>'` | see the section below | open |
| 2 | `Couldn't describe type: Unsolved symbol : JavaSymbolSolver / CombinedTypeSolver` | corpus gap, see below | not a transpiler bug |
| 1 | `In ThrowStmt: Unsolved symbol : CommandLine.ParameterException` | corpus gap (picocli sources absent) | not a transpiler bug |
| 1 | `In InitializerDeclaration: ObjectCreationExpr cannot be cast to BodyDeclaration` | see below | open |
| 1 | `In FieldAccessExpr: java.lang.StackOverflowError` | see below | open |
| 2 | `In unsolved FieldAccessExpr: …CombinedTypeSolver…` and `…ExceptionHandlers…` | corpus gap | not a transpiler bug |

## Open investigations

### Parameter types of classes declared later in the crate print as `/* Java */`

The 6 `Unknown identifier (not related to type solving)` ids are `java2rust.RustSelf`, `java2rust.RustVisibility`,
`java2rust.TypeMapper`, `cli.TestParser.Where`, `cli.TestParser.Snippet`, `cli.TestParser.Test` — and every one
of them reaches `TypeMapper.describeViaId` from a **method parameter**:

```
src/java2rust/rust_item.rs:26:  pub fn new(name: &java::lang::String, module: &crate::java2rust::rust_package::RustPackage,
               visibility: &/* Java */ java2rust::RustVisibility /**/) -> …
src/cli/main.rs:129:      fn rustfmt(&self, input: &java::lang::String, test: &/* Java */ cli::TestParser::Test /**/) -> java::lang::String {
```

The types *are* registered — `rust_self.rs`, `rust_visibility.rs`, `type_mapper.rs`, `test_parser.rs` all exist in
the generated crate — and the same crate prints a type fine when the referenced file sorts *earlier* (`module:
&crate::java2rust::rust_package::RustPackage` in the first signature above). Every miss is a parameter whose
type's file sorts *after* the file using it (`rust_item.rs` before `rust_self.rs`, `rust_visibility.rs`,
`type_mapper.rs`; `main.rs` before `test_parser.rs`), which points at analysis order: parameter types are rendered
by `RustParams.analyze` → `RustParam.analyze` inside the per-item pass, and a name not yet in `NameRegistry` falls
to `describeViaId`'s `/* Java */ …` branch.

Not a quick win: it needs a registration/analysis pass over the whole crate before any signature renders.
Reproduce with two files in one crate, user first: `src/a/A.java` referencing `W` declared in `src/a/W.java`.

### `In ClassOrInterfaceType: Unsolved symbol : <lowercase name>` — 45, all lowercase

The names are variables, not types: `sw`, `thread`, `printer`, `printWriter`, `printStream`, `stampedLock`,
`readWriteLock`, `predicate`, `parser`, `parseResult`, `r`, `r1`, `typeParametersMap`, `transpiler`, `comments`,
`found`, `matcher`, `obj`, `nodeText`, `node`, `methods`. `UnsolvedSymbolException(name)` carries only that name,
so the enclosing construct is unknown from the log. The site (`RustVisitor.visit(ClassOrInterfaceType)`, catch at
295) resolves the node and falls back to printing its source form, so output is affected but readable. Needs one
reproducer per name — blocked on the position gap further down.

### Recursion: `java.lang.StackOverflowError` (twice, adjacent)

`In NameExpr: java.lang.StackOverflowError` and `In FieldAccessExpr: java.lang.StackOverflowError` sit next to
each other in the log: printing a `NameExpr` recurses into printing a `FieldAccessExpr` until the JVM stack gives
up. The `catch (Throwable)` sites keep the run alive; the caught `Error` leaves the visitor mid-expression. Not
root-caused.

### `In InitializerDeclaration: ObjectCreationExpr cannot be cast to BodyDeclaration`

`DeclVisitor.visit(InitializerDeclaration)` (catch at 212) analyzes an initializer block whose enclosing item
context is an anonymous `ObjectCreationExpr` rather than a `BodyDeclaration`. A minimal anonymous class with an
instance initializer block does *not* reproduce it — the block and its methods print cleanly — so the trigger is a
deeper shape in javaparser's sources.

### Corpus gaps, not transpiler bugs

`Couldn't describe type: Unsolved symbol : JavaSymbolSolver / CombinedTypeSolver`, `In unsolved FieldAccessExpr:
Unsolved symbol in CombinedTypeSolver` and `Unsolved symbol : ExceptionHandlers`, `In ThrowStmt: Unsolved symbol:
CommandLine.ParameterException` are types from `javaparser-symbol-solver-core` and `picocli`, which the corpus only
registers as *solving* jars (no `-sources.jar` for them): the types exist for resolution but were never transpiled,
so `TypeMapper.describeViaId` finds neither a registry entry nor a `java.` prefix. Fix the corpus, not the code: add
`--maven com.github.javaparser:javaparser-symbol-solver-core:3.28.2` and the `picocli` sources jar.

### Diagnostics do not say where they come from

No message names the file, line or enclosing construct — which is why two sections above stop short of a root
cause. `storePositions` is configured nowhere (`cli/Main.java` builds a `ParserConfiguration` with only the language
level and the symbol resolver), so `node.getPosition()` is unavailable. The `tests` subcommand already solves this
for snippets: `cli.TestParser` records each literal's line/column and its `[start, end)` character offsets. Next step:
`config.setStorePositions(true)` and a `<file>:<line>` prefix on the construct-keyed messages.

### Generated output depends on what was analysed earlier in the run

Two runs of the same build are byte-identical, but changing an unrelated file of *this* project — itself in the
corpus — moved 12 `commons_lang3` files between `ArrayUtils::clone(input)` and `ArrayUtils.clone(input)` (the
`::`/`.` choice comes from `resolved.isStatic()` in `RustVisitor.visit(MethodCallExpr)`; the dot form is the unresolved
fallback). The shared `CombinedTypeSolver` + `TranspilerTypeSolver` state spans crates, so a crate's output is not a
function of its own sources alone. Investigate before trusting `generated/` diffs that cross crate boundaries.

### Initializer blocks still print as invalid Rust

```
$ Java2Rust.test("class A {\n\t{\n\t\tthrow new RuntimeException("x");\n\t}\n}\n")
struct A;

impl A {
        init {
            throw new RuntimeException("x");
        }
}
```

`InitInfo` renders an `init { … }` block (not a Rust construct) and the `throw` inside it prints raw. The
`DeclVisitor.visit(ThrowStmt)` guard above makes such a throw record on the initializer's frame instead of
reporting an NPE; rendering initializer blocks correctly is separate work.
