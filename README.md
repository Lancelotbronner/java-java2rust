# Java to Rust

This fork was rewritten from scratch.
The forked code serves only as a reminder for features to implement, it isn't called anywhere.

## Features (and Caveats)

> Note: Currently only nightly Rust is targeted, that means unsafe or experimental features can and should be used.

- Java names print as snake_case; keywords escape as raw identifiers
- Classes/records become structs; subclasses compose a `base` field
- Methods take `&mut self` for mutating fields, else `&self`
- Java `static`s become `const`s or module-level `static`s
- Nested types and enum variants flatten to file level
- Module names and imports are rooted at the declaring crate
- JDK types stay as `java::` paths via an assumed crate
- Unresolvable types print the model's unknown-type marker
- Partially parsed files still transpile, with `// FIXME:` lines
- Maven sources jars generate crates and feed the type solver
- Caveat: no overload handling
- Caveat: `>>`/`>>>` not distinguished; no `&mut` parameter analysis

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
