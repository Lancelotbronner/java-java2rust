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

	// A record body declares ordinary members: they are visited, analyzed and printed in the
	// record's impl block exactly like a class's — the render used to stop at the struct header
	// whenever it had no instance fields. The compact constructor in the snippet is still skipped
	// (no DeclVisitor) and the component fields are a separate open item, hence self.a here.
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
				pub struct P;

				impl P {
					pub fn is_big(&self) -> bool {
						return self.a > 10;
					}

					pub fn equals(&self, o: &java::lang::Object) -> bool {
						return true;
					}

					pub fn hash_code(&self) -> i32 {
						return 1;
					}

					pub fn to_string(&self) -> java::lang::String {
						return "P";
					}
				}""");
	}

	// The impl-for block is still missing for a record: javaparser resolves a record declaration's
	// getAllInterfaces() to null (JavaParserRecordDeclaration#getAllInterfaces is a stub), so analyzeRecord
	// gets no interface to render — while the body method now prints in the inherent impl block.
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
				pub struct P2;

				impl P2 {
					pub fn big(&self) -> bool {
						return self.a > 10;
					}
				}""");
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
	// module level, so every use of it prints that module path. An empty body prints no more:
	// like a field-less class, the record is a header-only struct.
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

		impl P {
			pub fn equals(&self, o: &java::lang::Object) -> bool {
				return true;
			}

			pub fn hash_code(&self) -> i32 {
				return self.a;
			}

			pub fn to_string(&self) -> java::lang::String {
				return String::valueOf(self.a);
			}
		}
		""";
		Java2Rust.assertConversion(java, expected);
	}

	// D-CONST applies to records as it does to classes: a compile-time constant static
	// renders inside the impl block, any other static as a module-level global after the item.
	@Test
	public void canPrintARecordsBodyStaticsToRust() {
		String java = """
		public record P(int a) {
			public static final int LIMIT = 7;
			static int s = 2;
			public int seven() { return 7; }
		}
		""";
		String expected = """
		#[derive(Debug, Hash, Eq, PartialEq)]
		pub struct P;

		impl P {
			pub const LIMIT: i32 = 7;

			pub fn seven(&self) -> i32 {
				return 7;
			}
		}

		static s: i32 = 2;
		""";
		Java2Rust.assertConversion(java, expected);
	}
}