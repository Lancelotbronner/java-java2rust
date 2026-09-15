import org.junit.jupiter.api.Test;

public class MarkdownDocTest {

	@Test
	public void canConvertMarkdownDocCommentsToRust() {
		Java2Rust.assertConversion(
			"""
				/** # Title
				 * Some **bold** and `code` text.
				 */
				public class A {
				}
				""", """
				/// # Title
				/// Some **bold** and `code` text.
				pub struct A;""");
	}

}
