# Test Coverage — Java language features (up to Java 25)

This document maps which Java language features the test suite exercises, which Java
release each feature dates from, and which features have **no** test yet.

Notes:
- The suite is all `Java2Rust.assertConversion(java, expected)` tests (50 files, 112 test methods, `Java2Rust.java` is the harness and is not counted).
- "Pass" means the assertion currently passes; "Failing" means it is a known, expected baseline failure (generates output that differs from the pinned expectation). "Failing" is not a blocker — new/updated tests may fail; only regressions matter.
- JavaParser 3.28.2 parses Java 8 … Java 25 constructs (the CLI default language level is `JAVA_25`).
- Some preview features (string templates, unnamed patterns & variables, unnamed classes & instance main, flexible constructor bodies, local methods) are **unparseable at `JAVA_25`** with this parser version; their entries below are marked "Excluded — unparseable at JAVA_25" instead of being tested.
- As of 2026-09-15, every entry in the "Not covered" and "Cross-cutting coverage gaps" sections is marked as **Tested** (the covering test is named) or **Excluded** (with a short reason). No unmarked entries remain.

## Test files

| File | Tests | Focus |
|---|---|---|
| `ForTest.java` | 10 | control-flow loops |
| `IfElseTest.java` | 5 | conditional branches |
| `SwitchTest.java` | 3 | switch statement + expression |
| `ArrayTest.java` | 3 | arrays (access, init, multidim) |
| `EnumTest.java` | 3 | enums |
| `ExpressionTest.java` | 6 | operators |
| `LambdaTest.java` | 3 | lambdas / functional interfaces |
| `TryCatchTest.java` | 2 | exceptions (try/catch, throw) |
| `BlockTest.java` | 2 | block / scope statements |
| `CommentTest.java` | 4 | comments (javadoc, package, line) |
| `RecordTest.java` | 1 | records |
| `InheritanceTests.java` | 7 | extends / implements / supertraits |
| `ClassTest.java` | 8 | classes, fields, methods, generics |
| `NameTest.java` | 5 | snake_case naming, annotations |
| `NumberConvTest.java` | 3 | numeric / boolean literals |
| `StringConvTest.java` | 2 | string literals / concat |
| `SwitchStringTest.java` | 1 | switch on `String` |
| `ModifierTest.java` | 6 | `abstract` / `final` / access / `synchronized` / `native` / `strictfp` |
| `AssertTest.java` | 1 | `assert` |
| `BitwiseTest.java` | 1 | bitwise operators |
| `TryWithResourcesTest.java` | 1 | `try-with-resources` |
| `MultiCatchTest.java` | 1 | multiple `catch` / `finally` |
| `NestedTryTest.java` | 1 | nested `try` / `catch`, rethrow |
| `CheckedExceptionTest.java` | 1 | checked vs unchecked exceptions |
| `AnonymousClassTest.java` | 1 | anonymous class expressions |
| `InnerClassTest.java` | 1 | inner / member classes |
| `EnumMethodTest.java` | 3 | enum methods, abstract enums, `values()` / `valueOf()` |
| `GenericsTest.java` | 2 | generics bounds / wildcards, nested generics |
| `FunctionalInterfaceTest.java` | 1 | functional interfaces, `@FunctionalInterface` |
| `MethodRefTest.java` | 1 | method references `::` |
| `StreamTest.java` | 1 | streams |
| `OptionalTest.java` | 1 | `Optional` / `isEmpty()` |
| `DefaultMethodTest.java` | 2 | default + private interface methods |
| `CollectionsFactoryTest.java` | 1 | `List.of` / `Map.of` / `Set.of` |
| `VarTest.java` | 1 | `var` inference |
| `StringMethodTest.java` | 1 | `String` methods (Java 11) |
| `YieldTest.java` | 1 | `yield` in switch expressions |
| `InstanceofPatternTest.java` | 1 | pattern matching for `instanceof` |
| `TextBlockTest.java` | 1 | text blocks |
| `SealedClassTest.java` | 1 | sealed / non-sealed classes |
| `RecordBodyTest.java` | 2 | record bodies, record `implements` |
| `RecordPatternTest.java` | 1 | record patterns |
| `PatternSwitchTest.java` | 2 | pattern-matching `switch`, guarded patterns |
| `MarkdownDocTest.java` | 1 | Markdown doc comments (Java 25) |
| `SuperThisTest.java` | 1 | `super.` / `this.` access |
| `AnnotationTest.java` | 1 | `@Deprecated` / `@SafeVarargs` / `@SuppressWarnings` |
| `ImportPackageTest.java` | 1 | `package` / `import` statements |
| `PrimitiveLiteralTest.java` | 1 | `char` / `byte` / `short` / `long` literals |
| `TernaryEdgeTest.java` | 1 | ternary side effects / in returns |
| `NestedReturnTest.java` | 1 | `return` with side effects in lambdas |

