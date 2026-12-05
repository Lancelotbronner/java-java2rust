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
		use java::lang::*;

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
		use java::lang::*;

		struct A;

		impl A {
			fn method_m_is(&self) -> String {}
		}
		""";
		Java2Rust.assertConversion(java, expected);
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

	// A call javaparser cannot resolve still knows its scope, and the scope decides the
	// separator: a scope that names a type is a static call, so it must print through the
	// type with `::` (the way a resolved static call does) rather than with a plain dot.
	@Test
	public void unresolvedCallOnATypeScopeUsesColonColon() {
		Java2Rust.assertConversion(
			"class A { void m() { A.tool(1); } }", """
				struct A;
				
				impl A {
					fn m(&self) {
						A::tool(1);
					}
				}
				""");
	}

	// The other half of that fallback: a variable's scope resolves to its declared
	// type's name, which is not the scope's own name, so the call is an instance call and
	// keeps the dot.
	@Test
	public void unresolvedCallOnAVariableScopeKeepsTheDot() {
		Java2Rust.assertConversion(
			"class A { void m() { String s; s.tool(1); } }", """
			use java::lang::*;

			struct A;

			impl A {
				fn m(&self) {
					let s: String;
					s.tool(1);
				}
			}
			""");
	}

	// When the scope is absent entirely the receiver still has to come from somewhere:
	// the member the call sits in - an instance member calls through `self.`, a static one
	// through its declaring type, the same D-PATH type path a resolved static sibling call
	// gets from `resolved.declaringType()` (otherwise the call prints as invalid Rust like
	// `.tool(1);`).
	@Test
	public void unresolvedCallInAnInstanceMemberQualifiesWithSelf() {
		Java2Rust.assertConversion(
			"class A { void m() { tool(1); } }", """
				struct A;
				
				impl A {
					fn m(&self) {
						self.tool(1);
					}
				}
				""");
	}

	@Test
	public void unresolvedCallInAStaticMemberQualifiesWithItsType() {
		Java2Rust.assertConversion(
			"class A { static void m() { tool(1); } }", """
				struct A;
				
				impl A {
					fn m() {
						crate::A::tool(1);
					}
				}
				""");
	}

}
