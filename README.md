# Java to Rust

This fork was rewritten from scratch.
The forked code serves only as a reminder for features to implement, it isn't called anywhere.

## Features (and Caveats)

> Note: Currently only nightly Rust is targeted, that means unsafe or experimental features can and should be used.

- Converts Java names to Rust
  - Rust keywords are escaped as Rust raw identifiers (`loop` → `r#loop`)
  - Printed type paths are rooted at their crate: `crate::org::…::Foo` inside the crate that declares the type, `<crate name>::org::…::Foo` from any other crate
  - *currently no overload handling*
- Converts classes, records and their local variants to structs
  - Parameters either take a primitive by value or a Java class by reference
  - Parameters that are mutated are emitted as `mut`
  - Promotes to `const` when possible
  - Methods take `&mut self` if fields are modified (directly or indirectly) and `&self` otherwise; the mutation follows calls made on `this`, `super` or one of the class’s own fields, so callers of a mutating method become `&mut self` too
  - Static methods take no `self`; interfaces/abstract classes become `trait`s, subclasses chain with supertraits and `impl` blocks and compose their superclass as a `base: <superclass>` field (inherited fields are reached through `self.base.`, not flattened into the subclass) — every class with a class superclass composes one, fields or none, whenever it is declared, and a JDK superclass composes the assumed `java` crate's own type (`base: java::lang::RuntimeException`)
  - `throw` becomes `return Err(…)`; a call graph (`RustCalls`) tracks thrown exceptions, though generated error propagation beyond direct throws is still partial
  - *currently no analysis for `&mut` parameter types*
