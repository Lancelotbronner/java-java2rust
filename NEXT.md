# Next Tasks

## Module identifier sanitization

Rust module names need to be valid, `package-info` is invalid. Add a test to validate that Java package info get turned
into a `pub mod package_info;` and `package_info.rs` output.

## Diagnostics are persisted with generated sources

Ensure all errors go through Diagnostics and output an `stderr.log` along the `generated` folder with the result from
these diagnostics.

## Don't try to transpile the JDK

We are assuming that a `java` crate that mirrors the JDK will eventually be available so we don't translate eg. `List`
to `Vec`.

## Promote to `const` where possible, statics cannot be in impls

Promote Java statics to `const` if possible.
Statics (globals) cannot be within `impl`.

```rust
// For the following example we assume:
// - Integer::MAX_VALUE is const
// - StandardCharsets::ISO_8859_1 to be computed at runtime.

// This is invalid Rust
impl SomeStruct {
	pub static MAX_CACHE_SIZE: i32 = Integer::MAX_VALUE /* signed */ >> 3;
	pub static ISO_8859_1: String = StandardCharsets::ISO_8859_1.name()
	static BIT_INDEX_MASK: i32 = 0x7;
	static BITS_PER_BYTE: i32 = 8;
}

// This is valid rust, note that statics can't be declared in an impl
impl SomeStruct {
	pub const MAX_CACHE_SIZE: i32 = Integer::MAX_VALUE /* signed */ >> 3;
	const BIT_INDEX_MASK: i32 = 0x7;
	const BITS_PER_BYTE: i32 = 8;
}
pub static ISO_8859_1: String = StandardCharsets::ISO_8859_1.name()
```

## Bug: Some functions are missing their `self` parameter

Some functions are missing their `self`/`&self`/`&mut self` parameter. Example the
`org.apache.commons.lang3.RandomStringUtils.random` function.

## Bug: Full type paths need a crate reference

In the following example, we have a `commons_lang3` crate which contains the modules and `SystemProperties` struct
referenced below.

```rust
// This full path is WRONG because its missing the crate reference
org::apache::commons::lang3::system_properties::SystemProperties
// Within the commons_lang3 crate it needs to be
crate::org::apache::commons::lang3::system_properties::SystemProperties
// From other crates it needs to be
commons_lang3::org::apache::commons::lang3::system_properties::SystemProperties
```

## Bug: Roll back `format!`

While it may be nice later, currently it breaks more expressions than it fixes. We can also assume `java::String` will
have `Add<&str>` so `"literal" + someJavaString` will compile.

## Bug: Roll back flattened subclass fields

Rust subclasses should use a `base` field instead of flattening fields.

```java
class A {
	public int a;

	public void example() {}
}

class B extends A {
	int b;
}
```

```rust
struct A {
	a: i32
}

// currently:
struct B {
	a: i32,
	b: i32,
}

// should be:
struct B {
	base: A,
	b: i32,
}
```

## Bug: Escape keywords in module names

Module names such as `type` will conflict with the Rust keyword. There's already a `Java2Rust.escapeKeyword` method that
would turn it into a valid identifier `r#type`.
