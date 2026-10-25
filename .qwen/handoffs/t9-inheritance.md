# T9 — Inheritance model (WS6)

Status: complete

Baseline: 124 run, 107 pass, 17 fail, 0 errors.
Failing set: ClassTest(1: putSelfAsParam), EnumTest(4), InheritanceTest(8),
InnerClassTest(3), SealedClassTest(1).
Acceptance: 124 run, 117 pass, 7 fail, 0 errors; remaining failing set exactly
EnumTest(4) + InnerClassTest(3).

## Result

**124 run, 116 pass, 8 fail, 0 errors** (adjusted — see contradictions).

Fixed by T9 (11 baseline failures):
- `ClassTest.putSelfAsParam` (D9 statics: `fn static_method() {}`).
- `InheritanceTest` all 8 (own-trait / supertraits / field flattening /
  impl-for blocks).
- `SealedClassTest.canConvertSealedClassesToRust` (D5 `pub trait I {}` +
  D-T9-3 `impl crate::I for A {}`; `sealed`/`non-sealed` dropped as modifiers
  never print).
- **Bonus**: `EnumTest.canConvertEnumImplementsMultipleToRust` — an enum
  implementing two interfaces; the `RustImpls`/supertrait rework now emits
  the pinned output. Not in the task's expected-fail list (it was a baseline
  failure), so the final count is 8, not the planned 9.

Remaining failing set (8), exactly:
- `EnumTest` (3): canConvertEnumWithValuesToRust, enumDeclarationCreatesNewBlock,
  canConvertEnumWithMethodsToRust — unchanged known baseline failures.
- `InnerClassTest` (3): canConvertInnerClassesToRust,
  canConvertAnonClassWithCtorArgsToRust, canConvertAnonymousClassToRust —
  unchanged known baseline failures.
- `LambdaTest.canConvertMethodRefsToRust` — NEW (D9 contradiction, below).
- `SuperThisTest.canConvertSuperThisAccessToRust` — NEW (D7 contradiction, below).

## Files changed

- `src/java2rust/JavaTranspiler.java` — item registry: `Map<String, RustItem>
  items`, `register` stores by id, new `item(String id)` accessor.
- `src/java2rust/RustItem.java` — `implPath()` (pub → `path()`, else bare name).
- `src/java2rust/RustMethod.java` — D9: static methods get null self in
  `RustParams`; `inlineBody()` (one-statement body rendered bare);
  `toTraitMethod()` (interface trait entry, body kept); `toClassTraitMethod()`
  (class-trait entry, body dropped → `;`); `toImplMethod()` (impl-for entry,
  inline bodies, abstract → `{}`).
- `src/java2rust/RustInterface.java` — `decl` now `@Nullable` (class traits);
  `supertraits` list from the `extends` clause (registered items print
  implPath, D-T9-3); D5 empty traits print ` {}`; method separator: blank
  line for interfaces, never for class traits; class traits render methods
  via `toClassTraitMethod()`.
- `src/java2rust/RustImpls.java` — interface impl names from registered
  items print `implPath()` (D-T9-3: `pub interface I` → `impl crate::I`).
- `src/java2rust/RustClass.java` — `base` field DELETED; `ownTrait`
  (D-T9-1 participation rule), `traitImpls` (chain + own trait, nearest
  override resolution, `ownTraitMethods` = non-overriding instance methods),
  `supers`/`superclass` helpers, `extendedBy`; toString: trait(s) → struct →
  chain impl-for blocks → inherent impl (own-trait instance methods removed
  from it) → interface impls.
- `src/java2rust/DeclVisitor.java` — D7 field flattening: ancestor fields
  (shared RustField objects, farthest first, deduped) added at class
  registration.

## Key decisions

- **D-T9-1 (when a class gets its own trait).** A class emits `trait <Name>`
  only if it (a) declares ≥1 non-static, non-constructor method AND
  (b) participates in a class hierarchy: it extends a class other than
  `java.lang.Object`, OR another class in the crate extends it (the subclass
  needs it as a supertrait). Evidence: `canConvertClassWithDefaultMethods`
  gives `trait A` to non-abstract `class A` (extended by B) but
  `SealedClassTest`/D22 pins and ~all currently-passing pins show NO trait for
  unrelated classes with instance methods. Interfaces always get a trait (even
  empty, D5 `{}`).
