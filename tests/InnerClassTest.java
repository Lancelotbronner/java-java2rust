import org.junit.jupiter.api.Test;

public class InnerClassTest {

	@Test
	public void canConvertInnerClassesToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					int x = 1;
					class Inner {
						int m() { return x; }
					}
					static class Nested {
						int m() { return 1; }
					}
					void m() {
						class Local {
							int m() { return 2; }
						}
					}
				}
				""", """
				pub struct A {
					x: i32 = 1,
				}
				
				impl A {
					fn m(&self) {
						/* LocalClassDeclarationStmtclass Local {
					
					    int m() {
					        return 2;
					    }
					}
						*/\s
					}
				}
				
				struct Inner;
				
				impl Inner {
					fn m(&self) -> i32 {
						return ;
					}
				}
				
				struct Nested;
				
				impl Nested {
					fn m(&self) -> i32 {
						return 1;
					}
				}
				
				struct Local;
				
				impl Local {
					fn m(&self) -> i32 {
						return 2;
					}
				}""");
	}

	@Test
	public void canConvertAnonymousClassToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					Runnable r = new Runnable() {
						public void run() { System.out.println("run"); }
					};
					java.io.StringWriter w = new java.io.StringWriter(32) {
						void x() {}
					};
				}
				""", """
				pub struct A {
					r: /* Java */ java::lang::Runnable /**/ = Runnable::new() {
					pub fn run(&self) {
						System::out.println("run");
					}

				},
					w: /* Java */ java::io::StringWriter /**/ = java.io.StringWriter::new(32) {
					fn x(&self) {}

				},
				}""");
	}
	@Test
	public void canConvertAnonClassWithCtorArgsToRust() {
		String java = """
		public class A {
			Object m(Object o) {
				return new Object(o) { public String toString() { return "anon"; } };
			}
		}
		""";
		String expected = "pub struct A;\n\nimpl A {\n\tfn m(&self, o: ()) -> () {\n\t\treturn Object::new(o) {\n\t\t\tpub fn to_string(&self) -> String {\n\t\t\t\treturn \"anon\";\n\t\t\t}\n\t\n\t\t};\n\t}\n\n\tpub fn to_string(&self) -> String {\n\t\treturn \"anon\";\n\t}\n}";
		Java2Rust.assertConversion(java, expected);
	}
}
