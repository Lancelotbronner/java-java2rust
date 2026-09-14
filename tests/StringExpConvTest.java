import org.junit.jupiter.api.Test;

public class StringExpConvTest {
	//TODO: Rename to StringConvTest
	//TODO: Add more tests for other string literal and string concatenation related Java features if applicable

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
}
