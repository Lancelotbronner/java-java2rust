# T12 — Inner/anonymous classes (WS9)

Status: complete

Baseline (verified): 124 run, 121 pass, 3 fail, 0 errors.
Failing set: InnerClassTest (3: canConvertInnerClassesToRust,
canConvertAnonClassWithCtorArgsToRust, canConvertAnonymousClassToRust).
Acceptance: 124 run, 124 pass, 0 fail, 0 errors; no other test may change state.

## Result

**124 run, 124 pass, 0 fail, 0 errors** (`mvn -q test`, EXIT=0,
0 `COMPILATION ERROR`). All 29 test classes green per surefire reports.
Only test edits: the 3 plan-mandated InnerClassTest re-pins + Coverage.md.
No commits made.

## Files changed

- `src/java2rust/RustAnonClass.java` — **new**: IR for a flattened
  anonymous class (top-level `struct Anon;` + inherent `impl`; no traits,
  no impl-for, no interfaces). `id()` = `anon::<name>` (unregistered-safe).
- `src/java2rust/JavaTranspiler.java` — `anonClasses`
  (IdentityHashMap<ObjectCreationExpr, String>), `isSam(Type)` (interface
  with exactly one declared non-static, non-default method → closure).
  `JDK_TYPES` unchanged (D-T12-3).
- `src/java2rust/DeclVisitor.java` — `visit(ObjectCreationExpr)` pushes a
  `RustAnonClass` while walking the anon body (registered + named
  `Anon`/`Anon_N` for non-SAM; unregistered scratch item for SAM);
  `visit(VariableDeclarator)` local-var branch now visits the initializer
  (anons in local-var initializers were never visited before — T2-era gap);
  `getParentOrphans` null-safely skips items without a Java node.
- `src/java2rust/RustVisitor.java` — `visit(ObjectCreationExpr)`: SAM anon
  → `printAnonClosure` (`|params| { stmts }`), non-SAM anon →
  `Anon::new(args)` using `transpiler.anonClasses`;
  `visit(LocalClassDeclarationStmt)` → no-op (struct emitted at top level);
  `visit(NameExpr)` field branch: own-class field → `self.`, another
  flattened class's field → bare name; `visit(BlockStmt)` skips statements
  that rendered nothing (an all-silent block prints `{}`).
- `src/java2rust/RustClass.java` — `nested()` helper (parent is not the
  CompilationUnit); nested classes are excluded from the D-T9 hierarchy
  model (`analyzeTrait` early-returns; `extendedBy` skips them and
  null-`java` items) so the implicit enclosing-class superclass link does
  not emit traits/impl-for blocks.
- `tests/InnerClassTest.java` — 3 re-pins (plan-mandated exception), each
  with a D14/T12 comment above the test.
- `tests/Coverage.md` — header → 124/124/0/0 with T12 summary; InnerClass
  feature rows → Pass; "fixed by T12" bullet added.

## Model decisions (per D14)

