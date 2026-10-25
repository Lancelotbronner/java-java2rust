import org.junit.jupiter.api.Test;

public class ArrayTest {

	@Test
	public void canConvertArrayAccessToRust() {
		String java = """
			class A {
				void access(int[] arr) {
					int x = arr[0];
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn access(&self, arr: &[i32]) {
					let x: i32 = arr[0];
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// D4: array sizes are always `_` (this pin's `[i32; 3]` conflicts with the
	// re-pinned `[i32; _]` in canConvertArrayDeclaration — same syntax, cannot both hold)
	@Test
	public void canConvertArrayInitializationToRust() {
		String java = """
			class A {
				void init() {
					int[] arr = {1, 2, 3};
				}
			}
			""";
		String expected = """
			struct A;

			impl A {
				fn init(&self) {
					let arr: [i32; _] = [1, 2, 3];
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertMultidimensionalArrayToRust() {
		String java = """
			class A {
				void init() {
					int[][] a = { {1, 2}, {3, 4} };
				}
			}
			""";
		String expected = """
			struct A;

			impl A {
				fn init(&self) {
					let a: [[i32; _]; _] = [[1, 2], [3, 4]];
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertArrayDeclaration() {
		String java = """
			class A { void m() { int[] b = { 1, 2 }; } }
			""";
		String expected = """
			struct A;

			impl A {
				fn m(&self) {
					let b: [i32; _] = [1, 2];
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);

		String java2 = """
			class A { void m() { int[][] d = { { 1, 4, 5, 6 }, { 1, 6 } }; } }
			""";
		String expected2 = """
			struct A;

			impl A {
				fn m(&self) {
					let d: [[i32; _]; _] = [[1, 4, 5, 6], [1, 6]];
				}
			}
			""";
		Java2Rust.assertConversion(java2, expected2);
	}
}