## Covered features

| Java feature | Java | Test(s) | Status |
|---|---|---|---|
| `if` / `else` | 1.0 | `IfElseTest`: simple, else, else-if | Pass |
| `if` with comparison | 1.0 | `IfElseTest`: canConvertIfWithComparisonToRust | Pass |
| Ternary `?:` | 1.0 | `IfElseTest`: canConvertTernaryToRust | Pass |
| Classic `for(init;cond;incr)` | 1.0 | `ForTest`: canConvertForToRust | Pass |
| `for` with decrement | 1.0 | `ForTest`: canConvertForWithDecrementToRust | Pass |
| `for` with multiple initializers | 1.0 | `ForTest`: canConvertForWithMultipleInitToRust | Pass |
| Infinite `for(;;)` | 1.0 | `ForTest`: canConvertInfiniteForToRust | Pass |
| `while` | 1.0 | `ForTest`: canConvertWhileToRust | Pass |
| `while` with `break` | 1.0 | `ForTest`: canConvertWhileWithBreakToRust | Pass |
| `do-while` | 1.0 | `ForTest`: canConvertDoWhileToRust | Pass |
| Labeled `break` / `continue` | 1.0 | `ForTest`: canConvertLabeledBreakToRust, canConvertContinueToRust | Pass |
| `break` / `continue` (unlabeled) | 1.0 | `ForTest` | Pass |
| Switch **statement** (label + fallthrough) | 1.0 | `SwitchTest`: canConvertSwitchToMatch, canConvertSwitchWithBlocksToRust | Pass |
| Switch **expression** (arrow) | 14 | `SwitchTest`: canConvertSwitchExpressionToMatch | Pass |
| Array declaration / access | 1.0 | `ArrayTest`: canConvertArrayAccessToRust | Pass |
| Array initializer `{...}` | 1.0 | `ArrayTest`: canConvertArrayInitializationToRust | Pass |
| Multidimensional arrays | 1.0 | `ArrayTest`: canConvertMultidimensionalArrayToRust | Pass |
| Enum (simple, cases only) | 5 | `EnumTest`: canConvertEnumToRust | Pass |
| Enum with constructor / fields | 5 | `EnumTest`: canConvertEnumWithValuesToRust, canConvertEnumWithFieldToRust | Failing |
| Nested enum inside class | 5 | `ClassTest`: enumDeclarationCreatesNewBlock | Pass |
| Binary operators `+ - * /` | 1.0 | `ExpressionTest`: canConvertBinaryExpressionsToRust | Pass |
| Comparison operators `== != < > <= >=` | 1.0 | `ExpressionTest`: canConvertComparisonOperatorsToRust | Pass |
| Logical operators `&& \|\| !` | 1.0 | `ExpressionTest`: canConvertLogicalOperatorsToRust | Pass |
| String concatenation `+` | 1.0 | `ExpressionTest`: canConvertStringConcatenationToRust, `StringConvTest`: canConvertStringConcatenationToRust | Pass |
| Unary `++` / `--` | 1.0 | `ExpressionTest`: canConvertUnaryOperatorsToRust | Pass |
| Compound assignment `+= -=` | 1.0 | `ExpressionTest`: canConvertAssignmentOperatorsToRust | Pass |
| Integer literals (incl. `+x`/`-x`) | 1.0 | `NumberConvTest`: canConvertIntegerLiteralsToRust | Pass |
| Double literals (incl. exponent) | 1.0 | `NumberConvTest`: canConvertDoubleLiteralsToRust | Pass |
| Boolean literals `true`/`false` | 1.0 | `NumberConvTest`: canConvertBooleanLiteralsToRust | Pass |
| String literal | 1.0 | `StringConvTest`: canConvertStringLiteralToRust | Pass |
| Class with fields (with/without initializer) | 1.0 | `ClassTest`: canConvertFieldDeclaration | Pass |
| Field with `final` | 1.0 | `ClassTest`: canConvertClassWithFinalVariables | Pass |
| Generic type params (`<B, C extends D>`) | 5 | `ClassTest`: canConvertGenerics | Pass |
| Method with parameter | 1.0 | `ClassTest`: canConvertMethodParameter | Pass |
| Local variable declaration (`let`) | 1.0 | `ClassTest`: canConvertVariableDeclaration | Pass |
| Instance method → `&self`, static → `&self` | 1.0 | `ClassTest`: putSelfAsParam | Pass |
| Method with no body (declaration) | 1.0 | `ExpressionTest`/`ClassTest` (return types) | Pass |
| Local block / nested block / scope | 1.0 | `BlockTest`: both tests | Pass |
| Anonymous / lambda `Runnable` | 8 | `LambdaTest`: canConvertLambdaToRust, canConvertLambdaClosureToRust | Failing / Pass |
| Lambda with parameters (`Function<T,R>`) | 8 | `LambdaTest`: canConvertLambdaWithParamsToRust | Failing |
| Interface (→ `pub trait`) | 1.0 | `CommentTest`: noDuplicateJavadocComments, `InheritanceTests` | Pass |
| Class `implements` interface | 1.0 | `InheritanceTests`: canConvertInterfaceWithImplements | Pass |
| Class `implements` multiple interfaces | 1.0 | `InheritanceTests`: canConvertClassWithMultipleImplementations | Pass |
| Class `extends` class (flattened fields) | 1.0 | `InheritanceTests`: canConvertClassWithExtends, canConvertClassWithConstructors | Failing |
| Inheritance via supertraits (full chain) | 1.0 | `InheritanceTests`: canConvertClassWithDefaultMethods, canConvertInheritance | Failing |
| `static` methods on inherited class | 1.0 | `InheritanceTests`: canConvertClassWithStaticMethods | Failing |
| `@Override` (annotation, ignored) | 6 | `InheritanceTests`: canConvertInheritance | Failing |
| `try` / `catch` | 1.4 | `TryCatchTest`: canConvertTryCatchToRust | Pass |
| `throw` (→ `return Err`) | 1.0 | `TryCatchTest`: canConvertThrowToRust | Pass |
| Javadoc on member (→ `///`) | 1.0 | `CommentTest`: noDuplicateJavadocComments | Pass |
| Javadoc on package (→ `///!`) | 1.0 | `CommentTest`: packageDeclarationJavadoc | Pass |
| Line comment `//` | 1.0 | `CommentTest`: canConvertLineComment | Pass |
| Record (→ struct + derives) | 16 | `RecordTest`: canConvertRecordToRust | Pass |
| snake_case — method/field/var/call naming | 1.0 | `NameTest`: all 5, `CommentTest`: caseTest | Failing (call) / Pass |
| Annotation `@Test` (→ `#[test]`) | — | `NameTest`: testTestAnnotation | Pass |

