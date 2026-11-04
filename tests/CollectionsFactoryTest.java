import org.junit.jupiter.api.Test;

public class CollectionsFactoryTest {

	// D-JDK: the collection types print as paths into the `java` crate
	// (`java::util::List` etc.) with their type arguments dropped — a generics
	// gap; no `Vec`/`HashMap` aliasing happens.
	// D3: struct field initializers are dropped (Rust struct fields have no default
	// values); D2: the old `= java.util.List::of(...)` initializers also used an
	// unstripped dotted call scope.
	@Test
	public void canConvertCollectionsFactoriesToRust() {
		// D3: drop the (invalid Rust) field initializers; the types keep their JDK paths
		Java2Rust.assertConversion(
			"""
				public class A {
					java.util.List<String> l = java.util.List.of("a");
					java.util.Map<String, Integer> m = java.util.Map.of("a", 1);
					java.util.Set<String> s = java.util.Set.of("a");
				}
				""", """
				pub struct A {
					l: java::util::List,
					m: java::util::Map,
					s: java::util::Set,
				}""");
	}

}
