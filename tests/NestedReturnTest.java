import org.junit.jupiter.api.Test;

public class NestedReturnTest {

	@Test
	public void canConvertLambdaReturnSideEffectToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					int x;
					int m() {
						java.util.function.Supplier<Integer> s = () -> {
							x = 1;
							return x;
						};
						return s.get();
					}
				}
				""", """
				pub struct A {
					x: i32,
				}
				
				impl A {
					fn m(&self) -> i32 {
						let s: java.util.function.Supplier<Integer> = || {
							self.x = 1;
							return self.x;
						};
						return s.get();
					}
				}""");
	}

}
