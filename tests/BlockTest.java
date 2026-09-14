import org.junit.jupiter.api.Test;

public class BlockTest {
	//TODO: Add more tests for other block-related Java features if applicable

	@Test
	public void canConvertBlockStatementsToRust() {
		String java = """
			class A {
				void block() {
					{
						int x = 1;
						int y = 2;
					}
					System.out.println("done");
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn block(&self) {
					{
						let x: i32 = 1;
						let y: i32 = 2;
					}
					System::out.println("done");
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
