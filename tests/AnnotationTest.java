import org.junit.jupiter.api.Test;

public class AnnotationTest {

	@Test
	public void canConvertMiscAnnotationsToRust() {
		Java2Rust.assertConversion(
			"""
				@Deprecated
				public class A {
					@SuppressWarnings("unchecked")
					@SafeVarargs
					public <T> T m(T... xs) { return xs[0]; }
				}
				""", """
				pub struct A;
				
				impl A {
					pub fn m<T>(&self, xs: T) -> T {
						return xs[0];
					}
				}""");
	}

}
