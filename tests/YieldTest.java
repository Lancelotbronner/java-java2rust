import org.junit.jupiter.api.Test;

public class YieldTest {

	@Test
	public void canConvertYieldToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					int m(String s) {
						return switch (s) {
							case "a" -> {
								yield 1;
							}
							default -> 0;
						};
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self, s: String) -> i32 {
						return match s {
						"a" => {
							{
								/* YieldStmtyield 1;
								*/\s
							}
						},
						_ => 0,
						};
					}
				}""");
	}

}
