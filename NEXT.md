# Next Tasks


## Bug: `this(…)` / `super(…)` printed as a statement

881 live statement lines in 418 files. Constructors should print a **struct literal** rather than use `self`, so
these two forms disappear with that work.

- `generated/java_java2rust/src/java2rust/rust_unit.rs:23`: `this(jar, path, pkg, &parser.parse(path)?);`
- `generated/java_java2rust/src/java2rust/rust_package.rs:325`: `super(name, module, visibility, null, null, null);`

Suspected site: `RustVisitor.visit(ExplicitConstructorInvocationStmt)` (line 486). stderr.log: yes — 7 lines read
`Cannot analyze this constructor: 'CtClass' …`.

## Bug: `use` rooted at a crate that `generated` does not contain

47 `use javassist::` lines (18 files), 3 `use javax::xml::stream::`, 24 `use commons_lang3::org::jspecify::annotations::…` —
those jars were registered for **solving** only, so no crate was generated, yet the import is still emitted.

- `generated/javaparser_symbol_solver_core/src/com/github/javaparser/symbolsolver/utils/javassist_module_helper.rs:5`: `use javassist::CtClass;`
- `generated/javaparser_core/src/com/github/javaparser/printer/xml_printer.rs:12`: `use javax::xml::stream::XMLOutputFactory;`
- `generated/java_java2rust/src/java2rust/rust_package.rs:10`: `use commons_lang3::org::jspecify::annotations::NonNull;`

Suspected site: `src/java2rust/RustImport.java` (path built at line 22, printed as `use %s;` at line 35) — nothing
checks that the crate exists. stderr.log: partly — `GuavaCache.java:47:5: 'com.google.common.cache.Cache' is unknown
to the symbol solver`.

## Bug: An array creation in expression position prints a declaration fragment

47 lines in 11 files: `visit(ArrayCreationExpr)` always prints `: <ty> = <fill>`, which is only legal in a `let`
statement.

- `generated/commons_lang3/src/org/apache/commons/lang3/string_utils.rs:5075`: `return String::new(&ArrayFill::fill(: [Option<char>; count] = [None; count], repeat));`
- `generated/javaparser_symbol_solver_core/src/com/github/javaparser/symbolsolver/cache/default_cache_stats.rs:184`: `return Arrays::hashCode(: [i64; ] = [0; ]);`

Suspected site: `RustVisitor.visit(ArrayCreationExpr)` (lines 67-80). stderr.log: not reported.

## Bug: Static initializer blocks print as live raw Java

19 `init {` blocks in 15 files, and their bodies are untranspiled Java (19 live `new X()` inside them).

- `generated/commons_lang3/src/org/apache/commons/lang3/class_utils.rs:35`: `init {` with line 36 `NAME_PRIMITIVE_MAP.put(Boolean.TYPE.getName(), Boolean.TYPE);`
- `generated/commons_lang3/src/org/apache/commons/lang3/arch_utils.rs:15`: `ARCH_TO_PROCESSOR = new HashMap<>();`

Suspected site: `src/java2rust/InitInfo.java` line 23 (`return "init %s".formatted(java.getBody())`) — the body goes
through the Java `toString`. `STDERR.md` already lists "Initializer blocks still print as invalid Rust".
stderr.log: no line names `ClassUtils.java`.

Scope note from the `X.class` fix: this item also owns the **131** `.class` tokens that survive it, because
they are statements inside these blocks (`class_utils.rs:47-55`: `PRIMITIVE_WRAPPER_MAP.put(Boolean.TYPE, Boolean.class);`)
and a `getBody()` `toString` never reaches `RustVisitor.visit(ClassExpr)`. After that fix the corpus's remaining
`.class` is 192 lines in 27 files: 131 here, 58 doc-comment prose, 3 string literals.

## Bug: A solver failure message pasted into type position

19 files print `-> /* Unsolved symbol : X */ X {`, so the fallback comment lands inside a signature.

- `generated/javaparser_symbol_solver_core/src/com/github/javaparser/symbolsolver/resolution/typesolvers/jar_type_solver.rs:266`: `fn get_class_from_pool(&self, class_name: &java::lang::String) -> /* Unsolved symbol : CtClass */ CtClass {`

Suspected site: `src/java2rust/TypeMapper.java` line 28 (`return "/* %s */ %s"`). stderr.log: yes (line 312,
`GuavaCache.java:47:5 …`).

## Bug: `/* Java */ <path> /**/` placeholders inside live signatures

32 files wrap an unresolvable type in a comment pair, which makes the member unreadable rather than merely unknown.

- `generated/java_java2rust/src/java2rust/java_transpiler.rs:25`: `type_mapper: /* Java */ java2rust::TypeMapper /**/,`
- `generated/java_java2rust/src/java2rust/rust_params.rs:10`: `r#self: /* Java */ java2rust::RustSelf /**/,`

