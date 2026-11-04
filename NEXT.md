# Next Tasks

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

## Investigation: Try to figure out where all those errors come from

Take a look at `generated/stderr.log` (very long, 8650 lines) and try to figure out where those issues could be coming from.

Fix quick wins immediately. Document more complex issues and investigations to `STDERR.md` at the root of the repo.