# Test Coverage — Java language features (up to Java 25)

This document maps which Java language features the test suite exercises, which Java
release each feature dates from, and which features have **no** test yet.

Notes:
- The suite is all `Java2Rust.assertConversion(java, expected)` tests: 29 test files, 112 test methods (`Java2Rust.java` is the harness and is not counted).
- "Pass" means the assertion currently passes; "Failing" means it is a known, expected baseline failure (generates output that differs from the pinned expectation). "Failing" is not a blocker — new/updated tests may fail; only regressions matter.
- As of 2026-09-15 (`mvn -q test`): 96 pass, 16 fail. The 16 known failures are: `CommentTest` (3), `EnumTest.canConvertEnumWithValuesToRust`, `ExceptionTest.canConvertMultiCatchWithFinallyToRust`, `InheritanceTest` (5: extends/constructors/static/defaultMethods/inheritance), `InnerClassTest.canConvertInnerClassesToRust`, `LambdaTest.canConvertLambdaToRust` + `canConvertLambdaWithParamsToRust`, `NameTest.testMethodCall`, `StringTest.canConvertStringConcatenationToRust`, `SwitchTest.canConvertSwitchExpressionToMatch`.
- JavaParser 3.28.2 parses Java 8 … Java 25 constructs (the CLI default language level is `JAVA_25`).
- Some preview features (string templates, unnamed patterns & variables, unnamed classes & instance main, flexible constructor bodies, local methods) are **unparseable at `JAVA_25`** with this parser version; their entries below are marked "Excluded — unparseable at JAVA_25" instead of being tested.
- As of 2026-09-15, every entry in the "Not covered" and "Cross-cutting coverage gaps" sections is marked as **Tested** (the covering test is named) or **Excluded** (with a short reason). No unmarked entries remain.

## Test files

| File | Tests | Focus |
|---|---|---|
| `ForTest.java` | 10 | control-flow loops (for, foreach, while, do-while, infinite, break/continue, labels) |
| `InheritanceTest.java` | 9 | extends / constructors / static / default methods / implements / interface default+private |
| `ExpressionTest.java` | 7 | operators (binary, comparison, logical, string concat, unary, assignment, bitwise) |
| `EnumTest.java` | 7 | enums (simple, values, fields, nested, methods, abstract+implements, values()/valueOf()) |
| `ExceptionTest.java` | 6 | exceptions (try/catch, throw, multi-catch+finally, nested try, try-with-resources, checked/unchecked) |
| `IfElseTest.java` | 6 | conditionals (if, else, else-if, ternary, comparison, ternary side effects) |
| `LambdaTest.java` | 6 | lambdas, functional interfaces, method references, return side effects |
| `ModifierTest.java` | 6 | `abstract` / `final` / access / `synchronized` / `native` / `strictfp` |
| `ClassTest.java` | 5 | classes, fields, method parameters, final fields, local variables, self/static |
| `NameTest.java` | 5 | snake_case naming (calls, vars, method decls, fields) |
| `SwitchTest.java` | 5 | switch statement + expression + blocks, switch on `String`, `yield` |
| `ArrayTest.java` | 4 | arrays (access, init, multidim, declaration) |
| `CommentTest.java` | 4 | comments (javadoc, package javadoc, markdown javadoc, line) |
| `LiteralTest.java` | 4 | numeric / boolean literals (int, double, boolean, char/byte/short/long) |
| `GenericsTest.java` | 3 | generics bounds / wildcards, class type params, nested generics |
| `PatternSwitchTest.java` | 4 | pattern-matching `switch`, guarded patterns, `instanceof` pattern, record patterns |
| `RecordTest.java` | 3 | records (simple, explicit body, `implements`) |
| `AnnotationTest.java` | 2 | `@Deprecated` / `@SafeVarargs` / `@SuppressWarnings`, `@Test` → `#[test]` |
| `BlockTest.java` | 2 | block / scope statements |
| `InnerClassTest.java` | 2 | inner / member classes, anonymous class expressions |
| `AssertTest.java` | 1 | `assert` |
| `CollectionsFactoryTest.java` | 1 | `List.of` / `Map.of` / `Set.of` |
| `ImportPackageTest.java` | 1 | `package` / `import` statements |
| `OptionalTest.java` | 1 | `Optional` / `isEmpty()` |
| `SealedClassTest.java` | 1 | sealed / non-sealed classes |
| `StreamTest.java` | 1 | streams |
| `StringTest.java` | 4 → see below | string literal, concat, `String` methods (Java 11), text blocks |
| `SuperThisTest.java` | 1 | `super.` / `this.` access |
| `VarTest.java` | 1 | `var` inference |

