import org.junit.jupiter.api.Test;

public class GenericsTest {

	// TODO: the generator drops generic arguments and wildcards (`l: Vec` is E0107);
	// the expectation restores them as `Vec<T>`. `-> HashMap` is a missing-generics
	// error; the expectation maps the Java arguments (`HashMap<String, Vec<i32>>`).
	// Java `return null` has no Rust equivalent; the expectation uses
	// `unimplemented!()` (a design decision). The dotted FQNs are parse errors;
	// the expectation uses bare (unresolved) names.
	@Test
	public void canConvertGenericsBoundsAndWildcardsToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					<T extends Number> T id(T t) { return t; }
					<T> void take(java.util.List<? extends T> l) {}
					<T> void takeSuper(java.util.List<? super T> l) {}
					java.util.Map<String, java.util.List<Integer>> m() { return null; }
					void calls() {
						id(1);
						java.util.Optional<Integer> o = java.util.Optional.of(1);
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn id<T: /* Java */ java::lang::Number /**/>(&self, t: T) -> T {
						return t;
					}
				
					fn take<T>(&self, l: Vec<T>) {}

					fn take_super<T>(&self, l: Vec<T>) {}

					fn m(&self) -> HashMap<String, Vec<i32>> {
						unimplemented!();
					}

					fn calls(&self) {
						self.id(1);
						let o: Optional<i32> = Optional::of(1);
					}
				}""");
	}

	// TODO: a Java class bound (`C extends D`) has no Rust equivalent (Rust bounds
	// must be traits; `C: crate::D` is E0404); the expectation drops the bound.
	@Test
	public void canConvertGenerics() {
		String java = """
			class D {}
			class A<B, C extends D, E> { C i; }
			""";
		String expected = """
			struct D;

			struct A<B, C, E> {
				i: C,
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// TODO: the generator emits a bare `HashMap` (missing generic arguments), the
	// dotted FQN with a `<>` diamond (a parse error), and a field initializer
	// (E0658, not stable Rust). The expectation maps the Java argument types and
	// drops the initializer.
	@Test
	public void canConvertNestedGenericsToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					java.util.Map<String, java.util.List<Integer>> m = new java.util.HashMap<>();
				}
				""", """
				pub struct A {
					m: HashMap<String, Vec<i32>>,
				}""");
	}

}
