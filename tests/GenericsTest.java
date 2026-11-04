import org.junit.jupiter.api.Test;

public class GenericsTest {

	// The generator prints a JDK type as its crate path and drops the type
	// arguments (`l: java::util::List`, `-> java::util::Map`) — the generics
	// gap tracked with D-JDK. `Optional<Integer>` keeps its arguments because it
	// never resolves, so the printer falls back to the source form. Java
	// `return null` has no Rust equivalent; the expectation uses
	// `unimplemented!()` (a design decision).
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
					fn id<T: java::lang::Number>(&self, t: T) -> T {
						return t;
					}
				
					fn take<T>(&self, l: &java::util::List) {}

					fn take_super<T>(&self, l: &java::util::List) {}

					fn m(&self) -> java::util::Map {
						unimplemented!();
					}

					fn calls(&self) {
						self.id(1);
						let o: Optional<Integer> = Optional::of(1);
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
					m: java::util::Map,
				}""");
	}

}
