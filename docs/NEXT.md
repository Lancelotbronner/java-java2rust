# Next Tasks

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

What was **unverified** — why an ambiguous call resolves in one launch and not the next — is settled by
the D-DET finding at the end of this file: the report order follows javaparser's own resolution attempts, which
iterate over declaration objects with no `hashCode` of their own, and the transpiler stopped letting that order
decide anything printed: `RustItem.candidates` + `RustVisitor.propagates` choose the error-propagation decision
from the members this run registered (name and arity), so an ambiguous call prints the same way in every launch.
Print-only changes (a comment, the member-path fix) still move the same families.

What that means for the workflow in this file: every `generated/` diff carries one-sided `stderr.log`
lines and `.rs` files the task did not cause; read a line-count change as signal only when a
diagnostic **family appears that was previously empty**, or the movement is well outside the band below
and **not** a count inside the ambiguous-overload family; re-run the same tree before attributing a count to a
change in `src/`. The band is wider than the ~60 lines / 3 files this finding first guessed: measured at
`9238378` by two launches of one unchanged tree, **5** `.rs` files plus `stderr.log` move, and the log
differences ±7 to ±9 lines with both members of the ambiguous pair shifting the same way (1,556/1,008/240 against
1,549/1,001/233 — see the D-DET finding at the end of this file for the recipe). **Closed there:** after that
item two launches of one unchanged tree write byte-identical crates, so a `generated/` diff carries only the
change that caused it.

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

## Finding: a NEXT line pointer is a hint, and a corpus count depends on the recipe you ran

- The delegation item blamed `RustVisitor.visit(ExplicitConstructorInvocationStmt)` at "line 486"; the visit was at
  **517**, and it already had a raw-Java fallback comment — the two printed forms came from the happy path, which the
  item never mentioned. Grep the visit name before editing; never trust a remembered line number.
- javaparser 3.28.2, proven from `javaparser-core-3.28.2-sources.jar` during this item: `ClassOrInterfaceDeclaration`
  has `getExtendedTypes()` (a `NodeList<ClassOrInterfaceType>`) and **no** superclass accessor; `ClassOrInterfaceType`
  has `getName()` returning a `SimpleName` and `getNameWithScope()`, and **no** `getSimpleName()`; `ExplicitConstructorInvocationStmt`
  gives `isThis()`, `getExpression()` (the outer-instance qualifier), `getTypeArguments()`, `resolve()`. Unzip the one
  path you need and grep once — a guessed accessor costs a compile cycle (`getSimpleName()` was exactly that here).
- Counts do not transfer between recipes: `super.` is 1,120 lines / 148 files, but only 662 lines / 15 files at statement
  start; `this.` looks like 768 lines and is 755 lines of doc-comment prose plus 13 unrelated matches. Count the shape
  you intend to change, and count the same shape on both trees before quoting a delta.
- The delegation fix needed **two** corpus runs to read at all: `stderr.log` 1,333 → 1,348 on the change, then 1,341 from
  the identical build. Re-run the same build before attributing any log movement to the change — the ambiguous-overload
  family alone moves ±15 between launches (see the drift table in `STDERR.md`).

- `locate` matching **file** modules is the trap behind this fix: a crate built from `src/org/other/Helper.java` holds a
  `RustPackage` with id `org.other` (the directory) **and** one with id `org.other.helper` (the file). The old
  qualifier walk queried the import's full name first, hit `helper`, and its `found.id.equals(head)` gate then rejected
  the match — turning four green pins into comments. An exact-id lookup has no walk to get wrong and needs no gate; the
  file module is *supposed* to be reachable, it is where the type lives (the NEXT item above).
- `RustImport.analyze` assumes every segment below the package is part of the package, so a nested-class import asks for
  a package that does not exist: `import picocli.CommandLine.Model.CommandPoint;` queries `picocli.command_line.model`
  and is commented out although that crate **is** generated — 12 of the 103 `no package …` diagnostics are that shape.
  Cutting the query at the first PascalCase segment is the same split the corpus checker below uses, and the same one the
  NEXT item needs.