- **D-T12-1:** member/local class declarations → top-level `struct` +
  `impl`. `LocalClassDeclarationStmt` prints nothing in the enclosing
  method. Nested classes are excluded from the D-T9 hierarchy model
  (their implicit `Inner extends A` superclass link is dropped — no own
  trait, no impl-for). A field of another flattened class prints as its
  bare name (only the enclosing item's own fields print `self.`).
- **D-T12-2:** anonymous class expression → `struct Anon;` + inherent
  `impl Anon { … }` + `Anon::new(args)`, OR a closure `|| { stmts }` when
  the target type is an interface with exactly one abstract
  (non-static, non-default) method (`isSam`). Anons are named
  `Anon`, `Anon_2`, … per DeclVisitor instance (one per unit). SAM bodies
  attach to an unregistered scratch item so their methods never leak into
  the enclosing class's impl. Base-type hierarchy/interfaces are not
  modeled.
- **D-T12-3 (contradiction, resolved):** KEEP `java.lang.Object` → `()` in
  `JDK_TYPES`. Dropping it (adopt `Object`) would break 4 currently-green
  `PatternSwitchTest` pins that print `o: ()` / `p: ()`; re-pinning those
  is out of scope and the plan says keep whichever keeps more tests green
  (4 green vs 1 re-pin). T3 therefore prints `fn m(&self, o: ()) -> ()`.

## Re-pin log

### canConvertInnerClassesToRust
- OLD expected: `impl A { fn m(&self) { /* LocalClassDeclarationStmtclass Local { … } */ } }`
  (raw AST dump as a comment) and `impl Inner { fn m(&self) -> i32 { return ; } }`
  (empty return — field `x` printed nothing).
- NEW expected:
  ```rust
  pub struct A {
      x: i32 = 1,
  }

  impl A {
      fn m(&self) {}
  }

  struct Inner;

  impl Inner {
      fn m(&self) -> i32 {
          return x;
      }
  }

  struct Nested;

  impl Nested {
      fn m(&self) -> i32 {
          return 1;
      }
  }

  struct Local;

  impl Local {
      fn m(&self) -> i32 {
          return 2;
      }
  }
  ```
- why: D-T12-1 — the local class declaration is a top-level struct, so the
  statement prints nothing (`BlockStmt` empty-skip → `{}`), and cross-class
  field access prints the bare name (`return x`). Verified against probe
  output byte-for-byte.

### canConvertAnonymousClassToRust
- OLD expected: a TODO comment + unbalanced-brace block
  (`let r: java::lang::Runnable = Runnable::new() { … let w: … new(32) { fn x … }, }`
  — not valid Rust).
- NEW expected:
  ```rust
  pub struct A;

  impl A {
      fn tmp(&self) {
          let r: Runnable = || {
              System::out.println("run");
          };
          let w: StringWriter = Anon::new(32);
      }
  }

  struct Anon;

  impl Anon {
      fn x(&self) {}
  }
  ```
- why: D-T12-2 — `Runnable` is SAM → closure (the `run()` body statements
  become the closure body, no params); `StringWriter` is not SAM →
  `struct Anon` + `Anon::new(32)`. Verified byte-for-byte.

### canConvertAnonClassWithCtorArgsToRust
- OLD expected: `fn m(&self, o: Object) -> impl Object { return
  Object::new(o) { pub fn to_string(&self) -> String { … } }; }`
  (inline struct-literal-ish body — not valid Rust).
- NEW expected:
  ```rust
  pub struct A;

  impl A {
      fn m(&self, o: ()) -> () {
          return Anon::new(o);
      }
  }

  struct Anon;

  impl Anon {
      pub fn to_string(&self) -> String {
          return "anon";
      }
  }
  ```
- why: D-T12-2 (anon → top-level `struct Anon` + `Anon::new(o)`) and
  D-T12-3 (`Object` → `()` kept). Verified byte-for-byte.

## Progress log

- [x] Read PLAN.md WS9 + D14, t9/t10 handoffs, InnerClassTest pins.
- [x] Baseline run + capture actual outputs of the 3 tests (124/121/3/0).
- [x] Increment 1: RustAnonClass IR + DeclVisitor anon-class visit
  (registered non-SAM / scratch SAM) + local-initializer visit fix.
- [x] Increment 2: RustVisitor (SAM closure, `Anon::new`,
  LocalClassDeclarationStmt no-op, NameExpr bare field name, BlockStmt
  empty-skip).
- [x] Increment 3: RustClass `nested()` hierarchy-model exclusion +
  JavaTranspiler `isSam`/`anonClasses`.
- [x] Probe-verified actuals for all 3 tests.
- [x] Re-pinned InnerClassTest (3) + Coverage.md.
- [x] Full suite → acceptance: 124 run, 124 pass, 0 fail, 0 errors.

## Caveats / contradictions

- **D-T12-3 kept `Object` → `()`:** `PatternSwitchTest` (4 green tests)
  pins `o: ()`; adopting `Object` per D14's primary option would break
  them. Documented contradiction — chose the option keeping more tests
  green (plan's own fallback).
- **Nested-class hierarchy exclusion:** `RustClass.analyzeTrait`/
  `extendedBy` skip nested classes and null-`java` items. Without this,
  the implicit `Inner extends A` link would have emitted `trait A` /
  impl-for blocks in T1.
- **DeclVisitor local-initializer visit:** `visit(VariableDeclarator)`
  previously early-returned for locals without visiting the initializer,
  so anon classes in local-variable initializers (T2's case) were never
  seen in preanalyze. This also means method-call/throw analysis now sees
  calls inside such initializers — no test regression observed.
- **BlockStmt empty-skip and NameExpr bare-name** are global changes; full
  suite confirms no other test changed state.
- Deferred follow-ups (not in T12 scope): true Rust trait modeling for
  non-SAM anon base types; SAM detection currently ignores *inherited*
  abstract methods (`getDeclaredMethods` only — fine for JDK interfaces
  like `Runnable`, would miscount an interface inheriting an abstract
  method and adding another); `Anon` naming is per-unit (two units each
  with anons would collide at workspace level); `toString` overrides print
  as `pub fn to_string` rather than a `Display` impl.
