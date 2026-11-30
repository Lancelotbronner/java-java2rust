import org.junit.jupiter.api.Test;

public class IfElseTest {

	@Test
	public void canConvertSimpleIfToRust() {
		String java = """
			class A {
				void check(int x) {
					if (x > 0) {
						System.out.println("positive");
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn check(&self, x: i32) {
					if x > 0 {
						System::out.println("positive");
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertIfElseToRust() {
		String java = """
			class A {
				void check(int x) {
					if (x > 0) {
						System.out.println("positive");
					} else {
						System.out.println("negative");
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn check(&self, x: i32) {
					if x > 0 {
						System::out.println("positive");
					} else {
						System::out.println("negative");
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertIfElseIfToRust() {
		String java = """
			class A {
				void check(int x) {
					if (x > 10) {
						System.out.println("large");
					} else if (x > 0) {
						System.out.println("medium");
					} else {
						System.out.println("small");
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn check(&self, x: i32) {
					if x > 10 {
						System::out.println("large");
					} else if x > 0 {
						System::out.println("medium");
					} else {
						System::out.println("small");
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertTernaryExpressionToRust() {
		String java = """
			class A {
				int abs(int x) {
					return x > 0 ? x : -x;
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn abs(&self, x: i32) -> i32 {
					return if x > 0 { x } else { -x };
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertIfWithComparisonToRust() {
		String java = """
			class A {
				void check(int x) {
					if (x == 5) {
						System.out.println("five");
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn check(&self, x: i32) {
					if x == 5 {
						System::out.println("five");
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// TODO: Java post-increment `x++` is an expression (yields the old value); the
	// generator's `x += 1` block is `()`, which mismatches the `i32` annotation
	// (E0308). The expectation captures the old value, increments, and yields the
	// old value (the `/* check: UnaryExpr */` markers are generator artifacts).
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
						let side: i32 = if b { let v = x; x += 1; v } else { let v = x; x -= 1; v };
						return if b { self.m(false) } else { side };
					}
				}""");
	}
}
