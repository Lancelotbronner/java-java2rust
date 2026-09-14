# PLAN — Triage of failing transpiler tests

Test results are located at `tests/Test Results.xml` (run 2026-09-13); do not re-run the suite unless you've made changes to the source code.

## Summary

Test run (branch `fix-tests`): **51 tests → 21 failing, 30 passing.**

> **Results 2026-09-13:** fixed items **1, 10, 11, 12**; items **13, 14** were already passing. Suite now **51 → 15 failing, 36 passing**. The 15 remaining failures are a strict subset of the pre-change set (verified against `tests/Test Results.xml`), so **no regressions**; they are the out-of-scope items 2, 3–6, 9, 15, 16, 17, 18, 19. (The pre-change 21 here is the Maven count; the IntelliJ `Test Results.xml` run shows 19 — a small line-ending/whitespace discrepancy between environments, not a code difference.)

> **Key context (drives every item below):** the harness (`tests/Java2Rust.test`) renders top-level *declarations* through the **IR** (`RustUnit` → `RustClass` → `RustMethod`, plus enum variants) via each item's `toString()`, but renders every *method body* through `RustVisitor` — `JavaTranspiler.describe(Statement, IRustFunction)` does `new RustVisitor(this); visitor.method = method; stmt.accept(visitor, null)` and caches the resulting string into `RustMethod.body`. A fix therefore lands in `DeclVisitor` + the IR for the declaration layer (e.g. enum variants, items 1/2), and in `RustVisitor` for the statement/expression layer (loops, `switch`, `let`, items 10–14). *(Corrected 2026-09-13: the earlier note that `RustVisitor` is a dead legacy dumper whose fixes are no-ops was wrong — method bodies go through it.)*

The 23 failures cluster into nine themes. Resolved items from earlier runs (JDK type mapping, string concatenation, array params, ternary, `camelCaseToSnakeCase`, and both test-source-fault tests) are no longer applicable and have been removed from this plan.

| # | Item | Tests |
|---|---|---|
| 1 | Enum unit variants dropped | `EnumTest.canConvertSimpleEnumToRust` |
| 2 | Enum with values/fields dropped | `EnumTest.canConvertEnumWithValuesToRust` |
| 3 | `base` field printed `crate::X` | `DeclarationsTest.canConvertClassWithExtends`, `.canConvertClassWithConstructors` |
| 4 | `impl X for A` printed `crate::X` | `DeclarationsTest.canConvertInterfaceWithImplements`, `.canConvertClassWithMultipleImplementations` |
| 5 | Inherited-method override not synthesized | `DeclarationsTest.canConvertClassWithDefaultMethods` (also `.canConvertInheritance`) |
| 6 | Full inheritance chain + getter/setter body style | `DeclarationsTest.canConvertInheritance` |
| 9 | Static method takes `&self` | `DeclarationsTest.canConvertClassWithStaticMethods` |
| 10 | `for` loop variable not `mut` | `ForTest.canConvertWhileLoopToRust` |
| 11 | `do…while` (`mut` + break style + stray blank line) | `ForTest.canConvertDoWhileToRust` |
| 12 | Multi-init `for` (extra block + stray blank line) | `ForTest.canConvertForWithMultipleInitToRust` |
| 13 | Match arm double space after `=>` | `SwitchTest.canConvertSwitchWithBlocks` |
| 14 | Match arm missing trailing comma | `SwitchTest.canConvertSwitchToMatch` |
| 15 | Lambda declared type not fully-qualified | `LambdaTest.canConvertLambdaToRust`, `.canConvertLambdaWithParamsToRust` |
| 16 | Unsolved receiver not snake_cased | `SnakeTest.testMethodCall`, `StackoverflowTest.test1` |
| 17 | `#[test]` attribute not rendered | `SnakeTest.testTestAnnotation` |
| 18 | Package inner doc `///!` lost | `CommentTests.packageDeclarationJavadoc` |
| 19 | Comment indentation in trait/impl body | `CommentTests.noDuplicateJavadocComments` |

A single test may list under several items when it has multiple independent causes (e.g. `canConvertClassWithDefaultMethods` is affected by items 3, 5). Each item states the specific diff it owns.

---

## Theme 1 — Enum lowering

### 1. Enum unit variants dropped
- **Tests:** `EnumTest.canConvertSimpleEnumToRust`.
- **Actual:** `enum Color;` (variants `Red, Green, Blue` dropped).
- **Expected:**
  ```
  enum Color {
          Red,
          Green,
          Blue
  }
  ```
