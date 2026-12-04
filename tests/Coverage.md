# Test Coverage — Java language features (up to Java 25)

This document maps the Java language features exercised by the tests, the Java
release that introduced each feature, and features that remain uncovered. The
suite has 222 tests across 33 test files as of 2026-12-03 (215 passing, 7 failing: 4 in `EnumTest`, 3 in `InnerClassTest`). The feature
map below is the current reference; intermediate run-by-run history is omitted.

## Test files

| File | Tests | Focus |
|---|---|---|
| `ForTest.java` | 12 | control-flow loops (for, foreach, while, do-while, infinite, break/continue, labeled continue, do-while+break) |
| `InheritanceTest.java` | 17 | extends (+ `base` half for a superclass declared later, without fields, or in the assumed JDK crate) / constructors (+ `super`/`this` delegation) / static / default methods / implements / interface default+private / analysis order of `impl <super> for <sub>` signatures / an inherited static reached at its declaration site / an unresolvable interface supertrait |
| `ExpressionTest.java` | 11 | operators (binary, comparison, logical, string concat, unary, assignment, bitwise, precedence/short-circuit) + an increment in expression position |
| `EnumTest.java` | 7 | enums (simple, values, nested, methods, abstract+implements, implements multiple, values()/valueOf()) |
| `ExceptionTest.java` | 15 | exceptions (try/catch, throw, multi-catch `A|B`+finally, nested try, try-with-resources single/multiple, `AutoCloseable` local, checked/unchecked, a catch arm's runtime type filter, an ambiguous call's error propagation, a constructor's sorted `throws` list) |
| `IfElseTest.java` | 6 | conditionals (if, else, else-if, ternary, comparison, ternary side effects) |
| `LambdaTest.java` | 6 | lambdas, functional interfaces, method references, return side effects |
| `ModifierTest.java` | 6 | `abstract` / `final` / access / `synchronized` / `native` / `strictfp` |
| `ClassTest.java` | 14 | classes, fields, method parameters, final fields, local variables, self/static, static fields and a static member's own path, `&mut self` propagation and a static call not propagating it, static and instance initializer blocks commented out, an unresolvable type in a signature |
| `NameTest.java` | 9 | snake_case naming (calls, vars, method decls, fields) + an unresolved call's scope separator and receiver |
| `SwitchTest.java` | 7 | switch statement + expression (incl. `default`/no-default) + blocks, switch on `String`, `yield` |
| `ArrayTest.java` | 10 | arrays (access, init, multidim, declaration, a `new` creation in expression position, in a field/static, as a local declaration, values at slice sites, an array field in the constructor literal, a named variable at a slice site) |
| `CommentTest.java` | 4 | comments (javadoc, package javadoc, markdown javadoc, line) |
| `LiteralTest.java` | 6 | numeric / boolean literals (int, double, boolean, char/byte/short/long), class literals (`X.class`, primitives, arrays) |
| `GenericsTest.java` | 5 | generics bounds / wildcards, class type params, nested generics, JDK type arguments in source syntax, a bound the solver cannot resolve |
| `PatternSwitchTest.java` | 6 | pattern-matching `switch`, guarded patterns, `instanceof` (plain and pattern), record patterns |
| `RecordTest.java` | 9 | records (simple, explicit body, `implements` with its impl-for blocks, custom `equals`/`hashCode`/`toString`), header components as struct fields, body statics and `const`, a record used as a field/parameter type, a record nested in a class |
| `AnnotationTest.java` | 4 | `@Deprecated` / `@SafeVarargs` / `@SuppressWarnings`, `@Test` → `#[test]`, `@interface` annotations as traits with their members as required methods |
| `BlockTest.java` | 2 | block / scope statements |
| `InnerClassTest.java` | 6 | inner / member classes, anonymous class expressions (incl. ctor args), nested type members printed where the flattening declared them |
| `AssertTest.java` | 2 | `assert` (plain, with message) |
| `CollectionsFactoryTest.java` | 1 | `List.of` / `Map.of` / `Set.of` |
| `ImportPackageTest.java` | 12 | `package` / `import` statements, module identifier sanitization and keyword escaping, crate-rooted type paths, member paths printed whole, `use` lines rooted at the module that prints their type (the per-file module), unresolved imports kept as comments |
| `DiagnosticsTest.java` | 22 | diagnostics (a parse problem in a file is reported and that file keeps its symbol solver): every stderr message persisted to `stderr.log` beside the generated crates; one line per message, cut at `MESSAGE_LIMIT`, dedup keyed on the printed form; node diagnostics prefixed with `<file>:<line>:<col> in <Type>#<member>: ` (the path relative to its sources directory or `-sources.jar`, the longest matching root winning), failure kinds named by `Diagnostics.reason`; an initializer block reported and its translated body kept commented out in the crate; a failed type lookup reported with its reason while the crate keeps the unknown-type marker; corpus runs report instead of dying |
| `OptionalTest.java` | 1 | `Optional` / `isEmpty()` |
| `SealedClassTest.java` | 1 | sealed / non-sealed classes |
| `StreamTest.java` | 1 | streams |
| `StringTest.java` | 4 | string literal, concat, `String` methods (Java 11), text blocks |
| `SuperThisTest.java` | 5 | `super.` / `this.` access through the composed base (call, field, dropped type name), `&mut self` through a super call, constructor delegation |
| `VarTest.java` | 1 | `var` inference |
| `ConstructorTest.java` | 6 | constructors (`self_` local struct literal, defaulting fields, unit struct, bare `return;`, lambdas, initializers without constructor) |
| `JdkTypeTest.java` | 2 | JDK types printed as `java` crate paths while primitives keep Rust mapping |
| `TestParserTest.java` | 2 | snippet extraction and source positions for the `tests` subcommand |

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
| `while` / `while`+`break` | 1.0 | `ForTest`: canConvertWhileLoopToRust, canConvertWhileWithBreakToRust | Pass (both) - a keyword method name prints as the raw identifier `r#loop` |
| `do-while` | 1.0 | `ForTest`: canConvertDoWhileToRust | Pass |
| Labeled `break` / `continue` | 1.0 | `ForTest`: canConvertBreakWithLabelToRust, canConvertContinueToRust | Pass |
| Switch **statement** (label + fallthrough, blocks) | 1.0 | `SwitchTest`: canConvertSwitchToMatch, canConvertSwitchWithBlocks | Pass (both) |
| Switch **expression** (arrow) | 14 | `SwitchTest`: canConvertSwitchExpressionToMatch | Pass (D8 tail form; the `WithDefault`/`NoDefault` sibling pins still fail on an arm-indentation conflict, see T5 note below) |
| Switch on `String` | 7 | `SwitchTest`: canConvertSwitchOnStringToRust | Pass |
| `yield` in switch expressions | 13 | `SwitchTest`: canConvertYieldToRust | Pass (the nightly `gen fn` form is as intended) |
| Array declaration / access | 1.0 | `ArrayTest`: canConvertArrayAccessToRust, canConvertArrayDeclaration | Pass |
| Array initializer `{...}` | 1.0 | `ArrayTest`: canConvertArrayInitializationToRust | Pass |
| Multidimensional arrays | 1.0 | `ArrayTest`: canConvertMultidimensionalArrayToRust | Pass |
| Array creation (`new T[]{…}`, `new T[n][m]`, in a field/static/local) | 1.0 | `ArrayTest`: canConvertArrayCreationInExpressionPosition, canConvertArrayCreationInFieldAndStatic, canConvertArrayCreationLocalDeclaration | Pass (only a local also prints its `: <ty> = ` head; elsewhere the value is the whole print) |
| Array value at a slice site (argument, `return`, static, field assignment, literal entry) | 1.0 | `ArrayTest`: canConvertArrayValuesAtSliceSites, canConvertArrayFieldIntoTheConstructorLiteral, cannotConvertAnArrayVariableAtASliceSite | Pass (the value takes one `&` per level; a **named** variable at a `&[T]` parameter still needs `&a`, pinned as the gap) |
| Enum (simple, cases only) | 5 | `EnumTest`: canConvertSimpleEnumToRust | Pass |
| Enum with constructor / values | 5 | `EnumTest`: canConvertEnumWithValuesToRust | Pass (T10: ctor fields → match accessor in `impl`) |
| Nested enum inside class | 5 | `EnumTest`: enumDeclarationCreatesNewBlock | Pass (T10) |
| Enum with methods / `implements` / multiple `implements` | 5 | `EnumTest`: canConvertEnumWithMethodsToRust, canConvertEnumImplementsToRust, canConvertEnumImplementsMultipleToRust | Fail (all 3) |
| Enum `values()` / `valueOf()` | 5 | `EnumTest`: canConvertEnumValuesValueOfToRust | Fail |
| Binary operators `+ - * /` | 1.0 | `ExpressionTest`: canConvertBinaryExpressionsToRust | Pass |
| Comparison operators `== != < > <= >=` | 1.0 | `ExpressionTest`: canConvertComparisonOperatorsToRust | Pass |
| Logical operators `&& \|\| !` | 1.0 | `ExpressionTest`: canConvertLogicalOperatorsToRust | Pass |
| String concatenation `+` (kept as `+`; D10 rolled back) | 1.0 | `ExpressionTest`: canConvertStringConcatenationToRust, `StringTest`: canConvertStringConcatenationToRust | Pass (both; D10 stays rolled back, `+` stays `+`) |
| Unary `++` / `--` | 1.0 | `ExpressionTest`: canConvertUnaryOperatorsToRust | Pass |
| Increment/decrement whose value is read (`while (i-- > 0)`, `f(i++)`, `arr[i++] = x`) | 1.0 | `ExpressionTest`: postfixDecrementInAConditionYieldsTheOldValue, anIncrementUsedAsAnArgumentKeepsJavaValueSemantics, aStandaloneIncrementStillPrintsAnAssignment | Pass |
| Compound assignment `+= -=` | 1.0 | `ExpressionTest`: canConvertAssignmentOperatorsToRust | Pass |
| Bitwise operators `& \| ^ << >> >>> ~` | 1.0 | `ExpressionTest`: canConvertBitwiseOperatorsToRust | Pass |
| Integer / double / boolean literals | 1.0 | `LiteralTest`: canConvertIntegerLiteralsToRust, canConvertDoubleLiteralsToRust, canConvertBooleanLiteralsToRust | Pass |
| `char` / `byte` / `short` / `long` literals | 1.0 | `LiteralTest`: canConvertPrimitiveLiteralsToRust | Pass |
| Class literal `X.class` (reference, primitive, array) | 2.0 | `LiteralTest`: canConvertClassLiterals, canConvertPrimitiveAndArrayClassLiterals | Pass (`java::lang::class_of::<T>()` into the assumed `java` crate; the type argument stays D1-bare, a primitive keeps its alias, an array keeps the `[T; _]` fragment) |
| Class with fields (with/without initializer) | 1.0 | `ClassTest`: canConvertFieldDeclaration | Pass |
| Field with `final` | 1.0 | `ClassTest`: canConvertClassWithFinalVariables | Pass |
| Generic type params (`<B, C extends D>`) | 5 | `GenericsTest`: canConvertGenerics | Pass (class bounds dropped, T3) |
| Generics bounds on methods / wildcards | 5 | `GenericsTest`: canConvertGenericsBoundsAndWildcardsToRust | Pass (the Number bound prints as the `java::lang::Number` path) |
| Nested generic instantiations | 5 | `GenericsTest`: canConvertNestedGenericsToRust | Pass (the JDK generic still prints without its type arguments - the generics gap) |
| A JDK type in source syntax (D-JDK) | 21 | `GenericsTest`: canDropTypeArgumentsOfJdkTypesPrintedFromSourceSyntax | Pass (a JDK name never carries type arguments in the output - a declared position and a local annotation alike; a generic class from the sources keeps them) |
| Method with parameter | 1.0 | `ClassTest`: canConvertMethodParameter | Pass |
| Local variable declaration (`let`) | 1.0 | `ClassTest`: canConvertVariableDeclaration | Pass |
| Instance method → `&self`, static → no self (D9) | 1.0 | `ClassTest`: putSelfAsParam | Pass |
| `&mut self` propagated through calls on `this` / own fields, incl. transitively and via lambdas (D-MUT) | 1.0 | `ClassTest`: mutSelfPropagatesThroughCallsOnThis | Pass |
| Static fields → `const` in `impl`, other globals outside `impl` (D-CONST) | 1.0 | `ClassTest`: staticsBecomeConstsOrModuleGlobals | Pass (enum / interface static fields are still dropped by `RustRender`) |
| A static member reached where D-CONST declared it: `const` → item path, global → module path, never `self.` (D-STATIC) | 1.0 | `ClassTest`: canReachAStaticFieldByItsOwnPathFromAStaticMethod, canReachStaticsNextToAnInstanceFieldByTheirOwnPath, canKeepAStaticMethodCallFromMutatingTheCaller, canReachAStaticsOfAnotherClassByItsDeclarationSite; `InheritanceTest`: canReachAnInheritedStaticByItsDeclarationSite | Pass (a static call never drags `&mut self` onto its caller; a keyword-named static stays unescaped on both sides, an interface / enum static is still dropped, and a static written only in a `static {}` block declares the uninitializable `static F: &[i32];`) |
| Initializer blocks (`static { … }` / `{ … }`) | 1.0 | `ClassTest`: canCommentOutAStaticInitializerBlock, canCommentOutAnInstanceInitializerBlock | Pass (the body is transpiled — `X.class` → `java::lang::class_of::<T>()` — then commented out line by line, reason on the block's own line; the write inside a static block now prints the static's own path (`crate::F = &[1, 2];`), while a static field written only in a block declares the uninitializable `static F: &[i32];`) |
| Local block / nested block / scope | 1.0 | `BlockTest`: canConvertBlockStatementsToRust, canConvertBlockWithDeclarationsToRust | Pass |
| Lambda `Runnable` / closure | 8 | `LambdaTest`: canConvertLambdaToRust, canConvertLambdaWithParamsToRust, canConvertLambdaClosureToRust | Pass (all three; the `Function` annotation prints without its type arguments per D-JDK) |
| Functional interfaces, `Supplier`/`Consumer`/`Predicate`/`BiFunction` | 8 | `LambdaTest`: canConvertFunctionalInterfacesToRust | Pass (the `java::util::function::*` paths resolve, so no `/* Java */` fallback; the closure takes `&mut self` per D-MUT) |
| Method references (`::`) | 8 | `LambdaTest`: canConvertMethodRefsToRust | Pass (T9 contradiction resolved; re-pinned for D-JDK on 2026-11-02: the fields print `java::lang::Runnable` / `java::util::function::Supplier`) |
| `return` in lambda with side effects | 8 | `LambdaTest`: canConvertLambdaReturnSideEffectToRust | Pass |
| Interface (→ `pub trait`) | 1.0 | `InheritanceTest`: canConvertInterfaceWithImplements, `CommentTest`: noDuplicateJavadocComments | Pass / Pass |
| Class `implements` interface(s) | 1.0 | `InheritanceTest`: canConvertInterfaceWithImplements, canConvertClassWithMultipleImplementations | Pass |
| Class `extends` class (composed `base: <superclass>` field) | 1.0 | `InheritanceTest`: canConvertClassWithExtends, canConvertClassWithConstructors | Pass |
| Inheritance via supertraits (full chain) | 1.0 | `InheritanceTest`: canConvertClassWithDefaultMethods, canConvertInheritance | Pass |
| Superclass signatures analyzed before a subclass's `impl <super> for <sub>` block | 1.0 | `InheritanceTest`: canConvertSubclassDeclaredBeforeItsSuperclass | Pass |
| Inherited field access through `base` (`self.base.`) | 1.0 | `InheritanceTest`: canConvertInheritedFieldAccessToRust, `SuperThisTest`: canConvertSuperThisAccessToRust | Pass |
| `static` methods on inherited class | 1.0 | `InheritanceTest`: canConvertClassWithStaticMethods | Pass |
| Default methods on interfaces | 8 | `InheritanceTest`: canConvertDefaultInterfaceMethodToRust | Pass (T9 resolved the T11 contradiction: trait body, D5 braces and `impl crate::I` all match the pin) |
| Private interface methods | 9 | `InheritanceTest`: canConvertPrivateInterfaceMethodToRust | Pass (T9 resolved the T11 contradiction, as above) |
| `@Override` (annotation, ignored) | 6 | `InheritanceTest`: canConvertInheritance | Pass |
| `try` / `catch` | 1.4 | `ExceptionTest`: canConvertTryCatchToRust | Pass |
| `catch` parameter bound by name in the `Err(<name>)` arm, filtered by `if java::lang::instance_of::<Type>(<name>)` | 1.0 | `ExceptionTest`: canConvertCatchParameterNameToRust | Pass |
| A `catch (Throwable t)` arm that guards, logs, rethrows, with `finally` | 1.4 | `ExceptionTest`: canConvertCatchArmRethrowWithFinallyToRust | Pass |
| `throw` (→ `return Err`) | 1.0 | `ExceptionTest`: canConvertThrowToRust | Pass |
| Multiple `catch` / `finally` | 7 | `ExceptionTest`: canConvertMultiCatchWithFinallyToRust | Pass |
| Nested `try` / `catch`, rethrow | 1.4 | `ExceptionTest`: canConvertNestedTryRethrowToRust | Pass |
| `try-with-resources` | 7 | `ExceptionTest`: canConvertTryWithResourcesToRust | Pass |
| Checked vs unchecked exceptions | 1.0 | `ExceptionTest`: canConvertCheckedUncheckedExceptionsToRust | Pass |
| An ambiguous call (several overloads match) propagating from the candidates this run registered — every one throwing ⇒ `?`, a non-throwing candidate ⇒ bare, an unscoped / field-scoped receiver both matching | 1.0 | `ExceptionTest`: canConvertAmbiguousCallToRustWhenEveryOverloadThrows, canConvertAmbiguousCallToRustWhenAnOverloadDoesNotThrow, canConvertAmbiguousCallOnAFieldToRust | Pass |
| A constructor's declared `throws` list printed in sorted order (so the comment does not move between launches) | 1.0 | `ExceptionTest`: canConvertConstructorThrowsListToRustInSortedOrder | Pass |
| Javadoc on member (→ `///`) | 1.0 | `CommentTest`: noDuplicateJavadocComments | Pass |
| Javadoc on package (→ `///!`) | 1.0 | `CommentTest`: packageDeclarationJavadoc | Pass |
| Markdown doc comments (JEP 540) | 25 | `CommentTest`: canConvertMarkdownDocCommentsToRust | Pass |
| Line comment `//` | 1.0 | `CommentTest`: canConvertLineComment | Pass |
| Record (→ struct + derives) | 16 | `RecordTest`: canConvertRecordToRust | Pass |
| Record with explicit body | 16 | `RecordTest`: canConvertRecordWithBodyToRust | Pass |
| Record `implements` | 16 | `RecordTest`: canConvertRecordImplementsToRust | Pass |
| A record's interfaces printed as impl-for blocks (declaration order, bare vs crate-rooted trait naming, a JDK interface by its path) | 16 | `RecordTest`: canPrintRecordImplementsMultipleInterfaces | Pass |
| Inner / member classes | 1.0 | `InnerClassTest`: canConvertInnerClassesToRust | Pass (T12: member/local classes → top-level `struct` + `impl`, D-T12-1) |
| Anonymous class expressions | 1.0 | `InnerClassTest`: canConvertAnonymousClassToRust, canConvertAnonClassWithCtorArgsToRust | Pass (both; Object prints as `&java::lang::Object`) |
| Members of a nested type (`A.B.C.COUNT`, `A.B.E.FIRST`) printed by their registered path | 1.0 | `InnerClassTest`: canPrintNestedTypeMembersByTheirPath | Fail (a static keeps its D-CONST path — `crate::COUNT`; a nested type / variant stops short of the enclosing types — `E::First`) |
| `super.` / `this.` qualified member access (→ `self.base.<member>`) | 1.0 | `SuperThisTest`: canConvertSuperThisAccessToRust, canPrintSuperFieldsAndCallsOnTheSameBase, canDropTheTypeNameOfAQualifiedSuperCall | Pass (T9 contradiction resolved by a later re-pin; `super.<member>` lowers to the D7 composed base, `<Type>.super.<member>` keeps that form and drops its type name) |
| `&mut self` propagated through a call on `super` (D-MUT) | 1.0 | `SuperThisTest`: canMakeAMutatingSuperCallTakeMutSelf | Pass (a super receiver counts as the instance, so the caller and the re-printed superclass method both take `&mut self`) |
| Constructor-delegation statements (`this(…)` / `super(…)`) | 1.4 | `SuperThisTest`: canPrintConstructorDelegationAsANewCall, `InheritanceTest`: canConvertConstructorDelegationToRust | Pass (both; `this` calls the item struct's `new`, `super` the declared superclass's — a `super()` of a class with no `extends` clause prints nothing) |
| Constructor bodies (the value built as a `self_` local from a struct literal) | 1.0 | `ConstructorTest`: canBindTheInstanceAsALocal, canDefaultEveryFieldInTheLiteral, canYieldAUnitStruct, canReturnTheValueFromABareReturn, canKeepABareReturnInsideALambda, canDropAnInitializerWithNoConstructor | Pass (the literal carries one entry per field — the initializer when it prints, Java's zero otherwise, since a Rust struct field cannot hold a default (`error[E0658]`); a `super(args)` fills the composed `base:` entry, a `this(args)` call becomes the whole binding, a bare `return;` yields `self_`, and with no constructor the initializer lands nowhere) |
| `abstract` / `final` / `synchronized` / `native` / `strictfp` | 1.0 | `ModifierTest`: all 6 | Pass |
| `assert` | 1.4 | `AssertTest`: canConvertAssertToRust, canConvertAssertWithMessageToRust | Pass |
| Pattern matching `switch` (guarded) | 21 | `PatternSwitchTest`: canConvertPatternSwitchToRust, canConvertGuardedPatternsToRust | Pass (both) |
| Record patterns | 21 | `PatternSwitchTest`: canConvertRecordPatternToRust | Pass |
| `instanceof` (operator) | 1 | `PatternSwitchTest`: canPrintAnInstanceOfAsTheJavaCrateFunction, canPrintAnInstanceOfInsideACompoundCondition | Pass (`java::lang::instance_of::<T>(x)` into the assumed `java` crate; the type argument stays D1-bare) |
| Pattern matching for `instanceof` | 16 | `PatternSwitchTest`: canConvertInstanceofPatternToRust | Pass (the pin expects the Integer binding, which D1 never rewrote; the test itself prints as the type-only `instance_of::<String>(o)`) |
| Sealed / non-sealed classes | 17 | `SealedClassTest`: canConvertSealedClassesToRust | Pass (T9: `sealed`/`non-sealed` drop as unprinted modifiers, D5 `pub trait I {}`, `impl crate::I for A {}`) |
| `List.of` / `Map.of` / `Set.of` | 9 | `CollectionsFactoryTest`: canConvertCollectionsFactoriesToRust | Pass (JDK paths without type arguments, as the generator prints) |
| `var` local inference | 10 | `VarTest`: canConvertVarInferenceToRust | Pass |
| `Optional` / `isEmpty()` | 8/12 | `OptionalTest`: canConvertOptionalToRust | Pass |
| Streams | 8 | `StreamTest`: canConvertStreamsToRust | Pass |
| `String` methods (`isBlank`, `strip`, `lines`, `repeat`, `equals`) + `Files.readString`/`writeString` | 11 | `StringTest`: canConvertStringMethodsToRust | Pass |
| String literal | 1.0 | `StringTest`: canConvertStringLiteralToRust | Pass |
| Text blocks (`"""`) | 15 | `StringTest`: canConvertTextBlockToRust | Pass |
| snake_case — method/field/var/call naming | 1.0 | `NameTest`: the 5 naming tests | Pass (all 5) |
| Static-call separator recovered from an unresolved call's scope | 1.0 | `NameTest`: unresolvedCallOnATypeScopeUsesColonColon, unresolvedCallOnAVariableScopeKeepsTheDot | Pass |
| Receiver of an unqualified unresolved call, from the enclosing member | 1.0 | `NameTest`: unresolvedCallInAnInstanceMemberQualifiesWithSelf, unresolvedCallInAStaticMemberQualifiesWithItsType | Pass |
| `package` / `import` statements | 1.0 | `ImportPackageTest`: canConvertPackageAndImportsToRust | Pass (D-JDK: the pin expects the `java::...` paths) |
| Module identifier sanitization (`package-info.java` → `package_info`) | 1.0 | `ImportPackageTest`: canSanitizePackageInfoModuleIdentifier | Pass |
| Module names that collide with a Rust keyword escaped (`type` -> `r#type`) | 1.0 | `ImportPackageTest`: canEscapeKeywordModuleNames | Pass |
| Type paths rooted at their crate (`crate::` in the declaring crate, `<crate>::` from another) (D-PATH) | 2.0 | `ImportPackageTest`: canCrateRootTypePathsWithinACrate, canCrateNameTypePathsFromAnotherCrate | Pass |
| `use` lines rooted at the module spelling this run printed (a package path normalized through `moduleName`: `a.barBaz` -> `crate::a::bar_baz`) | 1.0 | `ImportPackageTest`: canCrateNameTypePathsFromAnotherCrate, canEscapeKeywordModuleNames, canPrintAStaticMemberOfAnotherCrateRootedAtThatCrate | Pass |
| An `import` of a package this run never printed stays a comment; stderr names the missing package | 1.0 | `ImportPackageTest`: canCommentOutAnImportOfACrateThisRunNeverGenerated, canCommentOutAnImportWhosePackageMatchesOnlyShallowly; `DiagnosticsTest`: useOfAPackageThisRunNeverGeneratedIsReported | Pass |
| Member reached through its declaring type: static field, nested class, enum constant — path printed whole, never spliced behind the scope (a static's path is the one D-CONST declared it at: item path for a `const`, module path for a global) | 1.0 | `ImportPackageTest`: canPrintAStaticMemberThroughItsDeclaringType, canPrintAStaticMemberOfAnotherModuleInTheSameCrate, canPrintAStaticMemberOfAnotherCrateRootedAtThatCrate | Pass |
| A nested type or enum variant reached where the flattening printed it (`Column.Overflow.WRAP` → `Overflow::Wrap`, `A.E.FIRST` → `E::First`) (D-NEST) | 1.0 | `InnerClassTest`: canReachANestedEnumVariantAtItsOwnEnum, canReachANestedTypeFromAnotherClassAtItsOwnPath | Fail (both; a `use` line's last segment still spells the variant raw; a JDK nested chain keeps the Java nesting) |
| A `use` line names the module this run prints its type in (the per-file module; a nested class after D-T12; a member import hangs below its type; an on-demand package import stays put) | 1.0 | `ImportPackageTest`: canNameAnImportByTheModuleThatPrintsItsType, canFallBackToPackageLevelForAnUnregisteredType | Pass |
| JDK types as `java` crate paths, primitives still mapped (D-JDK) | 1.0 | `JdkTypeTest`: jdkTypesPrintAsJavaCratePaths, primitivesKeepRustMappingWhileBoxedTypesFollowTheJdkCrate | Pass |
| Diagnostic persistence (`stderr.log` beside generated crates; one line per message, `MESSAGE_LIMIT` cut) | — | `DiagnosticsTest`: diagnosticsArePersistedWithGeneratedSources, diagnosticsCollapseEachMessageToOneLine, diagnosticsCutMessagesAtTheLimit, diagnosticsCollapseDumpVariants | Pass |
| Diagnostic position + failure-kind wording (`<file>:<line>:<col> in <Type>#<member>: ` prefix; `Diagnostics.reason` naming stack overflow / ambiguity / unsolved symbol / messageless throwable) | — | `DiagnosticsTest`: diagnosticsPointAtTheOffendingNode, diagnosticsLeadWithTheUnsolvedSymbol, diagnosticsCallAnAmbiguityAnAmbiguity, diagnosticsLabelAThrowableWithoutAMessage | Pass |
| Corpus diagnostics kept survivable and honest (an unresolvable static field type reported not fatal, one line per unresolvable call, method-reference qualifier and `instanceof` pattern binding not reported, solver name dumps reduced to their kind) | — | `DiagnosticsTest`: anUnresolvableStaticFieldTypeIsReportedNotFatal, anUnresolvableCallIsReportedOnce, aMethodReferenceQualifierIsNotReportedAsAType, anInstanceOfPatternBindingPrintsWithoutADiagnostic, diagnosticsKeepTheKindOfASolverNameDump | Pass |
| Diagnostic paths relative to where the unit was read from (the `--sources` directory, or the `-sources.jar` name for a jar entry; the longest matching root wins) | — | `DiagnosticsTest`: diagnosticsNameAJarEntryRelativeToItsSourcesJar, diagnosticsPreferTheLongestMatchingRoot, diagnosticsPointAtTheOffendingNode, anUnresolvableStaticFieldTypeIsReportedNotFatal | Pass |
| The call family's report owned by the printer, not preanalysis: an ambiguous call this run **can** name reports nothing, a call no name here matches keeps exactly one positioned line (D-DET) | — | `DiagnosticsTest`: anAmbiguousCallThisRunCanNameReportsNothing, anUnnameableCallIsStillReportedOnce | Pass |
| An unresolvable type printing the model's `/* Java */` marker — never javaparser's failure message — with a type parameter whose bound cannot resolve printing unbounded | — | `ClassTest`: canPrintAnUnresolvableTypeInASignature, `GenericsTest`: canPrintAnUnresolvableTypeParameterUnbounded, `InheritanceTest`: canPrintAnUnresolvableSupertraitFromItsSourceText, `DiagnosticsTest`: aFailedTypeLookupReportsItsReasonNotItsOwnText | Pass |
| A record registered when declared — its type printing the module path its item prints from, nested or top level — and an id this run never declares keeping one `/* Java */ <path>` marker with no empty `/**/ | — | `RecordTest`: canPrintARecordUsedInSignatures, canPrintANestedRecordType, `DiagnosticsTest`: aRecordTypeInASignaturePrintsItsRegisteredPath | Pass |
| A record's header components printed as its struct's fields (a class-typed component following D-JDK, an array component a slice, a keyword-named component escaped) | — | `RecordTest`: canPrintRecordComponentsAsFields, canConvertRecordToRust, canPrintARecordsBodyStaticsToRust, `PatternSwitchTest`: canConvertRecordPatternToRust | Pass |
| Snippet extraction with source positions (the `tests` subcommand) | — | `TestParserTest`: followsLocalSnippetsToTheirOwnTextBlocks, inlineSnippetsCarryTextAndPosition | Pass |
| Annotation `@Test` (→ `#[test]`, no `&self`) | — | `AnnotationTest`: testTestAnnotation | Pass |
| `@Deprecated` / `@SafeVarargs` / `@SuppressWarnings` (dropped; varargs → `&[T]`) | 5 | `AnnotationTest`: canConvertMiscAnnotationsToRust | Pass |
| Annotation type declarations (`@interface`) as traits, members as required methods, a `default` dropped | — | `AnnotationTest`: canConvertNestedAnnotationDeclarationToRust, canConvertAnnotationMembersWithDefaultsToRust | Pass |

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

## Historical notes

The former failure timeline and documentation-discrepancy ledger were removed.
They described earlier intermediate test baselines rather than the current
215/222 passing status above. Repository history retains that chronology.

## Remaining suggested gaps

> Ordered by likely value / likelihood of passing:

1. `EnumTest` — enum constants with class bodies (the multiple-interfaces half of the earlier item is now covered).
2. `RecordTest` — record with a compact constructor (`public P { }`): measured, it no longer throws — it prints nothing and reports nothing, having no `JavaPreanalyzer` visitor — so a pin would freeze that gap rather than a behaviour.
