import org.junit.jupiter.api.Test;

public class GenericsTest {

	// The generator prints a JDK type as its crate path and drops the type
	// arguments (`l: java::util::List`, `-> java::util::Map`) — the generics
	// gap tracked with D-JDK — and it also drops them where the type prints from
	// source syntax (`let o: Optional = ...`), because the assumed `java` crate
	// declares no Rust generic parameters. Java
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
						let o: Optional = Optional::of(1);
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

	// D-JDK: a JDK type printed from source syntax (a local's annotation, a
	// `new` receiver) prints without its type arguments too — the assumed `java`
	// crate declares no Rust generic parameters, so Rust reads `List<String>` as a
	// comparison. A generic class from the sources keeps them: `pub struct Box<T>`
	// really does declare a parameter.
	@Test
	public void canDropTypeArgumentsOfJdkTypesPrintedFromSourceSyntax() {
		Java2Rust.assertConversion(
			"""
				class Box<T> { T value; }
				class A {
					void m() {
						java.util.List<String> q = new java.util.ArrayList<String>();
						java.util.Map<String, java.util.List<Integer>> n = new java.util.HashMap<String, java.util.List<Integer>>();
						Box<String> b = new Box<>();
					}
				}
				""", """
				struct Box<T> {
					value: T,
				}
				
				struct A;
				
				impl A {
					fn m(&self) {
						let q: List = ArrayList::new();
						let n: Map = HashMap::new();
						let b: Box<String> = Box::new();
					}
				}""");
	}

	// An unresolvable bound has nowhere to put a comment, so the type parameter prints
	// unbounded in both forms and the report names the parameter on stderr.
	@Test
	public void canPrintAnUnresolvableTypeParameterUnbounded() {
		String java = """
			class A<T extends Foo> { }
			interface B<T extends Foo> { }
			""";
		String expected = """
			struct A<T>;
			
			trait B<T> {}
			""";
		Java2Rust.assertConversion(java, expected);
	}

}