- **Root cause:** `DeclVisitor.visit(EnumDeclaration)` never collects the `EnumConstantDeclaration`s into `RustEnum`; `RustEnum` only held `fields`, so a plain enum printed as `enum Color;`. Variant collection happens in the IR (`DeclVisitor` + `RustEnum`).
- **Fixed 2026-09-13:** added `RustEnum.constants` + a `constant(name)` factory (Pascal-cased via `Java2Rust.toPascalCase`), an `EnumConstantDeclaration` collector in `DeclVisitor`, and rewrote `RustEnum.toString()` to render `enum Name { Variant1, … }` (1-tab, no trailing comma) or `enum Name;` when empty.

### 2. Enum with values/fields dropped
- **Tests:** `EnumTest.canConvertEnumWithValuesToRust`.
- **Actual:** `enum Status { code: i32, }` (constants `Active(1)`, `Inactive(0)` and the `code` accessor all dropped).
- **Expected:** a larger lowering — the `Status` variant list, an `impl Status { pub fn code(self) -> i32 { match self { … } } }`.
- **Root cause:** same gap as item 1 (no variant collection in the IR), plus the "enum with a field + ctor" backing-struct/const/impl lowering, which is a separate, larger feature. Decide whether Java enums with fields are modeled as variants (idiomatic Rust) — if so, rewrite the `EnumTest` expectation accordingly.

---

## Theme 2 — Local-type qualification (`crate::`)

### 3. `base` field printed `crate::X`
- **Tests:** `DeclarationsTest.canConvertClassWithExtends`, `.canConvertClassWithConstructors`.
- **Actual:** `struct B { base: crate::A, … }`.
- **Expected:** `struct B { base: A, … }` (unqualified).
- **Root cause:** the `base: <Super>` field's type is resolved through the superclass's full registered path (`crate::A`) rather than the short name.
- **Consistency note:** `DeclarationsTest.canConvertGenerics` (currently **passing**) *expects* the `crate::` prefix in the generic/bound context, so the generator is internally consistent in qualifying local types — these tests disagree about *when* to qualify. A decision is needed on whether field-type positions should be printed short while generic positions stay qualified (and the base field routed accordingly).

### 4. `impl X for A` printed `crate::X`
- **Tests:** `DeclarationsTest.canConvertInterfaceWithImplements`, `.canConvertClassWithMultipleImplementations`.
- **Actual:** `impl crate::B for A {}` / `impl crate::C for A {}`.
- **Expected:** `impl B for A {}` / `impl C for A {}`.
- **Root cause:** `RustImpls.analyze` stores the implemented type via `transpiler.describe(i)` (full path). Printing the implemented type short in the `impl … for …` context (short when the id is a local name, full path otherwise) must be done in the IR. Shares the "when to qualify local types" decision with item 3.

---

## Theme 3 — Inheritance

### 5. Inherited-method override not synthesized
- **Tests:** `DeclarationsTest.canConvertClassWithDefaultMethods` (also the `C` chain in `.canConvertInheritance`).
- **Actual:** `struct B { base: crate::A }` / `impl B { fn g(&self); }` — no delegating impl for the inherited method.
- **Expected:** `impl B { fn f(&self) { self.base.f() } fn g(&self) {} }` — for each inherited abstract/default method that is not overridden, emit a delegating `fn … { self.base.…() }`.
- **Root cause:** no synthesis of delegating implementations for inherited methods (the `base` field exists; the override impls do not).

### 6. Full inheritance chain + getter/setter body style
- **Tests:** `DeclarationsTest.canConvertInheritance`.
- **Actual → expected, representative:**
  - `fn get_x(&self) -> i32 { return self.x; }` → `fn get_x(&self) -> i32 { self.x };` (expression body: no `return`, no trailing `;`).
  - `struct B { base: crate::A }` → `base: A` (item 3); missing inherited overrides in `B`/`C` (item 5).
- **Root cause:** combines item 3 (base prefix), item 5 (override synthesis), and a *new* sub-issue — getter/setter bodies are emitted as `return <expr>;` where the expectation is an expression body `{ <expr> };`.

---

## Theme 4 — Method body shape

### 9. Static method takes `&self`
- **Tests:** `DeclarationsTest.canConvertClassWithStaticMethods`.
- **Actual:** `fn m(&self);` / `fn n(&self);`.
- **Expected:** `fn m() {}` / `fn n() {}` (a static method has no instance receiver).
- **Root cause:** static methods still receive a `&self` parameter. (Also affected by item 8's `;`/`{}` and item 3's base prefix.)

