import org.junit.jupiter.api.Test;

public class TernaryEdgeTest {

	@Test
	public void canConvertTernaryWithSideEffectsToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					int m(boolean b) {
						int x = 1;
						int side = b ? x++ : x--;
						return b ? m(false) : side;
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self, b: bool) -> i32 {
						let mut x: i32 = 1;
						let side: i32 = if b { x += 1 /* check: UnaryExpr */ } else { x -= 1/* check: UnaryExpr */ };
						return if b { self.m(false) } else { side };
					}
				}""");
	}

}
