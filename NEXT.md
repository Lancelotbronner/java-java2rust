# Next Tasks

## Bug: Some static functions are no longer called with `::` 

See `generated/commons_lang3/src/org/apache/commons/lang3/builder/diff_builder.rs`:

```diff
-	return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils.to_object(rhs), [Byte; _].class) };
+	return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils.to_object(lhs), || ArrayUtils.to_object(rhs), [Byte; _].class) };
```

The correct answer is `ArrayUtils::to_object` in **both** expressions, so it was already half-broken before.

Across the corpus: 546 live lines in 97 files call a static method through `.` (1,161 occurrences), e.g. `generated/java_java2rust/src/java2rust/java_transpiler.rs:105` (`FilenameUtils.remove_extension(&input.getName())`) and `generated/java_java2rust/src/java2rust/java2_rust.rs:43` (`ArrayUtils.to_object(&java.toCharArray())`). Suspected site: `RustVisitor.printScope` (line 345) versus `printTypeScope` (line 356); the call sites that choose between them are 825, 827 and 998. stderr.log: not reported as such — these calls resolve, they just print wrong.

## Bug: Some impl methods print `null` values

See the diff from `generated/commons_lang3/src/org/apache/commons/lang3/builder/diff.rs` where these `null` obviously come from the transpiler.

```diff
-	fn apply(&self, function: null)nullnull
+	fn apply(&self, function: null)null { function.apply(&self.get_key(), &self.get_value()) }
```

It again seems like it was broken before-hand.

Quantified: 4,922 parameters print `: null` and 10,398 `)null` occurrences — the parameter **and** the return type are missing, and the return type's text is swallowed into the body (`name_expr.rs:72` (`fn set_token_range(&mut self, token_range: null)null {`), `immutable_pair.rs:40` (`fn apply(&self, function: null)null { … }`)). Suspected chain: `TypeMapper.describe` (line 17) → `RustParam.analyze`/`toString` (24-26, 40) → `MethodInfo.toString` (line 150). stderr.log: yes, 7 lines read `Cannot analyze this constructor: 'CtClass' …`, and the same unknown type also prints as `-> /* Unsolved symbol : CtClass */ CtClass {` (`jar_type_solver.rs:266`).

## Bug: Some expressions lose their qualifiers

Here are some diffs introduced in the last few patches, they've reverted to incorrect (and invalid Rust) expressions.

Quantified: 99 live sites. `generated/commons_lang3/src/org/apache/commons/lang3/array_utils.rs:5608` (`.reverse(array, 0, array.length);`) starts a **statement**, right after `if array != null {` — so the lost receiver was `this`, not a method chain. Suspected site: `RustVisitor.printScope` (line 345) prints nothing when `getScope()` is empty. stderr.log: not reported.

```diff
-	return if array == null { crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, element) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::insert(0, array, element)? };
+	return if array == null { crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, element) } else { .insert(0, array, element) };
```

```diff
-	return !crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array);
+	return !.is_empty(array);
```

## Bug: `++`/`--` inside an expression becomes a statement-style assignment

`RustVisitor.visit(UnaryExpr)` rewrites a prefix/postfix increment as `x += 1` even when the
expression's **value** is used. 181 live lines in 34 files, each tagged for review.

- `generated/commons_lang3/src/org/apache/commons/lang3/object_utils.rs:129`: `while length -= 1/* check: UnaryExpr */ > 0 {` — assigns first, so the loop bound is off by one and the comparison binds to the wrong operand.
- `generated/commons_lang3/src/org/apache/commons/lang3/char_sequence_utils.rs:278`: `let c1: char = cs.charAt(index1 += 1 /* check: UnaryExpr */);` — Java read `charAt(index1)` and only then incremented.

Suspected site: `src/java2rust/RustVisitor.java` lines 1523-1535 (`visit(UnaryExpr)`), which prints `%s += 1` with no
way to recover the original value. stderr.log: no line names these files — the tag is the only signal.

## Bug: The crate root is spliced into the middle of a path

`Name::crate::…` — 111 live lines in 32 files. Invalid Rust, and it buries the real module path behind a value path.

