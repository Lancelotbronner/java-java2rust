import org.junit.jupiter.api.Test;

public class CollectionsFactoryTest {

	// D1 (resolved in T2): collection aliases print bare WITH type args
	// (`List<String>` → `Vec<String>`, `HashMap<K,V>`, `HashSet<T>`).
	// D3: struct field initializers are dropped (Rust struct fields have no default
	// values); D2: the old `= java.util.List::of(...)` initializers also used an
	// unstripped dotted call scope.
	@Test
	public void canConvertCollectionsFactoriesToRust() {
		// D2+D3: drop the (invalid Rust) field initializers, keep bare collection aliases
		Java2Rust.assertConversion(
			"""
				public class A {
					java.util.List<String> l = java.util.List.of("a");
					java.util.Map<String, Integer> m = java.util.Map.of("a", 1);
					java.util.Set<String> s = java.util.Set.of("a");
				}
				""", """
				pub struct A {
					l: Vec<String>,
					m: HashMap<String, i32>,
					s: HashSet<String>,
				}""");
	}

}
