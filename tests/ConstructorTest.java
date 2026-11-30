import org.junit.jupiter.api.Test;

/// Constructors build a value, not a `self`: the body opens with a `let mut self_ = <literal>`
/// binding (see ConstructorInfo), the struct itself never carries an initializer (`error[E0658]:
/// default values on fields are experimental`), and the value is yielded as the body's trailing
/// expression. A delegation call is not a statement any more either: `this(…)` becomes the binding,
/// `super(…)` the `base:` entry of the literal (see InheritanceTest / SuperThisTest for those).
public class ConstructorTest {

	// The field Java assigns in the constructor body prints as `self_.` — the local, not a
	// phantom `self` parameter the caller would have to pass.
	@Test
	public void canBindTheInstanceAsALocal() {
		String java = """
			class A { int x; A(int x) { this.x = x; } }
			""";
		String expected = """
			struct A {
				x: i32,
			}
			
			impl A {
				fn new(x: i32) -> crate::A {
					let mut self_ = A {
						x: 0,
					};
			
					self_.x = x;
					self_
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// A field initializer moves into the literal; a field with none gets Java's zero value
	// (`0` / `false` / the model's `null`), so every declared field has an entry.
	@Test
	public void canDefaultEveryFieldInTheLiteral() {
		String java = """
			class A { int i = 1; int j; boolean b; String s; A() { j = 2; } }
			""";
		String expected = """
			struct A {
				i: i32,
				j: i32,
				b: bool,
				s: java::lang::String,
			}
			
			impl A {
				fn new() -> crate::A {
					let mut self_ = A {
						i: 1,
						j: 0,
						b: false,
						s: null,
					};
			
					self_.j = 2;
					self_
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// A unit struct is a value expression: the literal degenerates to the bare type name.
	@Test
	public void canYieldAUnitStruct() {
		String java = """
			class A { A() { } }
			""";
		String expected = """
			struct A;
			
			impl A {
				fn new() -> crate::A {
					let mut self_ = A;
					self_
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// A bare `return;` ends the value being built, which rustc wants spelled as the binding.
	@Test
	public void canReturnTheValueFromABareReturn() {
		String java = """
			class A { int x; A(int x) { if (x == 0) { return; } this.x = x; } }
			""";
		String expected = """
			struct A {
				x: i32,
			}
			
			impl A {
				fn new(x: i32) -> crate::A {
					let mut self_ = A {
						x: 0,
					};
			
					if x == 0 {
						return self_;
					}
					self_.x = x;
					self_
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// …but a `return;` inside a lambda in that body belongs to the lambda: it stays bare.
	@Test
	public void canKeepABareReturnInsideALambda() {
		String java = """
			class A { A() { Runnable r = () -> { return; }; } }
			""";
		String expected = """
			struct A;
			
			impl A {
				fn new() -> crate::A {
					let mut self_ = A;
			
					let r: Runnable = || {
						return;
					};
					self_
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// With no constructor at all the initializer has nothing to move into: the struct declares
	// the field and the value goes nowhere (the follow-on NEXT finding, pinned as-is).
	@Test
	public void canDropAnInitializerWithNoConstructor() {
		String java = """
			class A { int e = 7; }
			""";
		String expected = """
			struct A {
				e: i32,
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
