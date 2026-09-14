import org.junit.jupiter.api.Test;

public class CommentTests {
	//TODO: Rename file and class to CommentTest to match the other files
	//TODO: Add more tests for other comment-related or javadoc-related Java features if applicable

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
				///! License
				// Comment
				
				/// Class.
				pub struct C;
				""");
	}

	@Test
	public void caseTest() {
		Java2Rust.assertConversion(
			"""
				public class C {
					public void glfwErrorCapture() {}
				}
				""", """
				pub struct C;
				
				impl C {
					pub fn glfw_error_capture(&self) {}
				}
				""");
	}
}
