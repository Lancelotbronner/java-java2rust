import org.junit.jupiter.api.Test;

public class StringConvTest {

	@Test
	public void canConvertStringConcatenationToRust() {
		String java = """
			class A {
				void concat(int i) {
					String s = "5 choose " + i + " gdgahdgs";
				}
			}
			""";
		String expected = """
			struct A;

			impl A {
				fn concat(&self, i: i32) {
					let s: String = "5 choose " + i + "gdgahdgs";
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertStringLiteralToRust() {
		String java = """
			class A {
				void m() {
					String s = "hello";
				}
			}
			""";
		String expected = """
			struct A;

			impl A {
				fn m(&self) {
					let s: String = "hello";
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}