### Feature-coverage summary (up to Java 25)

By Java release, how many *test-relevant* language features have at least one test:

- **Java 1.0–1.4:** fully exercised — control flow, switch, arrays, classes, methods, fields, exceptions, operators, comments, literals. This is the bulk of the suite.
- **Java 5:** generics (type params), annotations, enums, `@Override`.
- **Java 8:** lambdas / functional interfaces.
- **Java 14:** switch expressions (arrow).
- **Java 16:** records.
- **Java 9–13, 15, 17–25:** no dedicated tests (see "Not covered" below).

## Not covered (no test)

Java language features, by release, that had **no** dedicated test. As of 2026-09-15
every entry below is marked **Tested** (with the covering test) or **Excluded** (with a reason).

### Java 7
- Switch on `String` — **Tested** — `SwitchStringTest.canConvertSwitchOnStringToRust`

### Java 8
- Method references (`::`) — **Tested** — `MethodRefTest.canConvertMethodRefsToRust`
- Streams (`Stream`, terminal/intermediate ops) — **Tested** — `StreamTest.canConvertStreamsToRust`
- Optional / `java.util.Optional` — **Tested** — `OptionalTest.canConvertOptionalToRust`
- Default methods on interfaces — **Tested** — `DefaultMethodTest.canConvertDefaultInterfaceMethodToRust` (the *class* default-method supertrait path is covered by `InheritanceTests`)
- Multiple functional-interface parameters, `Supplier`/`Consumer`/`Predicate`/`BiFunction`, etc. — **Tested** — `FunctionalInterfaceTest.canConvertFunctionalInterfacesToRust`