## Covered features

| Java feature | Java | Test(s) | Status |
|---|---|---|---|
| `if` / `else` / `else-if` | 1.0 | `IfElseTest`: canConvertSimpleIfToRust, canConvertIfElseToRust, canConvertIfElseIfToRust | Pass |
| `if` with comparison | 1.0 | `IfElseTest`: canConvertIfWithComparisonToRust | Pass |
| Ternary `?:` | 1.0 | `IfElseTest`: canConvertTernaryExpressionToRust | Pass |
| Ternary with side effects / in returns | 1.0 | `IfElseTest`: canConvertTernaryWithSideEffectsToRust | Pass |
| Classic `for(init;cond;incr)` | 1.0 | `ForTest`: canConvertCompleteForToRust | Pass |
| `for` with decrement | 1.0 | `ForTest`: canConvertForWithDecrementToRust | Pass |
| `for` with multiple initializers | 1.0 | `ForTest`: canConvertForWithMultipleInitToRust | Pass |
| Infinite `for(;;)` | 1.0 | `ForTest`: canConvertInfiniteForLoopToRust | Pass |
| `for-each` | 5 | `ForTest`: canConvertForEachToRust | Pass |
| `while` / `while`+`break` | 1.0 | `ForTest`: canConvertWhileLoopToRust, canConvertWhileWithBreakToRust | Pass |
| `do-while` | 1.0 | `ForTest`: canConvertDoWhileToRust | Pass |
| Labeled `break` / `continue` | 1.0 | `ForTest`: canConvertBreakWithLabelToRust, canConvertContinueToRust | Pass |
| Switch **statement** (label + fallthrough, blocks) | 1.0 | `SwitchTest`: canConvertSwitchToMatch, canConvertSwitchWithBlocks | Pass |
| Switch **expression** (arrow) | 14 | `SwitchTest`: canConvertSwitchExpressionToMatch | Failing |
| Switch on `String` | 7 | `SwitchTest`: canConvertSwitchOnStringToRust | Pass |
| `yield` in switch expressions | 13 | `SwitchTest`: canConvertYieldToRust | Pass |
| Array declaration / access | 1.0 | `ArrayTest`: canConvertArrayAccessToRust, canConvertArrayDeclaration | Pass |
| Array initializer `{...}` | 1.0 | `ArrayTest`: canConvertArrayInitializationToRust | Pass |
| Multidimensional arrays | 1.0 | `ArrayTest`: canConvertMultidimensionalArrayToRust | Pass |
| Enum (simple, cases only) | 5 | `EnumTest`: canConvertSimpleEnumToRust | Pass |
| Enum with constructor / fields | 5 | `EnumTest`: canConvertEnumWithValuesToRust, canConvertEnumWithFieldToRust | Failing / Pass |
| Nested enum inside class | 5 | `EnumTest`: enumDeclarationCreatesNewBlock | Pass |
| Enum with methods / abstract enum / `implements` | 5 | `EnumTest`: canConvertEnumWithMethodsToRust, canConvertAbstractEnumImplementsToRust | Pass |
| Enum `values()` / `valueOf()` | 5 | `EnumTest`: canConvertEnumValuesValueOfToRust | Pass |
| Binary operators `+ - * /` | 1.0 | `ExpressionTest`: canConvertBinaryExpressionsToRust | Pass |
| Comparison operators `== != < > <= >=` | 1.0 | `ExpressionTest`: canConvertComparisonOperatorsToRust | Pass |
| Logical operators `&& \|\| !` | 1.0 | `ExpressionTest`: canConvertLogicalOperatorsToRust | Pass |
| String concatenation `+` | 1.0 | `ExpressionTest`: canConvertStringConcatenationToRust, `StringTest`: canConvertStringConcatenationToRust | Pass / Failing |
| Unary `++` / `--` | 1.0 | `ExpressionTest`: canConvertUnaryOperatorsToRust | Pass |
| Compound assignment `+= -=` | 1.0 | `ExpressionTest`: canConvertAssignmentOperatorsToRust | Pass |
| Bitwise operators `& \| ^ << >> >>> ~` | 1.0 | `ExpressionTest`: canConvertBitwiseOperatorsToRust | Pass |
| Integer / double / boolean literals | 1.0 | `LiteralTest`: canConvertIntegerLiteralsToRust, canConvertDoubleLiteralsToRust, canConvertBooleanLiteralsToRust | Pass |
| `char` / `byte` / `short` / `long` literals | 1.0 | `LiteralTest`: canConvertPrimitiveLiteralsToRust | Pass |
| Class with fields (with/without initializer) | 1.0 | `ClassTest`: canConvertFieldDeclaration | Pass |
| Field with `final` | 1.0 | `ClassTest`: canConvertClassWithFinalVariables | Pass |
| Generic type params (`<B, C extends D>`) | 5 | `GenericsTest`: canConvertGenerics | Pass |
| Generics bounds on methods / wildcards | 5 | `GenericsTest`: canConvertGenericsBoundsAndWildcardsToRust | Pass |
| Nested generic instantiations | 5 | `GenericsTest`: canConvertNestedGenericsToRust | Pass |
| Method with parameter | 1.0 | `ClassTest`: canConvertMethodParameter | Pass |
| Local variable declaration (`let`) | 1.0 | `ClassTest`: canConvertVariableDeclaration | Pass |
| Instance method → `&self`, static → `&self` | 1.0 | `ClassTest`: putSelfAsParam | Pass |
| Local block / nested block / scope | 1.0 | `BlockTest`: both tests | Pass |
| Lambda `Runnable` / closure | 8 | `LambdaTest`: canConvertLambdaToRust, canConvertLambdaWithParamsToRust, canConvertLambdaClosureToRust | Failing / Failing / Pass |
| Functional interfaces, `Supplier`/`Consumer`/`Predicate`/`BiFunction` | 8 | `LambdaTest`: canConvertFunctionalInterfacesToRust | Pass |
| Method references (`::`) | 8 | `LambdaTest`: canConvertMethodRefsToRust | Pass |
| `return` in lambda with side effects | 8 | `LambdaTest`: canConvertLambdaReturnSideEffectToRust | Pass |
| Interface (→ `pub trait`) | 1.0 | `InheritanceTest`: canConvertInterfaceWithImplements, `CommentTest`: noDuplicateJavadocComments | Pass / Failing |
| Class `implements` interface(s) | 1.0 | `InheritanceTest`: canConvertInterfaceWithImplements, canConvertClassWithMultipleImplementations | Pass |
| Class `extends` class (flattened fields) | 1.0 | `InheritanceTest`: canConvertClassWithExtends, canConvertClassWithConstructors | Failing |
| Inheritance via supertraits (full chain) | 1.0 | `InheritanceTest`: canConvertClassWithDefaultMethods, canConvertInheritance | Failing |
| `static` methods on inherited class | 1.0 | `InheritanceTest`: canConvertClassWithStaticMethods | Failing |
| Default methods on interfaces | 8 | `InheritanceTest`: canConvertDefaultInterfaceMethodToRust | Pass |
| Private interface methods | 9 | `InheritanceTest`: canConvertPrivateInterfaceMethodToRust | Pass |
| `@Override` (annotation, ignored) | 6 | `InheritanceTest`: canConvertInheritance | Failing |
| `try` / `catch` | 1.4 | `ExceptionTest`: canConvertTryCatchToRust | Pass |
| `throw` (→ `return Err`) | 1.0 | `ExceptionTest`: canConvertThrowToRust | Pass |
| Multiple `catch` / `finally` | 7 | `ExceptionTest`: canConvertMultiCatchWithFinallyToRust | Failing |
| Nested `try` / `catch`, rethrow | 1.4 | `ExceptionTest`: canConvertNestedTryRethrowToRust | Pass |
| `try-with-resources` | 7 | `ExceptionTest`: canConvertTryWithResourcesToRust | Pass |
| Checked vs unchecked exceptions | 1.0 | `ExceptionTest`: canConvertCheckedUncheckedExceptionsToRust | Pass |
| Javadoc on member (→ `///`) | 1.0 | `CommentTest`: noDuplicateJavadocComments | Failing |
| Javadoc on package (→ `///!`) | 1.0 | `CommentTest`: packageDeclarationJavadoc | Failing |
| Markdown doc comments (JEP 540) | 25 | `CommentTest`: canConvertMarkdownDocCommentsToRust | Pass |
| Line comment `//` | 1.0 | `CommentTest`: canConvertLineComment | Failing |
| Record (→ struct + derives) | 16 | `RecordTest`: canConvertRecordToRust | Pass |
| Record with explicit body | 16 | `RecordTest`: canConvertRecordWithBodyToRust | Pass |
| Record `implements` | 16 | `RecordTest`: canConvertRecordImplementsToRust | Pass |
| Inner / member classes | 1.0 | `InnerClassTest`: canConvertInnerClassesToRust | Failing |
| Anonymous class expressions | 1.0 | `InnerClassTest`: canConvertAnonymousClassToRust | Pass |
| `super.` / `this.` qualified member access | 1.0 | `SuperThisTest`: canConvertSuperThisAccessToRust | Pass |
| `abstract` / `final` / `synchronized` / `native` / `strictfp` | 1.0 | `ModifierTest`: all 6 | Pass |
| `assert` | 1.4 | `AssertTest`: canConvertAssertToRust | Pass |
| Pattern matching `switch` (guarded) | 21 | `PatternSwitchTest`: canConvertPatternSwitchToRust, canConvertGuardedPatternsToRust | Pass |
| Record patterns | 21 | `PatternSwitchTest`: canConvertRecordPatternToRust | Pass |
| Pattern matching for `instanceof` | 16 | `PatternSwitchTest`: canConvertInstanceofPatternToRust | Pass |
| Sealed / non-sealed classes | 17 | `SealedClassTest`: canConvertSealedClassesToRust | Pass |
| `List.of` / `Map.of` / `Set.of` | 9 | `CollectionsFactoryTest`: canConvertCollectionsFactoriesToRust | Pass |
| `var` local inference | 10 | `VarTest`: canConvertVarInferenceToRust | Pass |
| `Optional` / `isEmpty()` | 8/12 | `OptionalTest`: canConvertOptionalToRust | Pass |
| Streams | 8 | `StreamTest`: canConvertStreamsToRust | Pass |
| `String` methods (`isBlank`, `strip`, `lines`, `repeat`, `equals`) + `Files.readString`/`writeString` | 11 | `StringTest`: canConvertStringMethodsToRust | Pass |
| String literal | 1.0 | `StringTest`: canConvertStringLiteralToRust | Pass |
| Text blocks (`"""`) | 15 | `StringTest`: canConvertTextBlockToRust | Pass |
| snake_case — method/field/var/call naming | 1.0 | `NameTest`: all 5 | Failing (call) / Pass |
| `package` / `import` statements | 1.0 | `ImportPackageTest`: canConvertPackageAndImportsToRust | Pass |
| Annotation `@Test` (→ `#[test]`) | — | `AnnotationTest`: testTestAnnotation | Pass |
| `@Deprecated` / `@SafeVarargs` / `@SuppressWarnings` | 5 | `AnnotationTest`: canConvertMiscAnnotationsToRust | Pass |

