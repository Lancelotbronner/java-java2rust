import org.junit.jupiter.api.Test;

public class NameTest {

	@Test
	public void testMethodCall() {
		String java = "class A { void m() { xAA.xAAB(); } }";
		String expected = """
		struct A;

		impl A {
			fn m(&self) {
				x_a_a.x_a_a_b();
			}
		}
		""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void testVarDecl() {
		String java = "class A { void m() { String xTestString; } }";
		String expected = """
		struct A;

		impl A {
			fn m(&self) {
				let x_test_string: String;
			}
		}
		""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void testMethodDecl() {
		String java = "class A { String methodMIs(); }";
		String expected = """
		struct A;

		impl A {
			fn method_m_is(&self) -> String {}
		}
		""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void testTestAnnotation() {
		String java = "class A { @Test void testMethod() { int i; } }";
		String expected = """
		struct A;

		impl A {
			#[test]
			fn test_method(&self) {
				let i: i32;
			}
		}
		""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void testFieldName() {
		String java = "class A { int someJavaField; }";
		String expected = """
		struct A {
			some_java_field: i32,
		}
		""";
		Java2Rust.assertConversion(java, expected);
	}
}