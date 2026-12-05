# Unstable features worth considering

A survey of the unstable Rust features (from the `unstable-book` list: compiler
variables, compiler flags, language features, library features) that might help
this project: a Java → Rust nightly transpiler that emits nightly Rust into
`generated/`. The project already adopts exactly one feature — `default_field_values` — and
the plan is broader adoption, so this doc is a map of the territory with honest
verdicts, not a promise that each entry fixes anything.

Sources: every feature below is cross-checked against the local unstable book at
`/Users/lancelot/Developer/Languages/Rust/rust/src/doc/unstable-book` (see each entry for
the page that was read). Features with no local page are marked **unverified** and are
listed only as candidates to confirm before adopting — the local book is a subset of the
full list (78 language-feature pages, 30 library-feature pages, 82 compiler-flag pages),
not the complete upstream list.

The judgement here is anchored on three questions:

1. Would it produce cleaner generated Rust?
2. Would it let the transpiler translate Java syntax or semantics it cannot express today?
3. Would it help implement Java/JDK features that have no stable equivalent?

## Already adopted

### `default_field_values` (language feature) — ADOPTED

Allows giving struct fields a const default in the definition, so constructors may omit
those fields and write `Type { .. }`; the book example is exactly the pattern
`ConstructorInfo` uses for fields with Java initializers (`docs/PLAN.md`, D3).
Verification: `language-features/default-field-values.md`.

Adoption mechanism — conditional per-crate emission, already implemented:
`RustPackage.usesDefaultFieldValues()` walks the item tree (fields and subpackages) and
`RustPackage.generate()` prepends `#![feature(default_field_values)]` to the crate root
when any field has a default. Generated crates currently carry
`#![feature(default_field_values)]` at their root. Any future feature should reuse this
per-crate, per-feature gate shape rather than a hard-coded header line.

## Language features — strong candidates

### `deref_patterns` (language feature)

Per the book: permits pattern matching on smart pointers through their `Deref` target
(implicitly, or explicitly with `deref!(_)`), so `if let [Some(x)] = &mut v` works through
`Box<Option<_>>`-style chains instead of unwrapping with temporaries.
Verification: `language-features/deref-patterns.md`. Supersedes `box_patterns`.

Fit: generated Rust matches on collections and `Option` fields, and any slice-of-`Option`
or `Option<Box<…>>`-style value would match through the indirection instead of printing
as nested `if let`s. Plausible win in the deepest-nested-value cases.

Ties: none of the known gaps in `docs/NEXT.md` are literally this feature, but the
"bare, unresolvable values" and array/slice edges (`[None; buffer_size]`, `&[T]` fields)
all reduce to matching and printing nested structures — the exact shape this feature
flattens. Worth a probe before adopting.

### `try_blocks` (language feature)

Per the book: adds `try { … }` blocks — a scope in which `?` is valid and the block
evaluates to a `Result` (`let result = try { … ? … }; assert_eq!(result, Ok(6));`).
Verification: `language-features/try-blocks.md`.

Fit: speculative. Java `try`/`catch` is currently rendered as a guarded `match` arm
(see `docs/PLAN.md` and `AGENTS.md`); a "try block evaluates to `Result`" lowering could
let the transpiler print more literal control flow. Whether that is *cleaner* than the
current guarded-match print is an open question — needs a code probe against the real
`try-with-resources` lowering.

### `trait_alias` (language feature)

Per the book: `trait Foo = Trait + AutoTrait;` — a name for a trait bound, usable
wherever bounds and trait objects are used.
Verification: `language-features/trait-alias.md`.

Fit: Java interfaces compose (`extends`) and the transpiler maps them to Rust traits.
An alias could name a whole composed bound once, used for the subclass trait, the
parameter bound, and the object type — as opposed to re-writing the full `+` chain at
every site. Low-risk cosmetic cleanup of the generated `use`/bound lines.

### `type_alias_impl_trait` (language feature)

Per the book: `type Alias = impl Trait;` — an opaque type alias whose concrete type is
fixed inside one function (or struct field) via `#[define_opaque(Alias)]`.
Verification: `language-features/type-alias-impl-trait.md`. Markers: this is `impl Trait`
in an alias, distinct from `impl_trait_in_assoc_type`.

