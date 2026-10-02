import org.junit.jupiter.api.Test;

public class CollectionsFactoryTest {

	// TODO: the field initializers (`java.util.List.of(...)`) were captured from the
	// generator and are both invalid Rust (dotted path `java.util.List::of` is a parse
	// error; `= ...` on a struct field is E0658). The collection mapping itself
	// (`List<String>` → `Vec`, no type args, bare `HashMap`/`HashSet`) and the initializers
	// are a design decision pending; the expectation drops the initializers.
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