- A `--maven` coordinate with **no** `-sources.jar` is registered in the type solver only, so its types resolve during
  analysis and never generate a crate: `javassist`, `org.jspecify.annotations`, `com.google.common.*`,
  `org.apache.commons.io`, `org.checkerframework…`. 103 `no package …` diagnostics are what that gap prints; whether
  such roots should be assumed external crates (D-JDK's answer for `java`) or stay comments is the open design question.
- A corpus `use` checker has three ways to lie: unescape `r#type` → `type` before matching a segment against a directory
  name, stop the path at the first PascalCase segment (a static import's trailing member —
  `use …::utils::Utils::isNullOrEmpty;` — is a member, not a module), and remember a file module is `<pkg>/<file>.rs`,
  not `<pkg>/<file>/mod.rs`. Getting those wrong reported **5,130** dangling lines on a tree where 0 exist; the same
  checker, fixed, reported 220 before the change and 0 after.
- `[T; _]` is real Rust, not a placeholder: `~/.cargo/bin/rustc --edition 2021` accepts `let b: [i32; _] = [1, 2];`
  and `let s: [i32; 3] = [0; 3]; f(&s);`, rejects `f([1, 2])` against `fn f(p: &[i32])` with `error[E0308]:
  mismatched types`, and rejects a runtime length with `error[E0435]: attempt to use a non-constant value in a
  constant`. So D4’s `_` sizes were never the bug — and `cli.Main tests tests` only runs **rustfmt as a parser**:
  it accepted the broken `[i32; ]`, which is how that damage reached a committed corpus. A snippet that has to *compile*
  needs `rustc`, not that command.
- A dead branch in a printer guard can hide the other half of a rewrite: `visit(ArrayCreationExpr)` wrapped its whole
  body in `if (!isNullOrEmpty(n.getLevels()))`, but javaparser always carries one `ArrayCreationLevel` per bracket
  pair (probed: `new int[]{1, 2}` → levels=1, dimensionless=1, initializer=true; `new int[2][]` → levels=2,
  dimensionless=1), so the branch that would have printed the initializer was unreachable and the edit looked complete
  after reading only the live branch. Probe a node’s own shape with `StaticJavaParser.parseExpression(String)` before
  editing a printer that branches on it.

- A printer fix widens the gap it shares with an older one: lowering `super.<member>` to `self.base` put 17 more files
  (203 → 220) behind a `base` field that 120 of them never declare, while `base:` declarations stayed flat at 193. When
  closing a raw-keyword bug, count the *target* form as well as the source family — otherwise the fix converts one broken
  shape into another and the family count alone looks like a clean win.
- `RustCalls.selfCalls` turns on a receiver-classification switch (`ThisExpr` / `SuperExpr` / `NameExpr` field / `FieldAccessExpr`
  chain in `JavaPreanalyzer.onSelf`): adding a node kind there changes *signatures* in this repo’s own crate — `analyze_types`
  went `&self` → `&mut self` in `rust_jar.rs` and `rust_package.rs` — so a `selfCalls` change shows up in the corpus diff
  as churn unrelated to the expression that was printed, and reads as `&mut self` propagation rather than a regression.

## Finding: a write through `self.base.` decides mutability from declaration order

`JavaPreanalyzer.reachableField` resolves an inherited field through `TypeInfo.supers` *during preanalysis*, so a write to a
superclass field declared later names no reachable field and the enclosing method keeps `&self` — while the printed body
still walks the hop, because `RustVisitor.baseDepth` reads that same list at print time, when it is complete. Probed through
`JavaTranspiler.transpile(String, JAVA_25)`: `class B extends A { void n() { x = 1; } }` written before `class A { int x; }`
prints `fn n(&self) { self.base.x = 1 }`, the same source with `class A` first prints `fn n(&mut self) …`. An assignment through
`super.` (`super.x = 1`) prints `&self` on either order too: `JavaPreanalyzer.onSelf` classifies a `SuperExpr` *receiver of a
call*, not an assignment target. rustc rejects the result — `error[E0594]: cannot assign to `self.base.x`, which is behind
a `&` reference` — while rustfmt, being only a parser, accepts it. Fix shape: run that receiver classification after
`composeSupers` too (the phase-order trap twice), and teach `onSelf` that assigning through `self.base` / `super.` mutates
the instance.
## Finding: two shapes still print `self.base.` on a struct that composes no half

After `composeSupers`, 219 corpus files read `self.base` and **2** declare no `base` field: `str_tokenizer.rs:299` reads
`self.base.clone()` inside `fn clone_reset(&self)` of a class with **no `extends` clause** — its implicit superclass is
`java.lang.Object`, which `composeSupers` filters out, the same class of site the constructor-delegation fix found at
`unicode_escape_processing_provider.rs` where `super()` printed nothing — and `control_flow_logic.rs:268`/`:272` read
`self.base.visit(n, arg)` inside `struct Anon_2`, an **anonymous class**: its `RustItem` holds an `ObjectCreationExpr`, which
`composeSupers` skips because it only handles `ClassOrInterfaceDeclaration`. Both want one decision: an interface default hop
(`I.super.m()`) and an implicit-`Object` `super.` have no composed half to reach, so either such a call keeps a `/* Java …
*/` comment or the superclass the assumed crate owns gets a field, as a JDK superclass now does.

## Finding: the constructor literal carries field values only where a constructor exists

Measured on the regenerated corpus: **1,495** `let mut self_` bindings (97 of them the unit-struct
`let mut self_ = ExitCode;` form) and **497** `base: <T>::new(` literal entries, against **159**
struct-field defaults removed from 40 files. Of those defaults, **130** move into a literal and
**29 land nowhere**: their class declares no constructor, so `ConstructorInfo.literal` never runs and
`FieldInfo.toString` prints the field bare. The owners are `Main`, `DefaultImportOrderingStrategy`,
`EclipseImportOrderingStrategy`, `IntelliJImportOrderingStrategy`, `TokenBase` and `ParserSpec`, plus
`CommandLine`'s `out`/`err` `PrintStream` pair — Java gives those classes an implicit no-arg constructor
that runs every field initializer, Rust gives them none.

Same cause, harder edge: **82** of the 812 structs with a body print **no `fn new` at all**, so a subclass
of one cannot reach the field values its own `base: <T>::new()` entry asks for — `error[E0599]: no associated
function or constant named `new` found for struct …`, the class of bug the delegation item opened. `ConstructorInfo.modeled`
deliberately keeps enum, interface and anonymous-class constructors in the old body-only form, which is
why those three print no literal.

Cheaper than either: the binding is always `let mut`, and **832** of the 1,495 bodies never mention `self_.`,
so they emit `unused_mut` warnings. A constructor's receiver mutability is knowable the way `propagateSelfMut`
settles a method's — over `RustCalls` minus the calls made on the `self_` local — and printing a no-arg `fn
new()` for a fielded class that declares no constructor would carry the 29 lost defaults and answer the 82
`new` lookups in one move.

## Finding: a `use` line now names the module that prints its type

The fix resolved the gap by asking `NameRegistry` for the registered item an import names
(`RustImport.type` from `typeId()`), because a run makes a module per directory **and** per
`.java` file while a package directory writes a `mod.rs` of `pub mod` lines only — the package
level names no type. Measured over `generated/` afterwards, the 7,412 live `use` lines split **4,209** naming a type in its
**file** module, 2,264 rooted at an assumed crate this run never prints (D-JDK's `java::`
and `javax::`), 367 type imports still at package level, 305 static-member imports and
267 on-demand module imports; 94 lines stay commented, the `no package` stderr family falling 105 -> 94 as 11
imports resolved while `Cannot resolve this call of` moved +1 to 1,007, inside the ±11 band.

- **305 static-member `use` lines print a path Rust cannot resolve.** An `import static T.m;`
  now prints `use <module>::T::m;`, but D-CONST puts a non-constant static at **module** level
  after the item, so the member hangs off the module rather than the type (`error[E0117]`); a
  body reaching the same member as `T::m` has the same problem. Closing it means naming the
  statics inside the item's own namespace (Rust forbids a `static` field inside `impl`, so a
  nested module or an equivalent scheme) or dropping the type segment from the printed path —
  and the body side is already pinned by Coverage's static-member rows, so change both together.
- **367 live lines name one of 8 types this run never registered**: `Generated` 217,
  `AllFieldsConstructor` 97, `OptionalProperty` 28, `NonEmptyProperty` 9, `DerivedProperty` 6,
  `NotNull` 4, `InternalProperty` 4, `Nullable` 2 — every one a Java **annotation declaration**
  (`public @interface`), which `JavaPreanalyzer` has no case for (`AnnotationTypeDeclaration`
  appears nowhere in `src/`), so such a type gets neither a `RustItem` nor a module file and
  its import can only fall back to package level. Transpiling annotation declarations is its
  own item, not a follow-up of this one.
- Pitfall worth keeping: a `use` checker has to model the per-file module. The same tree reads
  4,514 'chain breaks partway' under a package-only checker and 4,209 'type named in its file
  module' under one that knows `RustPackage` writes `<file>.rs`; the first number looks like a
  failure count and is not one, and a checker that forgets a crate name is a valid root also
  counts the 2,264 correct foreign-crate lines as failures.

- One `use` line stays unresolved **by design**: `import picocli.CommandLine.Model.*;`
  (`CommandLine.java:47`) is an on-demand import of a **nested class** used as a namespace —
  `belowType()` returns -1 and `typeId()` reports no item, so it falls back to package level and
  is commented out (it is the one `no package picocli…` line left of the 94). Printing it as
  `use …::command_line::Model::*;` is the obvious shape; whether a class may be a wildcard
  namespace at all is a design question, hence this note rather than a fix.
## Finding: an array value prints a reference where the model declares a slice

The fix moved the `&` onto the printing site rather than `getArrayDeclaration`, because the model's
declared type is what rustc checks: `m3(&[1, 2])` is accepted for `fn m3(v: &[i32])` while a bare value is
`error[E0308]: expected &[i32], found [{integer}; 2]`. `RustVisitor.sliceSite` is set by `printArguments`, by a
`return` from a member whose printed return type starts `&[` (`sliceReturn`), by an assignment to a slice-typed
field (`sliceTarget`, resolving the target's `ResolvedValueDeclaration`), and — through the new
`JavaTranspiler.describe(expr, sliceSite)` — by a static initializer (`StaticInfo.analyze`) and a constructor
struct-literal entry (`FieldInfo.defaultValue`, which reads its own type because fields are analyzed after a
constructor renders). Measured afterwards: 134 of the 179 array-typed statics gained the reference (0 bare values
left), 22 argument positions, 10 `self.field = &[…]` and 11 `return &[…]` print one, 49 lines carry nested
`&[&[…]]`, and no `let` binding or `for` iterable gained one; `stderr.log` 1,434 → 1,433 with 38 `.rs` files differing
(584 insertions / 501 deletions, 343 lines gaining exactly one value reference and 153 that already had `&[` in
their declared type).

- **A named array variable at a `&[T]` parameter still needs `&a`.** A local prints D4's `[T; _] = [ … ]` and
  passing it bare is the same E0308; pinned as `ArrayTest.cannotConvertAnArrayVariableAtASliceSite` instead of fixed,
  because the coercion depends on the local's declared shape — a lookup of the argument's own binding, not the
  context the value sites read.
- **Field and return slice sites are pinned from the transpiler, never compiled.** A struct field declared `&[T]`
  is rejected outright (`error[E0106]: missing lifetime specifier`), so nothing in the `&[T]`-field model can be
  rustc-checked until lifetimes (or `Vec`/`span` shapes) are settled; that is why this fix's evidence is the call-argument
  and static shapes only.
- **A multi-dimensional default value has no accepted repeat form.** `new int[2][3]` at a slice site wants
  `&[[0; 3]; 2]`; rustc rejects that and its own suggestion, accepting only the spelled `&[&[0; 3], &[0; 3]]`. The
  corpus has 0 such sites (all 49 constant-size repeats are locals or fields), so `visit(ArrayCreationExpr)` puts
  `&` on the level that carries the size and leaves the shape open.
- Unrelated array gaps this touched but did not change: non-constant lengths in a repeat (`error[E0435]`), and the
  element-wrap inconsistency — only a local wraps reference elements in `Option<…>`, so a local's element type differs
  from the field/argument type the same value is passed to.

## Finding: an initializer block prints its translated body inside a comment

Closed in `InitInfo.render` (describe the body through the transpiler) + `InitInfo.toString` (comment it, put the
reason on the block's own line) + the new `RustItem.commented` (one `// ` per line, a blank line stays bare). The
decision worth keeping: translate **first**, then comment, so the commented lines show the model's own call shapes
(`X.class` → `java::lang::class_of::<T>()`, `new X()` → `<T>::new(…)`) instead of raw Java a reader could mistake
for something the transpiler does not understand. Commented rather than live because the statements could never run
where they print: Rust has no initializer block, a module-level `static` of D-CONST is not an assignable binding,
and a function standing in for the block would have no caller. One report per block, on the block's own node
(`<file>:<line>:<col> in <Type>#init: A static initializer block: Rust has no equivalent, so its body is commented
out`), and the print states which form it is: `// Rust has no static initializer`, or `// Rust has no instance
initializer, so its writes belong in the constructor`.

Measured on the corpus (same route, `generated/`, both trees counted with the identical recipe):
- 19 `// init {` blocks in 15 files — all static, this corpus declares no instance block — and **0** live `init {`
  lines left. They now hold 137 `class_of` occurrences in 7 files (HEAD: 0), where the old scope note reserved 131
  `.class` tokens for this item: `describe` reaches a few class literals the note did not count.
- `.class` counted with `\.class` not followed by `[_A-Za-z0-9]`: **206 occurrences in 27 files → 70 in 22**, **192
  lines → 62**, and split by context the live-code lines go **130 → 0** — the 62 left are 54 line-comments and 8
  string-literal lines. `concrete_syntax_model.rs` (javaparser's `ConcreteSyntaxModel` static block) went from ~100
  lines of raw Java to 100 commented `class_of` lines.
- `generated/` diff: 20 files, 443 insertions / 363 deletions (19 crate files + `stderr.log`).
- `stderr.log` **1,433 → 1,463**. The +30 is fully attributed: the 19 block reports, plus 12 new
  `Cannot resolve this type '<X>MemberValue'` lines in `JavassistAnnotationMemberDeclaration#init` (a static block
  body's names, resolved for the first time now that its statements are analysed), minus one `Cannot resolve this
  call of` line. That family also swapped 20 of its own lines between `ArrayUtils`/`ToStringStyle` positions; two
  consecutive launches of the identical build are byte-identical (1,463 / 1,463, empty diff), so that movement comes
  from this change's new resolution work rather than launch noise. `no package` 94, `Couldn't describe type` 19,
  `Cannot analyze this constructor` 15, `Unknown identifier` 10 and the pre-existing `Cannot analyze this initializer`
  (`VisitorList#init`'s javaparser `ClassCastException`) are flat.
- Suite: **196 run, 196 pass, 0 fail, 0 errors** (`ClassTest` +2, pinned from measured output; `DiagnosticsTest` +1
  for the report and the commented crate file); `cli.Main tests tests` **181 valid / 4 invalid** (the same 4 preview-
  FE snippets).

Still open, recorded rather than fixed:
- A static block's field write prints `self.F` — `RustVisitor.receiver()` answers `self` for an init body — which
  is the "A static member is printed as an instance member" item, not this one.
- A statement the transpiler cannot resolve inside a block body still prints raw Java, now *inside* the comment, so
  only 7 of the 19 blocks show real `class_of` calls.
- A static field whose only assignment lived in a static block now prints `static F: &[i32];` — invalid Rust, a
  `static` needs an initializer — which is what this fix leaves behind (the `ClassTest` pin keeps it visible).
- An instance block's writes belong in the constructor's struct literal and land nowhere today: a class with no
  constructor prints no literal (see the constructor-literal finding's 29-site gap).

## Finding: an unresolvable type prints its own text, never the solver's message

Closed in `TypeMapper.describe(Type)`, `RustTyParams.analyze` and `TypeInfo.analyzeInterface` (supertraits,
type parameters) + `TypeInfo.analyzeImpls`: the five sites that built their fallback string out of `e.getMessage()`
now print what the source says, and the positioned stderr report — which every one of them already emitted — carries
the reason. The rule to keep: **javaparser's own failure text never enters the printed program.** It is a sentence,
sometimes a whole node dump, and in type position it does not print as a comment but as the member's declared type
(`f: /* Unsolved symbol : Foo */ Foo,`, `trait A: /* Unsolved symbol : Foo */ {}`, `struct A<T: /* … */>;` and,
worst, the broken Rust `trait A</* Unsolved symbol : Foo */ T> {}`). What the program gets instead is the model's
existing marker for the same fact: `/* Java */ <name>`, the pair `describeViaId` already prints for an
unregistered id.

Where a comment cannot stand, the construct loses the failed part: a type-parameter bound has nowhere to put a
comment, so the parameter prints **unbounded** (`class A<T extends Foo>` → `struct A<T>;`), the same way
`RustTyParams` already drops a class bound. `analyzeImpls` is the one site with a real comment of its own (a
standalone `/* … */` block above the item, no signature touched), so it keeps a reason and now takes it from the
model's own `Diagnostics.reason(e)` — `StackOverflowError`, `MethodAmbiguityException`, `'<X>' is unknown to the
symbol solver: …` — instead of the raw message.

Measured on the corpus (same route, both trees counted with the identical recipe):
- `Unsolved symbol` in `.rs`: **20 lines in 17 files → 1 line in 1 file**. The line left is javaparser's own
  `unsolved_symbol_exception.rs:28` string argument, not a paste; the 19 removed ones count directly in the diff
  (`git diff generated/ | grep -c '^-.*Unsolved symbol'` = 19).
- The model's marker `/* Java */`: **33 lines in 12 files → 53 lines in 29 files** (54 occurrences; one line
  carries two). The +20 is the 19 sites — all 16 paste files were marker-free at HEAD, and they sit in crates
  disjoint from the 12 marker files, so 12 + 16 + 1 = 29 — plus one
  line in `type_info.rs`, which now transpiles the model's own `"/* Java */ %s"` string literal.
- `generated/` diff: 21 files, 124 insertions / 121 deletions — the 19 sites sit in 16
  `javaparser_symbol_solver_core` files (14 javassist/cache files with 15 sites, `least_upper_bound_logic.rs` 1,
  `jar_type_solver.rs` 2, whose other 2 lines are thrown-order drift); this repo's own transpiled analysis code
  (`rust_ty_params.rs` 3/1, `type_info.rs` 3/3); two drift files (`array_utils.rs` 5/5, `command_line.rs` 3/3); and
  `stderr.log` 89/88.
- `stderr.log` **1,463 → 1,464**; `Couldn't describe type` stays **19** — a print-only fix adds and removes no
  report — while the rest is band: `Cannot resolve this call of` 1,005 → 1,006, `several overloads match` 237 → 238,
  `Cannot resolve this type` 56, `no package` 94, `Unknown identifier` 10 and `array_utils.rs`'s 46
  `ArrayUtils::clone(` flat. The whole `stderr.log` diff is 71 one-sided lines and **all** of them are ambiguous
  overloads: `diff <(git show HEAD:generated/stderr.log | sort) <(sort generated/stderr.log)` reports 0 lines outside
  that family.
- **The corpus log is not launch-deterministic** (measured, then used to explain the +1): two launches of the
  *identical* build printed **1,466 then 1,464** lines, all movement in the ambiguous-overload family, and the same
  pair of launches flips `)?` propagation markers in `array_utils.rs` (5+/5−) and `command_line.rs`'s
  `/* thrown(… | …) */` order (3/3). So never attribute a `stderr.log` delta to a print-only change without that
  sorted-set diff — and since `generated/` is tracked, an unchanged build already produces a non-empty diff.
- Suite: **200 run, 200 pass, 0 fail, 0 errors** (`ClassTest` +1 field+return signature pin, `GenericsTest` +1
  unbounded class/interface parameter, `InheritanceTest` +1 supertrait from source text, `DiagnosticsTest` +1
  report-and-crate-file check); `cli.Main tests tests` **184 valid / 4 invalid** (the same 4 preview-FE snippets).

Still open, recorded rather than fixed:
- An unresolvable **superclass** is fatal, not printed: `class A extends Foo { }` makes `Java2Rust.test` throw
  `UnsolvedSymbolException{context='null', name='Foo', cause='null'}` — no marker, no item, the whole snippet dies.
- A **local's** unresolvable type prints **bare** (`let x: Foo = null;`): that path never goes through
  `TypeMapper.describe(Type)`, so it gets neither marker nor report, and the corpus's 56 `Cannot resolve this type`
  lines say the failure was seen.
- An **array of** an unresolvable type keeps raw Java spelling (`fs: /* Java */ Foo[],`) — D-ARR's slice form is not
  applied on the failure path.
- ~~The launch-to-launch drift above~~ closed by the D-DET finding at the end of this file: two launches of one build now write byte-identical crates, so `generated/` *can* be diffed as a fixed snapshot — a diff of it carries only your changes.


## Finding: a declared record registers its item, and the empty `/**/` pair goes with it

The bug was not in the placeholder's spelling but one layer up: `JavaPreanalyzer.visit(RecordDeclaration)` built the
record's `RustItem` — so the record's own `struct` rendered — and never called `registry.register(item)`. `nameOf`
then returned null for the record's **id**, which sends every field, parameter and return of that type into
`TypeMapper.describeViaId`: a stderr `Unknown identifier (not related to type solving) '<id>'` plus the printed placeholder.
Rule to keep: **every declaration kind `JavaPreanalyzer` creates registers its item** — `visit(TypeDeclaration)` and
`visit(EnumDeclaration)` already did, records were the odd one out. The empty `/**/` that used to trail that placeholder
carried no information and made the slot read as a broken comment pair, so `describeViaId` now prints the same
`/* Java */ <name>` marker as the other two fallbacks (D-MSG).

The file-order story in `STDERR.md` was wrong and this is the correction: the six non-picocli ids were records
(`java2rust.RustSelf`, `RustVisibility`, `TypeMapper` at package level; `cli.TestParser.Where`, `Test`, `Snippet`
nested), not classes declared later in the crate. The correlation was coincidence — misses were records, hits were
classes (`module: &crate::java2rust::rust_package::RustPackage` in the same signature). Four corpus signatures fixed:

```
visibility: &crate::java2rust::rust_visibility::RustVisibility
r#self: crate::java2rust::rust_self::RustSelf
type_mapper: crate::java2rust::type_mapper::TypeMapper
r#where: &crate::cli::test_parser::Where … -> crate::cli::test_parser::Snippet
```

Measured on one corpus build with the same four sources (HEAD → now):
- `/**/` in `.rs`: **31 lines in 11 files → 0**. `/* Java */`: **53 lines in 29 files → 30 lines in 21 files** — the
  21 are 16 files / 19 lines in `javaparser_symbol_solver_core` (1 each in 13 others, 2 each in the 2 javassist adapter
  files) plus 4 files with 1 each in `java_java2rust` (`type_info.rs`, `rust_ty_params.rs`, `rust_render.rs`,
  `name_registry.rs` — all transpiling the model's own string literals).
- `Unknown identifier`: **10 → 4** lines, the 4 being picocli's nested annotation ids. `stderr.log` **1,464 → 1,462**
  lines; inside the drift band `Cannot resolve this call of` sits at 1,010 and `several overloads match` moved 238 →
  242. The sorted-set diff of the two logs is 34 one-sided HEAD lines / 32 now, all in the ambiguous-overload family
  except the 6 record ids, which simply vanish.
- `RustRender.accessor`'s bare `/* Java */` fallback (the item's third suspected site) has **0** call sites on the
  corpus — `field.rustType` is never null where it prints — so it was left alone rather than guessed at.
- `git diff --numstat generated/`: 13 files, +130/−132 (12 crate files carry only the signature fixes plus per-file
  drift, e.g. `rust_package.rs` 11/11; `stderr.log` 89/91; `array_utils.rs` 4/4 is pure drift).
- Suite: **203 run, 203 pass, 0 fail, 0 errors** (`RecordTest` 4 → 6: a record used as a field and parameter type,
  a record nested in a class; `DiagnosticsTest` 18 → 19: a disk-source run asserting the record's path prints and
  the crate's `stderr.log` keeps no `Unknown identifier` line). `cli.Main tests tests` **186 valid / 4 invalid**, the
  same 4 preview-FE snippets.

Still open, recorded rather than fixed:
- **Annotation type declarations** — no `AnnotationTypeDeclaration` visitor at all, 4 ids / 7 marker lines in
  `command_line.rs` (the new top-level item).
- **A record body carrying a field** aborts `preanalyze` (the other new item); `RecordTest`'s nested pin keeps an
  empty body until that is fixed.
- An **annotation-typed** member in a class this run *does* compile still prints the marker: correct fallback, but
  the path is now the only hint — no stderr line names the declared-but-untranspiled type separately from the
  unknown-id line.
## Finding: javaparser only attaches the symbol solver to a unit that parsed successfully

`## Bug: A record whose body carries a field aborts the run` was not about records, and its stated suspicion —
`TranspilerTypeSolver.reload` resolving a record's members "through a node whose source unit lost the per-file
symbol solver" — was wrong twice: the solver is not something a node can lose, and a class body holding the same
field was never relevant. Measured with a parse dump of the snippet (`Probe13`): `ParseResult.isSuccessful()` is
**false**, because the JAVA_25 validator emits `(line 2,col 3) Record Declarations must have zero non-static fields.`,
and javaparser stores the configured solver in the `CompilationUnit` inside `ParserConfiguration.java:381`'s
`result.ifSuccessful(resultNode -> … setData(Node.SYMBOL_RESOLVER_KEY, …))`. A partly parsed unit therefore has no
such key, `Node.getSymbolResolver()` throws `IllegalStateException: Symbol resolution not configured`, and since
`TranspilerTypeSolver.visit` resolves every `TypeDeclaration` — reached from `reload`, the **first** statement of
`preanalyze` — one validator complaint in one file kills the whole run.

Rule to keep: **a partly parsed unit keeps its solver and reports its problems.** `RustUnit`'s constructor now re-attaches
`StaticJavaParser.getParserConfiguration().getSymbolResolver()` when the parse was unsuccessful and sends each
`Problem` to `Diagnostics` as `<file>: parse problem: <javaparser's position and message>`; `toString` still puts
`// FIXME: …` in the printed program. Keeping the partial AST silently would have been the wrong fix — the invalid
construct would vanish as if it had never been written.

The construct is genuinely invalid Java: `javac --release 25` on `public record P(int a) { String b; }` answers
`error: field declaration must be static` / `(consider replacing field with record component)`. javaparser and javac
agree, so the transpiler's job is to keep going and say so. Measured after the fix:

- snippet `class TestParser { public record Where(String file, int line) { String method; } Where where; }` →
  `struct TestParser { r#where: crate::Where, }` plus `pub struct Where { method: java::lang::String, }` plus the
  `// FIXME:` line, and `test.java: parse problem: (line 2,col 3) …` on stderr.
- a disk harness (`package a;` + the record + `Snippet snippet;`) → `pub struct Snippet { method: java::lang::String, }`,
  `snippet: crate::a::a::Snippet,`, a `stderr.log` holding only the parse-problem line.
- corpus (HEAD → now, same four sources): **0** `parse problem` lines — every corpus file parses fully — and the 8
  `// FIXME:` files are pre-existing and unchanged. `stderr.log` 1,462 → **1,456**; `Cannot resolve this call of`
  1,010 → 1,004 and `several overloads match` 242 → 236 inside the drift band (earlier launches printed 1,466 / 1,464 /
  1,462 / 1,453). Sorted-set diff: 32 HEAD / 26 now one-sided lines, 31 + 25 in that ambiguous family and 1 line each
  side the `RustUnit.java` import shift (`:9:1` → `:11:1`). `git diff --numstat generated/` is 4 files — `rust_unit.rs`
  13/1 (the fix, transpiled), `array_utils.rs` 2/2 and `jar_type_solver.rs` 2/2 (drift), `stderr.log` 89/95 — with
  `array_utils.rs`'s 46 `ArrayUtils::clone(` (51 tree-wide) flat on both trees.
- suite **204 run, 204 pass, 0 fail, 0 errors** (`DiagnosticsTest` 19 → 20: a disk-source run asserting the parse
  problem appears, that no `Symbol resolution not configured` does, and that both the record's body field and its
  registered path print); `cli.Main tests tests` **186 valid / 4 invalid** — the new test has no `assertConversion`, so
  the snippet validator does not see it.

Still open, recorded rather than fixed:
- **A record body's members are dropped** — a body method and a `static` body field both print
  `#[derive(Debug, Hash, Eq, PartialEq)] pub struct Where;` (measured through the same harness); only the javac-illegal
  non-static field prints today. That is the new top-level item.
- **Annotation type declarations** — unchanged, 4 ids / 7 marker lines in `command_line.rs`.
## Finding: A record's members were dropped by the renderer, not by the analysis pass

The item's hypothesis — "the item is built from the components and the declaration body's members are never visited" —
was wrong in both halves, and the fix is two edits in `RustRender.renderRecord`, not a `JavaPreanalyzer` one.

- The members **are** visited: javaparser's `VoidVisitorAdapter.visit(RecordDeclaration)` (line 739) walks `members`,
  and `JavaPreanalyzer.visit(FieldDeclaration)` / `visit(MethodDeclaration)` built and registered their `StaticInfo` /
  `MethodInfo`. stderr proved it while stdout printed a bare struct: `test.java:1:43 in P#m: Cannot resolve this call
  of 'nonsense' …` and `test.java:1:41 in P: …` for `public record P(int a) { int m() … static int s … }`.
- The components are **not** what the struct is built from: nothing prints `getParameters()` (`members=0 parameters=2`
  for a component-only record, printing `pub struct P;`), so "a record's components render" was the other half-false
  claim — and reading one inside a body now prints `self.a`, which rustc rejects as `error[E0609]: no field 'a' on type
  '&P'`. That is the new top-level item.
- The real cause: `if (item.fields.isEmpty()) { sb.append(';'); return sb.toString(); }`. A legal record has no *instance*
  body fields, so `fields` is empty for **every** valid record and that return skipped the impl `StringJoiner`, the
  statics/globals **and** `renderImpls(info)`. The javac-illegal non-static body field (javaparser "Record Declarations
  must have zero non-static fields.", `javac --release 25` "field declaration must be static") was the only member that
  printed because it made `fields` non-empty — which is why the earlier probe read as "some members work".
- The shape now matches `renderClass`: the field list is the optional part (`;` when empty), then the impl joiner with
  suffix `"\n}"` and `"\t" + RustItem.reindent(…)` per const static and method, then the globals. D-CONST applies
  unchanged: `pub const LIMIT: i32 = 7;` inside `impl P`, `static s: i32 = 2;` after the item.

Measured:

- Suite **205 run, 205 pass, 0 fail, 0 errors** (`RecordTest` 6 → 7: `canPrintARecordsBodyStaticsToRust`; `canConvert
  RecordWithBodyToRust`, `canConvertRecordImplementsToRust` and `canConvertRecordCustomMethodsToRust` re-pinned from
  measured output — they had pinned the empty item, i.e. the bug); the pre-fix run measured **204 run, 3 failures**, exactly
  those three.
- `cli.Main tests tests` **186 → 187 valid / 4 invalid** (the same four preview-FE snippets): rustfmt parses the new
  record bodies. `~/.cargo/bin/rustc --edition 2024 --crate-type lib` compiles the statics printout (2 naming / dead-code
  warnings); the method-body one fails with that E0609.
- Corpus (same four sources): the tree holds **6** record items — all this project's own — and **4 files** grew their
  members: `rust_self.rs` 5 → 17 lines, `rust_visibility.rs` 4 → 24, `type_mapper.rs` 11 → 144, `test_parser.rs` 205 →
  211 (its `impl Where` with `describe`); inherent impl blocks went 0 → 1 in the three standalone files and 1 → 2 in
  `test_parser.rs`. `git diff --numstat generated/`: 8 files — those four (7/1, 13/1, 21/1, 134/1), `rust_render.rs`
  12/11 (the fix transpiled), `stderr.log` 88/91, plus `array_utils.rs` 3/3 and `jar_type_solver.rs` 2/2 drift.
- `stderr.log` 1,456 → **1,453**, the whole delta inside the ambiguous-overload family (`Cannot resolve this call of`
  1,004 → 1,001, `several overloads match` 236 → 233; earlier launches measured 1,466 / 1,464 / 1,462 / 1,453) and a
  sorted-set diff leaves every one-sided line in that family. Flat: 1,149 `.rs`, `unable to find the method declaration`
  46, the recursion family 158, `Cannot resolve this type` 56, `Unknown identifier` 4, `parse problem` 0, `// FIXME:` 8
  files. The unknown-type marker moved 30 lines in 21 files → **32 in 22**, the two new ones being `type_mapper.rs:36`
  and `:136` — this project's own `"/* Java */ %s".formatted(…)` statements printing inside `TypeMapper`'s newly rendered
  methods, not new unresolved sites.

Still open, recorded rather than fixed: the item at the top (a record's interfaces), then annotation type
declarations (4 ids / 7 marker lines in `command_line.rs`), unchanged. The components item is resolved — see the
finding at the end of this file.

## Finding: a record's components were in `getParameters()`, never in the field list

Resolved 2026-11-05, closing the first item (deleted here): one `ComponentFieldInfo` per `getParameters()` entry now
joins `RustItem.fields` in `JavaPreanalyzer.visit(RecordDeclaration)` (`src/java2rust/JavaPreanalyzer.java`), before
`super.visit(n, arg)` — so the components print first and any body declaration after them, and the renderer the previous
finding fixed (`RustRender.renderRecord`, which already printed `fields` when non-empty) renders them.

Probe `/tmp/probe_rec/src/a.java` (`Point` with a method and a static, `Box` with array components, `Holder` holding a
`Point`, `Ctor` with a secondary constructor) prints, with 0 diagnostics:

```rust
#[derive(Debug, Hash, Eq, PartialEq)]
pub struct Point {
        x: i32,
        label: java::lang::String,
}

impl Point {
        pub fn describe(&self) -> java::lang::String {
                return self.label + ":" + self.x;
        }

        pub fn zero() -> i32 {
                return 0;
        }
}

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct Box {
        data: &[i32],
        tail: &[java::lang::String],
}
```

rustc (`--edition 2024 --crate-type lib`) on the primitives-only probe (`/tmp/probe_out2/probe_rec2/src/a.rs`:
`record P(int a, boolean flag)`, two methods reading them): **exit 0, no output**. The same file in its pre-fix form
(`pub struct P;` plus those two methods) gives **2** errors — `error[E0609]: no field `a` on type `&P`` at `return
self.a * 2;`, the same for `self.flag`.

`ComponentFieldInfo` stands in for the component the way `BaseFieldInfo` stands in for D7's composed half: a
`VariableDeclarator(component.getType().clone(), name)` gives `FieldInfo.toString()` the printed name, while both
`analyze` and `defaultValue` describe the **component's own** type node instead of the stand-in's — the stand-in is
detached from the parsed unit, so `TypeMapper.describe`'s `resolve()` fails there. Proven by mutation: delete
`ComponentFieldInfo.defaultValue` and the probe run gains 2 lines,

```
17:20: Couldn't describe type 'String': IllegalStateException: The node is not inserted in a CompilationUnit
17:33: Couldn't describe type 'int': IllegalStateException: The node is not inserted in a CompilationUnit
```

both from the struct literal a record constructor builds (`Ctor { name: null, n: 0 }`), which is why `FieldInfo.javaDefault`
went from `private` to package-private. Reading the component's node is also what lets a class-typed component print its
D-JDK path, an array component print a slice, and a component named like a Rust keyword escape at the field site —
`RustVisibility(String in)` prints `r#in: java::lang::String,`.

Corpus (same 4 sources): `stderr.log` **1,453 → 1,459** lines, inside the 1,453-1,466 band, and a sorted `comm` of the
two logs leaves only ambiguous-overload lines on either side (`several overloads match` 233 → 239), i.e. the recorded
shuffle rather than new sites. `generated/` moves 17 files, plus the new `java2rust/component_field_info.rs`:
`java2rust/mod.rs` 1/0 (`pub mod component_field_info;`), `cli/test_parser.rs` 19/3, `java2rust/rust_self.rs` 5/1,
`rust_visibility.rs` 3/1, `type_mapper.rs` 4/1 — this project's six records gaining **19** component fields, so the reads
that used to dangle now match fields: `rust_self.rs:13` `return self.template;`, `rust_visibility.rs:20`
`"pub(in %s) ".formatted(self.r#in)`, `type_mapper.rs:33/61` `self.diagnostics` / `self.registry`,
`test_parser.rs:225` `formatted(self.file, self.line, self.suite, self.name, self.ordinal)`. The other 12 moves are the
recorded `thrown(A | B)` order and `?`-propagation noise.

Tests: `RecordTest` gained `canPrintRecordComponentsAsFields` (a class-typed component, an array component, and the read
of both from a body method — which printed `fn describe` without `pub`, that being measured too); 7 more `RecordTest`
structs and 2 `PatternSwitchTest` ones (`Pair` → `a: i32, b: i32`) were re-pinned from measured
`target/surefire-reports` output, every one of them a struct header that had gained its component lines. Suite **206 run,
0 failures** (was 205), `cli.Main tests tests` **188 valid, 4 invalid** (was 187).

Still open in the same construct: a `CompactConstructorDeclaration` (javaparser's node for `public P { }`)
has no `JavaPreanalyzer` visitor — measured again, it prints nothing and reports nothing. A record implementing an interface
is resolved — see the finding at the end of this file.

## Finding: a record's interfaces were read from javaparser's own `return null;` stub

`TypeInfo.analyzeRecord` asked `getAllInterfaces()`. For a record declaration that is `JavaParserRecordDeclaration.getAllInterfaces() { return null; }` (javaparser-symbol-solver-core 3.28.2, line 262) — a stub, not a verdict about the
language: its neighbour `getInterfaces()` (line 243) walks `wrappedNode.getImplementedTypes()`, and `ResolvedRecordDeclaration` documents that list as "all the interfaces implemented directly by this class". Records do implement
interfaces — `javac` compiles `record P(int a) implements I`, and javaparser puts the clause in the same `implementedTypes` slot a class uses. The null came from a method rather than a failure, so nothing reported it: `analyzeImpls` returns early on null and `Cannot resolve this implemented interface` never fires — 0 lines of either interface family in `stderr.log` before or after.

The fix reads `getInterfaces()` inside the same try/catch `analyzeClass` uses, which turns an unresolvable interface into a report rather than a disappearance — measured by pointing that call at `asClass()`: 2 lines,

```
src/a.java:5:1 in P2: Cannot resolve the interfaces this type implements: UnsupportedOperationException: JavaParserClassDeclaration{wrappedNode=public record P2(int a) implements Small, Big { public boolean big() { return a > 10; } }} is not a class
src/a.java:9:1 in R: Cannot resolve the interfaces this type implements: UnsupportedOperationException: … is not a class
```

and `record Q(int a) implements Small, Big` now prints, after its inherent impl block,

```
impl Small for Q {}

impl crate::Big for Q {}
```

— declaration order, the bare name for a package-private trait and the crate-rooted path for a `pub` one, the same rule a class's blocks get (D6). An unregistered interface falls back to `describe`, so a JDK one prints `impl java::lang::Runnable for R {}`. The parity probe `/tmp/probe_rec4` puts `class C implements Big2` and `record Rec implements Big2` in one file: rustc (`--edition 2024 --crate-type lib`) gives each of them `error[E0046]: not all trait items implemented, missing: `big2`` — the pre-existing empty-block pattern, so the record block is exactly as valid as the class's, and both blocks parse and resolve (`crate::a::Big` finds the trait).

Corpus: 7 record structs in 5 files, none implementing an interface, so no block is added anywhere; the only substantive move is `java2rust/type_info.rs` **16/4**, `analyze_record`'s try/catch rendered with the labeled-block translation the 4 other try sites in that file already use. `stderr.log` 1,459 → **1,458**, and the same code re-ran at **1,455** then **1,458** with every one-sided line inside the recorded ambiguity shuffle (`several overloads match` 239 → 238, `Cannot resolve this call of` 1,007 → 1,006) — drift, not this fix. 11 more files move in the noise band (`array_utils.rs` 4/4, `command_line.rs` 3/3, `jar_type_solver.rs` 2/2, 8 × 1/1).

Tests: `RecordTest.canPrintRecordImplementsMultipleInterfaces` (new) and `canConvertRecordImplementsToRust` re-pinned to gain `impl crate::Big for P2 {}`; with `getAllInterfaces()` restored the suite measures **207 run, 2 failures**, with `getInterfaces()` **207 run, 0 failures**. `cli.Main tests tests` **189 valid, 4 invalid** (was 188). The one record gap left is the compact constructor.


## Finding: an annotation type is a trait, and its members are a javaparser node kind of their own

The NEXT item named `AnnotationTypeDeclaration` / `AnnotationTypeMemberDeclaration`; **neither exists in the pinned
javaparser 3.28.2** (`unzip` on the sources jar: `caution: filename not matched`). The real names are
`AnnotationDeclaration` — `TypeDeclaration<AnnotationDeclaration>` + `Resolvable<ResolvedAnnotationDeclaration>`,
documented as "An annotation type declaration. `@interface X { … }`" — and `AnnotationMemberDeclaration`
(`BodyDeclaration<?>` with `getDefaultValue(): Optional<Expression>`). Check a javaparser API name against the
sources jar before acting on an item's wording (see the javaparser-API finding).

`AnnotationMemberDeclaration` is **not** a `MethodDeclaration`, so `JavaPreanalyzer.visit(MethodDeclaration, Object)`
never builds a `MethodInfo` for an annotation member: registering the item alone prints an empty trait.
`AnnotationMemberInfo` (a `FunctionInfo` over the member node — the same attached-node reading
`ComponentFieldInfo` does for a record component) supplies the methods, describing the return type from the member's
own type node, which resolves because it sits inside the parsed unit.

Two consequences the tests pin:

- A member's `default` has nothing to become. `int[] counts() default {};` prints `fn counts(&self) -> &[i32];` and
  reports `An annotation member's default value: Rust traits have no default, so it is dropped` — **100** such lines
  in the corpus, all from `picocli-4.7.7-sources.jar/picocli/CommandLine.java`.
- The member is **not** in `NameRegistry`'s method map: `ResolvedAnnotationMemberDeclaration` extends
  `ResolvedValueDeclaration` and has no `getQualifiedSignature()`, so only the solver can resolve a *call* of an
  annotation member. `AnnotationMemberInfo.id()` copies the `<declaring type>.<name>()` shape a zero-argument
  `MethodInfo` id has, ready for that call-site work but unused by it.

A nested annotation prints where every nested type prints — at file level — while its uses take the registered path
(`crate::a::Command`, the `InnerClassTest` `crate::B` shape): that is the nesting-path-mismatch item, not this.
The call-site family `Cannot resolve this call of '…': the solver reached JavaParserAnnotationDeclaration, which it
cannot use here` (`CommandLine.java:10918:28 in Builder#updateArgGroupAttributes` and its siblings) still measures
**237** lines naming that declaration, so the fix leaves it untouched.

## Finding: an ambiguous call propagates as the members this run registered (D-DET)

`RustItem.candidates(n, transpiler)` matches a call against the members **this run** registered — the printed name
(`escapeKeyword(camelCaseToSnakeCase(name))`) and `RustParams.size()` arity — over the item and its
`TypeInfo.supers` chain, and `RustVisitor.propagates` takes the trailing `?` from that list instead of from
javaparser: every candidate declares a `throws` ⇒ propagate, any candidate that declares none ⇒ bare, no
candidate this run can name ⇒ javaparser's answer still stands (`RustItem` stamps itself on its node through
`RustData.ITEM`, so `receiverItem` gets an unscoped or `super.` call's owner from the AST and a typed scope's
owner from `registry.item(<qualified name>)`). The other half of the same drift is closed the same way:
`FunctionInfo.thrown` and `RustCalls`' sets are `LinkedHashSet`s and `ConstructorInfo.render` sorts the list it
joins, as `MethodInfo.render` already did. `JavaPreanalyzer` reports an unresolvable call no longer at all — mid-preanalysis
this run's own members are still being registered, so the call graph cannot judge a call of a member declared below
its caller — the printer owns that line and `error`'s dedup keeps one per site.

Measured before, on `9238378` built in a detached worktree: two launches of one unchanged tree write trees differing in
**5** `.rs` files plus `stderr.log`, at 1,556/1,008 call-family/**240** ambiguity lines against 1,549/1,001/**233**
(the committed snapshot reads 1,558/1,010/242). Measured after, on this tree: **1,085/537/8** in both launches,
`diff -rq` of the two trees clean and the log's md5 identical. On the smaller `commons-lang3` + picocli corpus the
same recipe gave 645…651 lines / 488…494 call family across **4** distinct trees in 10 launches, then 233 / 76 in one
tree. Only the call family moved: `Couldn't describe type` **19**, `no package` **94**, `Cannot resolve the declared
type` **1**, `Cannot resolve this name` **81**, `Cannot resolve this field access` **71** identical before and after;
`several overloads match` fell **242 → 8** because a call this run can name is no longer an unresolved one.

The `generated/` diff that carries it is **177** files — commons_lang3 9, java_java2rust 12, javaparser_core 140,
javaparser_symbol_solver_core 14, picocli 1, plus `stderr.log` — and a HEAD-code-tree against new-code comparison of the
four dependency crates reads **168** `.rs` files (9 / 143 / 15 / 1), 589 changed lines, all of it `?`-shaped: delete
every `?` and the two sides match line-for-line in commons_lang3 (56/56, no residual), with residuals of 21 / 19 / 11
lines elsewhere — the `Ok(`/`Err(e) => break` arms a call inside a `try` gains when it starts propagating, plus two
`fn new` lines whose `/* thrown(…) */` list is now sorted. So the corpus now prints **less** propagation than a lucky
launch used to (`if !self.get_range().get().contains(range)?` → bare in `javaparser_core`): propagation follows what
this run registered, which is a real behaviour change, not only stability.

The hole to know: a body renders during `analyze`, so `propagates` only sees a candidate that was analyzed **already**
— overloads declared before the caller make the unanimity rule fire, declared after it leave the call to javaparser
(and that caller also loses its own `/* thrown(…) */` marker, because `RustCalls.callees` comes from
`unresolvedCalls`, which a refused `resolve()` never fills). That is deterministic per file order, so it is not a
launch hazard, and `ExceptionTest` pins both sides. The deeper fix is to resolve after analysis — the phase-order
trap for the third time. `RustCalls.unresolvedCalls`/`callees` still store javaparser's picks, so a thrown-list's
**content** could still move between JVMs, and `?` still prints only inside a `try`.

Recipe caveat: build the baseline in a detached worktree (`git worktree prune && git worktree add --detach /tmp/<new>
HEAD`, then `mvn -q compile exec:java` inside it) and remember that crate is named after the **source directory** —
`j2r_bh2026` in the worktree, `java_java2rust` in the repo — so a tree comparison that ignores the crate name reads a
phantom difference. Never reuse a path a stale worktree entry left behind: git refuses, and the old `generated/` sitting
there reports numbers that look real (it read 1,443/1,007/239).
## Finding: a static member is reached where D-CONST declared it (D-STATIC)

`RustVisitor.staticFieldPath(declaringId, bare)` is the single answer for the three routes that can name a static
field — `visit(NameExpr)`, `visit(FieldAccessExpr)`'s resolved-static route and that visit's
`UnsolvedSymbolException` fallback (a scope that is a type rather than a value). D-CONST splits the declaration in
two shapes and the path now follows the shape: a compile-time constant is a `const` **inside** `impl <Item>`, so
it carries the type segment (`owner.path()` / `absolutePath()`); any other static is a module-level `static` printed
**beside** the item, so the path stops at the module (`owner.module.path` / `absolute`). D-PATH still decides the
root (`registry.printing`), and the lookup takes the **raw Java name**, because that is the spelling `StaticInfo`
declares — a snake_cased reference to a camelCase static pointed at nothing.

Two traps this item paid for. `StaticInfo.isConst` is only assigned by `StaticInfo.analyze`, so a print site that
**reads** it can disagree with the declaration it is printing next to: instrumentation counted 46 `isConst=true`
against 1 `isConst=false` for one static, and the corpus printed `crate::…::string_utils::INDEX_NOT_FOUND` beside
`pub const INDEX_NOT_FOUND` inside `impl StringUtils`. The print site therefore **asks**
`StaticInfo.promotable(transpiler)`, the same cached predicate the declaration decides with. And a static is not
instance state: `RustCalls.addCallee` skips a static callee (`onSelf && !resolved.isStatic()`) and
`JavaPreanalyzer.reachableField` answers false for one, so writing a static no longer drags `&mut self` through the
call graph.

The item's own prose had drifted too, measured on a detached worktree of `f2e3583`: the probe's static `g` already
printed `fn g(x: i32) -> i32` (no `&self`), and HEAD prints `struct A;` plus a module-level `static f: i32;` rather
than the `struct A { static f: i32; }` the item quoted. The live symptom was `self.f` alone — re-verify a NEXT
quote before believing its diagnosis.

Measured corpus consequence (`mvn -q compile exec:java`): **332** files, 4,085 insertions / 4,041 deletions;
`self.` **51,604 → 47,587** (−4,017) and `crate::` **37,829 → 42,160** (+4,331) counted with the identical recipe
on both trees; **284** of the 332 changed files are identical once every `name::` qualifier and `self.`/`base.` prefix
is collapsed, and the 48 residual files' 86 unique changed pairs are all static-path rewrites, snake-to-declared-name
fixes, constructor-context `self_.` writes, or one self-hosted line of this repo's own new comment. No signature
moved in the four dependency crates (`&self)` 713 / 13,784 / 1,410 / 693 and `mut self)` 106 / 1,809 / 3 / 47
identical, static and const declaration counts identical at 313/240, 182/22, 34/2, 15/30), and `stderr.log` stays
**1,085** lines with an md5 identical to HEAD — no diagnostic appears or disappears. Two launches of this tree write
byte-identical crates (tree md5 `ce8e4651f5188a32b246bfd852bbc9d5` twice), so the D-DET guarantee survives a print
site that mutates a cache.

Still open, with measurements:

- An interface's (or enum's) `static final` constant prints **nothing** and reports **nothing**: `interface I {
static final int C = 5; }` → `trait I {}`. `RustRender` never renders those items, so the constant is
simply absent — `Coverage.md` already says "enum / interface static fields are still dropped by `RustRender`",
and now the same silence applies to a body that would have read it.
- A static named after a Rust keyword prints unescaped on **both** sides: the corpus's only one is
`node_finder_visitor.rs`'s `static fn: java::util::function::BiFunction;` with references
`crate::…::node_finder_visitor::fn.apply(n, arg)` — self-consistent, invalid Rust; `escapeKeyword` is not
applied to `StaticInfo.toString()`'s name. Neither the const nor the global shape escapes it.
- A static whose only write is in a `static { … }` block still declares the uninitializable `static F: &[i32];`
(a Rust `static` needs a value); the block's write is now `crate::F = …` in the comment, so the comment at
least reads correctly.

Also worth knowing: `base: <superclass>` is added for a superclass that has **only** statics (pinned by
`InheritanceTest.canComposeABaseFieldForASuperclassWithoutFields`), so a `base` field is not evidence that the
superclass holds instance state.

## Finding: a nested member reached where the flattening printed it leaves three edges (2026-11-05)

Measured after the fix (`RustVisitor.memberTypePath` / `typeMemberPath` / `variantPath`), on the regenerated tree (189 files, **2,376 insertions / 2,443 deletions**, two launches byte-identical, tree md5 `6a6a2ca3b6e2f82e957c431188f191f9`):

- **71** of **7,423** `use` lines still spell their last segment with the raw Java name — `generated/picocli/src/picocli/command_line.rs:32-34`'s `use crate::picocli::command_line::Overflow::SPAN;` sits beside a declared `pub enum Overflow { Truncate, Span, Wrap }` while the **14** body lines now read `Overflow::Span`. Only the import side lags, and that is the `use`-roots item's territory.
- A **JDK** nested-type chain keeps the Java nesting: **16** two-hop `Pascal::Pascal::Pascal` chains remain — `Character::UnicodeBlock::…` **15** and `Normalizer::Form::NFKD` **1** — every one an id this run never registers, so `memberTypePath`/`typeMemberPath` answer null and the chain prints raw. Whether it resolves is the assumed `java` crate's contract (D-JDK), not this fix's.
- Two nested types that share a **simple name** in one file module collide: `A { static class Box { static int n() } }` plus `B { static class Box { static int m() } }` prints two `pub struct Box;` and two `impl Box` blocks, and `User.u()` becomes `Box::n() + Box::m()`. D-T12 flattening already collided the *declarations*, so this fix did not create the clash — but it does turn a path that never resolved into one that silently binds whichever duplicate survives, because nothing disambiguates a flattened member by its enclosing type.
- The variant spelling is read from `TypeInfo.constants` (`Java2Rust.toPascalCase(name)`) and `variantPath` answers **only** when that list contains it, so an unregistered enum keeps its raw Java spelling rather than inventing a PascalCase name. The resolved route takes the enclosing enum id through `getType().asReferenceType()` because 3.28.2's `ResolvedEnumConstantDeclaration` has no `declaringType()`; `printEnumConstant` is untouched, so a bare resolved constant (WS7) and a chained one now print the same thing.