Fit: hides the concrete type of generated locals/fields — e.g. a Java collection-like
value whose concrete Rust type would otherwise leak into the printed signature. Useful
for the assumed `java` crate boundary where the transpiler does not want to print
`Vec<…>`-shaped concrete types for abstract JDK types. Moderate; measure first.

### `arbitrary_self_types` (language feature)

Per the book: `self` may implement `core::ops::Receiver<Target = T>`, not just `T` or
`&T`/`&mut T`, so methods can hang off smart-pointer receivers. A blanket impl covers
`T: Deref`.
Verification: `language-features/arbitrary-self-types.md`. Related and also read:
`language-features/arbitrary-self-types-pointers.md` — the book extends this to methods
receiving `self` by raw pointer (`self: *const Self`), and marks it **not advised**; the
recommended pattern there is to wrap the pointer in a newtype implementing
`core::ops::Receiver`, which needs only `arbitrary_self_types`. Neither is the default
shape the transpiler emits, so both stay as candidates, not adoptions.

Fit: the transpiler already picks `&self` vs `&mut self` (D-MUT). With a receiver type
you could express e.g. an owning/borrowed receiver without printing it in the
signature — marginal today, but potentially reusable when subclass field ownership
gets more explicit (e.g. `base` fields).

## Language features — marginal or speculative

### `postfix_match` (language feature)

Per the book: `value.match { … }` postfix-match form. Small cosmetic win for generated
`match` expressions; keep in mind the codebase currently prints `match`
statements/expressions in a consistent shape — adopt only if it measurably improves the
print. Verification: `language-features/postfix-match.md`.

### `import_trait_associated_functions` (language feature)

Per the book: `use std::ops::Add::add;` — importing trait associated functions
directly. Fit: `use` lines are already rooted and validated via `RustPath`; a bare
associated-function import could simplify generated `use`s for traits Java classes
implement. Low; the current `use …::T::m` printing is already correct.
Verification: `language-features/import-trait-associated-functions.md`.

### `half_open_range_patterns_in_slices` (language feature)

Per the book: range patterns in slice literals, e.g. `let [a @ 3.., b @ ..3, ..] = xs`.
The transpiler does print slices/arrays, and nested-array printing is already a known
edge (`new int[2][3]`, see `docs/NEXT.md`) — but this is a slice-*pattern* sugar, not a
fix for the repeat-syntax problem. Low; note for completeness.
Verification: `language-features/half-open-range-patterns-in-slices.md`.

### `generic_const_exprs` / `gca_const_items` / `gca_min_const_items` (language features)

Per the book: non-trivial const expressions in signatures (`Foo<const N: usize>` with
`[(); N + 1]:` and `x: [usize; N + 1]`). `gca_const_items` is an interim successor based
on `gca_min_const_items`, both marked incomplete. The tracking note in the book says
`gca_const_items` requires `-Znext-solver` to compile.
Verification: `language-features/generic-const-exprs.md`, `language-features/gca-const-items.md`.

Fit: const-expression array sizes. **Important**: the known gap in `docs/NEXT.md` —
"Runtime array sizes (`[None; buffer_size]`) fail rustc (E0435)" — is **not** fixable by
this family; runtime sizes require `Vec`/slices, not const generics. These features help
only where the array length is a genuine const expression in the signature (e.g.
default dimensions derived from a constant) — marginal today, since generated code keeps
array sizes literal or `..`-filled.

### `adt_const_params` (language feature)

Per the book: const parameters of complex types (structs/enums), e.g. `const F: Foo` /
`const B: Bar`. Java has no equivalent concept in source. Low; note for completeness.
Verification: `language-features/adt-const-params.md`.

### `type_changing_struct_update` (language feature)

Per the book: functional-update literals that change the struct's type parameters
(`let updated: Foo<f64, i32> = Foo { field1: 3.14, ..base }`). The transpiler's struct
literals are the same type with defaults omitted (`..` for defaulted fields), which
`default_field_values` already covers; no type-changing update is printed today. Low.
Verification: `language-features/type-changing-struct-update.md`.

