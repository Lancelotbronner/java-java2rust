import org.junit.jupiter.api.Test;

public class CollectionsFactoryTest {

	// D-JDK: collection types print as paths into the assumed `java` crate and their
	// type arguments are dropped; Java factory-call initializers are retained as field defaults.
	@Test
	public void canConvertCollectionsFactoriesToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					java.util.List<String> l = java.util.List.of("a");
					java.util.Map<String, Integer> m = java.util.Map.of("a", 1);
					java.util.Set<String> s = java.util.Set.of("a");
				}
				""", """
				pub struct A {
					l: java::util::List = List::of("a"),
					m: java::util::Map = Map::of("a", 1),
					s: java::util::Set = Set::of("a"),
				}""");
	}

}