Suspected site: `src/java2rust/TypeMapper.java` (lines 30, 124) and `RustRender.java` (line 230). stderr.log: yes
(line 1346, `Unknown identifier (not related to type solving) 'java2rust.TypeMapper'`).


## Bug: A static member is printed as an instance member

Probe: `class A { static int f; static void m() { f = g(1); } static int g(int x) { return x; } }` prints

```rust
struct A {
	static f: i32;
}

impl A {
	fn m() {
		self.f = crate::A::g(1);
	}
	fn g(&self, x: i32) -> i32 {
		return x;
	}
}
```

Two symptoms of one gap — the transpiler never asks whether the *enclosing member* is static outside the call receiver just fixed:

- the static field read prints `self.f` in a method with no `self` parameter (`visit(NameExpr)`'s field path, around `baseDepth`, assumes an instance receiver; a static enclosing member should print the declaring type the way `RustVisitor.typeReceiver` now does for calls).
- the static method `g` takes `&self`, though no caller can pass one (`TypeMapper.needsRef`/`RustCalls.selfCalls` decide self-ness without consulting `FunctionInfo.isStatic()`).


## Bug: A nested type's registered path does not match where it is printed

The crate-root splice is fixed, and the paths it now prints are syntactically whole - but they still
do not resolve, because a nested type is *printed* at module level while its registered name keeps
the enclosing type as a path segment.

- `generated/picocli/src/picocli/command_line.rs:14613`: `struct GroupValidationResult {` with field
  `r#type: Type,`; its nested `enum Type` prints at `:14659`, at module level, while members are reached
  as `crate::picocli::command_line::GroupValidationResult::Type::FAILURE_PRESENT` (`:11665`, `:11669`,
  `:11674`) - an intermediate that does not exist.
- The same constant is reached by a shorter route inside the type: `:14638`: `self.r#type == Type::FAILURE_PRESENT`
  - and that enum's constants are declared `FailurePresent`, not `FAILURE_PRESENT`, so neither form resolves.
- `:20292`: `pub enum Overflow` at module level, reached as `crate::picocli::command_line::Column::Overflow::SPAN`
  (`:19045`, `:19071`) and as `Overflow::Span` (`:19917`). The `use` lines at `:32-34` carry the Java nesting
  (`crate::picocli::CommandLine::Help::Column::Overflow::SPAN`) - that is the `use`-roots item, not this one.

Two registration shapes are involved: `NameRegistry.register` stores `item.path()` - the *module* path plus
the type's own name, so a nested class registers as `crate::C` - while `registerName(id, item.name)` re-registers
an enum bare (D1) and `NameRegistry.qualified` then re-roots that id at its declaring type's item, so a nested
enum prints as `crate::B::E`. Both name a namespace that the flattening (T12: member classes become top-level
items) never emits. Pick one: print a nested type inside a `mod` matching its Java nesting, or strip the
enclosing-type segments from member paths. stderr.log: not reported.

## Finding: `generated/stderr.log` is not reproducible launch to launch

Measured 2026-11-05 with **no code change between two runs**, on both routes. Tracked route
(`mvn -q compile exec:java`): 1,337 lines / 1,004 `Cannot resolve this call of` lines / 237
`several overloads` lines, then 1,343 / 1,010 / 243. Direct route, at the same unchanged
`43a65da`: 1,347 / 247 then 1,339 / 239. The drift belongs to the run, not to how it was launched.

Measured line by line (`sort -u` + `comm -23`/`comm -13` over whole lines), **every** one-sided
line sits in the `Cannot resolve this call of 'm' (N argument(s)): several overloads match
these arguments …` family — 28 + 34 one-sided lines on the tracked route, 36 + 28 on the direct
one — while every other line is identical between launches (1,100 of the direct route's
`stderr.log`; the two `exec:java` captures share their 2,149 non-family lines, maven noise among
them). Everything outside that family is stable; the family alone is not a usable count.
(The earlier "wordings are identical, `cut -c1-66 | sort -u` diffs empty" was an artifact: char
66 lands *inside the file path* of a jar-sourced line, so that recipe never compared a position
or a message. The earlier 317/313-file numbers were each launch diffed against the committed
snapshot, so they carried the task's own diff; a launch-to-launch pair of `generated/` trees is
compared below instead.)

The generated sources drift for the same reason, and that pair is now captured: two direct launches
of one unchanged HEAD write `generated/` trees differing in **3 `.rs` files** (4 with `stderr.log`)
— `array_utils.rs` puts the trailing `?` on a different `insert(0, array, element)` in each launch,
and `command_line.rs` plus `jar_type_solver.rs` reverse the two names inside a `/* thrown(…) */`
comment on two `fn new` lines each.

The thrown-list order is a **verified** cause: `FunctionInfo.thrown` is a `HashSet<ResolvedType>`
(`src/java2rust/FunctionInfo.java:21`) and javaparser's resolved types hash by identity, while
`ConstructorInfo.render` joins that set straight away (`src/java2rust/ConstructorInfo.java:54-56`)
and `MethodInfo.render`'s identical chain sorts it first (`src/java2rust/MethodInfo.java:81-86`) —
which is why only `fn new(…)` lines flip, and why one `.sorted()` there would close that half of
the drift. The `?` half stays open.

What remains **unverified** is why an ambiguous call resolves in one launch and not the next: report
order follows javaparser's resolution attempts, which iterate over declaration objects with no
`hashCode` of their own, and a print-time resolution that caches (or gives up) in one launch can
do the opposite in the next. Print-only changes (a comment, the member-path fix) move the same
families.

What that means for the workflow in this file: every `generated/` diff carries ~60 one-sided `stderr.log`
lines and 3 `.rs` files the task did not cause; read a line-count change as signal only when a
diagnostic **family appears that was previously empty**, or the movement is well outside ~11 lines
and **not** a count inside the ambiguous-overload family; re-run the same tree before attributing a
count to a change in `src/`.

## Finding: `transpile` needs `--maven`, and a bare `--sources` file emits nothing

`--maven` is optional in the docs but not in code: omitting it throws
`java.lang.NullPointerException: Cannot read the array length because "<local7>" is null` at
`src/cli/Main.java:57` (`for (String dep : maven)`) before one source file is parsed, so a probe run
cannot leave it out. A cheap stub that costs almost nothing to parse:
`--maven org.junit.jupiter:junit-jupiter:6.0.0` (its `-sources.jar` holds only two `module-info.java`s).

`--sources <one.java>` is accepted, creates the crate (`Cargo.toml` + an empty `src/`), writes **no**
`.rs` and reports **no** diagnostic — measured with `/tmp/j2r_t12/C.java`. Pass the project directory
(its `src/` subfolder is what gets read) when probing a single snippet.

## Finding: a call named `new` on a type aborts the run instead of reporting

`Registry.put(String.class, Helper.new());` in a source file kills `preanalyze`:

```
java.lang.IllegalStateException: Symbol resolution not configured: to configure consider setting a SymbolResolver in the ParserConfiguration
        at com.github.javaparser.ast.body.ClassOrInterfaceDeclaration.resolve(ClassOrInterfaceDeclaration.java:485)
        at java2rust.TranspilerTypeSolver.visit(TranspilerTypeSolver.java:63)
        at java2rust.TranspilerTypeSolver.reload(TranspilerTypeSolver.java:56)
        at java2rust.JavaTranspiler.preanalyze(JavaTranspiler.java:148)
```

No crates are written and no `stderr.log` appears, so the failure is invisible downstream. javaparser parks
the receiver `Helper` in a **type** slot for the invocation `new()`, and `resolve()` there reaches a
`CompilationUnit` that has no symbol resolver attached — the same type-slot shape `RustVisitor` already
works around for a method reference's left-hand side. Unrelated to `X.class` (found while probing it), so
recorded rather than fixed.



## Finding: a NEXT item's quoted Rust line can lose `@` (markdown eats it)

The catch-arm item quoted the corpus arm as `Err(e ` SomeError) => {`; the file's real line is
`Err(e @ SomeError) => {`. A `@ ` in a markdown line swallows the text after it, so before trusting a
quoted corpus line, grep the file it names (that item's counts were exact).

## Finding: javaparser API questions are answerable from the sources jar already on disk

`~/.m2/repository/com/github/javaparser/javaparser-core/3.28.2/javaparser-core-3.28.2-sources.jar`,
unzipped to /tmp/jpt, is the authority for this project's parser API. Facts learned while fixing the
catch arm: a multi-catch parameter's `getParameter().getType()` is a **`UnionType`** (there is no
`MultiCatchType` in 3.28.2) with `getElements()` returning `List<ReferenceType>`; `CatchClause` lives at
`com/github/javaparser/ast/stmt/CatchClause.java`; `ClassOrInterfaceType` has `getNameWithScope()`, NOT
`getQualifiedName()` (which exists on `ResolvedReferenceType`). Guessing a javaparser accessor wastes a
compile cycle; unzip the jar and grep once.

## Finding: the `tests` subcommand cannot catch an arm that is syntactically fine but not a filter

The three arm shapes — the old `Err(e @ Throwable)` binding, `Err(e) => if java::lang::instance_of::<Throwable>(e) {`
and `Err(e) if java::lang::instance_of::<Throwable>(e) => {` — all parse under `rustfmt --edition 2024`, so
`cli.Main tests tests` reports 158 valid for all three while only the third filters at all — rustc calls
the arm behind the other two `warning: unreachable pattern`. A `match` arm's semantics (guard vs body,
fallback order) need a scratch `rustc` run against stub types, not the snippet validator: pin expectations
to the shape rustc treats as the intended one.
