import org.junit.jupiter.api.Test;

public class LiteralTest {

	@Test
	public void canConvertIntegerLiteralsToRust() {
		String java = """
			class A {
				void literals() {
					int a = 10;
					int b = +20;
					int c = -30;
				}
			}
			""";
		String expected = """
			struct A;

			impl A {
				fn literals(&self) {
					let a: i32 = 10;
					let b: i32 = +20;
					let c: i32 = -30;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertDoubleLiteralsToRust() {
		String java = """
			class A {
				void doubles() {
					double a = 1.5;
					double b = 2.0;
					double c = 1e10;
				}
			}
			""";
		String expected = """
			struct A;

			impl A {
				fn doubles(&self) {
					let a: f64 = 1.5;
					let b: f64 = 2.0;
					let c: f64 = 1e10;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertBooleanLiteralsToRust() {
		String java = """
			class A {
				void booleans() {
					boolean a = true;
					boolean b = false;
				}
			}
			""";
		String expected = """
			struct A;

			impl A {
				fn booleans(&self) {
					let a: bool = true;
					let b: bool = false;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertPrimitiveLiteralsToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					char c = 'a';
					byte b = (byte) 1;
					short s = (short) 1;
					long l = 123L;
					void m() {
						char cc = '\\n';
						long ll = 9_000_000_000L;
					}
				}
				""", """
				pub struct A {
					c: u16 = 'a',
					b: i8 = 1 as i8,
					s: i16 = 1 as i16,
					l: i64 = 123,
				}

				impl A {
					fn m(&self) {
						let cc: char = '\\n';
						let ll: i64 = 9_000_000_000;
					}
				}""");
	}

}
