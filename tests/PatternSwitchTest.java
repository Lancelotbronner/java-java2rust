import org.junit.jupiter.api.Test;

public class PatternSwitchTest {

	@Test
	public void canConvertPatternSwitchToRust() {
		Java2Rust.assertConversion(
			"""
				public record Pair(int a, int b) {
				}
				public class A {
					String describe(Object o) {
						return switch (o) {
							case Pair(int x, int y) -> "pair " + x + y;
							case String s -> "str " + s;
							case Integer i -> "int " + i;
							default -> "other";
						};
					}
				}
				""", """
				#[derive(Debug, Hash, Eq, PartialEq)]
				pub struct Pair;
				
				pub struct A;
				
				impl A {
					fn describe(&self, o: ()) -> String {
						return match o {
						/* RecordPatternExprPair(int x, int y)
						*/  => "pair " + x + y,
						/* TypePatternExprString s
						*/  => "str " + s,
						/* TypePatternExprInteger i
						*/  => "int " + i,
						_ => "other",
						};
					}
				}""");
	}

	@Test
	public void canConvertGuardedPatternsToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					String describe(Object o) {
						return switch (o) {
							case Integer i when i > 0 -> "positive";
							case Integer i -> "non-positive";
							default -> "other";
						};
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn describe(&self, o: ()) -> String {
						return match o {
						/* TypePatternExprInteger i
						*/  if i > 0 => "positive",
						/* TypePatternExprInteger i
						*/  => "non-positive",
						_ => "other",
						};
					}
				}""");
	}

}
