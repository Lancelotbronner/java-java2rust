## Status: started

# java2rust — implementation plan (49 known failures → 0)

**Baseline (2026-10-24, `mvn test`): 124 run, 75 pass, 49 fail, 0 errors.**
Every one of the 49 failures was diffed against the pinned expectation
(`/tmp/failure_diffs.txt`, surefire reports) and mapped to a concrete generator
change. This plan groups them into **9 workstreams** and **12 tasks**.

**Summary**
- Workstreams: **9** (WS1…WS9)
- Tasks: **12** (T1…T12, medium-sized, one per agent session)
- Recommended order: **T1 → T4 → T2 → T6 → T7 → T3 → T5 → T11 → T8 → T9 → T10 → T12**
  (T6/T7/T3/T5/T11 are mutually independent and may be reordered or parallelized once T1 and T2 land)
- Headline: **T1 is a test-only "decision register" re-pin batch.** The re-pinned
  expectations (2026-09-17…2026-10-02) are **not internally consistent** with each
  other or with several currently-passing pins (detailed in §Decision register).
  Without picking one coherent design and re-pinning ~9 losing expectations up
  front, a handful of tests are mathematically impossible (two pins contain
  literal typos). All subsequent tasks build on that one design.
- Top-3 highest-impact tasks: **T2** (type-name mapping — 8 tests, and the
  foundation for exceptions/enums/inheritance), **T8** (try/catch match model —
  8 tests), **T9** (inheritance model — 6 tests).
- Big risk: **~9 currently-passing tests must be re-pinned** (accepted
  regressions, listed per decision below). These are clean breaking changes to
  the output spec — there are no users, and the old pins are documented in the
  test sources themselves as known-invalid Rust (see TODO comments in
  `tests/CollectionsFactoryTest.java:5`, `tests/ExceptionTest.java:164,195`,
  `tests/EnumTest.java:144`).

---

## Decision register (read before touching the generator)

The 34 re-pinned expectations contradict each other and ~9 passing pins. Each
decision below picks the **re-pinned side as the spec** where a re-pin exists,
otherwise the idiomatic-Rust side, and lists exactly which expectations must be
re-pinned (T1). Justification for every re-pin: the losing pin is either
invalid Rust, a typo, or the minority of conflicting pins.

