import org.junit.jupiter.api.Test;

public class JdkTypeTest {

	// The JDK is not transpiled: a `java` crate that mirrors the JDK is assumed. Types visible
	// through `java.lang` or an explicit import print by their imported name; other JDK types
	// retain their `java::...` crate path rather than becoming built-ins or `/* Java */` markers.
	// TODO: the generator still drops the type arguments of `List<String>` (a generics gap)
	// and prints the unqualified receiver of `Optional.of` (see Coverage.md name mapping).
	@Test
	public void visibleJdkTypesUseImportsAndOtherTypesKeepPaths() {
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
				use java::lang::*;

				pub struct A {
					s: String,
					items: java::util::List,
				}
				
				impl A {
					pub fn pick(&self, key: &String) -> java::util::Optional {
						return Optional::of(key);
					}
				}
				""");
	}

	// Primitives keep their Rust mapping; boxed JDK classes follow the `java` crate, with the
	// implicit `java.lang` import shortening `java.lang.Integer` to `Integer`.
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
				use java::lang::*;

				pub struct A {
					i: i32,
					n: Integer,
					flag: bool,
					boxed: Boolean,
				}
				""");
	}

}
