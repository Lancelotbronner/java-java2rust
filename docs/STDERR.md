# STDERR — where the transpiler's diagnostics come from

The pipeline never aborts on an unresolvable construct: each printing site catches and reports through
`Diagnostics` (`src/java2rust/Diagnostics.java`). Messages go to stderr as they are raised, and
`JavaTranspiler.generate` stages the collected set to `stderr.log` beside the generated crates through `Bundle`.
This file maps the diagnostic families and open findings.

## Measuring it

Run the corpus the `pom.xml` `exec` configuration runs, keeping the log out of the repo:

```bash
mvn -q compile dependency:build-classpath -Dmdep.outputFile=/tmp/cp.txt
java -cp "target/classes:$(cat /tmp/cp.txt)" cli.Main transpile /tmp/j2r_out \
	--sources . --maven com.github.javaparser:javaparser-core:3.28.2 \
	--maven org.apache.commons:commons-lang3:3.20.0 \
	--maven com.github.javaparser:javaparser-symbol-solver-core:3.28.2 \
	--maven info.picocli:picocli:4.7.7
wc -l /tmp/j2r_out/stderr.log
```

This measures the transpiler plus the four Maven source crates in the command above. The tracked `generated/stderr.log`
is produced through `exec:java`, which can differ slightly from the direct CLI route; compare outputs from the same route.

## Diagnostic families

| Family | Meaning and handling |
|---|---|
| Unresolved calls and overloads | Calls the solver cannot resolve, ambiguous overloads, or unsupported AST shapes are reported at the call site. Calls matching members registered in the current run are decided against those candidates. |
| Unresolved types and names | A failed type lookup reports its cause and keeps the model's `/* Java */` marker. Names that appear in a type position but are likely variables print their source spelling and remain an open resolution edge. |
| Recursive resolution | Stack overflows during expression or field resolution are reported rather than aborting the run; output around the failed expression may be incomplete. |
| Missing packages | Imports whose packages are absent from this run remain comments and produce a diagnostic. Solver-only jars can resolve types without contributing generated packages. |
| Parse problems | A partially parsed unit reports each parser problem and emits a `// FIXME:` line while continuing transpilation. |
| Initializer blocks | Java initializer bodies are transpiled and commented out because Rust has no equivalent; each block is reported. |
| Annotation defaults | Annotation members render as required trait methods; a Java default value is dropped and reported because Rust traits have no default implementation. |
| Static field types | A failed static field type lookup is reported and falls back to the type written in the AST, avoiding an abort during type resolution. |

## Open investigations

### Type names in type positions

Some unresolved names in type positions are likely variables rather than types. The printer reports the name and
source location, then keeps the source spelling as a readable fallback. A targeted reproducer is needed to determine
whether the AST context or the solver lookup is responsible.

### Recursive expression resolution

Resolution can recurse through names, field accesses, and calls until the stack is exhausted. The visitor reports the
failure and continues, but the expression being printed can be incomplete; the root cause remains open.

### Initializer in an anonymous class

An initializer nested in an anonymous class can fail when its enclosing item is treated as a body declaration. A
minimal anonymous class with an instance initializer does not reproduce the observed shape, so a focused reproducer
is still needed.

### Missing dependency sources

Solver-only jars can provide symbols without generated source crates. Some types referenced by solver dependencies,
including javassist and Guava APIs, may therefore remain unresolved until their source jars are included.

### Cross-crate sensitivity and diagnostic noise band

`java2rust` transpiles itself alongside the corpus and shares one `CombinedTypeSolver` and `TranspilerTypeSolver`
across crates. Changes under `src/` can shift call resolution and diagnostic deduplication; an inert comment can
move `stderr.log` by about 11 lines. Compare generated-log changes by diagnostic family, and treat a new
family or movement well outside that noise band as a regression. Identical runs of the same tree are deterministic.