### `more_qualified_paths` (language feature)

Per the book: qualified paths inside patterns (`let <Foo as A>::Assoc { br } = …`).
Edge case; not printed by the transpiler today. Low.
Verification: `language-features/more-qualified-paths.md`.

### `yeet_expr` (language feature)

Per the book: `do yeet` expressions, used to early-exit from a function or `try` block
(`do yeet 4` in a `Result`-returning function yields `Err(4)`; `do yeet;` in an
`Option` function yields `None`). Highly experimental, placeholder syntax.
Verification: `language-features/yeet-expr.md`.

Fit: marginal — Java early-exits print as `return`/`unimplemented!()` or panics today;
`do yeet` could print a cleaner early-exit once the placeholder syntax stabilizes, but
adopting it now would bake in a moving target. Note for the next adoption milestone.

### `new_range` (language feature)

Per the book: switches `a..`, `a..b`, `a..=b` to resolve the new range types. Low —
the transpiler prints `lo..hi` loops and constants; adopting this changes range
semantics and could silently alter generated loops. Not recommended.
Verification: `language-features/new-range.md`.

### `marker_trait_attr` (language feature)

Per the book: opt-in overlapping implementations for marker traits. Java annotations on
classes map to doc comments and no marker-trait machinery is needed. Not useful.
Verification: `language-features/marker-trait-attr.md`.

### `ref_pat_eat_one_layer_2024` (and `-structural`) (language features)

Per the book: experimental edition-dependent `&`:” patterns, explicitly marked
"incomplete and not yet intended for general use" (the `-structural` variant is an
alternative design). Not recommended for generated nightly code; the `_structural` name
itself signals instability. Verification: `language-features/ref-pat-eat-one-layer-2024.md`.

### `loop_match` (language feature)

Per the book: `#[loop_match]` / `#[const_continue]` attributes that improve codegen for
the classic `loop { state = match state { … } }` state-machine shape. A codegen
hint, not a source feature — irrelevant to code the transpiler emits. Not useful.
Verification: `language-features/loop-match.md`.

### `unboxed_closures` (language feature)

Per the book: the `"rust-call"` ABI for implementing the `Fn*` traits — not "closures
that don't box". The transpiler does not implement `Fn*` manually. Not useful.
Verification: `language-features/unboxed-closures.md`.

### `doc_cfg`, `doc_masked`, `doc_notable_trait`, `frontmatter` (language features)

Verified against the local book:

- `doc_cfg` — rustdoc `#[doc(cfg)]` for "Available on (platform) only" gating.
- `doc_masked` — the `#[doc(masked)]` attribute on `extern crate` so traits from
  masked crates are hidden from the trait-implementation lists. The generated crates do
  carry `use java::…` — masking the assumed `java` crate from rustdoc lists is the one
  real fit here.
- `doc_notable_trait` — `#[doc(notable_trait)]` so a trait appears in the "Notable
  traits" dialog for functions returning types implementing it.
- `frontmatter` — read: an extra metadata block at the top of a file for external
  tools (e.g. `cargo-script` dependency headers); not something generated crates emit.

All four are rustdoc-doc features, not codegen features. Low, note for completeness.

## Language features — not useful (grouped)

Names with a local page, grouped by family. Each bullet is a family-level judgment from
the task's list — no page was individually read for any of these (only the strong /
marginal / adopted entries above carry per-page verification). These do not plausibly
help a transpiler that emits nightly Rust; any candidate a feature might plausibly fix is
in this doc with a real entry above. Names with no local page are in the next section.

- **ASM / ABI / intrinsics** (nothing here is emitted): `asm_experimental_arch`,
  `asm_experimental_reg`, `asm_goto_with_outputs`, `asm_unwind`, `intrinsics`,
  `ffi_const`, `ffi_pure`, `link_arg_attribute`, `link_cfg`, `abi_cmse_nonsecure_call`,
  `abi_msp430_interrupt`, `abi_ptx`, `abi_vectorcall`.
