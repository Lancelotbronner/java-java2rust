import org.junit.jupiter.api.Test;

public class RecordTest {

	@Test
	public void canConvertRecordToRust() {
		String java = """
			public record Point(int x, int y) {}
			""";
		String expected = """
			#[derive(Debug, Hash, Eq, PartialEq)]
			pub struct Point;
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertRecordWithBodyToRust() {
		Java2Rust.assertConversion(
			"""
				public record P(int a, String b) {
					public boolean isBig() { return a > 10; }
					public P { }
					public boolean equals(Object o) { return true; }
					public int hashCode() { return 1; }
					public String toString() { return "P"; }
				}
				""", """
				#[derive(Debug, Hash, Eq, PartialEq)]
				pub struct P;""");
	}

	@Test
	public void canConvertRecordImplementsToRust() {
		Java2Rust.assertConversion(
			"""
				public interface Big {
					boolean big();
				}
				public record P2(int a) implements Big {
					public boolean big() { return a > 10; }
				}
				""", """
				pub trait Big {
					fn big(&self) -> bool;
				}

				#[derive(Debug, Hash, Eq, PartialEq)]
				pub struct P2;""");
	}
	@Test
	public void canConvertRecordCustomMethodsToRust() {
		String java = """
		public record P(int a) {
			@Override public boolean equals(Object o) { return true; }
			@Override public int hashCode() { return a; }
			@Override public String toString() { return String.valueOf(a); }
		}
		""";
		String expected = """
		#[derive(Debug, Hash, Eq, PartialEq)]
		pub struct P;
		""";
		Java2Rust.assertConversion(java, expected);
	}
}