import org.junit.jupiter.api.Test;

public class TextBlockTest {

	@Test
	public void canConvertTextBlockToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					String m() {
						String s = ""\"
						line1
						line2
						""\";
						return s;
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self) -> String {
						let s: String = r#"
						line1
						line2
						"#;
						return s;
					}
				}""");
	}

}
