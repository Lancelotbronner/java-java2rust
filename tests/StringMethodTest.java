import org.junit.jupiter.api.Test;

public class StringMethodTest {

	@Test
	public void canConvertStringMethodsToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					void m(String s) throws java.io.IOException {
						boolean b = s.isBlank();
						String t = s.strip();
						long lines = s.lines().count();
						String r = s.repeat(2);
						boolean e = s.equals("x");
						boolean id = s == "x";
						String c = java.nio.file.Files.readString(java.nio.file.Path.of("f"));
						java.nio.file.Files.writeString(java.nio.file.Path.of("f"), c);
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self, s: String) /* thrown(java.io.IOException) */ {
						let b: bool = s.isBlank();
						let t: String = s.strip();
						let lines: i64 = s.lines().count();
						let r: String = s.repeat(2);
						let e: bool = s.equals("x");
						let id: bool = s == "x";
						let c: String = java.nio.file.Files::readString(&java.nio.file.Path::of("f"));
						java.nio.file.Files::writeString(&java.nio.file.Path::of("f"), c);
					}
				}""");
	}

}
