# Next Tasks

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