| # | Decision | Loser(s) to re-pin (T1) | Why |
|---|---|---|---|
| D1 | **Type positions:** wrapper→primitive (`java.lang.Integer`→`i32`); JDK collection aliases bare with type args (`List`→`Vec<T>`, `Map`→`HashMap<K,V>`, `Set`→`HashSet<T>`, via existing `JavaTranspiler.JDK_TYPES`); other **resolvable** types → bare simple name + args (`Runnable`, `Function<i32,i32>`, `Optional<i32>`, `String`); unresolvable → existing `/* Java */ fqn:: /**/` comment form (dots→`::`) | `LambdaTest.canConvertLambdaToRust` (`java::lang::Runnable`→`Runnable`); `LambdaTest.canConvertLambdaWithParamsToRust` (`java::util::function::Function<java::lang::Integer, java::lang::Integer>`→`Function<i32, i32>`); `LambdaTest.canConvertLambdaReturnSideEffectToRust` (`java::util::function::Supplier<Integer>`→`Supplier<i32>`); `EnumTest.canConvertEnumWithMethodsToRust` impl block (`java::lang::String`→`String`) | Passing pins already use bare `Runnable` (LambdaTest closure), `/* Java */ … /**/` (functional interfaces); re-pins use `i32`/`Vec`/`HashMap`/bare names in GenericsTest. FQN-with-`::` is the minority and non-idiomatic |
| D2 | **Call scopes (expressions):** strip to the simple name — `IOException::new`, `Optional::of`, `List::of`, `Files::readString` | `VarTest.canConvertVarInferenceToRust` (`java::util::List::of`→`List::of`); **currently passing** `StringTest.canConvertStringMethodsToRust` (`java.nio.file.Files::readString`→`Files::readString`) and `CollectionsFactoryTest.canConvertCollectionsFactoriesToRust` (`java.util.List::of`→`List::of`, plus D3) | Re-pinned failing pins use simple names (ExceptionTest, GenericsTest); dotted FQN is invalid Rust anyway. Tension with README roadmap item "ensure all printed types use the full path" — revisit only when `RustPackage`→`RustJar` import tracking (roadmap) lands and real crate paths exist |
| D3 | **Struct field initializers: dropped** (Rust struct fields have no default values) | **currently passing** `CollectionsFactoryTest` (pins `l: Vec = java.util.List::of("a"),` — its own TODO comment says this was captured from the generator and is invalid Rust) | Only legal Rust option; `ImportPackageTest` re-pin already expects the dropped form |
| D4 | **Array sizes always `_`** (`[i32; _]`), including with initializers; fix the multidim double-bracket bug (`[[i32; _]; _]`) | **currently passing** `ArrayTest.canConvertArrayInitializationToRust` (`[i32; 3]`→`[i32; _]`) | `ArrayTest.canConvertArrayDeclaration` was re-pinned to `_`; the two pins are the same syntax and cannot both hold. `_` is the more recent pin |
| D5 | **Empty traits get braces:** `trait X {}` | **currently passing** `InheritanceTest.canConvertInterfaceWithImplements` and `canConvertClassWithMultipleImplementations` (both pin `trait B;` — a Rust parse error, flagged by the TODO at `tests/EnumTest.java:144`) | `trait I;` is invalid Rust; re-pins (SealedClassTest, EnumTest) demand `{}` |
| D6 | **`impl` for same-crate traits: bare name** (`impl A for B`, not `impl crate::A for B`) | same two `InheritanceTest` tests as D5 (they pin `impl crate::B for A {}`) | Re-pinned `canConvertInheritance` pins bare names; `crate::` prefix on a local trait is wrong |
| D7 | **Superclass fields flattened into the subclass struct; no `base: crate::A` field** | **currently passing** `InheritanceTest.canConvertConstructorDelegationToRust` (pins `base: crate::A`) | Re-pins (ClassWithExtends/Constructors/Inheritance) all show flat fields; flattening is the idiomatic model and removes an IR field (breaking, welcome) |
| D8 | **Switch expression = tail-expression `match`, no `return`** | **currently passing** `SwitchTest.canConvertSwitchExpressionWithDefaultToRust` and (check) `canConvertSwitchExpressionNoDefaultToRust` (pinned to old actual `return match …;`) | Re-pinned `canConvertSwitchExpressionToMatch` demands the tail form; it is also the idiomatic one |
| D9 | **Static methods: no `&self`** (`fn m() {}`) | **currently passing** `ClassTest.putSelfAsParam` (pins static→`&self`; Coverage.md row "static → `&self`") | Re-pinned `canConvertClassWithStaticMethods` and `EnumTest` (`fn find(s: String)`) both omit self; no users, `RustParams`/`RustSelf` change is trivial |
| D10 | **String `+` → `format!` with named inline args** (`format!("Hello, {name}!")`), reusing/extending the dead `genStringExprSequence`/`printStringExpression` helpers in RustVisitor | `StringTest.canConvertStringConcatenationToRust` — pin is `"5 choose " + i + "gdgahdgs"` (uses `+`, **and drops a literal's leading space**: unimplementable typo). Re-pin to the `format!` form, e.g. `let s: String = format!("5 choose {i}gdgahdgs");` | ExpressionTest re-pin demands `format!`; the StringTest pin is invalid Rust (`String + i32`) and corrupts a string literal |
| D11 | **`CommentTest.packageDeclarationJavadoc`: re-pin `///! License` → `///! Licence`** (verbatim from source) | itself (it's a failing test, but no generator change can make it pass — the source says `Licence`, the pin says `License`) | Transpilers don't rewrite words; the rest of the fix (emitting `///!` at all) is real work, see WS8 |
| D12 | **`@Test` → `#[test] fn name()` with self dropped** | none (only `AnnotationTest.testTestAnnotation` pins this) | Re-pin |
| D13 | **`return null` → `unimplemented!();`** | none known | GenericsTest re-pin |
| D14 | **Inner/anonymous classes:** member/local classes → top-level `struct` + `impl`; anonymous class → `struct` + `impl` (single abstract method: closure). All three `InnerClassTest` pins are placeholder-quality (one contains a `//TODO: … How do we represent that in Rust?` inside the expected string, one pins `return ;`, one has unbalanced braces) → re-pin all three to the chosen model's actual output | all 3 `InnerClassTest` tests | No coherent Rust model can match the existing pins; they are aspirational notes, not a spec |

Re-pin totals: **~14 expectations** — 9 in currently-passing tests (accepted
regressions: `StringTest.canConvertStringMethodsToRust`,
`CollectionsFactoryTest.canConvertCollectionsFactoriesToRust`,
`ArrayTest.canConvertArrayInitializationToRust`,
`InheritanceTest.{canConvertInterfaceWithImplements,
canConvertClassWithMultipleImplementations, canConvertConstructorDelegationToRust}`,
`SwitchTest.canConvertSwitchExpressionWithDefaultToRust`,
`ClassTest.putSelfAsParam`, plus
`SwitchTest.canConvertSwitchExpressionNoDefaultToRust` if it pins the `return`
form) and ~5 in currently-failing tests whose pins are self-contradictory or
typo'd. **After T1, the re-pinned suite is the spec.**

---

## Workstreams

### WS1 — Expression & statement one-liners (9 failing tests)
- **Goal:** small, surgical RustVisitor fixes with no design change.
- **Failing tests:** `ExpressionTest.canConvertBitwiseOperatorsToRust`,
  `AssertTest.{canConvertAssertToRust, canConvertAssertWithMessageToRust}`,
  `NameTest.testMethodCall`, `ForTest.canConvertWhileWithBreakToRust`,
  `IfElseTest.canConvertTernaryWithSideEffectsToRust`,
  `SwitchTest.{canConvertSwitchExpressionToMatch, canConvertYieldToRust}`.
  (`VarTest` lands here conceptually but its `List::of` scope needs T2.)
- **Files/functions (all in `src/java2rust/RustVisitor.java` unless noted):**
  - `visit(UnaryExpr)` (~L1673): `BITWISE_COMPLEMENT` prints `~` → print `!`.
  - `visit(AssertStmt)` (~L193): stray space in `assert!( ` and ` : ` separator →
    `assert!(cond);` / `assert!(cond, "msg");`.
  - `visit(NameExpr)` (~L1201): `UnsolvedSymbolException` catch prints the raw
    name → run it through the same snake_case path as resolved names
    (`toSnakeIfNecessary` / `Java2Rust.identifier`). Fixes `xAA.xAAB()` →
    `x_a_a.x_a_a_b()`.
  - `visit(VarType)` (~L1945): drops the `/* VarType */` marker by emitting
    nothing (`let x = 1;`).
  - Keyword escaping for identifiers: new helper in `src/java2rust/Java2Rust.java`
    (e.g. `escapeKeyword`: `loop`→`loop_`, `match`→`match_`, `type`→`type_`, …)
    applied where names are registered/printed (`RustMethod`/`RustField` naming
    in `DeclVisitor`); fixes method `loop` → `fn loop_`.
  - `visit(ConditionalExpr)` (~L524): ternary whose branch is a `BlockExpr` →
    inline single-line `if c { let v = x; x += 1; v } else { … }`; requires
    **mut-local analysis** (pin expects `let mut x: i32 = 1;` when the local is
    mutated inside the branches) — extend the existing mutability walk
    (currently `DeclVisitor.visit(AssignExpr)` for fields/params) to locals.
  - `visit(SwitchExpr)` (~L2005) + `visit(ReturnStmt)` (~L1424): in tail
    position, emit bare `match x { … }` without `return` (D8).
  - `visit(YieldStmt)` (~L2023): emit `yield <expr>` and mark the enclosing
    method `gen fn` (nightly; README targets nightly). Pin:
    `gen fn m(&self, s: String) -> i32 { return match s { "a" => yield 1, _ => 0, }; }`
    — note this pin keeps `return match` because `yield` appears inside an arm,
    so D8's tail form does **not** apply when the match contains a `yield`.
- **Done =** 7 tests pass (`VarTest` counted under T2): the 7 listed above minus
  `VarTest` — i.e. AssertTest×2, NameTest, ForTest.whileWithBreak,
  IfElseTest, SwitchTest×2, ExpressionTest.bitwise.

### WS2 — String concatenation → `format!` (4 failing tests)
- **Goal:** Java `+` on strings becomes `format!("… {name} …")` with named
  inline arguments (re-pins use `{i}`, `{name}` — never positional `{}`).
- **Failing tests:** `ExpressionTest.canConvertStringConcatenationToRust`,
  `ForTest.{canConvertCompleteForToRust, canConvertForWithMultipleInitToRust}`,
  `StringTest.canConvertStringConcatenationToRust` (re-pinned in T1 per D10).
- **Files/functions:** `src/java2rust/RustVisitor.java` —
  `visit(BinaryExpr)` (~L232): when either side is a String literal/expression,
  build the `format!` call. **Reuse the dead helpers**
  `genStringExprSequence`/`printStringExpression` (~L2256-2300) — they already
  implement the emission; they only need (a) to actually be called and (b)
  positional `{}` changed to named inline `{ident}` for variable operands
  (literals stay inline in the format string). Do not write a parallel
  implementation.
- **Done =** 4 tests pass.

### WS3 — `mut` parameters (2 failing tests)
- **Goal:** a parameter targeted by `++`/`--` (or assignment) is printed
  `mut name: T`.
- **Failing tests:** `ExpressionTest.canConvertUnaryOperatorsToRust`,
  `ForTest.canConvertDoWhileWithBreakToRust` (both diff only on `mut x: i32`).
- **Files/functions:** `src/java2rust/DeclVisitor.java` — add
  `visit(UnaryExpr)` mirroring the existing `visit(AssignExpr)`
  (`isMutableScope` logic) for `PLUSPLUS`/`MINUSMINUS` whose operand names a
  parameter. `RustParam.isMutable` already exists and already prints `mut`; no
  IR change.
- **Done =** 2 tests pass.

### WS4 — try/catch → match model (8 failing tests, largest single rewrite)
- **Goal:** one consistent model for the whole `ExceptionTest` failure set:
  ```rust
  let r0 = 'try0: {
      { let c: StringWriter = StringWriter::new(); <resource init stmts>; }   // resources: BLOCK, one `let` per resource
      <body stmts>
      break 'try0 Ok(());
  };
  match r0 {
      Err(e @ <Type>) => { <handler> },        // one arm per catch clause
      Err(e @ (A | B)) => { … },               // multi-catch: parenthesized or-pattern
      Err(_) => (),                            // catch-all swallows (no more `Err(e)?` rethrow arm)
      Ok(_) => (),
  }
  ```
  Nested try rethrows as `break 'tryN Err(e);` (already emitted correctly).
  `throw` stays `return Err(Type::new(…))` with the scope stripped (D2).
- **Failing tests:** all 8 of `ExceptionTest`:
  `canConvertTryCatchToRust`, `canConvertMultiCatchWithFinallyToRust`,
  `canConvertNestedTryRethrowToRust`, `canConvertTryWithResourcesToRust`,
  `canConvertCheckedUncheckedExceptionsToRust`, `canConvertMultiCatchOrSyntaxToRust`,
  `canConvertMultipleResourcesToRust`, `canConvertAutoCloseableLocalToRust`.
- **Files/functions:** `src/java2rust/RustVisitor.java`:
  - `visit(TryStmt)` (~L1574): rewrite arm emission — drop the
    `Err(e) => Err(e)?` and bare `Ok` arms, emit `Err(_) => (),` +
    `Ok(_) => (),`; fix the or-pattern name mangling
    (`IllegalArgumentExceptionIllegalStateException | ` → `(A | B)`); resources
    in a block `{ … }` instead of `( … )`.
  - `visit(UnionType)` (~L1410): parenthesize `A | B` for patterns.
  - `visit(ObjectCreationExpr)` (~L1284) and `visit(MethodCallExpr)` (~L1062):
    strip scopes to the simple name (shared with T2 — implement once, used here).
  - Resource declarations: type from the resolved resource type, name
    keyword-escaped (`in` → `in_`, per the multiple-resources pin).
- **Done =** 8 tests pass.

### WS5 — Type-name mapping & generics (7 failing tests + the re-pin targets)
- **Goal:** implement D1/D2/D13 end-to-end. This is the highest-leverage
  workstream: the mapping exists in `JavaTranspiler.JDK_TYPES` but the printing
  path barely uses it, and no type arguments are printed on the alias path.
- **Failing tests:** all 3 of `GenericsTest`
  (`canConvertGenerics`, `canConvertBoundsAndWildcardsToRust`,
  `canConvertNestedGenericsToRust`), all 3 of `LambdaTest`
  (`canConvertLambdaToRust`, `canConvertLambdaWithParamsToRust`,
  `canConvertLambdaReturnSideEffectToRust` — re-pinned in T1),
  `ImportPackageTest.canConvertPackageAndImportsToRust`.
  Also flips the T1 re-pins: `CollectionsFactoryTest`,
  `StringTest.canConvertStringMethodsToRust`, `VarTest` (with T4's VarType
  omission).
- **Files/functions:**
  - `src/java2rust/JavaTranspiler.java`: `describe`/`describeViaId`
    (~L278-323) — make the printed type name follow D1 for **all** resolvable
    ids (bare simple name + rendered type args), keep the `/* Java */ fqn:: /**/`
    fallback for unresolvable ids; `JDK_TYPES` entries (Vec/HashMap/HashSet/String)
    printed bare **with** their type arguments (fix the `HashMap = …` /
    missing-args bug visible in the nested-generics actual).
  - `src/java2rust/RustVisitor.java`: `visit(ClassOrInterfaceType)` / reference
    type printing (emit `<…>` args, unbox `Integer`→`i32`),
    `visit(NameExpr)`/`visit(MethodCallExpr)`/`visit(ObjectCreationExpr)`
    (scope stripping per D2), `visit(NullLiteralExpr)`/`visit(ReturnStmt)`
    (`return null` → `unimplemented!();`, D13), `visit(TypeParameter)` (~L1655):
    **drop class bounds**, keep trait bounds as
    `T: /* Java */ java::lang::Number /**/>`, drop wildcards (`? extends T`,
    `? super T` → plain `T`).
  - `src/java2rust/RustTyParams.java`: `toRustImpl`/`toRustBounds` — same
    class-vs-trait bound distinction.
- **Done =** 8 tests pass: GenericsTest×2 (NestedGenerics, BoundsAndWildcards —
  `canConvertGenerics` also needs T3's bound dropping, but both are in this
  stream; count all 3 once T3 lands), LambdaTest×3, ImportPackageTest,
  CollectionsFactoryTest, StringTest.methods, VarTest.

### WS6 — Inheritance model (6 failing tests)
- **Goal:** the re-pinned model: every (abstract) class/interface gets a
  `trait <Name> { fn get_x(&self) -> i32; fn set_x(&mut self, x: i32); }`
  (setters get `&mut self` via the existing field-mutation analysis);
  subclasses chain with **supertraits** (`trait B: A`); concrete classes
  **flatten** inherited fields into their own struct (D7); each concrete class
  emits one `impl <Trait> for <Struct>` per trait in its chain (bare names,
  D6); classes with no fields become unit structs (`struct A;`); static
  methods lose `&self` (D9); empty traits get `{}` (D5). `sealed`/`non-sealed`
  keywords are dropped.
- **Failing tests:** all 5 of `InheritanceTest`
  (`canConvertInheritance`, `canConvertClassWithExtends`,
  `canConvertClassWithConstructors`, `canConvertClassWithDefaultMethods`,
  `canConvertClassWithStaticMethods`),
  `SealedClassTest.canConvertSealedClassesToRust`.
- **Files/functions:**
  - `src/java2rust/DeclVisitor.java`: `visit(ClassOrInterfaceDeclaration)` —
    register a `RustInterface` for abstract classes/interfaces (method lists
    from the declaration), compute the supertrait list from
    `extends`+`implements`.
  - `src/java2rust/RustClass.java`: delete the `base` field
    (constructor `fields.add(new RustField("base", superClass))`), flatten
    superclass fields instead; unit-struct emission when field-less.
  - `src/java2rust/RustInterface.java`: emit `trait X { … }` (D5 — replace the
    `sb.append(';')` empty-case), supertrait list after the name, `&mut self`
    for setter methods.
  - `src/java2rust/RustMethod.java` / `RustParams`: static → `RustSelf.NONE`
    (D9); `@Test` → drop self (D12 — shared with WS8).
  - `src/java2rust/RustUnit.java`/`RustPackage.java` or `RustClass.toString()`:
    ordering = trait(s), struct, `impl for` blocks, then the inherent `impl`.
- **Done =** 6 tests pass (+ the T1 re-pins `InheritanceTest`×3,
  `ClassTest.putSelfAsParam`, `SealedClassTest` stay green).

### WS7 — Enum completion (4 failing tests)
- **Goal:** enums are valid Rust: trailing comma after the last constant,
  constructor fields **not** inside the enum body, a match-based accessor in an
  `impl` block, and an `impl` block for enum methods (statics without `self`).
- **Failing tests:** all 4 of `EnumTest`
  (`canConvertEnumWithValuesToRust`, `enumDeclarationCreatesNewBlock`,
  `canConvertEnumWithMethodsToRust`, `canConvertEnumImplementsMultipleToRust`).
- **Files/functions:**
  - `src/java2rust/RustEnum.java`: `toString()` — trailing commas; move
    per-constant field values out of the body into
    `pub fn code(self) -> i32 { match self { Status::Active => 1, … } }`;
    emit an `impl` block for methods (statics via D9).
  - `src/java2rust/RustVisitor.java`: `visit(EnumDeclaration)` (~L665) — the
    inline enum-printing path must follow the same rules.
  - `canConvertEnumImplementsMultipleToRust` needs D5 (`trait I {}`) — lands
    with WS6, so WS7 runs after it.
- **Done =** 4 tests pass.

### WS8 — Comments / annotations / arrays pack (6 failing tests)
- **Goal:** the loose collection of output-hygiene fixes.
- **Failing tests:** `AnnotationTest.{testTestAnnotation (D12),
  canConvertMiscAnnotationsToRust}`, `CommentTest.{packageDeclarationJavadoc,
  noDuplicateJavadocComments}`, `ArrayTest.{canConvertArrayDeclaration (D4),
  canConvertMultidimensionalArrayToRust}`.
- **Files/functions:**
  - `@Test` → `#[test]` without `&self`: `RustMethod.toRustAttribute` + param
    logic (shared with WS6 — implement once).
  - Unknown annotations: `RustVisitor` `visit(MarkerAnnotationExpr)` /
    `visit(NormalAnnotationExpr)` / `visit(SingleMemberAnnotationExpr)` stop
    emitting their `MarkerAnnotationExpr`-style debug comments (drop silently);
    this currently corrupts the whole following declaration.
  - Package javadoc: `DeclVisitor.visit(PackageDeclaration)` already calls
    `modules.peek().setPackageComment(renderInnerComment(…))` — investigate why
    the `///! …` line never reaches the output (comment attachment vs
    `RustPackage.toString`), emit it before the first item; keep the current
    behavior of not printing `// package x;` in unit output. Re-pin the
    `License`/`Licence` typo (D11).
  - `CommentTest.noDuplicateJavadocComments`: member javadoc must be rendered
    inside the `impl`/`trait` body with body indentation, once per member (no
    duplicate), and a line comment directly above an fn must stay attached to
    the fn at the right indent. Check `RustClass`/`RustInterface`/`RustMethod`
    `toString` comment rendering.
  - Arrays: `RustVisitor.visit(ArrayType)` (~L1380) + `getArrayDeclaration` —
    size always `_` (D4), and fix the multidimensional double-bracket
    (`[[i32; _]; _]`, not `[[[i32; _]; 2]; 2]`).
- **Done =** 6 tests pass.

### WS9 — Inner / anonymous classes (3 failing tests)
- **Goal:** a coherent model per D14, then re-pin to its real output.
- **Failing tests:** all 3 of `InnerClassTest`.
- **Approach:** member/local class declarations → top-level `struct` + `impl`
  (the re-pins already sketch this: `struct Nested; impl Nested { … }`).
  Anonymous class expression → `struct Anon; impl Anon { … }` + instantiate, or
  a closure when the target type has exactly one abstract method. Also decide
  `Object` handling: `JDK_TYPES` maps `java.lang.Object`→`()`, but the (re-pinned)
  `canConvertAnonClassWithCtorArgsToRust` sketch uses `Object` — recommend
  `Object` (drop the `()` mapping) and re-pin accordingly.
  **This task ends with re-pinning all 3 tests to the model's actual output**
  (the existing pins are unmatchable — see D14).
- **Files/functions:** `DeclVisitor` (member/local class declarations),
  `RustVisitor.visit(ObjectCreationExpr)` (~L1284, anonymous bodies),
  `JavaTranspiler.JDK_TYPES`.
- **Done =** 3 tests pass against the re-pinned model.

---

## Tasks (one focused feature per agent session)

| Task | Workstream | Dependency | Acceptance (newly passing / total green) |
|---|---|---|---|
| **T1 — Re-pin the losing expectations** (test files only: edit ~14 pins per §Decision register; add a one-line comment above each re-pin citing the decision) | — | none — **first** | `mvn test` still 75 pass; the re-pinned currently-passing tests still pass (now against corrected pins); no generator changes |
| **T4 — One-liner expression/statement fixes** (bitwise `!`, assert, NameExpr snake_case, keyword escape `loop_`, VarType omission) | WS1 | T1 | AssertTest×2, NameTest, ForTest.whileWithBreak pass (+4) |
| **T2 — Type-name mapping core** (D1+D2+D3: JDK aliases bare with args, unbox wrappers, resolvable→simple name, unresolvable comment, scope stripping, drop field initializers) | WS5 | T1 | GenericsTest.NestedGenerics, ImportPackageTest, LambdaTest×3, VarTest, CollectionsFactoryTest, StringTest.methods green (8 tests; the other 2 of these may need T3) |
| **T6 — String concat → `format!`** (wire dead helpers, named `{ident}`) | WS2 | T1 | ExpressionTest.string, ForTest×2, StringTest.concat pass (4) |
| **T7 — `mut` parameters** (DeclVisitor UnaryExpr) | WS3 | T1 (independent of T2) | ExpressionTest.unary, ForTest.doWhile pass (2) |
| **T3 — Generics bounds / wildcards / `unimplemented!()`** (drop class bounds, trait-bound comment form, wildcards dropped, `return null`) | WS5 | T2 | all 3 GenericsTest pass (3) |
| **T5 — Ternary side effects, switch-expression tail, `gen fn`/`yield`** (incl. mut-local analysis for the ternary pin; remember: `return match` stays when a `yield` is inside) | WS1 | T1 (independent of T2) | IfElseTest, SwitchTest×2 pass (3; WithDefault/NoDefault re-pins stay green) |
| **T11 — Comments/annotations/arrays pack** | WS8 | T1 (annotation-self fix shared with T9 — coordinate or do one first) | AnnotationTest×2, CommentTest×2, ArrayTest×2 pass (6) |
| **T8 — try/catch match model rewrite** | WS4 | T2 (scope stripping) | all 8 ExceptionTest pass (8) |
| **T9 — Inheritance model** (traits+supertraits, flattening, `impl for`, statics, `trait X {}`) | WS6 | T2 | InheritanceTest×5, SealedClassTest pass (6; T1 re-pins stay green) |
| **T10 — Enum completion** | WS7 | T9 (D5 braces) | all 4 EnumTest pass (4) |
| **T12 — Inner/anonymous classes** (design per D14, implement, re-pin 3 tests to model output) | WS9 | T2, T9 | all 3 InnerClassTest pass (3) |

**Cumulative target: 49/49 of the original failures green, 75→75 passing
otherwise (the ~9 accepted re-pins remain passing in their corrected form),
0 errors.** After T12: `124 run, 124 pass` is achievable.

**Recommended execution order & why:**
T1 → T4 → T2 → T6 → T7 → T3 → T5 → T11 → T8 → T9 → T10 → T12.
T1 unblocks everything; T4 banks quick wins; T2 is the foundation most later
tasks print through; T6/T7/T3/T5/T11 are independent (any order, parallelizable);
T8/T9/T10 depend on T2 (and T10 on T9); T12 last because it ends by
re-pinning its own tests.

---

## Risks & breaking changes

1. **The re-pinned spec is internally inconsistent (biggest risk).** Mitigated
   by T1 + the decision register: after T1 there is exactly one coherent spec.
   If a later implementer finds another contradiction, resolve it the same
   way (re-pin the losing side, leave a comment citing the decision) and add it
   to this file.
2. **Accepted regressions of ~9 passing tests** (listed per decision). These
   are deliberate breaking output changes with no users; every loser is either
   invalid Rust or a documented known-bad pin (TODO comments exist in the test
   sources). Update `tests/Coverage.md` statuses as each task lands (it is the
   kept-current map); do **not** edit AGENTS.md (stale counts noted there).
3. **T2 (type mapping) ripples through all 75 passing tests.** Any passing pin
   that hard-codes a dotted FQN, boxed type, or `base:` field will flip.
   Mitigation: run the full suite immediately after T2 and classify every new
   red as (a) expected (on the re-pin list) or (b) a bug in T2. Known exposed:
   `CollectionsFactoryTest`, `StringTest.canConvertStringMethodsToRust`.
   Watch also `LambdaTest.canConvertFunctionalInterfacesToRust` (passing, pins
   `/* Java */ java::util::function::Supplier /**/`): resolution is
   import-sensitive — if T2's mapping makes `Supplier` resolvable in that
   snippet's context, re-pin it per D1; otherwise leave it.
4. **T7/T9 change IR (`RustClass.base` deleted, `RustParams` self-kinds) —
   breaking, welcome** (no users). The `generated/` folder (transpiled
   self-project) output will change wholesale after T2/T4/T8/T9; that is the
   intended signal, not a bug. Regenerate it only at the end, if at all.
5. **`gen fn` / `yield` (T5) and `mut`-local analysis** target nightly-only or
   analysis-heavy behavior that cannot be compile-checked here (no nightly
   toolchain, no rustfmt). Correctness = exact string match against pins only.
   Keep the `yield`-keeps-`return` exception from over-generalizing the tail
   form.
6. **T8 rewrite risk:** the labeled-block + `match` model is new; keep the
   existing `let r0 = 'try0: { … }` skeleton (already half-correct) and only
   fix arm/resource emission to minimize blast radius on the passing
   `ExceptionTest.canConvertThrowToRust`.
7. **Doc drift:** `AGENTS.md` still claims 125/109/16; `tests/Coverage.md` is
   canonical (124/75/49). Leave AGENTS.md alone per constraints; note it here.

## How to verify a task

There is **no nightly rustfmt / rustc** on this machine (stable rustfmt 1.9.0
only), so the `tests` CLI subcommand and any real Rust parse are unavailable.
`Java2Rust.assertConversion` string-equality **is** the entire validation.

```bash
export PATH=/opt/homebrew/bin:$PATH
cd /Users/lancelot/Developer/Languages/Rust/java-java2rust

# full suite (run after every task)
/opt/homebrew/bin/mvn -q test
grep -h "Tests run" target/surefire-reports/*.txt | awk -F'[:,]' '{r+=$2; f+=$5} END {print r" run, "f" fail"}'

# one test class
/opt/homebrew/bin/mvn -q test -Dtest=ExceptionTest

# one test method (per-failure triage)
/opt/homebrew/bin/mvn -q test -Dtest=ExceptionTest#canConvertTryCatchToRust
```

Per-test actual-vs-expected: read
`target/surefire-reports/<Class>.txt` (JUnit prints the expected/actual blocks
on failure). Baseline to beat: **124 run, 75 pass, 49 fail, 0 errors**.
A task is done when (a) its acceptance tests pass, (b) the failure count
dropped by exactly the accepted amount, and (c) **no test that passed at
baseline fails** (unless it is on the T1 re-pin list).

## Status: complete
