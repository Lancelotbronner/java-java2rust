import org.junit.jupiter.api.Test;

public class BlockTest {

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

	@Test
	public void canConvertBlockWithDeclarationsToRust() {
		String java = """
			class A {
				void m() {
					{ int x = 5; }
					{ int y = 6; }
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn m(&self) {
					{
						let x: i32 = 5;
					}
					{
						let y: i32 = 6;
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