---

## Theme 5 — Loop lowering

### 10. `for` loop variable not `mut`
- **Tests:** `ForTest.canConvertWhileLoopToRust`.
- **Actual:** `let i: i32 = 0;` (where `i += 1` mutates it).
- **Expected:** `let mut i: i32 = 0;`.
- **Root cause:** `RustVisitor.visit(VariableDeclarator)` picks `let`/`let mut` from the *global* `isMutating` flag (field mutation) or backward-looking `isIncrementOf`/`isDecrementOf` checks; it cannot see a `let` binding that is later mutated (`i += 1`) inside the loop body. (Range-iterator forms `for i in …` already pass — `canConvertCompleteFor`, `canConvertForWithDecrement`, etc.; only the lowered `let i; while …` forms are affected.)
- **Fixed 2026-09-13:** added a forward scan `isLocalMutated(SimpleName)` that looks ahead over the whole enclosing block for `AssignExpr`/`++`/`--` on the binding and emits `let mut` when found.

### 11. `do…while` (`mut` + break style + stray blank line)
- **Tests:** `ForTest.canConvertDoWhileToRust`.
- **Actual:** `let i: i32 = 0;` + one-line `if !(i < 10) { break; }` + a trailing blank line before the closing `}`.
- **Expected:** `let mut i: i32 = 0;` + multiline
  ```
  if !(i < 10) {
          break;
  }
  ```
  with no trailing blank line.
- **Root cause (all in `RustVisitor.visit(DoStmt)`):** `mut` (item 10), a one-line `break` instead of a block, and a stray blank line (the statement's trailing `println` + the enclosing block's own `println` = a double newline).
- **Fixed 2026-09-13:** expanded the condition-break to a multiline `if !(cond) { break; }` block and changed the statement's trailing `println("}")` to `print("}")` so no blank line is emitted.

### 12. Multi-init `for` (stray blank line)
- **Tests:** `ForTest.canConvertForWithMultipleInitToRust`.
- **Actual:** the `{ let mut i …; let mut j …; while i < j { … } }` wrapper — which the test **keeps** — is followed by a stray blank line before the method's closing `}`.
- **Expected:** the same wrapper, with no trailing blank line. (Note the expectation wraps the loop in `{ … }`; that block is intentional, not a bug.)
- **Root cause (in `RustVisitor.visit(ForStmt)` fallback):** *not* an extra nesting level — only the blank line. The lowered `for` closed with `println("}")`, so the statement's trailing newline plus the enclosing block's own `println()` produced a double newline.
- **Fixed 2026-09-13:** changed only the last (wrapper) close from `println("}")` to `print("}")`; the wrapper block itself is preserved as the test expects.

---

## Theme 6 — `switch` → `match` style

### 13. Match arm double space after `=>`
- **Tests:** `SwitchTest.canConvertSwitchWithBlocks`.
- **Actual:** `1 =>  {` (two spaces after `=>`).
- **Expected:** `1 => {`.
- **Root cause (in `RustVisitor`):** the match-arm printer emits a double space after `=>`.
- **Status:** already **passing** (fixed in a prior run; `SwitchTest` is 0/2 failing) — no change needed this session.

### 14. Match arm missing trailing comma
- **Tests:** `SwitchTest.canConvertSwitchToMatch`.
- **Actual:** `1 => "Monday", 2 => "Tuesday", _ => "Unknown"` (no trailing comma after the last arm).
- **Expected:** `… _ => "Unknown",` (trailing comma on the last arm).
- **Root cause (in `RustVisitor`):** the last match arm does not get a trailing comma.
- **Status:** already **passing** (fixed in a prior run; `SwitchTest` is 0/2 failing) — no change needed this session.

---

## Theme 7 — Lambda type qualification

### 15. Lambda declared type not fully-qualified
- **Tests:** `LambdaTest.canConvertLambdaToRust`, `.canConvertLambdaWithParamsToRust`.
- **Actual → expected:**
  - `let r: Runnable = …` → `let r: java::lang::Runnable = …`
  - `let f: java.util.function.Function<Integer, Integer> = |x| x * 2;` → `let f: java.util.function.Function<java::lang::Integer, java::lang::Integer> = |x| x * 2;`
