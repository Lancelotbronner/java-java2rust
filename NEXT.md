# Next Tasks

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
