import org.junit.jupiter.api.Test;

public class AnnotationTest {

	// TODO: `return xs[0]` on `xs: &[T]` is E0508 (cannot move out of a non-Copy slice);
	// taking `T...` by ownership or by `Clone` is a design decision pending.
	@Test
	public void canConvertMiscAnnotationsToRust() {
		Java2Rust.assertConversion(
			"""
				@Deprecated
				public class A {
					@SuppressWarnings("unchecked")
					@SafeVarargs
					public final <T> T m(T... xs) { return xs[0]; }
				}
				""", """
				pub struct A;
				
				impl A {
					pub fn m<T>(&self, xs: &[T]) -> T {
						return xs[0];
					}
				}""");
	}


	// TODO: `#[test]` may only be applied to free functions; the generator must drop
	// `&self` for `@Test` methods (currently a rustc attribute error).
	@Test
	public void testTestAnnotation() {
		String java = "class A { @Test void testMethod() { int i; } }";
		String expected = """
			struct A;
			
			impl A {
				#[test]
				fn test_method() {
					let i: i32;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// An annotation type declaration is a type like any other nested one: it becomes an item,
	// so its uses print the registered path (`crate::Command`) instead of the unknown-type marker,
	// and the declaration prints as a trait. Its members are javaparser's own
	// AnnotationMemberDeclaration — never a MethodDeclaration — so they need their own info to
	// give the trait its required methods.
	@Test
	public void canConvertNestedAnnotationDeclarationToRust() {
		String java = """
			class A {
				@interface Command {
					String value();
				}
			
				Command cmd;
			
				void m(Command c) {}
			}
			""";
		String expected = """
			struct A {
				cmd: crate::Command,
			}
			
			impl A {
				fn m(&self, c: &crate::Command) {}
			}
			
			trait Command {
				fn value(&self) -> java::lang::String;
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// A top-level annotation prints too, and a member keeps its signature when the declaration
	// gives it a `default`: Rust traits have no default a method can carry, so the value is dropped
	// and reported (see stderr.log), while the return type prints through the usual tables.
	@Test
	public void canConvertAnnotationMembersWithDefaultsToRust() {
		String java = """
			@interface Top {
				String name();
			
				int[] counts() default {};
			}
			""";
		String expected = """
			trait Top {
				fn name(&self) -> java::lang::String;
			
				fn counts(&self) -> &[i32];
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