- `generated/java_java2rust/src/java2rust/rust_visitor.rs:904`: `if Strings::crate::org::apache::commons::lang3::strings::Strings::CS.ends_with_any(value, search_strings) {`
- `generated/java_java2rust/src/java2rust/rust_item.rs:75`: `self.visibility == RustVisibility::crate::java2rust::rust_visibility::RustVisibility::PUB`

Suspected site: `RustVisitor.printTypeScope` (line 356), which prints `RustItem.absolutePath` / `RustPackage.absolute`
after a scope that already ends in the type's own name. stderr.log: not reported.

## Bug: Java `instanceof` is printed verbatim

1,998 live lines (2,204 occurrences) in 320 files — invalid Rust that no diagnostic mentions.

- `generated/java_java2rust/src/java2rust/diagnostics.rs:97`: `if e instanceof StackOverflowError {`
- `generated/commons_lang3/src/org/apache/commons/lang3/object_utils.rs:121`: `if obj instanceof Cloneable {`
- `generated/picocli/src/picocli/command_line.rs:1526`: `if (parsed.get_command() as Object) instanceof IHelpCommandInitializable2 {`

Suspected site: `RustVisitor.visit(InstanceOfExpr)` (line 738) — it renders the operator name instead of a real Rust
test. stderr.log: not reported.

## Bug: Java `X.class` is printed verbatim

1,585 live lines (1,736 occurrences) in 346 files — `.class` is not Rust, and it is usually an argument that should
become a `Class` value.

- `generated/commons_lang3/src/org/apache/commons/lang3/array_utils.rs:8251`: `return crate::org::apache::commons::lang3::array_utils::ArrayUtils::map(array, String.class, |e| Objects::toString(e, value_for_null_elements))?;`
- `generated/javaparser_symbol_solver_core/src/com/github/javaparser/symbolsolver/javaparsermodel/java_parser_facade.rs:154`: `let cu: Optional<CompilationUnit> = node.find_ancestor(CompilationUnit.class);`

Suspected site: `RustVisitor.visit(ClassExpr)` (line 273). `STDERR.md` already lists `X.class` as an open item.
stderr.log: not reported.

## Bug: Unqualified JDK type names still carry Java type arguments

3,165 occurrences of `let x: SomeType<…>` in 295 files: D-JDK printed the name as a `java`-crate path but kept the
`<…>` list, which Rust reads as a comparison.

- `generated/java_java2rust/src/java2rust/type_info.rs:60`: `let list: List<MethodInfo> = ArrayList::new();`
- `generated/java_java2rust/src/java2rust/rust_package.rs:239`: `let existing: Optional<RustPackage> = self.subpackages.stream()…`

Suspected site: `RustVisitor.visit(ClassOrInterfaceType)` (~line 283) and `printTypeArgs` (line 328) — the args are
printed for a JDK name that has no Rust generic parameters. stderr.log: not reported.

## Bug: `catch (E e) {` printed as a match arm

