import org.junit.jupiter.api.Test;

public class SealedClassTest {

	@Test
	public void canConvertSealedClassesToRust() {
		Java2Rust.assertConversion(
			"""
				public sealed interface I permits A, B {
				}
				public final class A implements I {
				}
				public non-sealed class B implements I {
				}
				""", """
				pub trait I {}
				
				pub struct A;
				
				impl crate::I for A {}
				
				pub struct B;
				
				impl crate::I for B {}""");
	}

}
