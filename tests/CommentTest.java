import org.junit.jupiter.api.Test;

public class CommentTest {

	// TODO: the expectation (indented `// World` / `fn hello` / `fn world`) is the intended
	// form; the generator currently emits those lines without the trait-body indentation.
	@Test
	public void noDuplicateJavadocComments() {
		Java2Rust.assertConversion(
			"""
				/**
				 * Interface comment
				 */
				public interface X {
				  /**
				   * Hello
				   */
				  // World
				  int hello();
				
				  /**
				   * Just javadoc
				   */
				   int world();
				}
				""", """
				/// Interface comment
				pub trait X {
					/// Hello
					// World
					fn hello(&self) -> i32;
				
					/// Just javadoc
					fn world(&self) -> i32;
				}
				""");
	}

	// D11: re-pin `License` → `Licence` (verbatim from the source; the old pin was a
	// typo no generator change can satisfy — emitting `///!` at all is WS8's job)
	@Test
	public void packageDeclarationJavadoc() {
		Java2Rust.assertConversion(
			"""
				/**
				 * Licence
				 */
				// Comment
				package y;
				
				/**
				 * Class.
				 */
				public class C {}
				""", """
				///! Licence
				// Comment
				
				/// Class.
				pub struct C;
				""");
	}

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

	@Test
	public void canConvertLineComment() {
		Java2Rust.assertConversion(
			"""
				public class C {
					void m() {
						// a line comment
						int i = 1;
					}
				}
				""", """
				pub struct C;
				
				impl C {
					fn m(&self) {
						// a line comment
						let i: i32 = 1;
					}
				}
				""");
	}
}