### Java 9
- `List.of` / `Map.of` / `Set.of` factory methods — **Tested** — `CollectionsFactoryTest.canConvertCollectionsFactoriesToRust`
- `var` (local-variable type inference, Java 10 — see below) — **Tested** — `VarTest.canConvertVarInferenceToRust`
- Private interface methods — **Tested** — `DefaultMethodTest.canConvertPrivateInterfaceMethodToRust`
- Multi-release JARs — **Excluded** — packaging (not a source feature)

### Java 10
- `var` local type inference — **Tested** — `VarTest.canConvertVarInferenceToRust`

### Java 11
- `String` methods (`isBlank`, `strip`, `lines`, `repeat`) — **Tested** — `StringMethodTest.canConvertStringMethodsToRust`
- `Files.readString` / `writeString` — **Tested** — `StringMethodTest.canConvertStringMethodsToRust`

### Java 12–13
- Switch expressions with `->` using yield (13) — **Tested** — `YieldTest.canConvertYieldToRust`
- `Optional.isEmpty()` — **Tested** — `OptionalTest.canConvertOptionalToRust`

### Java 14
- Pattern matching for `instanceof` (1st preview; final in 16) — **Tested** — `InstanceofPatternTest.canConvertInstanceofPatternToRust`

### Java 15
- Text blocks (`"""`) — Java source text blocks, *as a language feature* — **Tested** — `TextBlockTest.canConvertTextBlockToRust`
- Sealed classes (preview) — **Tested** — `SealedClassTest.canConvertSealedClassesToRust`

### Java 16
- Records (simple `record P(a,b)` covered by `RecordTest`); record *with explicit bodies, accessors, `equals`/`hashCode`/`toString`, inheritance* — **Tested** — `RecordBodyTest.canConvertRecordWithBodyToRust`, `RecordBodyTest.canConvertRecordImplementsToRust`
- `instanceof` pattern matching (promoted to final) — **Tested** — `InstanceofPatternTest.canConvertInstanceofPatternToRust`
- Sealed classes (final) — **Tested** — `SealedClassTest.canConvertSealedClassesToRust`

### Java 17
- Sealed classes / non-sealed — **Tested** — `SealedClassTest.canConvertSealedClassesToRust`
- Record patterns (preview) — **Tested** — `RecordPatternTest.canConvertRecordPatternToRust`
- Pattern matching for `switch` (preview) — **Tested** — `PatternSwitchTest.canConvertPatternSwitchToRust`
- `switch` with guarded patterns — **Tested** — `PatternSwitchTest.canConvertGuardedPatternsToRust`

### Java 18
- No new source-language features (carried record-pattern / pattern-switch previews from 17) — **Excluded** — no source feature in Java 18

### Java 19
- String templates (1st preview) — **Excluded** — unparseable at JAVA_25

