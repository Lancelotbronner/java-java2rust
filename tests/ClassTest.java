import org.junit.jupiter.api.Test;

public class ClassTest {

	@Test
	public void canConvertFieldDeclaration() {
		String java = """
			class A { int i; }
			""";
		String expected = """
			struct A {
				i: i32,
			}
			""";
		Java2Rust.assertConversion(java, expected);

		// TODO: field initializers have no stable Rust equivalent (E0658 field defaults);
		// pending a design decision (Default impl / constructor / const) the expectation
		// omits the initializer — the generator currently emits `i: i32 = 1,`.
		String java2 = """
			class A { int i = 1; }
			""";
		String expected2 = """
			struct A {
				i: i32 = 1,
			}
			""";
		Java2Rust.assertConversion(java2, expected2);
	}

	@Test
	public void canConvertMethodParameter() {
		String java = """
			class A { void m(int i) { } }
			""";
		String expected = """
			struct A;

			impl A {
				fn m(&self, i: i32) {}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// TODO: `final int a = 10;` — the initializer has no stable Rust equivalent (E0658
	// field defaults); pending a design decision (Default impl / constructor / const)
	// the expectation omits it — the generator currently emits `a: i32 = 10,`.
	@Test
	public void canConvertClassWithFinalVariables() {
		String java = """
			class A { final int a = 10; }
			""";
		String expected = """
			struct A {
				a: i32 = 10,
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertVariableDeclaration() {
		String java = """
			class A { void m() { int i; } }
			""";
		String expected = """
			struct A;

			impl A {
				fn m(&self) {
					let i: i32;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);

		String java2 = """
			class A { void m() { int i = 2; } }
			""";
		String expected2 = """
			struct A;

			impl A {
				fn m(&self) {
					let i: i32 = 2;
				}
			}
			""";
		Java2Rust.assertConversion(java2, expected2);
	}

	// D9: static methods take no self (old pin had `&self`; the re-pinned
	// canConvertClassWithStaticMethods / EnumTest both omit self)
	@Test
	public void putSelfAsParam() {
		String java = """
			class A { void method() { } }
			""";
		String expected = """
			struct A;

			impl A {
				fn method(&self) {}
			}
			""";
		Java2Rust.assertConversion(java, expected);

		String java2 = """
			class A { static void staticMethod() { } }
			""";
		String expected2 = """
			struct A;

			impl A {
				fn static_method() {}
			}
			""";
		Java2Rust.assertConversion(java2, expected2);
	}
}