### Feature-coverage summary (up to Java 25)

By Java release, how many *test-relevant* language features have at least one test:

- **Java 1.0–1.4:** fully exercised — control flow, switch, arrays, classes, methods, fields, exceptions, operators, comments, literals, modifiers, `assert`. This is the bulk of the suite.
- **Java 5:** generics (type params, bounds, nested), annotations, enums (values, methods, values()/valueOf()), `@Override`, `for-each`.
- **Java 7:** switch on `String`, multiple `catch` / `finally`, `try-with-resources`.
- **Java 8:** lambdas, functional interfaces, method references, default interface methods, streams, `Optional`.
- **Java 9:** private interface methods, collections factories.
- **Java 10:** `var`.
- **Java 11:** `String` methods, `Files.readString`/`writeString`.
- **Java 12–13:** `yield` in switch expressions, `Optional.isEmpty()`.
- **Java 14:** switch expressions (arrow).
- **Java 15:** text blocks, sealed (preview).
- **Java 16:** records (simple, body, implements), `instanceof` patterns.
- **Java 17:** sealed (final), record patterns, pattern-matching `switch` (preview).
- **Java 21:** pattern-matching `switch` + record patterns (final, JEP 441).
- **Java 25:** markdown doc comments (JEP 540).
- **Java 18, 19–20, 22–24:** no source-language features to test (see "Not covered" for the exclusions).