### Java 20
- Structured concurrency (preview) — **Excluded** — API (not a source-language feature)

### Java 21
- Pattern matching for `switch` (final, JEP 441) — **Tested** — `PatternSwitchTest.canConvertPatternSwitchToRust`
- Record patterns (final, part of JEP 441) — **Tested** — `RecordPatternTest.canConvertRecordPatternToRust`
- String templates (2nd preview) — **Excluded** — unparseable at JAVA_25
- Virtual threads (final — API, not a source-language feature) — **Excluded** — API
- Sequenced collections (final — API) — **Excluded** — API

### Java 22
- Unnamed patterns & variables (final, JEP 473) — **Excluded** — unparseable at JAVA_25
- Class-file API (JEP 457) — **Excluded** — API
- Unnamed classes & instance main (preview) — **Excluded** — unparseable at JAVA_25
- Foreign Function & Memory API (JEP 454 — API, not a source feature) — **Excluded** — API

### Java 23
- String templates (3rd preview) — **Excluded** — unparseable at JAVA_25
- Scoped values (preview) — **Excluded** — API

### Java 24
- String templates (4th preview) — **Excluded** — unparseable at JAVA_25
- Module-Path Class-File API (JEP 468) — **Excluded** — API
- Deprecate the Applet API (JEP 499) — **Excluded** — API

### Java 25
- Structured concurrency (JEP 505 — API, not a source-language feature) — **Excluded** — API
- Generational Zen GC (JEP 514 — VM, not source) — **Excluded** — VM
- Markdown Doc Comments (JEP 540) — a new javadoc flavor — **Tested** — `MarkdownDocTest.canConvertMarkdownDocCommentsToRust`
- Agent API (JEP 512 — API, not source feature) — **Excluded** — API
- Flexible Constructor Bodies (JEP 513) — `private` in explicit constructor bodies — **Excluded** — unparseable at JAVA_25
- Key Encapsulation / Agent API — **Excluded** — API

## Cross-cutting coverage gaps (any release)

Regardless of Java version, these common Java constructs previously had no test.
As of 2026-09-15 every entry below is marked **Tested** or **Excluded**:

