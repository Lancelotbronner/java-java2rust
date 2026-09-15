import org.junit.jupiter.api.Test;

public class CollectionsFactoryTest {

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
					l: Vec = java.util.List::of("a"),
					m: HashMap = java.util.Map::of("a", 1),
					s: HashSet = java.util.Set::of("a"),
				}""");
	}

}