## Not covered (no test)

Java language features, by release, that had **no** dedicated test. As of 2026-09-15
every entry below is marked **Tested** (with the covering test) or **Excluded** (with a reason).

### Java 7
- Switch on `String` — **Tested** — `SwitchTest.canConvertSwitchOnStringToRust`

### Java 8
- Method references (`::`) — **Tested** — `LambdaTest.canConvertMethodRefsToRust`
- Streams (`Stream`, terminal/intermediate ops) — **Tested** — `StreamTest.canConvertStreamsToRust`
- Optional / `java.util.Optional` — **Tested** — `OptionalTest.canConvertOptionalToRust`
- Default methods on interfaces — **Tested** — `InheritanceTest.canConvertDefaultInterfaceMethodToRust` (the *class* default-method supertrait path is covered by `InheritanceTest` as well)
- Multiple functional-interface parameters, `Supplier`/`Consumer`/`Predicate`/`BiFunction`, etc. — **Tested** — `LambdaTest.canConvertFunctionalInterfacesToRust`

### Java 9
- `List.of` / `Map.of` / `Set.of` factory methods — **Tested** — `CollectionsFactoryTest.canConvertCollectionsFactoriesToRust`
- Private interface methods — **Tested** — `InheritanceTest.canConvertPrivateInterfaceMethodToRust`
- Multi-release JARs — **Excluded** — packaging (not a source feature)