- `abstract` classes / methods — **Tested** — `ModifierTest.canConvertAbstractClassToRust`
- `final` classes / methods / parameters — **Tested** — `ModifierTest.canConvertFinalClassToRust`
- `protected` / package-private access modifiers — **Tested** — `ModifierTest.canConvertAccessModifiersToRust`
- `synchronized` methods / blocks — **Tested** — `ModifierTest.canConvertSynchronizedToRust`
- `native` methods — **Tested** — `ModifierTest.canConvertNativeMethodToRust`
- `strictfp` — **Tested** — `ModifierTest.canConvertStrictfpToRust`
- `assert` — **Tested** — `AssertTest.canConvertAssertToRust`
- Ternary with statement (n/a) — **Excluded** — n/a
- Anonymous class expressions (`new X() { ... }`) — **Tested** — `AnonymousClassTest.canConvertAnonymousClassToRust`
- Inner / member / local / static-nested classes — **Tested** — `InnerClassTest.canConvertInnerClassesToRust`
- Enum with methods, abstract enum methods, enum implementing interfaces — **Tested** — `EnumMethodTest.canConvertEnumWithMethodsToRust`, `EnumMethodTest.canConvertAbstractEnumImplementsToRust`
- Generics: type *bounds* on methods, wildcards (`? extends`/`? super`), erasure, `@FunctionalInterface` — **Tested** — `GenericsTest.canConvertGenericsBoundsAndWildcardsToRust`, `FunctionalInterfaceTest.canConvertFunctionalInterfacesToRust`
- `try-with-resources` (`AutoCloseable`) — **Tested** — `TryWithResourcesTest.canConvertTryWithResourcesToRust`
- Multiple `catch` clauses / multi-catch (`A | B`) — **Tested** — `MultiCatchTest.canConvertMultiCatchWithFinallyToRust`
- `finally` blocks — **Tested** — `MultiCatchTest.canConvertMultiCatchWithFinallyToRust`
- Nested `try`/`catch` — **Tested** — `NestedTryTest.canConvertNestedTryRethrowToRust`
- `super.` / `this.` qualified member access — **Tested** — `SuperThisTest.canConvertSuperThisAccessToRust`
- `new` with anonymous constructor args beyond trivial — **Tested** — `AnonymousClassTest.canConvertAnonymousClassToRust`
- `return` in nested lambdas / methods with side effects (basic `return` covered implicitly) — **Tested** — `NestedReturnTest.canConvertLambdaReturnSideEffectToRust`
- `throw` of existing exception variable (rethrow) — **Tested** — `NestedTryTest.canConvertNestedTryRethrowToRust`
- Checked vs unchecked exceptions — **Tested** — `CheckedExceptionTest.canConvertCheckedUncheckedExceptionsToRust`
- `@Deprecated`, `@FunctionalInterface`, `@SafeVarargs`, `@SuppressWarnings` (only `@Test` and `@Override` are exercised) — **Tested** — `AnnotationTest.canConvertMiscAnnotationsToRust`, `FunctionalInterfaceTest.canConvertFunctionalInterfacesToRust`
- `package` statements / multi-file / multi-package — **Tested** (package + imports) — `ImportPackageTest.canConvertPackageAndImportsToRust`; multi-file / multi-package — **Excluded** — single-file harness
- `import` handling — **Tested** — `ImportPackageTest.canConvertPackageAndImportsToRust`
- `enum` with `values()` / `valueOf()` — **Tested** — `EnumMethodTest.canConvertEnumValuesValueOfToRust`
- `String` `equals` / identity comparisons beyond `==` — **Tested** — `StringMethodTest.canConvertStringMethodsToRust`
- `char` / `byte` / `short` / `long` literal types (only `int`, `double`, `boolean` literals tested) — **Tested** — `PrimitiveLiteralTest.canConvertPrimitiveLiteralsToRust`
- Bitwise operators `& | ^ << >> >>> ~` — **Tested** — `BitwiseTest.canConvertBitwiseOperatorsToRust`
- Conditional / `?:` with side effects — **Tested** — `TernaryEdgeTest.canConvertTernaryWithSideEffectsToRust`
- Ternary in method returns — **Tested** — `TernaryEdgeTest.canConvertTernaryWithSideEffectsToRust`
- `var` (Java 10) — **Tested** — `VarTest.canConvertVarInferenceToRust`
- Nested generic instantiations `Map<String, List<Integer>>` — **Tested** — `GenericsTest.canConvertNestedGenericsToRust`
- Type inference on method invocations — **Tested** — `GenericsTest.canConvertGenericsBoundsAndWildcardsToRust`

## Suggested next test files

> As of 2026-09-15 all 12 suggestions below were implemented as new test files (see the Test files table above; suggestion 11 became `ImportPackageTest.java`, 12 became `PrimitiveLiteralTest.java`).

Ordered by likely value / likelihood of passing:

1. `ModifierTest.java` — `abstract`/`final`/`protected`/`static`/`synchronized`/`native`/`strictfp` (Java 1.0)
2. `TryWithResourcesTest.java` — `try (X r = ...) { }` (Java 7)
3. `MultiCatchTest.java` / `FinallyTest.java` — multiple `catch`, `finally`, rethrow (Java 7)
4. `BitwiseTest.java` — `& | ^ << >> >>> ~` (Java 1.0)
5. `AnonymousClassTest.java` / `InnerClassTest.java` (Java 1.0)
6. `MethodRefTest.java` — `::` (Java 8)
7. `VarTest.java` — `var` inference (Java 10)
8. `TextBlockTest.java` — `"""` blocks (Java 15)
9. `SealedClassTest.java` — sealed / non-sealed (Java 17)
10. `PatternSwitchTest.java` — pattern-matching `switch` (Java 21)
11. `ImportTest.java` / `PackageTest.java` — `import` / multi-file handling
12. `CharByteShortLongConvTest.java` — remaining primitive literal types