- **D-T9-2 (impl-for blocks).**
  - Class-chain impls (superclass chain + own trait): one `impl <T> for <S>`
    per trait T in [ancestor traits (top-down, only ancestors whose own
    trait is non-empty), own trait]; bodies contain one entry per method of
    T's own trait (i.e. T's non-overriding instance methods — `canConvertInheritance`
    pins `impl B for C` with ONLY B's own get_y/set_y, not the inherited
    get_x), each resolved to the NEAREST override in S's chain (self → super
    → …); abstract nearest (no body) → `{}`. Rendered without `pub`
    (trait-style); one-statement bodies print inline (`{ self.x }`,
    `{ self.x = x }`). Position: after the struct, BEFORE the inherent impl
    (task ordering; no pin has both).
  - Interface impls: keep the existing `RustImpls` empty-block mechanism,
    position after the inherent impl (D22 pin: `impl C { … }` then
    `impl crate::I for C {}`).
  - Class-trait entries always render bodyless with `;`, even when the Java
    method has a body (`canConvertInheritance` pins `trait A { fn get_x
    (&self) -> i32; }` while A's method returns `x`) — the body lives in the
    impl-for block instead.
- **D-T9-3 (`crate::` prefix rule).** `impl <path> for <S>` prefixes the trait
  with `crate::` when the TRAIT item is `pub` (SealedClassTest,
  canConvertDefaultInterfaceMethodToRust: `public interface I` →
  `impl crate::I for …`); package-private traits print bare (all
  InheritanceTest pins). Chosen over "implementing class is pub" — both fit
  the pins; the path describes the trait, so the trait's visibility is the
  natural trigger.
- **D-T9-4 (trait method separator).** In a trait body, consecutive methods
  are separated by a blank line for interfaces (always — D22
  canConvertDefaultInterfaceMethodToRust / canConvertPrivateInterfaceMethodToRust
  pins), and NEVER for class traits (canConvertInheritance pins bodyless
  `;` entries on consecutive single-newlines).
- **D-T9-5 (field flattening).** Superclass fields are copied (shared
  RustField objects) from the ancestor's RustClass IR, in ancestor-chain order
  (nearest Object last), before the class's own fields. Requires the ancestor
  to be registered (declaration order in the unit). `RustClass.base` deleted.
- **D-T9-6 (D9 statics).** `RustMethod` constructor: static methods get
  `params = new RustParams(null, …)` (RustSelf.NONE equivalent — params.self
  null), non-static keep `RustSelf.REF`. `#[test]` self-drop stays in the
  same constructor (T11).

## Progress log

- [x] Read PLAN.md WS6, t8/t11 handoffs, InheritanceTest/ClassTest/SealedClassTest.
- [x] Baseline run + capture actual outputs.
- [x] Increment 1: D9 statics (RustMethod ctor) → ClassTest.putSelfAsParam.
- [x] Increment 2: D5 empty traits `{}` + supertraits + D-T9-4 separator (RustInterface).
- [x] Increment 3: delete RustClass.base + field flattening (DeclVisitor).
- [x] Increment 4: class own-trait + chain impl-for blocks (RustClass + JavaTranspiler item lookup).
- [x] Increment 5: RustImpls `crate::` prefix for pub interfaces (D22, SealedClassTest).
- [x] Full suite → acceptance (adjusted; see contradictions).
- [x] Coverage.md update.

## Caveats / contradictions

- Task ordering note says "trait(s), struct, impl-for, then inherent impl" but
  the D22 pin places the INTERFACE impl-for AFTER the inherent impl. Pins win:
  class-chain impls before the inherent impl, interface impls after.
- **D9 contradiction — `LambdaTest.canConvertMethodRefsToRust` (regressed by
  design).** The pin (currently failing, was passing at baseline) expects
  `fn n(&self) {}` for `static void n() {}`, directly contradicting the
  registered D9 decision and the re-pinned `ClassTest.putSelfAsParam`
  (`fn static_method() {}`). Git history: pre-T1 both pins had `&self`; T1
  re-pinned only ClassTest and missed this one. Implemented uniform D9
  (static → no self); the test is left failing. **Recommend the orchestrator
  re-pin `LambdaTest.canConvertMethodRefsToRust` to `fn n() {}`.**
- **D7 contradiction — `SuperThisTest.canConvertSuperThisAccessToRust`
  (regressed by design).** The pin (was passing at baseline) expects
  `pub struct A { base: crate::B, y: i32 = 2 }` and NO traits for
  `public class A extends B`. WS6 mandates deleting `base`, flattening
  fields, and emitting hierarchy traits. Actual new output: flattened
  `x: i32 = 1, y: i32 = 2`, `pub trait B`, `pub trait A: crate::B`, and
  `impl crate::B for B/A` + `impl crate::A for A` blocks (D-T9-3 pub paths).
  **Recommend re-pinning to the WS6 output.**
- Bonus fix: `EnumTest.canConvertEnumImplementsMultipleToRust` (baseline
  failure) now passes; the task's expected final set (EnumTest 4) no longer
  holds — final failing set is EnumTest(3) + InnerClassTest(3) + the two
  contradiction tests = 8.
