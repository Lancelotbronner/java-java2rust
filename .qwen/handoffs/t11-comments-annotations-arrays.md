# T11 — Comments / annotations / arrays pack (WS8)

Status: complete (with 2 documented contradictions awaiting orchestrator re-pin)

Baseline: 124 run, 93 pass, 31 fail, 0 error.
Acceptance: 124 run, 100 pass, 24 fail, 0 error (AnnotationTest, CommentTest, ArrayTest green).

## Area 1: @Test → #[test] without &self (D12)
- DONE. `RustMethod` constructor (shared IR): after collecting attributes, if
  `attributes.contains("#[test]")` then `params.self = null`. Works for both
  `toString` (impl body) and `toTraitMethod` (traits — relevant to T9), and
  `mutateSelf()` (DeclVisitor) is a no-op when self is null.
  **T9: the #[test] self-drop lives in `RustMethod`'s constructor (src/java2rust/RustMethod.java).**

## Area 2: Unknown/other annotations dropped silently
- DONE. `RustVisitor` `visit(MarkerAnnotationExpr)` / `visit(NormalAnnotationExpr)` /
  `visit(SingleMemberAnnotationExpr)` now no-op (no more `MarkerAnnotationExpr...`
  debug comments).
- The misc-annotations test actually also failed on varargs: `T... xs` printed
  `xs: T`. Fixed in `RustParam`: `isVarArgs` → type = `&[T]` (slice of the
  component type), counted as array so no extra `&` is added.
- AnnotationTest: 2/2 green (verified with targeted run).

## Area 3: Comments (package javadoc, member javadoc dedup/indent)
- DONE.
- Package javadoc root cause (probed with a temporary scratch test, deleted):
  a `/** ... */` directly above `package x;` attaches to the **CompilationUnit**,
  never to the PackageDeclaration (or to an intervening `// Comment`). So
  `setPackageComment(n.getComment())` only ever saw the line comment.
  Fix: `DeclVisitor.visit(PackageDeclaration)` now passes BOTH
  `n.getComment()` (direct) and the CU's comment (`unit`) to
  `RustPackage.setPackageComment(Comment direct, Comment unit)` (signature
  changed — single caller). Javadoc preference: direct > unit > nested in
  direct; renders as `///!` then the direct non-javadoc comment. Still no
  `// package x;` line in unit output (that print lives only in
  `RustVisitor.visit(PackageDeclaration)`, unused by the pipeline output).
- Member javadoc: `RustInterface.toString` now re-indents every rendered
  method line to the trait body indent (`rendered.replace("\n", "\n\t")`),
  same pattern `RustClass` already used for impl bodies. No duplication
  existed; only indent was wrong.
- CommentTest: 4/4 green (verified with targeted run).

## Area 4: Arrays (size `_` per D4, multidim double-bracket fix)
- DONE. Third failure = `canConvertArrayInitializationToRust` (both
  `[i32; 2]`/`[i32; 3]` vs pinned `[i32; _]`).
- `RustVisitor.visit(ArrayType)`: one `[T; _]` pair per array level
  (`int[]` -> `[i32; _]`, `int[][]` -> `[[i32; _]; _]`).
- `RustVisitor.visit(ArrayInitializerExpr)`: type annotation is now exactly
  the ArrayType rendering — the initializer-derived `dims` wrapping (source
  of `[[[i32; _]; 2]; 2]`) is gone; `getDimensions` helper deleted (dead).
  `getArrayDeclaration` (ArrayCreationExpr path) untouched — still prints
  sizes for `new int[n]`.
- ArrayTest: 4/4 green (verified with targeted run).

## Files changed
- src/java2rust/RustMethod.java — #[test] self-drop (area 1)
- src/java2rust/RustParam.java — varargs -> &[T] (area 2)
- src/java2rust/RustVisitor.java — annotation visits no-op; ArrayType/
  ArrayInitializerExpr per D4; getDimensions deleted (areas 2, 4)
- src/java2rust/DeclVisitor.java — pass CU comment to setPackageComment (area 3)
- src/java2rust/RustPackage.java — setPackageComment(direct, unit) (area 3)
- src/java2rust/RustInterface.java — trait-body re-indent of methods (area 3)

## Decisions
- D12 self-drop lives in `RustMethod` constructor (T9 reuse point).
- D4 applied to ArrayType rendering; `getArrayDeclaration` (the `new int[n]`
  value path) intentionally still uses concrete sizes — no test covers it.

## Final suite (full `mvn test`, 2026-10-25)
- **124 run, 98 pass, 26 fail, 0 errors.**
- Green as required: AnnotationTest 2/2, CommentTest 4/4, ArrayTest 4/4.
- Remaining 26 = 16 baseline (ClassTest 1, EnumTest 4, ExceptionTest 7,
  InnerClassTest 3, SealedClassTest 1, + 0 of the 8 baseline InheritanceTest)
  + 8 baseline InheritanceTest + **2 NEW contradictions** (below).

## Known issues / contradictions
- **NEW (contradiction, re-pin needed, orchestrator decision):**
  `InheritanceTest.canConvertDefaultInterfaceMethodToRust` and
  `InheritanceTest.canConvertPrivateInterfaceMethodToRust` were passing at the
  T7 baseline because their pins enshrine the *broken* trait-body indentation
  (method body lines at the same indent as the `fn` line, closing `}` at
  column 0, e.g. `fn a(&self) {\nself.helper();\n}`). T11's
  `RustInterface.toString` re-indent (required to pass
  `CommentTest.noDuplicateJavadocComments`, same pattern `RustClass` already
  uses for impl bodies) now emits correct indentation
  (`\tfn a(&self) {\n\t\tself.helper();\n\t}`), so those 2 pins mismatch.
  The NEW actual output is strictly more correct Rust. No test file was
  edited; per protocol this is left for the orchestrator to re-pin.
- Acceptance count is therefore 98 pass / 26 fail, not 100/24 — the 2-point
  difference is exactly these 2 contradictions; no other state changed.
- Note: the plan's WS8 said ArrayTest×2; the third failure
  (`canConvertArrayInitializationToRust`) was included and fixed.
- `RustVisitor.getDimensions` (dead after D4) was deleted.
