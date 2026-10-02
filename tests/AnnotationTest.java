import org.junit.jupiter.api.Test;

public class AnnotationTest {

	// TODO: `return xs[0]` on `xs: &[T]` is E0508 (cannot move out of a non-Copy slice);
	// taking `T...` by ownership or by `Clone` is a design decision pending.
	@Test
	public void canConvertMiscAnnotationsToRust() {
		Java2Rust.assertConversion(
			"""
				@Deprecated
				public class A {
					@SuppressWarnings("unchecked")
					@SafeVarargs
					public final <T> T m(T... xs) { return xs[0]; }
				}
				""", """
				pub struct A;

				impl A {
					pub fn m<T>(&self, xs: &[T]) -> T {
						return xs[0];
					}
				}""");
	}


	// TODO: `#[test]` may only be applied to free functions; the generator must drop
	// `&self` for `@Test` methods (currently a rustc attribute error).
	@Test
	public void testTestAnnotation() {
		String java = "class A { @Test void testMethod() { int i; } }";
		String expected = """
	struct A;

	impl A {
		#[test]
		fn test_method() {
			let i: i32;
		}
	}
	""";
		Java2Rust.assertConversion(java, expected);
	}
}