481 live lines in 135 files. `Err(e ` SomeError) => {` is neither valid Rust nor what the surrounding `match` would
mean.

- `generated/commons_lang3/src/org/apache/commons/lang3/object_utils.rs:141`: `Err(e ` ReflectiveOperationException) => {`
- `generated/java_java2rust/src/java2rust/type_info.rs:213`: `Err(e ` Throwable) => {`

Suspected site: `RustVisitor.visit(TryStmt)` (lines 1404-1425 — line 1411 prints the literal `Err(%s ` ) and
`visit(CatchClause)` (line 256). stderr.log: not reported.

## Bug: `this(…)` / `super(…)` printed as a statement

881 live statement lines in 418 files. Constructors should print a **struct literal** rather than use `self`, so
these two forms disappear with that work.

- `generated/java_java2rust/src/java2rust/rust_unit.rs:23`: `this(jar, path, pkg, &parser.parse(path)?);`
- `generated/java_java2rust/src/java2rust/rust_package.rs:325`: `super(name, module, visibility, null, null, null);`

Suspected site: `RustVisitor.visit(ExplicitConstructorInvocationStmt)` (line 486). stderr.log: yes — 7 lines read
`Cannot analyze this constructor: 'CtClass' …`.

## Bug: `use` rooted at a crate that `generated` does not contain

47 `use javassist::` lines (18 files), 3 `use javax::xml::stream::`, 24 `use commons_lang3::org::jspecify::annotations::…` —
those jars were registered for **solving** only, so no crate was generated, yet the import is still emitted.

- `generated/javaparser_symbol_solver_core/src/com/github/javaparser/symbolsolver/utils/javassist_module_helper.rs:5`: `use javassist::CtClass;`
- `generated/javaparser_core/src/com/github/javaparser/printer/xml_printer.rs:12`: `use javax::xml::stream::XMLOutputFactory;`
- `generated/java_java2rust/src/java2rust/rust_package.rs:10`: `use commons_lang3::org::jspecify::annotations::NonNull;`

Suspected site: `src/java2rust/RustImport.java` (path built at line 22, printed as `use %s;` at line 35) — nothing
checks that the crate exists. stderr.log: partly — `GuavaCache.java:47:5: 'com.google.common.cache.Cache' is unknown
to the symbol solver`.

## Bug: An array creation in expression position prints a declaration fragment

47 lines in 11 files: `visit(ArrayCreationExpr)` always prints `: <ty> = <fill>`, which is only legal in a `let`
statement.

- `generated/commons_lang3/src/org/apache/commons/lang3/string_utils.rs:5075`: `return String::new(&ArrayFill::fill(: [Option<char>; count] = [None; count], repeat));`
- `generated/javaparser_symbol_solver_core/src/com/github/javaparser/symbolsolver/cache/default_cache_stats.rs:184`: `return Arrays::hashCode(: [i64; ] = [0; ]);`

Suspected site: `RustVisitor.visit(ArrayCreationExpr)` (lines 67-80). stderr.log: not reported.

## Bug: Static initializer blocks print as live raw Java

19 `init {` blocks in 15 files, and their bodies are untranspiled Java (19 live `new X()` inside them).

- `generated/commons_lang3/src/org/apache/commons/lang3/class_utils.rs:35`: `init {` with line 36 `NAME_PRIMITIVE_MAP.put(Boolean.TYPE.getName(), Boolean.TYPE);`
- `generated/commons_lang3/src/org/apache/commons/lang3/arch_utils.rs:15`: `ARCH_TO_PROCESSOR = new HashMap<>();`

Suspected site: `src/java2rust/InitInfo.java` line 23 (`return "init %s".formatted(java.getBody())`) — the body goes
through the Java `toString`. `STDERR.md` already lists "Initializer blocks still print as invalid Rust".
stderr.log: no line names `ClassUtils.java`.

## Bug: A solver failure message pasted into type position

19 files print `-> /* Unsolved symbol : X */ X {`, so the fallback comment lands inside a signature.

- `generated/javaparser_symbol_solver_core/src/com/github/javaparser/symbolsolver/resolution/typesolvers/jar_type_solver.rs:266`: `fn get_class_from_pool(&self, class_name: &java::lang::String) -> /* Unsolved symbol : CtClass */ CtClass {`

Suspected site: `src/java2rust/TypeMapper.java` line 28 (`return "/* %s */ %s"`). stderr.log: yes (line 312,
`GuavaCache.java:47:5 …`).

## Bug: `/* Java */ <path> /**/` placeholders inside live signatures

32 files wrap an unresolvable type in a comment pair, which makes the member unreadable rather than merely unknown.

- `generated/java_java2rust/src/java2rust/java_transpiler.rs:25`: `type_mapper: /* Java */ java2rust::TypeMapper /**/,`
- `generated/java_java2rust/src/java2rust/rust_params.rs:10`: `r#self: /* Java */ java2rust::RustSelf /**/,`

Suspected site: `src/java2rust/TypeMapper.java` (lines 30, 124) and `RustRender.java` (line 230). stderr.log: yes
(line 1346, `Unknown identifier (not related to type solving) 'java2rust.TypeMapper'`).
