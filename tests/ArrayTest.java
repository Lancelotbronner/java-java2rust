import org.junit.jupiter.api.Test;

public class ArrayTest {
	//TODO: Add more tests for other array-related Java features if applicable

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
					let arr: [i32; 3] = [1, 2, 3];
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
