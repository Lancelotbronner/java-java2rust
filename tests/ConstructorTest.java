import org.junit.jupiter.api.Test;

/// Constructors build a value, not a `self`: bodies that use the instance bind it as `self_`
/// (see ConstructorInfo), while others yield the struct literal as the body's final expression.
/// Java field initializers become Rust struct-field defaults and are omitted from this literal.
/// A delegation call is not a statement any more either: `this(…)` becomes the constructed value,
/// and `super(…)` the `base:` entry of the literal (see InheritanceTest / SuperThisTest).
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

	// A field initializer stays on the struct; fields without one get Java's zero value
	// (`0` / `false` / the model's `null`) in the constructor literal.
	@Test
	public void canDefaultEveryFieldInTheLiteral() {
		String java = """
			class A { int i = 1; int j; boolean b; String s; A() { j = 2; } }
			""";
		String expected = """
			struct A {
				i: i32 = 1,
				j: i32,
				b: bool,
				s: java::lang::String,
			}

			impl A {
				fn new() -> crate::A {
					let mut self_ = A {
						j: 0,
						b: false,
						s: null,
						..
					};
			
					self_.j = 2;
					self_
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canUseFieldDefaultsInTheStructAndConstructor() {
		String java = """
			class A { int i = 1; boolean enabled = true; int j; A() { j = 2; } }
			""";
		String expected = """
			struct A {
				i: i32 = 1,
				enabled: bool = true,
				j: i32,
			}

			impl A {
				fn new() -> crate::A {
					let mut self_ = A {
						j: 0,
						..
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
					A
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canYieldTheStructLiteralWithoutBindingAnUnusedInstance() {
		String java = """
			class Builder {
				String replacements = null;
				String synopsis = null;
				Builder() { }
			}
			""";
		String expected = """
			struct Builder {
				replacements: java::lang::String = null,
				synopsis: java::lang::String = null,
			}

			impl Builder {
				fn new() -> crate::Builder {
					Builder {
						..
					}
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
					let r: Runnable = || {
						return;
					};
					A
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// With no constructor at all the initializer remains on the struct field.
	@Test
	public void canKeepAnInitializerWithNoConstructor() {
		String java = """
			class A { int e = 7; }
			""";
		String expected = """
			struct A {
				e: i32 = 7,
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
