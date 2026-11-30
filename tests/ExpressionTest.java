import org.junit.jupiter.api.Test;

public class ExpressionTest {

	@Test
	public void canConvertBinaryExpressionsToRust() {
		String java = """
			class A {
				void calc(int a, int b) {
					int x = a + b;
					int y = a - b;
					int z = a * b;
					int w = a / b;
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn calc(&self, a: i32, b: i32) {
					let x: i32 = a + b;
					let y: i32 = a - b;
					let z: i32 = a * b;
					let w: i32 = a / b;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertComparisonOperatorsToRust() {
		String java = """
			class A {
				void compare(int a, int b) {
					boolean eq = a == b;
					boolean ne = a != b;
					boolean lt = a < b;
					boolean gt = a > b;
					boolean le = a <= b;
					boolean ge = a >= b;
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn compare(&self, a: i32, b: i32) {
					let eq: bool = a == b;
					let ne: bool = a != b;
					let lt: bool = a < b;
					let gt: bool = a > b;
					let le: bool = a <= b;
					let ge: bool = a >= b;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertLogicalOperatorsToRust() {
		String java = """
			class A {
				void logic(int a, int b) {
					boolean x = a > 0 && b > 0;
					boolean y = a > 0 || b > 0;
					boolean z = !(a > 0);
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn logic(&self, a: i32, b: i32) {
					let x: bool = a > 0 && b > 0;
					let y: bool = a > 0 || b > 0;
					let z: bool = !(a > 0);
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// Java `+` string concatenation prints as `+`: the `java` crate is assumed to give
	// `String` the matching `Add` operators (D10's `format!` rewrite rolled back). `System`
	// has no Rust mapping pending a design decision.
	@Test
	public void canConvertStringConcatenationToRust() {
		String java = """
			class A {
				void greet(String name) {
					System.out.println("Hello, " + name + "!");
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn greet(&self, name: &java::lang::String) {
					System::out.println("Hello, " + name + "!");
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// TODO: the generator emits by-value parameters without `mut`; `x++`/`x--`
	// (E0384, immutable argument) require a `mut` parameter in Rust.
	@Test
	public void canConvertUnaryOperatorsToRust() {
		String java = """
			class A {
				void increment(int x) {
					x++;
					x--;
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn increment(&self, mut x: i32) {
					x += 1;
					x -= 1;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertAssignmentOperatorsToRust() {
		String java = """
			class A {
				void assign() {
					int a = 0;
					a += 1;
					a -= 2;
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn assign(&self) {
					let mut a: i32 = 0;
					a += 1;
					a -= 2;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// TODO: `~` is not a Rust operator; the expectation uses `!` (bitwise not).
	// Java's `>>>` (logical shift) has no direct signed-integer equivalent in Rust;
	// the generator emits `>>` with a `/* unsigned */` marker.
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
						r = !a;
						return r;
					}
				}""");
	}

	@Test
	public void canConvertPrecedenceShortCircuitToRust() {
		String java = """
			public class A {
				boolean m(boolean a, boolean b, boolean c) {
					boolean x = a && b || c;
					x = x && (a || c);
					return x;
				}
			}
			""";
		String expected = """
			pub struct A;
			
			impl A {
				fn m(&self, a: bool, b: bool, c: bool) -> bool {
					let mut x: bool = a && b || c;
					x = x && (a || c);
					return x;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}


	@Test
	public void postfixDecrementInAConditionYieldsTheOldValue() {
		String java = """
			class A {
				void m() {
					int length = 3;
					while (length-- > 0) {
						f(length);
					}
				}
				void f(int x) {}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn m(&self) {
					let mut length: i32 = 3;
					while { let length_ = length; length -= 1; length_ } > 0 {
						self.f(length);
					}
				}
			
				fn f(&self, x: i32) {}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void anIncrementUsedAsAnArgumentKeepsJavaValueSemantics() {
		String java = """
			class A {
				void m() {
					int i = 0;
					f(i++);
					f(++i);
				}
				void f(int x) {}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn m(&self) {
					let mut i: i32 = 0;
					self.f({ let i_ = i; i += 1; i_ });
					self.f({ i += 1; i });
				}
			
				fn f(&self, x: i32) {}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void aStandaloneIncrementStillPrintsAnAssignment() {
		String java = """
			class A {
				void m() {
					int i = 0;
					int[] arr = new int[2];
					arr[i++] = 1;
					i++;
					--i;
					for (int j = 0; j < 3; j++) {
						f(j);
					}
				}
				void f(int x) {}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn m(&self) {
					let mut i: i32 = 0;
					let arr: [i32; 2] = [0; 2];
					arr[{ let i_ = i; i += 1; i_ }] = 1;
					i += 1;
					i -= 1;
					for j in 0..3 {
						self.f(j);
					}
				}
			
				fn f(&self, x: i32) {}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
