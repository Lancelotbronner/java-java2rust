import org.junit.jupiter.api.Test;

public class RecordPatternTest {

	@Test
	public void canConvertRecordPatternToRust() {
		Java2Rust.assertConversion(
			"""
				public record Pair(int a, int b) {
				}
				public class A {
					int sum(Object o) {
						if (o instanceof Pair(int x, int y)) {
							return x + y;
						}
						return 0;
					}
				}
				""", """
				#[derive(Debug, Hash, Eq, PartialEq)]
				pub struct Pair;
				
				pub struct A;
				
				impl A {
					fn sum(&self, o: ()) -> i32 {
						if o instanceof Pair {
							return x + y;
						}
						return 0;
					}
				}""");
	}

}