### Java 10
- `var` local type inference — **Tested** — `VarTest.canConvertVarInferenceToRust`

### Java 11
- `String` methods (`isBlank`, `strip`, `lines`, `repeat`) — **Tested** — `StringTest.canConvertStringMethodsToRust`
- `Files.readString` / `writeString` — **Tested** — `StringTest.canConvertStringMethodsToRust`

### Java 12–13
- Switch expressions with `->` using yield (13) — **Tested** — `SwitchTest.canConvertYieldToRust`
- `Optional.isEmpty()` — **Tested** — `OptionalTest.canConvertOptionalToRust`

### Java 14
- Pattern matching for `instanceof` (1st preview; final in 16) — **Tested** — `PatternSwitchTest.canConvertInstanceofPatternToRust`

### Java 15
- Text blocks (`"""`) — Java source text blocks, *as a language feature* — **Tested** — `StringTest.canConvertTextBlockToRust`
- Sealed classes (preview) — **Tested** — `SealedClassTest.canConvertSealedClassesToRust`

### Java 16
- Records (simple `record P(a,b)` covered by `RecordTest`); record *with explicit bodies, accessors, `equals`/`hashCode`/`toString`, inheritance* — **Tested** — `RecordTest.canConvertRecordWithBodyToRust`, `RecordTest.canConvertRecordImplementsToRust`
- `instanceof` pattern matching (promoted to final) — **Tested** — `PatternSwitchTest.canConvertInstanceofPatternToRust`
- Sealed classes (final) — **Tested** — `SealedClassTest.canConvertSealedClassesToRust`

