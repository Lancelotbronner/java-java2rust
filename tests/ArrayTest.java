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

	// D4: array sizes are always `_` — no size is taken from the initializer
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

	@Test
	public void canConvertArrayCreationInExpressionPosition() {
		String java = """
			class A {
				void m(int[] p, int[][] q) {
					m(new int[]{1, 2});
					q(new int[2][3]);
					return2();
				}
				int[] return2() {
					return new int[]{1, 2};
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn m(&self, p: &[i32], q: &[&[i32]]) {
					self.m(&[1, 2]);
					self.q(&[[0; 3]; 2]);
					self.return2();
				}
			
				fn return2(&self) -> &[i32] {
					return &[1, 2];
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertArrayCreationInFieldAndStatic() {
		String java = """
			class A {
				int[] f = new int[]{1, 2};
				static final int[] F = new int[]{3};
			}
			""";
		String expected = """
			struct A {
				f: &[i32] = &[1, 2],
			}
			
			static F: &[i32] = &[3];
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertArrayCreationLocalDeclaration() {
		String java = """
			class A {
				void m(String[] p) {
					int[] b = new int[]{1, 2};
					for (int x : new int[]{1, 2}) {}
					String[] s = new String[1];
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn m(&self, p: &[java::lang::String]) {
					let b: [i32; _] = [1, 2];
					for x in [1, 2] {}
					let s: [Option<String>; 1] = [None; 1];
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	/// The remaining slice sites: a multi-dimensional value keeps one `&` per level (`&[&[1, 2],
	/// &[3, 4]]`, because a slice's element type is the component the model declares a slice of), a
	/// field assignment takes the reference the declared field type asks for, and a field initializer
	/// stays on its struct field already at its slice shape. Constructors omit that field with `..`.
	/// The one site this design does NOT fix: a *named* array variable passed to a `&[T]` parameter -
	/// `&a` on a `[T; _]` local is the fix, and the transpiler does not know to add it.
	@Test
	public void canConvertArrayValuesAtSliceSites() {
		String java = """
			class A {
				static int[][] M = {{1, 2}, {3, 4}};
				int[][] m = {{5, 6}, {7, 8}};
				void g() { this.m = new int[][]{{9, 10}}; n(new int[][]{{11, 12}}); }
				void n(int[][] q) { }
			}
			""";
		String expected = """
			struct A {
				m: &[&[i32]] = &[&[5, 6], &[7, 8]],
			}
			
			impl A {
				fn g(&mut self) {
					self.m = &[&[9, 10]];
					self.n(&[&[11, 12]]);
				}
			
				fn n(&self, q: &[&[i32]]) {}
			}
			
			static M: &[&[i32]] = &[&[1, 2], &[3, 4]];
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertArrayFieldDefaultAndConstructorUpdate() {
		String java = """
			class A { int[] f = new int[]{1, 2}; A() { } }
			""";
		String expected = """
			struct A {
				f: &[i32] = &[1, 2],
			}
			
			impl A {
				fn new() -> crate::A {
					let mut self_ = A {
						..
					};
					self_
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void cannotConvertAnArrayVariableAtASliceSite() {
		String java = """
			class A {
				void m(int[] p) {
					int[] a = new int[]{1, 2};
					m(a);
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn m(&self, p: &[i32]) {
					let a: [i32; _] = [1, 2];
					self.m(a);
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