- Converts statements and expressions to Rust
  - Automatic `self.` for field access
  - Java `+` string concatenation stays `+`: the `java` crate is assumed to declare the matching `Add` operators (`format!` was tried and rolled back)
  - Java `instanceof` becomes a call into that crate: `x instanceof T` -> `java::lang::instance_of::<T>(x)`, with a pattern binding (`o instanceof String s`) printed as the type-only test
  - A class literal becomes a call into that crate: `X.class` -> `java::lang::class_of::<T>()` (Rust has no class literal), with the type argument printed as in source syntax (`int.class` -> `class_of::<i32>()`)
  - A JDK type never carries its Java type arguments: `List<String>` prints as `java::util::List` in a declared position and as a bare `List` where the type is printed from source syntax (`let l: List = ArrayList::new();`) — the assumed crate declares no Rust generic parameters; a generic class from the sources being transpiled keeps them (`Box<String>`)
  - `try`/`catch` statements emit a labeled block + `match` with `Err`/`Ok` arms; a `catch` arm binds the payload and filters it in **its guard** with that crate's `instance_of` — `Err(e) if java::lang::instance_of::<T>(e) => { … }`, one call per multi-catch alternative joined by `||` — because Rust cannot filter an arm by type; try-with-resources emits scoped `let`s in a block
  - A call whose arguments several overloads could accept — `pick(null)` against `pick(String)` and `pick(Object)` — takes its error-propagation `?` from the members **this run** registered: every candidate declaring `throws` prints `?`, one that does not prints bare, and only a call no registered name matches falls back to the solver's answer. That keeps a call of an overloaded member printing the same way from launch to launch (two runs of the command below now write byte-identical crates)
  - A constructor’s `this(args)` / `super(args)` delegation becomes a call of the constructed class’s `new` — `A::new(args)` for `this`, `<superclass>::new(args)` for `super` — since Rust has neither name (`super` is a keyword); a `super()` in a class with no `extends` clause constructs `java.lang.Object`, which the model does not represent, so it prints nothing
  - A constructor builds its value as a local and yields it — `fn new(x: i32) -> crate::A { let mut self_ = A { x: 0, }; self_.x = x; self_ }` — because Rust has no `self` before the value exists: every field gets an entry in that struct literal (its Java initializer, or Java's zero value `false` / `0` / `null` when the initializer cannot print), since a Rust struct field cannot carry a default (`error[E0658]: default values on fields are experimental`); a `super(args)` call fills the composed `base:` entry instead of its own statement, a `this(args)` call becomes the whole binding, and a bare `return;` yields `self_`. A class with no constructor prints no literal, so its field initializers land nowhere
  - `super.<member>` reads through that composed field: `super.m()` -> `self.base.m()`, `super.x` -> `self.base.x` (`RustVisitor.visit(SuperExpr)`), because Rust has no `super` value; the path form `<Super>::m(self)` would select the subclass’s own block in the `impl <Super> for <Sub>` chain and recurse, while the field form selects the superclass’s implementation as Java does. The optional type name of `<Type>.super.<member>` is dropped
  - An array creation prints an expression’s value: `int[] b = {1, 2}` and `new int[]{1, 2}` -> `let b: [i32; _] = [1, 2];` (`[T; _]` is Rust’s inferrable array length; no size is taken from the initializer), `new int[2][3]` -> `[[0; 3]; 2]` (Java’s default element value, one bracket pair per level); the `: <ty> = ` head is the declaring site’s, so a field declares bare (`f: &[i32],`) with its value moved into the constructor's struct literal; an array **value** prints with a `&` where the model declares a slice — `self.m(&[1, 2]);`, `return &[1, 2];`, `static F: &[i32] = &[3];`, one `&` per level of a nested initializer (`&[&[1, 2], &[3, 4]]`) — while a local declaration and a `for` iterable print it bare
  - Mutated locals are emitted as `let mut`
  - An initializer block (`static { … }` / `{ … }`) prints its body transpiled and then **commented out** (`// init { … }`, the reason on the block's own line) and stderr says so: Rust has no initializer block, so those statements could never run there — a static block's writes belong in the declaring field's `const`/`static` initializer, an instance block's in the constructor's struct literal
  - *currently no distinction between `>>` and `>>>`*
- JDK types are left alone: a `java` crate that mirrors the JDK is assumed, so `List` prints as `java::util::List` rather than becoming `Vec`
- A type the symbol solver cannot resolve prints as the model's marker for an unknown type — `f: /* Java */ Foo,`, `trait A: /* Java */ Foo {}` — and never as javaparser's own failure message: that text is a sentence, and in type position it reads as the member's declared type (`f: /* Unsolved symbol : Foo */ Foo,`); stderr carries the reason on the positioned line. A type parameter whose bound cannot be resolved prints unbounded (`class A<T extends Foo>` -> `struct A<T>;`)
- A record is a type like any other, so declaring one registers it and every use of its type prints the module path the record's own item sits in: `snippet: crate::java2rust::rust_self::RustSelf,`. Only a type this run never declares — a package it does not compile, a jar without sources — keeps the unknown-type marker (`cmd: &/* Java */ picocli::CommandLine::Command,`). An annotation type declaration is a declared type: `@interface Command { String value(); }` prints as a trait whose required methods are its members (`trait Command { fn value(&self) -> java::lang::String; }`), and a member's `default` value is dropped and reported, because a Rust trait has no default a method can carry.
- A record's body members print like a class's: `impl P` with its methods (snake_cased, `isBig` -> `is_big`), its `static final` compile-time constant as a `const` inside the block and any other static as a module-level `static` after the item. The header components are the record's fields: `record Point(int x, String label)` prints `pub struct Point { x: i32, label: java::lang::String, }` — a class-typed component prints its crate-rooted path, an array component a slice, a keyword-named component escapes (`String in` -> `r#in`) — so a body reading a component finds a field. A record's interfaces print the impl-for blocks a class's get, in declaration order and named the same way: `record Q(int a) implements Small, Big` gives `impl Small for Q {}` and `impl crate::Big for Q {}`, an unregistered JDK interface its path (`impl java::lang::Runnable for R {}`). 
- A file javaparser cannot fully parse is not fatal: its problems print on stderr (`src/a/A.java: parse problem: (line 3,col 1) Record Declarations must have zero non-static fields.`) and in the program as `// FIXME:` lines, and the file still transpiles with symbol resolution working — javaparser only attaches the solver to a successfully parsed unit, so a partly parsed one gets it back.
- Package and source-file names become Rust module names: sanitized (`package-info.java` -> `package_info`) and escaped where they collide with a Rust keyword (`type` -> `r#type`), while the file on disk keeps the bare name
- `import` lines are rooted at the module this run printed, package normalized the same way: `import a.barBaz.C;` -> `use crate::a::bar_baz::C;`. An import naming a package no crate in the run contains stays a comment (`// use javassist::CtClass;  // no such package in this run`) and stderr says which package is missing — a `--maven` crate is generated only from a `-sources.jar`, a plain jar just feeds the type solver
- Java statics become Rust `const`s when their initializer is a compile-time constant; the rest become module-level `static`s, since Rust has no `static` inside `impl`
- A static member is reached where it was declared: a `const` through its item path (`crate::A::BITS`), a module-level static through the bare module path (`crate::count`), and never as `self.`; a static method call never makes its caller `&mut self`
- A nested type and an enum variant are reached where they are printed, not through the Java nesting: member classes and nested enums flatten to file level, so `Outer.Deep.Deeper.N` reads as `crate::N` and `Column.Overflow.WRAP` as `Overflow::Wrap` — the variant spelling this run declares — while a static field keeps its D-CONST path and its Java spelling (`crate::p::INDEX_NOT_FOUND`)
- Support for specifying maven dependencies in order to improve analysis

## Architecture in brief

`JavaTranspiler` drives `preanalyze()` → `analyze()` → `generate()` over one
`RustJar` per crate. Computed Rust information is stored directly on the
JavaParser AST nodes via `DataKey` storage (`RustData`), not a parallel IR
tree; `NameRegistry` (type id → name/item, method signature → `FunctionInfo`)
and `TypeMapper` (Java type → printed Rust name) are the shared registries,
and diagnostics go through a small `Diagnostics` collector — one line per message (deduplicated, cut at `MESSAGE_LIMIT`).
See `PLAN.md` for the design rationale.

## Progress

You can see the current state of things in the `generated` folder which is the transpiled project itself.
I generate it with the following command:

```sh
java2rust transpile generated --sources . --maven com.github.javaparser:javaparser-core:3.28.2 --maven org.apache.commons:commons-lang3:3.20.0 --maven com.github.javaparser:javaparser-symbol-solver-core:3.28.2 --maven info.picocli:picocli:4.7.7
```
(or `mvn -q compile exec:java`, which runs the same command via `exec-maven-plugin`)

## Test status

The suite is 33 JUnit test classes (222 tests): `Java2Rust.assertConversion(java, rust)` assertions per
language construct, plus `TestParserTest` (the `tests` subcommand's snippet extraction) and
`DiagnosticsTest` (the `stderr.log` written beside the generated crates, and its one-line-per-message,
node-positioned form whose path is relative to the sources directory or `-sources.jar` it was read from).
As of 2026-11-05 (`mvn test`): **222 run, 222 pass, 0 fail, 0 errors** — the recorded baseline failure
set is empty, so a new failure is a regression on sight. The 23 pins that carried it were written before D-JDK
(`185b885`) replaced the JDK aliases with crate paths and before keyword escaping became a raw identifier;
they are now pinned to the model's output (`java::lang::String`, `&java::lang::Object`, `java::util::…`,
`r#loop`/`r#in`, `&mut self` for a mutating closure). A JDK type never carries its Java type arguments — the type arguments of a *resolved* type are off
(`List<String>` prints as `java::util::List`) and so is the list written from source syntax (`let l: List =
ArrayList::new();`), because the assumed crate declares no Rust generic parameters; the genericity of JDK
types themselves is the generics gap `tests/Coverage.md` tracks.
`tests/Coverage.md` is the canonical, kept-current map of which constructs pass/fail; the
`tests` subcommand reports each snippet's position in its test file, which is what makes a
stale expectation rewritable in place.

## Roadmap

- Tools to re-pin a stale expectation in place (cli.TestParser already records each snippet's `[start, end)` offsets)
- More tests for what is supposed to work right now, ensure they all pass
- Generate a `Cargo.toml` workspace containing all generated crates
- Ensure all printed types use the full path
- Generate a `rustc.log` which documents the build errors
- Complete transpilation from Java to idiomatic Rust.

## Usage

There's a CLI tool available with embedded help.

## Contributing

Feel free to fork and open a PR!
