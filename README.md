# Java to Rust

This fork was rewritten from scratch.
The forked code serves only as a reminder for features to implement, it isn't called anywhere.

## Features (and Caveats)

> Note: Currently only nightly Rust is targeted, that means unsafe or experimental features can and should be used.

- Converts Java names to Rust
  - Rust keywords are escaped with a trailing underscore (`loop` → `loop_`)
  - *currently no overload handling*
- Converts classes, records and their local variants to structs
  - Parameters either take a primitive by value or a Java class by reference
  - Parameters that are mutated are emitted as `mut`
  - Promotes to `const` when possible
  - Methods take `&mut self` if fields are modified (directly or indirectly) and `&self` otherwise
  - Static methods take no `self`; interfaces/abstract classes become `trait`s, subclasses chain with supertraits and `impl` blocks
  - `throw` becomes `return Err(…)`; a call graph (`RustCalls`) tracks thrown exceptions, though generated error propagation beyond direct throws is still partial
  - *currently no analysis for `&mut` parameter types*
- Converts statements and expressions to Rust
  - Automatic `self.` for field access
  - `try`/`catch` statements emit a labeled block + `match` with typed `Err`/`Ok` arms; try-with-resources emits scoped `let`s in a block
  - Mutated locals are emitted as `let mut`
  - *currently no distinction between `>>` and `>>>`*
- Support for specifying maven dependencies in order to improve analysis

## Architecture in brief

`JavaTranspiler` drives `preanalyze()` → `analyze()` → `generate()` over one
`RustJar` per crate. Computed Rust information is stored directly on the
JavaParser AST nodes via `DataKey` storage (`RustData`), not a parallel IR
tree; `NameRegistry` (type id → name/item, method signature → `FunctionInfo`)
and `TypeMapper` (Java type → printed Rust name) are the shared registries,
and diagnostics go through a small deduplicating `Diagnostics` collector.
See `PLAN.md` for the design rationale.

## Progress

You can see the current state of things in the `generated` folder which is the transpiled project itself.
I generate it with the following command:

```sh
java2rust transpile generated --sources . --maven com.github.javaparser:javaparser-core:3.28.2 --maven org.apache.commons:commons-lang3:3.20.0
```
(or `mvn -q compile exec:java`, which runs the same command via `exec-maven-plugin`)

## Test status

The suite is 29 JUnit test classes (124 tests), all `Java2Rust.assertConversion(java, rust)` assertions.
As of 2026-10-25 (`mvn test`): **124 run, 124 pass, 0 fail, 0 errors**. The 2026-10 orchestration
run implemented the whole remaining plan (T4–T12); its decisions and re-pins are documented in
`ORCHESTRATION_NOTES.md` and `.qwen/handoffs/`. `tests/Coverage.md` is the canonical,
kept-current map of which constructs pass/fail.

## Roadmap

- Tools for generating snippets from the CLI to help with unit tests
- Tools to validate Rust output from the CLI to help with unit tests
- More tests for what is supposed to work right now, ensure they all pass
- Assign `RustPackage` to their `RustJar`, allowing imports to track the crate
- Generate a `Cargo.toml` workspace containing all generated crates
- Ensure all printed types use the full path
- Generate a `stderr.log` alongside the generated files for any occuring errors
- Generate a `rustc.log` which documents the build errors
- Complete transpilation from Java to idiomatic Rust.

## Usage

There's a CLI tool available with embedded help.

## Contributing

Feel free to fork and open a PR!
