# Java to Rust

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
See [`docs/PLAN.md`](docs/PLAN.md) for the design rationale.

## Tests

Run the JUnit suite with `mvn -q test`. `tests/Coverage.md` maps the tested Java constructs and their current status.

## Open work

See [`docs/NEXT.md`](docs/NEXT.md) for current findings and follow-up work.

## Usage

There's a CLI tool available with embedded help.

## Contributing

Feel free to fork and open a PR!