- **Target / interrupt / ABI-family** (the generated crates are portable):
  `cmse_nonsecure_entry`, `explicit_extern_abis`, `native_link_modifiers_as_needed`.
- **Async / coroutines / no-std** (Java is synchronous): `auto_traits`, `coroutines`.
- **Const / generics machinery not already covered** (the transpiler already uses consts
  and generates literal-sized arrays): `generic_const_items`, `gca_macroless_args`,
  `gca_macroless_items`.
- **Docs / macros / trivia** (Java has no macros): `macro_metavar_expr`,
  `macro_metavar_expr_concat`, `closure_track_caller`, `register_tool`,
  `coverage_attribute`, `custom_test_frameworks`, `rustc_attrs`, `rustc_private`,
  `diagnostic_on_move`, `diagnostic_on_unknown`, `diagnostic_on_unmatched_args`
  (compiler-side diagnostics; the transpiler prints its own stderr lines).
- **Polymorphism / patterns / control flow not printed by the transpiler**:
  `negative_impls`, `sanitize`, `strict_provenance_lints`, `transparent_unions`,
  `loop_hints`.

## Language features — no local page (not verified)

These are the features from the task's list that have no page in the local book.
Nothing about them is verified — not their semantics, not their fit, and not their
treatability — so treat each name below as unverified until checked against the
upstream unstable book / tracking issue before adopting. They are not claimed exhaustive
of the task's list — every page-having feature from the inventory that is not given a
real entry above is in the grouped section above.

- **ASM / ABI / intrinsics**: `asm_const_ptr`, `extern_types`, `linkage`,
  `extern_item_impls`, `raw_dylib_elf`, `wasm_c_abi`, `wasm_proc_macros`,
  `wasm_target_feature`, `abi_avr_interrupt`, `abi_gpu_kernel`, `abi_riscv_interrupt`,
  `abi_swift`, `abi_x86_interrupt`.
- **Target / interrupt / ABI-family**: the per-target `*_target_feature` flags —
  `aarch64_unstable_target_feature`, `aarch64_ver_target_feature`,
  `apx_target_feature`, `arm_target_feature`, `avr_target_feature`,
  `avx10_target_feature`, `bpf_target_feature`, `clflushopt_target_feature`,
  `csky_target_feature`, `ermsb_target_feature`, `fma4_target_feature`,
  `hexagon_target_feature`, `lahfsahf_target_feature`, `loongarch_target_feature`,
  `m68k_target_feature`, `movrs_target_feature`, `mips_target_feature`,
  `nvptx_target_feature`, `powerpc_target_feature`, `prfchw_target_feature`,
  `riscv_target_feature`, `s390x_target_feature`, `sparc_target_feature`,
  `x86_amx_intrinsics`, `x87_target_feature`, `xop_target_feature`,
  `xtensa_target_feature` — plus `explicit_tail_calls`,
  `naked_functions_rustic_abi`, `naked_functions_target_feature`.
- **Async / coroutines / no-std**: `async_drop`, `async_fn_in_dyn_trait`,
  `async_fn_track_caller`, `async_for_loop`, `async_trait_bounds`,
  `coroutine_clone`, `must_not_suspend`, `needs_panic_runtime`, `panic_runtime`,
  `no_core`, `thread_local`, `rust_cold_cc`, `rust_preserve_none_cc`,
  `rust_tail_cc`, `eii_internals`.
- **Const / generics machinery**: `const_async_blocks`, `const_block_items`,
  `const_c_variadic`, `const_closures`, `const_destruct`, `const_for`,
  `const_param_ty_unchecked`, `const_precise_live_drops`, `const_trait_impl`,
  `const_try`, `contracts`, `contracts_internals`, `generic_assert`,
  `generic_const_parameter_types`, `static_align`, `gen_blocks`,
  `try_blocks_heterogeneous`, `transmute_generic_consts`.
