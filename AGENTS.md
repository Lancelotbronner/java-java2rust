# java2rust

A Java → Rust nightly transpiler, written in Java. It uses JavaParser (3.28.2) with its symbol solver to convert Java sources — files, directories, or Maven sources jars — into compilable Rust crates. This fork was rewritten from scratch (the original forked code only serves as a feature reminder, it isn't called).

`PLAN.md` documents the 2026-11 AST-attached (DataKey) re-architecture — complete, see its status section. The kept-current coverage/known-failure map lives in `tests/Coverage.md`; `STDERR.md` maps where the transpiler's diagnostics come from.

## Build system

Maven (`pom.xml`); dependencies and the non-standard layout mirror `java2rust.iml` (`.idea/libraries/*.xml`). IDEA project JDK is 25 (`maven.compiler.release=25`). Layout: single `src/` folder with tests in `tests/` (both configured in the pom).

Pinned dependencies:

| Maven coordinate | Version |
|---|---|
| `com.github.javaparser:javaparser-core` | 3.28.2 |
| `com.github.javaparser:javaparser-symbol-solver-core` | 3.28.2 |
| `org.apache.commons:commons-lang3` | 3.20.0 |
| `commons-io:commons-io` | 2.21.0 |
| `info.picocli:picocli` | 4.7.7 |
| `org.junit.jupiter:junit-jupiter` (tests) | 6.0.0 |

The symbol solver also needs javaparser's transitive deps (javassist, guava, jspecify, checker-qual, error_prone_annotations, j2objc-annotations, failureaccess, listenablefuture).

### Compile

```bash
mvn -q compile
```

### Run the CLI

The pom configures `exec-maven-plugin` with the README's command, so IDEA shows it as an `exec:java` Maven run configuration. From the shell:

```bash
mvn -q compile exec:java
```

(Overrides, e.g. a different output directory: pass your own `java` invocation, or temporarily edit the plugin's `<arguments>`.)

- `<output>` (positional, optional): directory where the generated crates are written. Required for the main command (omitting it prints a clear error); the `tests` subcommand does not use it.
- `--sources`: Java files or directories (a directory is read through its `src/` subfolder).
- `--maven` `groupId:artifactId:version`: looked up in `~/.m2/repository`; if a `-sources.jar` exists it is parsed as a source crate, otherwise the plain jar is registered for type solving.
- `--language`: parser language level (default `JAVA_25`).

### Validate unit tests (`tests` subcommand)

A developer tool that validate that the JUnit suite is using valid Java and Rust. For every `Java2Rust.assertConversion(java, rust)` call in the given test files/directories it (1) parses the `java` snippet and reports any parse problems, (2) uses `rustfmt` to parse the `rust` snippet and reports any parse problems, and (3) prints the invalid snippet for additional context. It ends with a `N valid, M invalid` summary.

Every report names the snippet's position: each test is headed `=== file:line Suite.method #ordinal ===` (`TestParser.Where.describe()`) and each snippet carries its own literal's `line`/`column` — parse-problem positions inside a snippet are snippet-relative, the snippet's own position is in the test file. `cli.TestParser` also records the literal's `[start, end)` character offsets in the file (`Snippet.start`/`end`, so `contents.substring(start, end)` is the literal including its `"""` delimiters), which is what lets a tool rewrite an expectation in place instead of searching for it.

It only reads test sources (never writes crates), so `<output>` is not required. It requires `~/.cargo/bin/rustfmt` with the `nightly` toolchain.

```bash
mvn -q compile dependency:build-classpath -Dmdep.outputFile=/tmp/cp.txt
java -cp "target/classes:$(cat /tmp/cp.txt)" cli.Main tests tests/IfElseTest.java   # one file, or `tests tests` for the whole suite
```

It shares `JavaTranspiler.transpile` with the JUnit harness (`tests/Java2Rust.java`), so there is a single "transpile one snippet" implementation.

### Run the tests

JUnit 6 via surefire (`junit-jupiter` is `test` scope):

```bash
mvn -q test
```

> **Current state (2026-11-04, `mvn test`): 169 run, 169 pass, 0 fail, 0 errors.** The baseline failure set is empty: the 23 pins that carried it predated D-JDK (`185b885`, which replaced the JDK aliases with `java::` crate paths) and the raw-identifier keyword escaping (`r#loop`/`r#in`), and were re-pinned to the model's documented output — no generator change was needed, which is why the next JDK gap to chase — a JDK generic keeping its type arguments — had to be found in the *source-syntax* printing route (`let l: List<String>` annotating a local), not in a failing test. Any new failure is therefore a regression on sight; `tests/Coverage.md` is the canonical, kept-current map of which constructs are exercised (32 test classes) and which of those pass/fail. Don't "fix" the generator to match a test without checking which side is intended.

## Architecture

Pipeline: `JavaTranspiler` drives three phases — `preanalyze()` → `analyze()` → `generate()` — over a list of `RustJar` (one per crate).

- **`src/cli/Main.java`** — picocli entry point (`cli.Main`); wires parser config + symbol solver into a `JavaTranspiler` and runs the pipeline. Its `transpile` command writes crates, its `tests` command validates the unit-test snippets (see above).
- **`src/cli/TestParser.java`** — parses test sources and pairs each `assertConversion` call with its snippets: `Test`(`Where` = file, call line, suite, method, ordinal; `java`, `rust`) and `Snippet`(`text`, literal `line`/`column`, `start`/`end` offsets in the file). A local variable argument is followed back to the literal it came from, so a snippet found in a call site can still be located and rewritten where it was written. Tested by `tests/TestParserTest.java`.
- **`src/java2rust/JavaTranspiler.java`** — the driver. Owns: the `crates` list, a `CombinedTypeSolver` (Reflection + `TranspilerTypeSolver` + per-jar solvers), and the shared registries: `NameRegistry` (type id → Rust name / `RustItem`; qualified signature → `FunctionInfo`; `printing` = the crate being analyzed/printed, which decides whether a registered path gets a `crate::` or a crate-name root; unregistered ids print as `/* Java */`), `TypeMapper` (primitive + JDK-alias tables; `describe(Type/ResolvedType/…)`; `isSam`/`needsRef`), and `Diagnostics` (stderr collector: one line per diagnostic, deduplicated on that printed form, capped at `MESSAGE_LIMIT`; a node-bearing site passes the node to `error(String, Node)` and the line is prefixed `<file>:<line>:<col> in <Type>#<member>: `, where `<file>` prints relative to the root it was read from — the `--sources` directory, or the `-sources.jar` for a jar entry (registered through `Diagnostics.sourceRoot`, rendered by `Diagnostics.display` — the longest registered root that contains the unit wins, so a jar inside a sources directory still prints by jar name; a jar line starts `picocli-4.7.7-sources.jar/picocli/CommandLine.java:14934:100`) — with `reason(Throwable)` naming the failure kind — see `STDERR.md`). The only `RustVisitor` entry points are `describe(Expression)` and `describe(Statement, FunctionInfo)`.
- **`src/java2rust/DeclVisitor.java`** — `VoidVisitorAdapter` that walks each `CompilationUnit` (the preanalyze pass) and builds the module tree (`RustJar` → `RustPackage` → `RustUnit` → `RustItem`), creating the per-node `*Info` data (stored on the AST via `RustData` `DataKey`s) and registering every name with the `NameRegistry`.
- **`src/java2rust/RustVisitor.java`** (~2170 lines) — the heart of the transpiler: converts AST statements/expressions/types/comments into printed Rust. All declaration-level visits were deleted in the 2026-11 sweep; only what is reachable from the two `describe` entry points is live. Most of the outstanding transpiler TODOs live here.
- **IR classes** (no shadow tree — computed info lives on the Java AST nodes via `DataKey` storage): `RustJar` (crate, emits `Cargo.toml`), `RustPackage` (module), `RustUnit` (file), `RustItem` (one concrete class per type item; holds the `TypeDeclaration`/`ObjectCreationExpr` node plus cached `methods`/`fields`/`statics` lists; rendered by `RustRender`), `TypeInfo` (type-level analysis, stored on `TypeDeclaration`), `FunctionInfo` (+ `MethodInfo`/`ConstructorInfo`/`InitInfo` stored on their declaration nodes), `FieldInfo`/`StaticInfo` (stored on `VariableDeclarator`; `BaseFieldInfo` is the synthetic `base: <superclass>` field of a subclass and has no Java declarator behind it). `RustData` holds every `DataKey` + accessors; `RustRender` holds the static render functions. Leaf helpers: `RustParam`/`RustParams`, `RustTyParams`, `RustSelf`, `RustVisibility`, `RustPrinter` (indentation-aware output builder).
- **`src/java2rust/TranspilerTypeSolver.java`** — feedback loop: resolves already-transpiled types back into the symbol solver so later analysis sees the Rust names.
- **`src/javaparser/SourceZipTypeSolver.java`** — type solver over a Maven `-sources.jar`.
- **`src/java2rust/IdTracker.java` / `IdTrackerVisitor.java`** — tracks Java element ids for import/name resolution.
- **`src/java2rust/RustCalls.java`** — per-function call graph: thrown exceptions (analysis exists; generated error-propagation code is still partial) plus `selfCalls`, the calls made on the enclosing instance, which `JavaTranspiler.propagateSelfMut` uses to settle `&mut self`.
- **`src/java2rust/Java2Rust.java`** — test harness: `test(String java)` runs the full pipeline on a single source string, `assertConversion(java, rust)` asserts trimmed equality; plus the snake_case helpers used for naming.
- **`tests/`** — 32 JUnit test classes, one per language construct (class, blocks, if/else, for, switch, enum, lambda, arrays, expressions, exceptions, generics, records, comments, strings, modifiers, snake_case, …), plus `TestParserTest.java` for the `tests` subcommand's snippet extraction and `DiagnosticsTest.java` for the generated `stderr.log`. `tests/Coverage.md` is the canonical coverage map (kept current); `tests/Test Results.xml` is a stale captured IntelliJ run (not a live artifact).
- **`generated/`** — output of the transpiler on this project plus the four Maven source crates in the README command (javaparser-core, commons-lang3, javaparser-symbol-solver-core, picocli); currently populated with `java_java2rust/`, `commons_lang3/`, `javaparser_core/`, `javaparser_symbol_solver_core/`, `picocli/`. Regenerate with the CLI command above (needs all four `-sources.jar`s in `~/.m2`). Regressions in its diagnostics are tracked in `STDERR.md` (`stderr.log` beside the crates).

### Behavior to know

- Primitive mapping (`TypeMapper.describe`): `byte`→`i8`, `short`→`i16`, `char`→`u16`, `int`→`i32`, `long`→`i64`, `boolean`→`bool`, `float`→`f32`, `double`→`f64`, `T[]`→`&[T]`, `void`→`()`.
- Java `+` string concatenation prints as plain `+` — the `java` crate is assumed to declare the matching `Add` operators for `String`. D10 rewrote such a chain into `format!(…)`; it is rolled back (it broke more expressions than it fixed), so `RustVisitor.visit(BinaryExpr)` has no string special case.
- The JDK is never transpiled (D-JDK): a `java` crate mirroring it is assumed, so a JDK binary name already is the path into that crate — `List` → `java::util::List`, `java.util.Map.Entry` → `java::util::Map::Entry`, `String` → `&java::lang::String` as a parameter — rather than being translated to `Vec`/`String` aliases (`TypeMapper.isJdk`).
- Java `instanceof` prints as a call into that assumed crate — `x instanceof T` → `java::lang::instance_of::<T>(x)` (`RustVisitor.visit(InstanceOfExpr)`) — since Rust has no `instanceof`; the same style of contract as the `Add` operators for `String`. The type argument prints as it would in source syntax (D1: bare simple name), and the operand sits inside the call’s own parentheses, so a compound operand stays one argument. A pattern binding (`o instanceof String s`) prints the type-only test and drops the binding, whose uses keep printing bare like a local’s (`DiagnosticsTest.anInstanceOfPatternBindingPrintsWithoutADiagnostic` pins that no per-use diagnostic is emitted); binding work stays in the pattern items.
- A Java class literal prints as a call into that assumed crate — `X.class` → `java::lang::class_of::<T>()` (`RustVisitor.visit(ClassExpr)`) — since Rust has no class literal; the same assumed-declaration contract as `instance_of` and the `Add` operators on `String`. The type argument prints through `n.getType().accept`, i.e. exactly as in source syntax (D1), which is what carries a primitive's alias (`int.class` → `class_of::<i32>()`) and an array's still-open `[T; _]` fragment (`String[].class` → `class_of::<[String; _]>()`) into the angle brackets without adding a diagnostic.
- A JDK type never carries Java type arguments in the output: a declared position prints them off through `TypeMapper` (`l: java::util::List`) **and** a type printed from source syntax drops its list through `RustVisitor.printTypeArgsUnlessJdk` (`let l: List = ArrayList::new();`) — the assumed `java` crate mirrors JDK classes without Rust generic parameters, so `List<String>` there reads as a comparison. A generic class from the sources being transpiled keeps them (`Box<String>`, since `pub struct Box<T>` really declares a parameter); the qualified name decides, via `getQualifiedName()` when the solver answered and `getNameWithScope()` when it did not.
- A `catch` clause prints as a guarded `match` arm: `RustVisitor.printCatchFilter` (called from `visit(TryStmt)`) emits `Err(<name>) if java::lang::instance_of::<T>(<name>) => { … }` — Rust cannot filter an arm by type, so the arm binds the payload and tests it in **its guard** (the old `Err(<name>) @ <T>` and an `=> if … {` body both parse under rustfmt and both filter nothing: rustc binds `@ <T>` as a second pattern and calls the arm behind either one `unreachable pattern`) with the same assumed-`java`-crate free function `instanceof` prints. One call per alternative of a multi-catch parameter's `UnionType` (`getElements()` → `List<ReferenceType>`; 3.28.2 has no `MultiCatchType`), joined by `||`; the types print as in source syntax (D1), so a JDK exception arrives bare. `visit(CatchClause)` is only the raw-Java fallback for a clause reached outside a `TryStmt`.
- Constructor delegation: a Java `this(args)` / `super(args)` statement prints as a call of the constructed class's `new` — `<class>::new(args)` for `this` (`RustItem.name`), the declared superclass for `super` (`ClassOrInterfaceDeclaration.getExtendedTypes()[0]`) — printed bare like every other construction in the model (`ArrayList::new()`), because neither name is usable in Rust: `super` is a keyword and `this` is never declared. A `super()` of a class with **no** `extends` clause constructs `java.lang.Object`, which the model never represents, so it prints nothing; `outer.super(args)` keeps the raw-Java comment fallback (`RustVisitor.constructorTarget`). Constructors themselves still assemble their value through `self` (`ConstructorInfo.render`'s TODO) — the struct-literal form is still open work.
- Static fields (D-CONST): a Java `static final` whose initializer is a compile-time constant prints as a Rust `const` inside the `impl` block; any other static prints as a module-level `static` after the item, because Rust has no `static` inside `impl` (`StaticInfo.promotable` / `constant`).
- Methods take `&mut self` if any field is mutated (directly or indirectly), `&self` otherwise; parameters are by-value for primitives, by-reference for classes.
- D-MUT: that indirect mutation follows calls, too — a method that invokes a `&mut self` method through an implied or explicit `this`, or through one of its own fields, takes `&mut self` as well (`DeclVisitor.onSelf` classifies the receiver, `JavaTranspiler.propagateSelfMut` runs the fixpoint over `RustCalls.selfCalls` before anything renders). A call on a parameter or an unrelated receiver never mutates `self`; constructors are outside this (they should print a struct literal, not `self`).
- Increments (`++`/`--`): Rust has neither, so `RustVisitor.visit(UnaryExpr)` prints `x += 1`/`x -= 1` only where the value is dropped — a statement of its own or a `for` update (`isEmbeddedInStmt`); where the value is read it prints a block expression instead, `{ x += 1; x }` for a prefix operator and `{ let x_ = x; x += 1; x_ }` for a postfix one (the temp from `incrementTemp`: the target's own name plus `_`), which is how Java's old-value/new-value ordering survives.
- D7 rollback: a subclass composes its superclass instead of flattening its fields — `struct B { base: A, … }` (`BaseFieldInfo`, added by `DeclVisitor` when the superclass is a registered class item that actually has fields; the type prints through `RustItem.implPath`, so `base: A` for a package-private superclass, `base: crate::B` for a `pub` one). Inherited field access prints as `self.base.` with one `base.` per hop (`RustVisitor.baseDepth` over `TypeInfo.supers`), and a method re-printed inside an `impl <super> for <sub>` block is rendered with the implementing struct as the owner of `self` (`MethodInfo.toImplMethod(transpiler, target)`) so its body walks that struct’s chain. A superclass with no fields adds no `base` (behaviour already travels through the hierarchy traits); interfaces never add one.
- Module names: `Java2Rust.moduleName` sanitizes a package or source-file name into a valid Rust identifier but deliberately leaves keyword collisions alone — `escapeKeyword` is applied at the print sites instead (`RustPackage` path/absolute segments, its `mod` declarations, `RustImport.path`), so `mod r#type;` reads the file `type.rs`. The `crate` root is a path qualifier, never escaped.
- D-PATH: a printed type path is rooted at its crate — `crate::` + module path inside the declaring crate, `<crate name>::` + module path from another one (`RustPackage.path`/`absolute`, `RustItem.absolutePath`, and `NameRegistry.printing`, which `JavaTranspiler` sets per crate before `analyze`/`generate`). `RustPackage.id` is the **module** spelling a run writes its directories in — every directory level *and* every `.java` file becomes a `RustPackage`, each named through `Java2Rust.moduleName` (`JavaTranspiler.addSubItem`, `RustJar.sources`) — so `JavaTranspiler.locate(String packageId)` matches that id **exactly** across `crates`, never a Java-spelling prefix of it.
- A member reached through the type that declares it prints that type's registered path **alone** — no scope and no separator in front of it. `RustVisitor.visit(FieldAccessExpr)` looks the member up under its declaring type's id (`<declaring type id>.<member>`, the key `StaticInfo.id` uses) for a static field, a nested class hop, or an enum constant, and prints just the registered path when it differs from the bare member name (`RustVisitor.memberPath`). Printing the scope as well spliced the crate root into the middle of the path (`Strings::crate::org::…::Strings::CS`, `A::crate::B::E::FIRST`). An id registered with the bare member name — D1 enums, instance fields — keeps printing `<scope>.<member>`; `NameRegistry.qualified` re-roots such a member id from its declaring type's item when printing from another crate.
- Imports (`RustImport`, analyzed in `RustPackage.analyzeMembers`): a `use` line is rooted at the package the import names, looked up with `Java2Rust.packageId` (every segment through `moduleName`, keyword collisions still escaped at print time) against `RustPackage.id` through `JavaTranspiler.locate`. Only an **exact** match counts — an ancestor would splice a crate root into the middle of a path (`use commons_lang3::org::jspecify::NonNull`), and the per-file module a type is printed in sits *below* its package, which is what the use line's own type segments then name. An import whose package this run never printed stays a comment (`// use javassist::CtClass;  // no such package in this run`) with one stderr line naming it: `use` and `import` are Rust keywords and `RustPackage.generate` only ever writes `pub mod` lines, so a dangling line can never be rescued by a module import. A `--maven` coordinate generates a crate only when a `-sources.jar` exists — a plain jar is registered in the type solver alone, which is why `javassist` / `org.jspecify.annotations` / `com.google.common.*` imports are comments in `generated/`.
- An unresolved call still decides its separator from its scope: `RustVisitor.visit(MethodCallExpr)`'s fallback asks the scope for its resolved type, and when that type's qualified name *is* the scope (or ends in the scope's last segment) the call is a static one — so it prints `Type::member` through `printTypeScope` (D2) rather than `Type.member`; a variable's scope resolves to its declared type, a different name, so the instance dot stays.
- Unhandled/unresolvable constructs are emitted as `/* Java */ ...` comments (or `/* <error> */`) rather than aborting — stderr noise during runs is expected, not fatal: each diagnostic is one line prefixed with the node it came from (`<file>:<line>:<col> in <Type>#<member>: `) and says which kind of resolution failed; `STDERR.md` maps what the remaining families are. Positions are on by default (`Node.getRange()`); javaparser 3.28.2 has no `setStorePositions`.
- Roadmap items (README): generate a Cargo workspace, ensure printed types use full paths (imports and cross-crate references already carry their crate, see D-PATH above).
- `generated/` is tracked and is **re-generated on every task that changes `src/`**: delete the folder, run `mvn -q compile exec:java` (the pom's configured command — the same command the folder was produced by) and commit the result with the change. Skim its diff for regressions, but read it against the noise band measured in `STDERR.md`: an inert comment in a corpus file alone moves `stderr.log` by ±11 lines and flips a few `::`/`.` call sites — and neither route is reproducible launch-to-launch (the same code regenerated 1,337 lines then 1,343 through `exec:java` and 1,347 then 1,339 through the direct recipe; every differing line is in the "several overloads match" family, the rest is identical, and 3 generated `.rs` files differ between two launches of one unchanged HEAD), so only a change well outside that band — or one in a diagnostic family that was previously empty, never a count of ambiguous calls — is a real regression.

## Development conventions

- Java source uses **tabs**; public fields with `///` doc comments (Rust-style) for IR classes; jspecify `@NonNull`/`@Nullable` annotations.
- Naming is snake_case via `Java2Rust.camelCaseToSnakeCase` (crate names: dashes → underscores).
- After any task that touches `src/`, re-generate the tracked `generated/` folder (`rm -rf generated && mvn -q compile exec:java`) and skim its diff before committing. Read that diff knowing a corpus file's own line numbers are in the analysis: an inert comment alone moves `stderr.log` by ±11 lines (see the measured table in `STDERR.md`), so only changes that large, or in a diagnostic family that was previously empty, are regressions.
- **Test pattern**: `Java2Rust.assertConversion(java, expectedRust)` with text blocks; expected output is exact (trimmed).
- `target/` (Maven) and `out/` (IntelliJ) are build output (both gitignored).
- The `stderr.log` at the repo root is a stale captured log, not a build artifact.
