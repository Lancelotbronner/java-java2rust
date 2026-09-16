import org.junit.jupiter.api.Test;

public class GenericsTest {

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
				
					fn take<T>(&self, l: Vec) {}
				
					fn take_super<T>(&self, l: Vec) {}
				
					fn m(&self) -> HashMap {
						return null;
					}
				
					fn calls(&self) {
						self.id(1);
						let o: java.util.Optional<Integer> = java.util.Optional::of(1);
					}
				}""");
	}

	@Test
	public void canConvertGenerics() {
		String java = """
			class D {}
			class A<B, C extends D, E> { C i; }
			""";
		String expected = """
			struct D;

			struct A<B, C: crate::D, E> {
				i: C,
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertNestedGenericsToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					java.util.Map<String, java.util.List<Integer>> m = new java.util.HashMap<>();
				}
				""", """
				pub struct A {
					m: HashMap = java.util.HashMap<>::new(),
				}""");
	}

}