- **Docs / macros / trivia**: `deprecated_suggestion`, `rustdoc_internals`,
  `rustdoc_missing_doc_code_examples`, `decl_macro`, `macro_attr`, `macro_derive`,
  `macro_guard_matcher`, `proc_macro_hygiene`, `closure_lifetime_binder`,
  `test_binder_constraints`, `test_incomplete_feature`, `test_unstable_lint`,
  `custom_mir`, `custom_inner_attributes`, `export_stable`, `diagnostic_on_const`,
  `diagnostic_on_type_error`, `diagnostic_opaque`.
- **Polymorphism / patterns / control flow**: `inherent_associated_types`,
  `exhaustive_patterns`, `guard_patterns`, `final_associated_functions`,
  `fn_delegation`, `fn_align`, `fn_static`, `move_expr`, `prelude_import`,
  `super_let`, `supertrait_item_shadowing`, `negative_bounds`, `never_patterns`,
  `with_negative_coherence`, `trivial_bounds`, `view_types`, `where_clause_attrs`,
  `non_exhaustive_omitted_patterns_lint`, `pattern_complexity_limit`,
  `pattern_types`, `pin_ergonomics`, `ergonomic_clones`, `unnamed_enum_variants`,
  `unqualified_local_imports`, `unsafe_binders`, `unsafe_fields`,
  `unsized_const_params`, `unsized_fn_params`, `used_with_arg`,
  `non_lifetime_binders`, `more_maybe_bounds`, `impl_restriction`,
  `associated_type_defaults`, `freeze_impls`, `fundamental`,
  `multiple_supertrait_upcastable`, `named_fn_trait_parameters`,
  `optimize_attribute`, `patchable_function_entry`, `reborrow`, `repr_simd`,
  `simd_ffi`, `sized_hierarchy`, `splat`, `staged_api`, `stmt_expr_attributes`,
  `structural_match`, `return_type_notation`, `field_projections`,
  `field_representing_type_raw`, `generic_pattern_types`, `global_registration`,
  `instrument_fn`, `large_assignments`, `link_enzyme_intrinsics`,
  `link_llvm_intrinsics`, `min_adt_const_params`, `min_specialization`.

## Library features — mostly rejected; a small shortlist

### `fn_traits` — not useful

Per the book: implementing the `Fn*` traits for a custom closure-like type. The
transpiler prints real `impl Fn(…)` expressions or anonymous structs; it does not
manually implement the `Fn*` traits. Verification: `library-features/fn-traits.md`.

### `try_as_dyn` — marginal

