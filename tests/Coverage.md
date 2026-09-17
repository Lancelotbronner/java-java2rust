# Test Coverage — Java language features (up to Java 25)

This document maps which Java language features the test suite exercises, which Java
release each feature dates from, and which features have **no** test.

Notes:
- The suite is all `Java2Rust.assertConversion(java, expected)` tests: 29 test files, 125 test methods (`Java2Rust.java` is the harness and is not counted).
- "Pass" means the assertion currently passes; "Failing" means it is a known, expected baseline failure (generates output that differs from the pinned expectation). "Failing" is not a blocker — new/updated tests may fail; only regressions matter.
- As of 2026-09-16 (`mvn test`, freshly re-verified today): 125 run, 109 pass, 16 fail, 0 errors. The 16 known failures are: `CommentTest` (3), `EnumTest.canConvertEnumWithValuesToRust`, `ExceptionTest.canConvertMultiCatchWithFinallyToRust`, `InheritanceTest` (5: extends/constructors/static/defaultMethods/inheritance), `InnerClassTest.canConvertInnerClassesToRust`, `LambdaTest.canConvertLambdaToRust` + `canConvertLambdaWithParamsToRust`, `NameTest.testMethodCall`, `StringTest.canConvertStringConcatenationToRust`, `SwitchTest.canConvertSwitchExpressionToMatch`.
- JavaParser 3.28.2 parses Java 8 … Java 25 constructs (the CLI default language level is `JAVA_25`). A few preview features remain **unparseable at `JAVA_25`** with this parser version; they are listed under "Not covered".

## Test files

| File | Tests | Focus |
|---|---|---|
| `ForTest.java` | 12 | control-flow loops (for, foreach, while, do-while, infinite, break/continue, labeled continue, do-while+break) |
| `InheritanceTest.java` | 10 | extends / constructors (+ `super`/`this` delegation) / static / default methods / implements / interface default+private |
| `ExpressionTest.java` | 8 | operators (binary, comparison, logical, string concat, unary, assignment, bitwise, precedence/short-circuit) |
| `EnumTest.java` | 8 | enums (simple, values, fields, nested, methods, abstract+implements, implements multiple, values()/valueOf()) |
| `ExceptionTest.java` | 9 | exceptions (try/catch, throw, multi-catch `A|B`+finally, nested try, try-with-resources single/multiple, `AutoCloseable` local, checked/unchecked) |
| `IfElseTest.java` | 6 | conditionals (if, else, else-if, ternary, comparison, ternary side effects) |
| `LambdaTest.java` | 6 | lambdas, functional interfaces, method references, return side effects |
| `ModifierTest.java` | 6 | `abstract` / `final` / access / `synchronized` / `native` / `strictfp` |
| `ClassTest.java` | 5 | classes, fields, method parameters, final fields, local variables, self/static |
| `NameTest.java` | 5 | snake_case naming (calls, vars, method decls, fields) |
| `SwitchTest.java` | 7 | switch statement + expression (incl. `default`/no-default) + blocks, switch on `String`, `yield` |
| `ArrayTest.java` | 4 | arrays (access, init, multidim, declaration) |
| `CommentTest.java` | 4 | comments (javadoc, package javadoc, markdown javadoc, line) |
| `LiteralTest.java` | 4 | numeric / boolean literals (int, double, boolean, char/byte/short/long) |
| `GenericsTest.java` | 3 | generics bounds / wildcards, class type params, nested generics |
| `PatternSwitchTest.java` | 4 | pattern-matching `switch`, guarded patterns, `instanceof` pattern, record patterns |
| `RecordTest.java` | 4 | records (simple, explicit body, `implements`, custom `equals`/`hashCode`/`toString`) |
| `AnnotationTest.java` | 2 | `@Deprecated` / `@SafeVarargs` / `@SuppressWarnings`, `@Test` → `#[test]` |
| `BlockTest.java` | 2 | block / scope statements |
| `InnerClassTest.java` | 3 | inner / member classes, anonymous class expressions (incl. ctor args) |
| `AssertTest.java` | 2 | `assert` (plain, with message) |
| `CollectionsFactoryTest.java` | 1 | `List.of` / `Map.of` / `Set.of` |
| `ImportPackageTest.java` | 1 | `package` / `import` statements |
| `OptionalTest.java` | 1 | `Optional` / `isEmpty()` |
| `SealedClassTest.java` | 1 | sealed / non-sealed classes |
| `StreamTest.java` | 1 | streams |
| `StringTest.java` | 4 | string literal, concat, `String` methods (Java 11), text blocks |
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
| Local block / nested block / scope | 1.0 | `BlockTest`: canConvertBlockStatementsToRust, canConvertBlockWithDeclarationsToRust | Pass |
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
- **Java 18, 19–20, 22–24:** no parseable source-language features to test (the only source features in these releases are unparseable at `JAVA_25`, see "Not covered").

## Not covered (unparseable at JAVA_25)

Source-language features that no test can exercise with JavaParser 3.28.2 at the
default `JAVA_25` language level (preview/failed JEPs):

| Feature | Java | JEP |
|---|---|---|
| String templates (1st–4th preview) | 19, 21, 23, 24 | 378, 434, 461, 485 |
| Unnamed patterns & variables (final) | 22 | 473 |
| Unnamed classes & instance `main` (preview) | 22 | 445 |
| Flexible constructor bodies (preview) | 25 | 513 |

## Added 2026-09-16 (13 tests, all passing — no regressions)

- `InheritanceTest.canConvertConstructorDelegationToRust` — constructor `super(...)` / `this(...)` delegation
- `SwitchTest.canConvertSwitchExpressionWithDefaultToRust`, `canConvertSwitchExpressionNoDefaultToRust` — switch expression `default ->` / no-default (pinned to actual output)
- `ExceptionTest.canConvertMultiCatchOrSyntaxToRust`, `canConvertMultipleResourcesToRust`, `canConvertAutoCloseableLocalToRust` — multi-catch `A | B`, `try` with multiple resources, `try` on an `AutoCloseable` local
- `InnerClassTest.canConvertAnonClassWithCtorArgsToRust` — anonymous class with constructor arguments
- `EnumTest.canConvertEnumImplementsMultipleToRust` — enum implementing multiple interfaces
- `ForTest.canConvertLabeledContinueInnerToRust`, `canConvertDoWhileWithBreakToRust` — labeled `continue` from an inner loop, `do-while` with `break`
- `RecordTest.canConvertRecordCustomMethodsToRust` — record with custom `equals` / `hashCode` / `toString`
- `AssertTest.canConvertAssertWithMessageToRust` — `assert` with a message expression
- `ExpressionTest.canConvertPrecedenceShortCircuitToRust` — operator precedence / short-circuit (`&&`, `||`) in assignments

## Remaining suggested gaps

> Ordered by likely value / likelihood of passing:

1. `EnumTest` — enum constants with class bodies (the multiple-interfaces half of the earlier item is now covered).
2. `RecordTest` — record with a compact constructor (custom-method half now covered; the compact-ctor path currently throws in the transpiler, so pin first).