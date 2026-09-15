import org.junit.jupiter.api.Test;

public class CheckedExceptionTest {

	@Test
	public void canConvertCheckedUncheckedExceptionsToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					void m() throws java.io.IOException {
						throw new java.io.IOException("io");
					}
					void n() {
						throw new IllegalStateException("ise");
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self) /* thrown(java.io.IOException) */ {
						return Err(java.io.IOException::new("io"));
					}
				
					fn n(&self) /* thrown(java.lang.IllegalStateException) */ {
						return Err(IllegalStateException::new("ise"));
					}
				}""");
	}

}
