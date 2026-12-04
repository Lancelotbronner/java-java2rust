# java2rust

A Java → Rust nightly transpiler, written in Java. It uses JavaParser (3.28.2) with its symbol solver to convert Java sources — files, directories, or Maven sources jars — into compilable Rust crates. This fork was rewritten from scratch (the original forked code only serves as a feature reminder, it isn't called).

Deep detail lives in the docs, not here: `docs/PLAN.md` (the 2026-11 AST-attached, DataKey re-architecture), `tests/Coverage.md` (the kept-current map of which constructs are exercised, passing, failing), `docs/STDERR.md` (where the diagnostics come from and their families), `docs/NEXT.md` (open findings and the next-step queue).

## Build system

Maven (`pom.xml`); configures dependencies, JDK 25 (`maven.compiler.release=25`), single `src/` source folder, and `tests/` test folder.

| Maven coordinate | Version |
|---|---|
| `com.github.javaparser:javaparser-core` | 3.28.2 |
| `com.github.javaparser:javaparser-symbol-solver-core` | 3.28.2 |
| `org.apache.commons:commons-lang3` | 3.20.0 |
| `commons-io:commons-io` | 2.21.0 |
| `info.picocli:picocli` | 4.7.7 |
| `org.junit.jupiter:junit-jupiter` (tests) | 6.0.0 |

### Compile

```bash
mvn -q compile
```

### Run the CLI

The pom configures `exec-maven-plugin`, so IDEA shows it as an `exec:java` Maven run configuration. From the shell:

```bash
mvn -q compile exec:java
```

- `<output>` (positional, optional): where the crates are written; required for the main command, unused by `tests`.
- `--sources`: Java files or directories (a directory is read through its `src/` subfolder).
- `--maven` `groupId:artifactId:version`: looked up in `~/.m2/repository`; a `-sources.jar` is parsed as a source crate, otherwise the plain jar is registered for type solving only.
- `--language`: parser language level (default `JAVA_25`).

Overrides (e.g. a different output directory) need a direct `java` invocation or a temporary plugin `<arguments>` edit.

### Validate unit tests (`tests` subcommand)

Reads test sources — never writes crates, so `<output>` is not required — and for every `Java2Rust.assertConversion(java, rust)` call parses the `java` snippet and runs `rustfmt` on the `rust` snippet, reporting problems with each snippet positioned in its test file. Ends with a `N valid, M invalid` summary. Requires `~/.cargo/bin/rustfmt` (nightly toolchain). It shares `JavaTranspiler.transpile` with the JUnit harness (`tests/Java2Rust.java`).

```bash
mvn -q compile dependency:build-classpath -Dmdep.outputFile=/tmp/cp.txt
java -cp "target/classes:$(cat /tmp/cp.txt)" cli.Main tests tests/IfElseTest.java   # one file, or `tests tests` for the whole suite
```

### Run the tests

```bash
mvn -q test
```

As of 2026-12-03: **222 run, 215 pass, 7 fail, 0 errors** (4 failures in `EnumTest`, 3 in `InnerClassTest`). Don't "fix" the generator to match a test without checking which side is intended.

## Architecture

Pipeline: `JavaTranspiler` drives `preanalyze()` → `analyze()` → `generate()` over one `RustJar` per crate. `analyze()` opens with `composeSupers()` (every subclass gets its composed `base` half once all crates are registered) and `propagateSelfMut()` (settles `&mut self` over the per-function call graph), then runs `analyzeMembers()` and `analyzeTypes()` per crate.

- `src/cli/Main.java` — picocli entry point; `transpile` writes crates, `tests` validates snippets.
- `src/cli/TestParser.java` — parses test sources, pairs each `assertConversion` call with its snippets (file, call line, suite, method, ordinal; each snippet carries its own literal's line/column and `[start, end)` offsets, so a pin can be rewritten in place).
- `src/java2rust/JavaTranspiler.java` — the driver: the `crates` list, per-run `ParserConfiguration`, the `CombinedTypeSolver` (Reflection + `TranspilerTypeSolver` + per-jar solvers), and the shared registries — `NameRegistry` (type id → Rust name/`RustItem`; qualified signature → `FunctionInfo`; `allItems()` is how whole-graph passes see the type tree; `printing` = the crate being analyzed, which decides a registered path's `crate::` vs `<crate>::` root), `TypeMapper` (Java type → printed Rust name) and `Diagnostics` (stderr: one line per diagnostic, deduplicated, capped at `MESSAGE_LIMIT`). `generate(Path)` stages crate outputs and `stderr.log` in `Bundle` (`src/java2rust/Bundle.java`) before writing. The `RustVisitor` entry points are `describe(Expression)` / `describe(Expression, boolean)` and `describe(Statement, FunctionInfo)`.
- `src/java2rust/RustPath.java` — validated, keyword-escaped Rust path builder used by `RustPackage` and `RustItem`.
- `src/java2rust/JavaPreanalyzer.java` — walks each `CompilationUnit`, builds the module tree (`RustJar` → `RustPackage` → `RustUnit` → `RustItem`) and registers every name with the `NameRegistry`.
- `src/java2rust/RustVisitor.java` — the heart of the transpiler; converts AST statements/expressions/types/comments into printed Rust. Declaration-level visits were removed in the 2026-11 sweep.
- IR classes — no shadow tree; computed info lives on the Java AST nodes via `RustData` `DataKey`s (`TypeInfo` on `TypeDeclaration`; `FunctionInfo` + `MethodInfo`/`ConstructorInfo`/`InitInfo`/`AnnotationMemberInfo` on their declaration nodes; `FieldInfo`/`StaticInfo` — plus their `BaseFieldInfo`/`ComponentFieldInfo` stand-ins — on `VariableDeclarator`). `RustRender` renders.
- `src/java2rust/RustCalls.java` — the per-function call graph: thrown exceptions plus `selfCalls` (calls made on the enclosing instance), which `propagateSelfMut` propagates to callers.
- `src/java2rust/TranspilerTypeSolver.java` — feedback loop: resolves already-transpiled types back into the symbol solver so later analysis sees the Rust names.
- `src/javaparser/SourceZipTypeSolver.java` — type solver over a Maven `-sources.jar`.
- `tests/` — 33 JUnit test classes (one per language construct) plus the `Java2Rust` harness (`test(String java)` / `assertConversion(java, rust)`).

## Behavior to know

- Primitives map directly: `byte`→`i8`, `short`→`i16`, `char`→`u16`, `int`→`i32`, `long`→`i64`, `boolean`→`bool`, `float`→`f32`, `double`→`f64`; `T[]`→`&[T]`; `void`→`()`.
- The JDK is never transpiled (D-JDK): a `java` crate mirroring it is assumed, so a JDK binary name is already the path into that crate (`List` → `java::util::List`, `String` → `&java::lang::String` as a parameter). JDK types never carry Java type arguments — in a declared position (`l: java::util::List`) and in source syntax alike (`let l: List = ArrayList::new();`).
- Arrays print their value, not the head: `new int[]{1, 2}` → `[1, 2]` (an initializer carries the size; a local declaration prints the head), `new int[2][3]` → `[[0; 3]; 2]`. An array **value** carries a `&` on the level whose bracket prints at a slice site (`return &[1, 2];`); a local declaration or `for` iterable stays bare.
- Java `+` string concatenation prints as plain `+` — the `java` crate is assumed to declare the matching `Add` operators for `String` (`format!` was tried and rolled back).
- `instanceof` and `.class` print as assumed-crate calls: `x instanceof T` → `java::lang::instance_of::<T>(x)`; `X.class` → `java::lang::class_of::<T>()`. A pattern binding (`o instanceof String s`) prints the type-only test.
- A `catch` clause prints as a guarded `match` arm — `Err(<name>) if java::lang::instance_of::<T>(<name>) => { … }` — one call per multi-catch alternative joined by `||`, because Rust cannot filter an arm by type. try-with-resources emits scoped `let`s in a block.
- Constructors build their value as a **local**, never through `self`: `fn new(…) -> <Class> { let mut self_ = <Class> { field: value, … }; … self_ }` — every field gets one entry in that literal (its initializer or Java's zero), because Rust has no `self` before the value exists and a struct field cannot carry a default. `this(args)`/`super(args)` delegation prints a call of the class's `new`; a `super()` of a class with no `extends` clause prints nothing.
- A `static final` whose initializer is a compile-time constant prints as a `const` inside the `impl` block (D-CONST); any other static prints as a module-level `static` after the item. Static members print at that declaration's site (`crate::A::BITS` for a `const`, bare `crate::count` for a global) and never via `self.`.
- Methods take `&mut self` if any field is mutated (directly or indirectly through `this`, an own field, or `super`), `&self` otherwise (D-MUT); parameters are by-value for primitives, by-reference for classes.
- `++`/`--` print as `+=`/`-=` where the value is dropped; a read prints a block expression (`{ x += 1; x }`, or with a temp for postfix).
- Initializer blocks (`static { … }` / `{ … }`) have no Rust equivalent: the body is transpiled then commented out (`// init { … }`, the reason on the block's own line); stderr gets one line per block.
- A subclass composes its superclass as `base: <superclass>` (D7) — inherited fields print `self.base.` with one `base.` per hop; a method re-printed in an `impl <Super> for <Sub>` block walks that struct's chain. An interface never composes one, and neither does the implicit `java.lang.Object`.
- `super.<member>` prints as a call or field read on that composed base (`self.base.<member>`), not a `<Super>::member(self)` path, which would recurse through the subclass's own impl block.
- A nested type or enum variant flattens to file level (D-T12); a member reached through the type that declares it prints that type's registered path alone (D-NEST/D-STATIC) — never through the Java nesting — while a static keeps its D-CONST path.
- Type paths are rooted at the declaring crate (D-PATH): `crate::` inside it, `<crate name>::` from another. A `use` line is rooted at the module this run actually prints the type in, not the package.
- Records and annotation types are registered items like any other (D-REC/D-ANN): header components print as the struct's fields (a class-typed component follows D-JDK, an array one a slice, a keyword-named one escaped), body members and statics print like a class's, annotation members print as trait methods (their `default` is dropped and reported).
- An unresolvable type prints the model's marker `/* Java */ <name>` — never javaparser's own failure text (D-MSG); the reason belongs on the positioned stderr line. A type-parameter bound that cannot resolve prints unbounded.
- A file javaparser cannot fully parse still transpiles (D-PARSE): each problem prints on stderr and as a `// FIXME:` line in the program, and the solver is re-attached.
- An ambiguous call's error-propagation `?` is decided against the members **this run** registered, not one solver answer — only a call no registered name matches falls back to the solver (D-DET). Two launches of the same tree write byte-identical crates.
- Module names are sanitized (`Java2Rust.moduleName`) but keyword collisions are left alone; `escapeKeyword` is applied at the print sites (`mod r#type;`, `use …::r#type::…`), while the file on disk keeps the bare name.

## Diagnostics

Unhandled constructs are emitted as `/* Java */ …` comments rather than aborting. Each diagnostic is one line prefixed `<file>:<line>:<col> in <Type>#<member>: ` (relative to the root it was read from), deduplicated, capped at `MESSAGE_LIMIT`; `docs/STDERR.md` maps the families. The live log is `generated/stderr.log` beside the crates.

## Development conventions

- Java source uses **tabs**; public IR fields carry `///` doc comments (Rust-style); jspecify `@NonNull`/`@Nullable` annotations.
- Naming is snake_case via `Java2Rust.camelCaseToSnakeCase` (crate names: dashes → underscores).
- Test pattern: `Java2Rust.assertConversion(java, rust)` with text blocks; expected output is exact (trimmed).
- `generated/` is tracked and is **re-generated on every task that changes `src/`**: `rm -rf generated && mvn -q compile exec:java`, committed with the change. Read its diff against the noise band in `docs/STDERR.md` (an inert comment alone moves `stderr.log` by ±11 lines and flips a few call sites); only a change well outside that band — or in a diagnostic family that was previously empty — is a real regression.
- `target/` (Maven) and `out/` (IntelliJ) are build output (both gitignored).