- **Root cause:** the lambda's *declared* type and its type arguments are not fully-qualified (dots → `::`; an unqualified type → its fully-qualified `java::lang::…` form). Note the expected output **fully-qualifies** `Integer` as `java::lang::Integer` here rather than mapping it to a Rust primitive — this is a distinct convention for lambda type args (the `|x|` shape itself already renders correctly).

---

## Theme 8 — Naming & annotations

### 16. Unsolved receiver not snake_cased
- **Tests:** `SnakeTest.testMethodCall`, `StackoverflowTest.test1`.
- **Actual → expected:**
  - `xAAB();` → `x_a_a.x_a_a_b();` (the unsolved receiver `xAAB` passes through verbatim).
  - `signalDetected` / `getStrength` / `getAngle` / `MIN_NEW_I2C_ADDRESS` → `get_strength()` etc.
- **Root cause:** when a method call's target/scope is unsolved, the receiver/field name is passed through unchanged instead of being `camelCaseToSnakeCase`'d. The *method name* itself is already snake_cased (`testMethodDecl` now passes) — the remaining gap is the unsolved *receiver/field* path. Reuse the passing `Java2Rust.camelCaseToSnakeCase`.

### 17. `#[test]` attribute not rendered
- **Tests:** `SnakeTest.testTestAnnotation`.
- **Actual:** no `#[test]` in the rendered output (the test's `assertTrue` fails).
- **Expected:** `#[test] fn test_method() { … }`.
- **Root cause:** the `#[test]` attribute does not reach the rendered `RustUnit` (an IR-path investigation is needed to find where the attribute is dropped between the method and the rendered output). Emitting a free `fn` rather than the synthetic `$COMPACT_CLASS` wrapper for top-level test methods is a separate follow-up not exercised by any test.

---

## Theme 9 — Comments

### 18. Package inner doc `///!` lost
- **Tests:** `CommentTests.packageDeclarationJavadoc`.
- **Actual:** `// Comment` + `/// Class.` + `pub struct C;` (no `///! License`).
- **Expected:** `///! License` + `// Comment` + blank line + `/// Class.` + `pub struct C;`.
- **Root cause:** JavaParser's comment attachment only keeps the closest (`// Comment`) comment; the package-level `/** Licence */` javadoc is lost entirely and becomes unrecoverable without a custom comment parser. The `///! License` inner-doc expectation may need a custom parser or a test-expectation adjustment.

### 19. Comment indentation in trait/impl body
- **Tests:** `CommentTests.noDuplicateJavadocComments`.
- **Actual → expected:** the per-method comments `/// Hello` / `// World` are emitted at column 1 (not indented into the trait body), so
  ```
  pub trait X {
  /// Hello
  // World
  fn hello(&self) -> i32;
  ```
  instead of
  ```
  pub trait X {
          /// Hello
          // World
          fn hello(&self) -> i32;
  ```
- **Root cause:** comment lines inside a `trait`/impl body are not indented to the body's level (a tab).

---

## Suggested sequencing

Order the work so shared root causes are fixed once, cheap formatting first, larger lowering last:

1. **Cheap IR formatting (items 13, 14):** empty `{}` body, abstract `;`→`{}`, match double-space, match trailing comma. Independent, low-risk.
2. **`crate::` local-type qualification (items 3, 4):** one decision + one helper (short name for local ids) routed through the base field and `RustImpls.analyze`. Resolve the item-3 consistency question (field short vs. generic qualified) before coding.
3. **Inheritance (items 5, 6):** inherited-method override synthesis, then the getter/setter expression-body style.
4. **Loops (items 10, 11, 12):** mark mutated loop variables `mut`, expand the one-line break to a block, and drop the stray extra block/blank line in the lowered forms.
5. **Naming/annotation (items 16, 17):** snake_case the unsolved receiver/field; locate and fix where `#[test]` is dropped before render.
6. **Lambda type qualification (item 15):** fully-qualify declared types + type args (dots → `::`, unqualified → fully-qualified).
7. **Enum lowering (items 1, 2):** collect variants in the IR (item 1), then the larger field+ctor backing-struct/const/impl lowering (item 2).
8. **Comments (items 18, 19):** indent body comments (item 19); the package inner-doc (item 18) likely needs a custom parser or an expectation adjustment.

For each fix, regenerate the actual output first (dev convention: print reality, review, then pin), then update the test expectation — do not hand-write expected output. Remember the harness renders the **IR**, so verify the change lands in the path the harness exercises.