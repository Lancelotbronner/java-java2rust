import org.junit.jupiter.api.Test;

public class BitwiseTest {

	@Test
	public void canConvertBitwiseOperatorsToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					int m(int a, int b) {
						int r = a & b;
						r |= a | b;
						r ^= a ^ b;
						r = a << 2;
						r = a >> 2;
						r = a >>> 2;
						r = ~a;
						return r;
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self, a: i32, b: i32) -> i32 {
						let mut r: i32 = a & b;
						r |= a | b;
						r ^= a ^ b;
						r = a << 2;
						r = a /* signed */ >> 2;
						r = a /* unsigned */ >> 2;
						r = ~a;
						return r;
					}
				}""");
	}

}
