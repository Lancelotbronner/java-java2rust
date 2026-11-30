import org.junit.jupiter.api.Test;

public class StringTest {

	@Test
	public void canConvertStringLiteralToRust() {
		String java = """
			class A {
				void m() {
					String s = "hello";
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn m(&self) {
					let s: String = "hello";
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// D10's `format!` rewrite is rolled back: `+` stays `+` (the `java` crate is
	// assumed to give `String` the matching `Add` operators).
	@Test
	public void canConvertStringConcatenationToRust() {
		String java = """
			class A {
				void concat(int i) {
					String s = "5 choose " + i + " gdgahdgs";
				}
			}
			""";
		String expected = """
			struct A;
			
			impl A {
				fn concat(&self, i: i32) {
					let s: String = "5 choose " + i + " gdgahdgs";
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertStringMethodsToRust() {
		// D2: call scopes strip to the simple name (java.nio.file.Files::readString → Files::readString)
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
					fn m(&self, s: &java::lang::String) /* thrown(java.io.IOException) */ {
						let b: bool = s.isBlank();
						let t: String = s.strip();
						let lines: i64 = s.lines().count();
						let r: String = s.repeat(2);
						let e: bool = s.equals("x");
						let id: bool = s == "x";
						let c: String = Files::readString(&Path::of("f"));
						Files::writeString(&Path::of("f"), c);
					}
				}""");
	}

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
					fn m(&self) -> java::lang::String {
						let s: String = r#"
						line1
						line2
						"#;
						return s;
					}
				}
				""");
	}

}