Per the book: `std::any::try_as_dyn::<_, dyn Trait>(&T)` — a runtime-specialization-like
downcast: a generic `T` with no bounds becomes `dyn Trait` inside a function body,
returning `Option` rather than raising a trait-checking failure (fallibility without
specialization is the feature's main motivation). The transpiler maps Java object
hierarchies onto structs/traits and uses `java::lang::instance_of` for dynamic checks
today, so there is no demonstrated need. Worth a look only if the assumed-`java` crate
ever needs its own downcast machinery.
Verification: `library-features/try-as-dyn.md` (read).

### `tuple_trait` — marginal, not fully knowable locally

Per the book: the local page documents only the tracking issue (#157987) — no semantics
beyond the feature name. Java has no tuples in source; marginal. Verification:
`library-features/tuple-trait.md` (read; tracking issue only).

### `rt`, `test`, `print_internals`, `str_internals`, `fmt_internals`, `derive-clone-copy-internals`,
`derive-eq-internals`, `libstd-sys-internals`, `fd`, `internal-output-capture`,
`update-panic-count`, `windows-c`, `windows-handle`, `windows-net`, `windows-stdio`,
`async-fn-traits`, `allocator-ext`, `core-intrinsics`, `core-private-bignum`,
`core-private-diy-float`, `dec2flt`, `flt2dec`, `duration-constructors`,
`profiler-runtime-lib`, `thread-local-internals`, `trace-macros`, `c-void-variant` —
not useful for the generated crates

All of these are std internals, profiling, Windows, or floating-point plumbing; the
generated code targets an assumed `java` crate and stable stdlib calls. The generator
emits no linking attributes, no custom allocators, no profiling, and no `windows`-specific
code paths.

## Compiler flags and environment variables

Most of the list is irrelevant: linking, instrumentation, codegen, IR printing,
memory layout, sanitizers, profiling, and codegen scheduling flags have no role in code
the transpiler emits. Worth a note:

### `RUSTC_BOOTSTRAP` (environment variable) — NOT recommended

Per the docs: enables all unstable features on a non-nightly toolchain by acting like
nightly. The project already targets nightly (the `#![feature(...)]` header requires it),
so this flag buys nothing and risks masking a genuine nightly dependency. Do not adopt.

### `allow_features` (compiler flag, `-Z allow-features=...`) — optional hygiene

Per the book: limits which features may be enabled with `#![feature(...)]`;
all others are disallowed. It is perma-unstable and ignored on stable. The generated
crates should only ever enable features the transpiler emits; an opinionated lock-down
flag (with the allow-list kept in sync with the emission code) would make that
guaranteed by the build instead of by convention. Requires emitting a Cargo config or
explicit flags — today the generated `Cargo.toml` is bare, so adopting this is a
follow-up rather than a one-line change. Verification: `compiler-flags/allow-features.md`.

### `default-visibility` (compiler flag) — not useful

Per the book: `-Z default-visibility=protected|hidden|interposable` for shared objects.
The generated crates are libraries, not shared objects. Not useful.
Verification: `compiler-flags/default-visibility.md`.

### RUSTC_OVERRIDE_VERSION_STRING — not useful, page not individually read

The local page records only that this variable is perma-unstable; it exists to override
the compiler's reported version string. A build-environment concern, not a codegen
feature. Verification: `compiler-environment-variables/RUSTC_OVERRIDE_VERSION_STRING.md`.

### `RUSTC_FORCE_RUSTC_VERSION`, `RUST_TARGET_PATH` — no local page

Neither has a page in the local book — **unverified** until checked against the upstream
book / tracking issue before adopting. Names suggest they are version-string /
target-path toolchain overrides; treat as not-useful, unverified.

## Where unstable features do NOT belong

The known gaps in `docs/NEXT.md` are mostly **not** unstable-feature gaps:

- `&[T]` fields/returns failing rustc E0106 — a stable lifetime-annotation issue;
  adding a feature does not add a lifetime.
- 82 fielded structs printing no `fn new` (E0599) — a constructor-emission bug.
- `let mut self_` unused-mut warnings — a mutability bug in the
  constructor-literal emission.
- Runtime array sizes (`[None; buffer_size]`) and multi-dimensional repeat syntax —
  `generic_const_exprs` covers const expressions only, and slice sugar will not fix
  runtime-sized values.
- `static` imports mismatch (E0117), missing `fn new` for anon classes, two-hop
  JDK nested-type chains — naming/path bugs, all in the transpiler's name registry
  and import handling, not the feature set.

The useful framing of this doc is: these gaps are mostly *bugs in the emitter* that a
doc can record but only the transpiler can fix.

## Adopt these now

Short list, in order of value:

1. **Keep `default_field_values`** — the one adopted feature. Reuse its per-crate,
   per-feature gate shape (`RustPackage.usesDefaultFieldValues()` + the root-header
   prepend) for any new feature rather than adding a hard-coded header line.
2. **Trial `deref_patterns` in a probe.** It is the strongest candidate among the
   language features in this doc: small surface, direct fit with generated match arms
   that must match through `&`/`Option`/smart-pointer chains. Gate it behind the same
   conditional header so nothing changes unless a crate needs it. Confirm with a
   rustfmt/rustc probe on a generated snippet before adopting.
3. **Trial `trait_alias` for generated interface bounds.** Cosmetic cleanup with a
   concrete, low-risk payoff (one alias instead of a repeated `+` chain). Same probe
   discipline as (2).

Also worth doing now, though not a feature adoption:

4. **Audit the header emission.** The per-crate gate exists for exactly one feature.
   The next feature should reuse it, and `generated/stderr.log`'s noise band should be
   re-read after any header change (an inert comment alone moves `stderr.log`).

Everything else in this doc is a candidate to keep on file for the next adoption
milestone, not an item to implement today.
