import org.junit.jupiter.api.Test;

public class AssertTest {

	@Test
	public void canConvertAssertToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					void m(int x) {
						assert x > 0;
						assert x > 0 : "must be positive";
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self, x: i32) {
						assert!(x > 0);
						assert!(x > 0, "must be positive");
					}
				}""");
	}

	@Test
	public void canConvertAssertWithMessageToRust() {
		String java = """
			public class A {
				void m(int x) {
					assert x > 0 : "x must be positive";
				}
			}
			""";
		String expected = """
			pub struct A;
			
			impl A {
				fn m(&self, x: i32) {
					assert!(x > 0, "x must be positive");
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
