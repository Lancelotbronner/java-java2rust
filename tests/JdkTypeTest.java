import org.junit.jupiter.api.Test;

public class JdkTypeTest {

	// The JDK is not transpiled: a `java` crate that mirrors the JDK is assumed, so a JDK
	// type in a resolved position prints as a path into that crate (`java.lang.String` ->
	// `java::lang::String`) rather than a Rust built-in or a `/* Java */ … /**/` marker.
	// TODO: the generator still drops the type arguments of `List<String>` (a generics gap)
	// and prints the unqualified receiver of `Optional.of` (see Coverage.md name mapping).
	@Test
	public void jdkTypesPrintAsJavaCratePaths() {
		Java2Rust.assertConversion(
			"""
				public class A {
					String s;
					java.util.List<String> items;

					public java.util.Optional<String> pick(String key) {
						return java.util.Optional.of(key);
					}
				}
				""", """
				pub struct A {
					s: java::lang::String,
					items: java::util::List,
				}

				impl A {
					pub fn pick(&self, key: &java::lang::String) -> java::util::Optional {
						return Optional::of(key);
					}
				}"""
			);
	}

	// Primitives keep their Rust mapping; boxed JDK classes follow the `java` crate instead,
	// so `int` stays `i32` while `java.lang.Integer` becomes `java::lang::Integer`.
	@Test
	public void primitivesKeepRustMappingWhileBoxedTypesFollowTheJdkCrate() {
		Java2Rust.assertConversion(
			"""
				public class A {
					int i;
					java.lang.Integer n;
					boolean flag;
					java.lang.Boolean boxed;
				}
				""", """
				pub struct A {
					i: i32,
					n: java::lang::Integer,
					flag: bool,
					boxed: java::lang::Boolean,
				}"""
			);
	}

}
