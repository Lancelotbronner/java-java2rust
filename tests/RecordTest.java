import org.junit.jupiter.api.Test;

public class RecordTest {

	@Test
	public void canConvertRecordToRust() {
		String java = """
			public record Point(int x, int y) {}
			""";
		String expected = """
			#[derive(Debug, Hash, Eq, PartialEq)]
			pub struct Point {
				x: i32,
				y: i32,
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// The header components ARE the record's fields — javaparser keeps them in
	// RecordDeclaration#getParameters, where the body's declarations do not reach — so a
	// component read by a body method needs a struct field, and a component of a class or
	// array type prints through the same tables a field's type does.
	@Test
	public void canPrintRecordComponentsAsFields() {
		String java = """
			record Point(int x, String label) {
				String describe() { return label + ":" + x; }
			}
			record Box(int[] data, String[] tail) {}
			""";
		String expected = """
			#[derive(Debug, Hash, Eq, PartialEq)]
			struct Point {
				x: i32,
				label: java::lang::String,
			}
			
			impl Point {
				fn describe(&self) -> java::lang::String {
					return self.label + ":" + self.x;
				}
			}
			
			#[derive(Debug, Hash, Eq, PartialEq)]
			struct Box {
				data: &[i32],
				tail: &[java::lang::String],
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	// A record body declares ordinary members: they are visited, analyzed and printed in the
	// record's impl block exactly like a class's — the render used to stop at the struct header
	// whenever it had no instance fields. The compact constructor in the snippet is still skipped
	// (no JavaPreanalyzer visitor); the header components print as the struct's fields.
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
				pub struct P {
					a: i32,
					b: java::lang::String,
				}
				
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

	// Records implement interfaces exactly like classes (javac compiles it; javaparser keeps
	// the list in getImplementedTypes), so analyzeRecord resolves them and the record gets the
	// same pre-rendered impl-for block a class would — the bare name for a package-private trait,
	// the crate-rooted path for a pub one.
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
				pub struct P2 {
					a: i32,
				}
				
				impl P2 {
					pub fn big(&self) -> bool {
						return self.a > 10;
					}
				}
				
				impl crate::Big for P2 {}""");
	}

	// A record may implement several interfaces; the blocks print in javaparser's
	// declaration order, and each is named the way the same-crate rule names a class's trait:
	// bare for a package-private one, crate-rooted for a pub one.
	@Test
	public void canPrintRecordImplementsMultipleInterfaces() {
		String java = """
			interface Small { }
			public interface Big { boolean big(); }
			public record Q(int a) implements Small, Big {
				public boolean big() { return a > 10; }
			}
			""";
		String expected = """
			trait Small {}
			
			pub trait Big {
				fn big(&self) -> bool;
			}
			
			#[derive(Debug, Hash, Eq, PartialEq)]
			pub struct Q {
				a: i32,
			}
			
			impl Q {
				pub fn big(&self) -> bool {
					return self.a > 10;
				}
			}
			
			impl Small for Q {}
			
			impl crate::Big for Q {}
			""";
		Java2Rust.assertConversion(java, expected);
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
			struct Snippet {
				text: java::lang::String,
				line: i32,
			}
			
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
	// module level, so every use of it prints that module path. Its components are its
	// fields, so the struct prints them even though its body is empty.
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
				pub struct Where {
					file: java::lang::String,
					line: i32,
				}""");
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
			pub struct P {
				a: i32,
			}
			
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
			pub struct P {
				a: i32,
			}
			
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