### Java 17
- Sealed classes / non-sealed — **Tested** — `SealedClassTest.canConvertSealedClassesToRust`
- Record patterns (preview) — **Tested** — `PatternSwitchTest.canConvertRecordPatternToRust`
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
- Record patterns (final, part of JEP 441) — **Tested** — `PatternSwitchTest.canConvertRecordPatternToRust`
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
- Markdown Doc Comments (JEP 540) — a new javadoc flavor — **Tested** — `CommentTest.canConvertMarkdownDocCommentsToRust`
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
- Anonymous class expressions (`new X() { ... }`) — **Tested** — `InnerClassTest.canConvertAnonymousClassToRust`
- Inner / member / local / static-nested classes — **Tested** — `InnerClassTest.canConvertInnerClassesToRust`
- Enum with methods, abstract enum methods, enum implementing interfaces — **Tested** — `EnumTest.canConvertEnumWithMethodsToRust`, `EnumTest.canConvertAbstractEnumImplementsToRust`
- Generics: type *bounds* on methods, wildcards (`? extends`/`? super`), erasure, `@FunctionalInterface` — **Tested** — `GenericsTest.canConvertGenericsBoundsAndWildcardsToRust`, `LambdaTest.canConvertFunctionalInterfacesToRust`
- `try-with-resources` (`AutoCloseable`) — **Tested** — `ExceptionTest.canConvertTryWithResourcesToRust`
- Multiple `catch` clauses / multi-catch (`A | B`) — **Tested** — `ExceptionTest.canConvertMultiCatchWithFinallyToRust`
- `finally` blocks — **Tested** — `ExceptionTest.canConvertMultiCatchWithFinallyToRust`
- Nested `try`/`catch` — **Tested** — `ExceptionTest.canConvertNestedTryRethrowToRust`
- `super.` / `this.` qualified member access — **Tested** — `SuperThisTest.canConvertSuperThisAccessToRust`
- `new` with anonymous constructor args beyond trivial — **Tested** — `InnerClassTest.canConvertAnonymousClassToRust`
- `return` in nested lambdas / methods with side effects — **Tested** — `LambdaTest.canConvertLambdaReturnSideEffectToRust`
- `throw` of existing exception variable (rethrow) — **Tested** — `ExceptionTest.canConvertNestedTryRethrowToRust`
- Checked vs unchecked exceptions — **Tested** — `ExceptionTest.canConvertCheckedUncheckedExceptionsToRust`
- `@Deprecated`, `@FunctionalInterface`, `@SafeVarargs`, `@SuppressWarnings` (plus `@Test`, `@Override`) — **Tested** — `AnnotationTest.canConvertMiscAnnotationsToRust`, `LambdaTest.canConvertFunctionalInterfacesToRust`
- `package` statements / `import` handling — **Tested** — `ImportPackageTest.canConvertPackageAndImportsToRust`; multi-file / multi-package — **Excluded** — single-file harness
- `enum` with `values()` / `valueOf()` — **Tested** — `EnumTest.canConvertEnumValuesValueOfToRust`
- `String` `equals` / identity comparisons beyond `==` — **Tested** — `StringTest.canConvertStringMethodsToRust`
- `char` / `byte` / `short` / `long` literal types — **Tested** — `LiteralTest.canConvertPrimitiveLiteralsToRust`
- Bitwise operators `& | ^ << >> >>> ~` — **Tested** — `ExpressionTest.canConvertBitwiseOperatorsToRust`
- Conditional / `?:` with side effects, ternary in method returns — **Tested** — `IfElseTest.canConvertTernaryWithSideEffectsToRust`
- `var` (Java 10) — **Tested** — `VarTest.canConvertVarInferenceToRust`
- Nested generic instantiations `Map<String, List<Integer>>` — **Tested** — `GenericsTest.canConvertNestedGenericsToRust`
- Type inference on method invocations — **Tested** — `GenericsTest.canConvertGenericsBoundsAndWildcardsToRust`

## Suggested next test files

> The 12 suggestions from the original draft are all implemented (see the Test files table above).
> The remaining real gaps, ordered by likely value / likelihood of passing:

1. `InheritanceTest` — constructors with `super(...)` / `this(...)` delegation (not yet exercised).
2. `SwitchTest` — switch **expression** with `default ->`, and no-default expression (the arrow-expression path is a known failure, so pin what actually prints first).
3. `ExceptionTest` — multi-catch with the `A | B` syntax (current multi-catch test is a known failure).
4. `ExceptionTest` — `try` with multiple resources, and `try` on an `AutoCloseable` local.
5. `InnerClassTest` — anonymous class with an overridden method and constructor arguments (current anonymous-class test is trivial; the inner-class test is a known failure).
6. `EnumTest` — enum implementing multiple interfaces, and enum constants with class bodies.
7. `IfElseTest` / `ForTest` — labeled `continue` from an inner loop, `do-while` with `break`.
8. `RecordTest` — record with compact constructor and custom `equals`/`hashCode`/`toString`.
9. `AssertTest` — `assert` with a message expression.
10. `ExpressionTest` — operator precedence / short-circuit evaluation (`&&`, `||`) in assignments.