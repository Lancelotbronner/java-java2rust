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
	public void canConvertGenerics() {
		String java = """
			class D {}
			class A<B, C extends D, E> { C i; }
			""";
		String expected = """
			struct D;

			struct A<B, C: crate::D, E> {
				i: C,
			}
			""";
		Java2Rust.assertConversion(java, expected);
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
				fn static_method(&self) {}
			}
			""";
		Java2Rust.assertConversion(java2, expected2);
	}

	@Test
	public void canConvertArrayDeclaration() {
		String java = """
			class A { void m() { int[] b = { 1, 2 }; } }
			""";
		String expected = """
			struct A;

			impl A {
				fn m(&self) {
					let b: [i32; 2] = [1, 2];
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);

		String java2 = """
			class A { void m() { int[][] d = { { 1, 4, 5, 6 }, { 1, 6 } }; } }
			""";
		String expected2 = """
			struct A;

			impl A {
				fn m(&self) {
					let d: [[[i32; _]; 4]; 2] = [[1, 4, 5, 6], [1, 6]];
				}
			}
			""";
		Java2Rust.assertConversion(java2, expected2);
	}

	@Test
	public void enumDeclarationCreatesNewBlock() {
		String java = """
			class X {
				enum A { AA; private final int id; }
				enum B { BB; private final int id; }
			}
			""";
		String expected = """
			struct X;

			enum A {
				Aa,
				id: i32
			}

			enum B {
				Bb,
				id: i32
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}