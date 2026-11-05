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
	// A record is a type like any other: declaring it must register it, or every
	// field, parameter and return of its type prints as an unknown-type placeholder while
	// the struct itself renders fine.
	@Test
	public void canPrintARecordUsedInSignatures() {
		String java = """
			record Snippet(String text, int line) {}

			class Other {
				Snippet snippet;
				void m(Snippet s) {
					snippet = s;
				}
			}
			""";
		String expected = """
			#[derive(Debug, Hash, Eq, PartialEq)]
			struct Snippet;

			struct Other {
				snippet: crate::Snippet,
			}

			impl Other {
				fn m(&mut self, s: &crate::Snippet) {
					self.snippet = s;
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// A record declared inside a class — a harness's own data records — is lifted to
	// module level, so every use of it prints that module path. The body stays empty because
	// a field inside a record body is a separate, still unresolved case.
	@Test
	public void canPrintANestedRecordType() {
		Java2Rust.assertConversion(
			"""
				class TestParser {
					public record Where(String file, int line) {
					}
					Where where;
				}
				""", """
				struct TestParser {
					r#where: crate::Where,
				}

				#[derive(Debug, Hash, Eq, PartialEq)]
				pub struct Where;""");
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