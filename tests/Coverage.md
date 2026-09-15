# Test Coverage — Java language features (up to Java 25)

This document maps which Java language features the test suite exercises, which Java
release each feature dates from, and which features have **no** test yet.

Notes:
- The suite is all `Java2Rust.assertConversion(java, expected)` tests (16 files, 67 test methods, `Java2Rust.java` is the harness and is not counted).
- "Pass" means the assertion currently passes; "Failing" means it is a known, expected baseline failure (generates output that differs from the pinned expectation). "Failing" is not a blocker — new/updated tests may fail; only regressions matter.
- JavaParser 3.28.2 parses Java 8 … Java 25 constructs (the CLI default language level is `JAVA_25`).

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

Java language features, by release, that have **no** dedicated test yet. These are
candidates for new test files.

### Java 7
- Switch on `String`

### Java 8
- Method references (`::`)
- Streams (`Stream`, terminal/intermediate ops)
- Optional / `java.util.Optional`
- Default methods on interfaces (only the *class* default-method supertrait path is tested)
- Multiple functional-interface parameters, `Supplier`/`Consumer`/`Predicate`/`BiFunction`, etc.

### Java 9
- `List.of` / `Map.of` / `Set.of` factory methods
- `var` (local-variable type inference, Java 10 — see below)
- Private interface methods
- Multi-release JARs (packaging, not a source feature)

### Java 10
- `var` local type inference

### Java 11
- `String` methods (`isBlank`, `strip`, `lines`, `repeat`)
- `Files.readString` / `writeString`

### Java 12–13
- Switch expressions with `->` using yield (13) — expression covered, `yield` not
- `Optional.isEmpty()`

### Java 14
- Pattern matching for `instanceof` (1st preview; final in 16)

### Java 15
- Text blocks (`"""`) — Java source text blocks, *as a language feature*, untested
- Sealed classes (preview)

### Java 16
- Records (covered: simple `record P(a,b)`); record *with explicit bodies, accessors, `equals`/`hashCode`/`toString`, inheritance* untested
- `instanceof` pattern matching (promoted to final)
- Sealed classes (final)

### Java 17
- Sealed classes / non-sealed
- Record patterns (preview)
- Pattern matching for `switch` (preview)
- `switch` with guarded patterns

### Java 18
- No new source-language features (carried record-pattern / pattern-switch previews from 17)

### Java 19
- String templates (1st preview)

### Java 20
- Structured concurrency (preview)

### Java 21
- Pattern matching for `switch` (final, JEP 441)
- Record patterns (final, part of JEP 441)
- String templates (2nd preview)
- Virtual threads (final — API, not a source-language feature)
- Sequenced collections (final — API)

### Java 22
- Unnamed patterns & variables (final, JEP 473)
- Class-file API (JEP 457)
- Unnamed classes & instance main (preview)
- Foreign Function & Memory API (JEP 454 — API, not a source feature)

### Java 23
- String templates (3rd preview)
- Scoped values (preview)

### Java 24
- String templates (4th preview)
- Module-Path Class-File API (JEP 468)
- Deprecate the Applet API (JEP 499)

### Java 25
- Structured concurrency (JEP 505 — API, not a source-language feature)
- Generational Zen GC (JEP 514 — VM, not source)
- Markdown Doc Comments (JEP 540) — a new javadoc flavor, untested
- Agent API (JEP 512 — API, not source feature)
- Flexible Constructor Bodies (JEP 513) — `private` in explicit constructor bodies
- Key Encapsulation / Agent API

## Cross-cutting coverage gaps (any release)

Regardless of Java version, these common Java constructs have no test:

- `abstract` classes / methods
- `final` classes / methods / parameters
- `protected` / package-private access modifiers
- `synchronized` methods / blocks
- `native` methods
- `strictfp`
- `assert`
- Ternary with statement (n/a)
- Anonymous class expressions (`new X() { ... }`)
- Inner / member / local / static-nested classes
- Enum with methods, abstract enum methods, enum implementing interfaces
- Generics: type *bounds* on methods, wildcards (`? extends`/`? super`), erasure, `@FunctionalInterface`
- `try-with-resources` (`AutoCloseable`)
- Multiple `catch` clauses / multi-catch (`A | B`)
- `finally` blocks
- Nested `try`/`catch`
- `super.` / `this.` qualified member access
- `new` with anonymous constructor args beyond trivial
- `return` in nested lambdas / methods with side effects (basic `return` covered implicitly)
- `throw` of existing exception variable (rethrow)
- Checked vs unchecked exceptions
- `@Deprecated`, `@FunctionalInterface`, `@SafeVarargs`, `@SuppressWarnings` (only `@Test` and `@Override` are exercised)
- `package` statements / multi-file / multi-package
- `import` handling
- `enum` with `values()` / `valueOf()`
- `String` `equals` / identity comparisons beyond `==`
- `char` / `byte` / `short` / `long` literal types (only `int`, `double`, `boolean` literals tested)
- Bitwise operators `& | ^ << >> >>> ~`
- Conditional / `?:` with side effects
- Ternary in method returns
- `var` (Java 10)
- Nested generic instantiations `Map<String, List<Integer>>`
- Type inference on method invocations

## Suggested next test files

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