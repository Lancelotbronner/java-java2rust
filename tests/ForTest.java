import org.junit.jupiter.api.Test;

public class ForTest {

	// The `java` crate is assumed to give `String` the matching `Add` operators: Java
	// `+` concatenation prints as `+`. `System` has no Rust mapping pending a design
	// decision.
	@Test
	public void canConvertCompleteForToRust() {
		String java = """
			class A {
				void main() {
					for (int i = 10; i < 100; i++)
						System.out.println("i: " + i);
					for (int i = 10; i < 100; i++) {
						System.out.println("i: " + i);
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn main(&self) {
					for i in 10..100 {
						System::out.println("i: " + i);
					}
					for i in 10..100 {
						System::out.println("i: " + i);
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertForWithDecrementToRust() {
		String java = """
			class A {
				void countDown() {
					for (int i = 10; i > 0; i--) {
						System.out.println(i);
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn count_down(&self) {
					for i in ((0 + 1)..(10 + 1)).rev() {
						System::out.println(i);
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertForEachToRust() {
		String java = """
			class A {
				void iterate(int[] arr) {
					for (int x : arr) {
						System.out.println(x);
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn iterate(&self, arr: &[i32]) {
					for x in arr {
						System::out.println(x);
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertWhileLoopToRust() {
		String java = """
			class A {
				void loopWhile() {
					int i = 0;
					while (i < 10) {
						i++;
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn loop_while(&self) {
					let mut i: i32 = 0;
					while i < 10 {
						i += 1;
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertDoWhileToRust() {
		String java = """
			class A {
				void loopDoWhile() {
					int i = 0;
					do {
						i++;
					} while (i < 10);
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn loop_do_while(&self) {
					let mut i: i32 = 0;
					loop {
						i += 1;
						if !(i < 10) {
							break;
						}
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertInfiniteForLoopToRust() {
		String java = """
			class A {
				void infiniteLoop() {
					for (;;) {
						break;
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn infinite_loop(&self) {
					loop {
						break;
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// `i + " " + j` prints unchanged: concatenation keeps `+` (the `java` crate supplies
	// the `Add` operators). `System` has no Rust mapping pending a design decision.
	@Test
	public void canConvertForWithMultipleInitToRust() {
		String java = """
			class A {
				void multiInit() {
					for (int i = 0, j = 10; i < j; i++, j--) {
						System.out.println(i + " " + j);
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn multi_init(&self) {
					{
						let mut i: i32 = 0;
						let mut j: i32 = 10;
						while i < j {
							System::out.println(i + " " + j);
							i += 1;
							j -= 1;
						}
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertBreakWithLabelToRust() {
		String java = """
			class A {
				void labeledBreak() {
					outer: for (int i = 0; i < 5; i++) {
						for (int j = 0; j < 5; j++) {
							if (j == 3) break outer;
						}
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn labeled_break(&self) {
					'outer: for i in 0..5 {
						for j in 0..5 {
							if j == 3 {
								break 'outer;
							}
						}
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertContinueToRust() {
		String java = """
			class A {
				void skipEven() {
					for (int i = 0; i < 10; i++) {
						if (i % 2 == 0) continue;
						System.out.println(i);
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn skip_even(&self) {
					for i in 0..10 {
						if i % 2 == 0 {
							continue;
						}
						System::out.println(i);
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// `loop` is a Rust keyword; the generator escapes the method name as the
	// raw identifier `r#loop`, so the expectation matches the emitted name.
	@Test
	public void canConvertWhileWithBreakToRust() {
		String java = """
			class A {
				void loop() {
					int i = 0;
					while (i < 10) {
						i++;
						if (i == 7) break;
					}
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn r#loop(&self) {
					let mut i: i32 = 0;
					while i < 10 {
						i += 1;
						if i == 7 {
							break;
						}
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertLabeledContinueInnerToRust() {
		String java = """
			public class A {
				void m() {
					outer: for (int i = 0; i < 10; i++) {
						for (int j = 0; j < 10; j++) {
							if (j == 5) continue outer;
						}
					}
				}
			}
			""";
		String expected = """
			pub struct A;
			
			impl A {
				fn m(&self) {
					'outer: for i in 0..10 {
						for j in 0..10 {
							if j == 5 {
								continue 'outer;
							}
						}
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// TODO: the generator emits by-value parameters without `mut`; `x++`
	// (E0384, immutable argument) requires a `mut` parameter in Rust.
	@Test
	public void canConvertDoWhileWithBreakToRust() {
		String java = """
			public class A {
				void m(int x) {
					do {
						if (x < 0) break;
						x++;
					} while (x < 10);
				}
			}
			""";
		String expected = """
			pub struct A;
			
			impl A {
				fn m(&self, mut x: i32) {
					loop {
						if x < 0 {
							break;
						}
						x += 1;
						if !(x < 10) {
							break;
						}
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
